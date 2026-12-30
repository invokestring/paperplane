use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::num::{ParseIntError, TryFromIntError};
use std::path::{Path, PathBuf};
use std::time::Duration;

use paperplane_client::{Bot, InvalidToken, Method, Token};
use serde::Serialize;
use serde_json::Value;

use super::generate::{FixtureError, fields};
use crate::spec::ir::Spec;
use crate::spec::snapshot::{self, SnapshotError};

const TOKEN_ENV: &str = "PAPERPLANE_TEST_TOKEN";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordReport {
    pub files: Vec<PathBuf>,
    pub next_offset: Option<i64>,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RecordError {
    #[error("environment variable PAPERPLANE_TEST_TOKEN {0}")]
    Environment(&'static str),
    #[error("invalid PAPERPLANE_TEST_TOKEN: {0}")]
    Token(#[from] InvalidToken),
    #[error("cannot load recorder specification: {0}")]
    Snapshot(#[from] SnapshotError),
    #[error("invalid recorder specification: {0}")]
    Fixture(#[from] FixtureError),
    #[error("cannot start recorder runtime: {0}")]
    Runtime(#[source] io::Error),
    #[error("getUpdates failed: {0}")]
    Backend(#[from] paperplane_client::Error),
    #[error("getUpdates timed out: {0}")]
    Timeout(#[source] tokio::time::error::Elapsed),
    #[error("recorded update does not match the Update schema: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("update {index} must contain an i64 update_id")]
    Update { index: usize },
    #[error("recorder counter exceeds the supported range")]
    Counter,
    #[error("too many identifiers: {0}")]
    IdentifierCount(#[from] TryFromIntError),
    #[error("invalid identifier: expected an integer, string, array or null")]
    Identifier,
    #[error("cannot access {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot write JSON to {path}: {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("cannot remove incomplete record {path}: {cleanup}; original error: {source}")]
    Cleanup {
        path: PathBuf,
        #[source]
        source: Box<RecordError>,
        cleanup: io::Error,
    },
    #[error("invalid --offset: {0}")]
    Offset(#[from] ParseIntError),
    #[error("usage: cargo xtask fixtures record [--offset <integer>]")]
    Arguments,
    #[error("redaction token must not be empty")]
    EmptyToken,
}

#[derive(Debug, Serialize)]
struct RawGetUpdates {
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<i64>,
    limit: i64,
    timeout: i64,
    allowed_updates: Vec<String>,
}

impl Method for RawGetUpdates {
    const NAME: &'static str = "getUpdates";
    type Response = Vec<Value>;
}

pub fn run(root: &Path, arguments: &[&str]) -> Result<RecordReport, RecordError> {
    let offset = match arguments {
        [] => None,
        ["--offset", value] => Some(value.parse()?),
        _ => return Err(RecordError::Arguments),
    };
    let raw = std::env::var_os(TOKEN_ENV)
        .ok_or(RecordError::Environment("is not set"))?
        .into_string()
        .map_err(|_| RecordError::Environment("is not valid Unicode"))?;
    let token = Token::parse(raw.clone())?;
    let bot = Bot::new(token);
    let parsed = snapshot::load(root)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(RecordError::Runtime)?;
    runtime.block_on(record(&bot, &parsed.spec, root, offset, &raw))
}

pub async fn record(
    bot: &Bot,
    spec: &Spec,
    root: &Path,
    offset: Option<i64>,
    secret: &str,
) -> Result<RecordReport, RecordError> {
    let allowed_updates = fields(spec, "Update")?
        .iter()
        .filter(|field| field.name != "update_id")
        .map(|field| field.name.clone())
        .collect();
    let method = RawGetUpdates {
        offset,
        limit: 100,
        timeout: 0,
        allowed_updates,
    };
    let mut updates = tokio::time::timeout(REQUEST_TIMEOUT, bot.execute(&method))
        .await
        .map_err(RecordError::Timeout)??;
    let mut next_offset = offset;
    for (index, value) in updates.iter().enumerate() {
        let id = value
            .get("update_id")
            .and_then(Value::as_i64)
            .ok_or(RecordError::Update { index })?;
        let next = id.checked_add(1).ok_or(RecordError::Counter)?;
        next_offset = Some(next_offset.map_or(next, |previous| previous.max(next)));
    }
    anonymize(&mut updates, secret)?;
    for value in &updates {
        let _: paperplane_types::Update = serde_json::from_value(value.clone())?;
    }
    let files = if updates.is_empty() {
        vec![]
    } else {
        append(&root.join("fixtures/updates/recorded"), &mut updates)?
    };
    Ok(RecordReport { files, next_offset })
}

pub fn anonymize(updates: &mut [Value], secret: &str) -> Result<(), RecordError> {
    if secret.is_empty() {
        return Err(RecordError::EmptyToken);
    }
    let mut anonymizer = Anonymizer {
        numbers: BTreeMap::new(),
        opaque: BTreeMap::new(),
        secret,
    };
    for update in updates {
        anonymizer.value(update)?;
    }
    Ok(())
}

struct Anonymizer<'a> {
    numbers: BTreeMap<String, i64>,
    opaque: BTreeMap<String, String>,
    secret: &'a str,
}

impl Anonymizer<'_> {
    fn value(&mut self, value: &mut Value) -> Result<(), RecordError> {
        match value {
            Value::Object(fields) => {
                for (key, value) in fields {
                    self.value(value)?;
                    if key == "id" || key.ends_with("_id") || key.ends_with("_ids") {
                        self.identifier(value)?;
                    } else if (key == "name"
                        || key == "title"
                        || key.ends_with("_name")
                        || key == "username")
                        && let Value::String(name) = value
                        && !name.is_empty()
                    {
                        *name = if key == "username" {
                            if name.starts_with('@') {
                                "@anonymous"
                            } else {
                                "anonymous"
                            }
                        } else {
                            "Anonymous"
                        }
                        .into();
                    }
                }
            }
            Value::Array(values) => {
                for value in values {
                    self.value(value)?;
                }
            }
            Value::String(value) => {
                *value = value
                    .replace(self.secret, "<redacted>")
                    .replace(&self.secret.replace(':', "%3A"), "<redacted>")
                    .replace(&self.secret.replace(':', "%3a"), "<redacted>");
            }
            _ => {}
        }
        Ok(())
    }

    fn identifier(&mut self, value: &mut Value) -> Result<(), RecordError> {
        match value {
            Value::Null => {}
            Value::Number(number) if number.is_i64() || number.is_u64() => {
                if number.as_i64() == Some(0) {
                    return Ok(());
                }
                let key = number.to_string();
                let next = next_index(self.numbers.len())?;
                let next = if number.as_i64().is_some_and(|number| number < 0) {
                    -next
                } else {
                    next
                };
                let anonymous = *self.numbers.entry(key).or_insert(next);
                *value = Value::from(anonymous);
            }
            Value::String(id) => {
                if id.is_empty() {
                    return Ok(());
                }
                let next = next_index(self.opaque.len())?;
                let anonymous = self
                    .opaque
                    .entry(id.clone())
                    .or_insert_with(|| format!("anonymous_id_{next}"));
                id.clone_from(anonymous);
            }
            Value::Array(values) => {
                for value in values {
                    self.identifier(value)?;
                }
            }
            _ => return Err(RecordError::Identifier),
        }
        Ok(())
    }
}

fn next_index(count: usize) -> Result<i64, RecordError> {
    i64::try_from(count)?
        .checked_add(1)
        .ok_or(RecordError::Counter)
}

fn append(directory: &Path, updates: &mut [Value]) -> Result<Vec<PathBuf>, RecordError> {
    std::fs::create_dir_all(directory).map_err(|source| io_error(directory, source))?;
    let mut index = 1_i64;
    let mut files = Vec::new();
    for (row, value) in updates.iter_mut().enumerate() {
        loop {
            let object = value
                .as_object_mut()
                .ok_or(RecordError::Update { index: row })?;
            object.insert("update_id".into(), Value::from(index));
            let path = directory.join(format!("update_{index:06}.json"));
            let opened = OpenOptions::new().write(true).create_new(true).open(&path);
            match opened {
                Ok(file) => {
                    write_record(file, &path, value)?;
                    files.push(path);
                    index = index.checked_add(1).ok_or(RecordError::Counter)?;
                    break;
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    index = index.checked_add(1).ok_or(RecordError::Counter)?;
                }
                Err(source) => return Err(io_error(&path, source)),
            }
        }
    }
    Ok(files)
}

fn write_record(mut file: File, path: &Path, value: &Value) -> Result<(), RecordError> {
    let result = serde_json::to_writer_pretty(&mut file, value)
        .map_err(|source| RecordError::Json {
            path: path.into(),
            source,
        })
        .and_then(|()| {
            file.write_all(b"\n")
                .map_err(|source| io_error(path, source))
        });
    drop(file);
    if let Err(source) = result {
        if let Err(cleanup) = std::fs::remove_file(path) {
            return Err(RecordError::Cleanup {
                path: path.into(),
                source: Box::new(source),
                cleanup,
            });
        }
        return Err(source);
    }
    Ok(())
}

fn io_error(path: &Path, source: io::Error) -> RecordError {
    RecordError::Io {
        path: path.into(),
        source,
    }
}
