use paperplane_types::{InputFile, UploadSource};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum HttpBody {
    Json(Vec<u8>),
    Multipart(Multipart),
}

impl HttpBody {
    pub fn as_json(&self) -> Option<&[u8]> {
        match self {
            Self::Json(bytes) => Some(bytes),
            Self::Multipart(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Multipart {
    pub fields: Vec<(String, String)>,
    pub files: Vec<MultipartFile>,
}

impl Multipart {
    #[must_use]
    pub fn new(
        fields: impl IntoIterator<Item = (String, String)>,
        files: impl IntoIterator<Item = MultipartFile>,
    ) -> Self {
        Self {
            fields: fields.into_iter().collect(),
            files: files.into_iter().collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MultipartFile {
    pub name: String,
    pub filename: String,
    pub source: UploadSource,
}

impl MultipartFile {
    #[must_use]
    pub fn new(name: impl Into<String>, filename: impl Into<String>, source: UploadSource) -> Self {
        Self {
            name: name.into(),
            filename: filename.into(),
            source,
        }
    }
}

pub(crate) trait PrepareFiles {
    fn collect_files(&mut self, files: &mut Vec<MultipartFile>);
}

impl PrepareFiles for InputFile {
    fn collect_files(&mut self, files: &mut Vec<MultipartFile>) {
        if let Self::Upload { name, source } = self {
            let existing = files
                .iter()
                .find(|file| file.filename == *name && file.source == *source);
            let part = if let Some(file) = existing {
                file.name.clone()
            } else {
                let part = format!("paperplane_file_{}", files.len());
                files.push(MultipartFile::new(&part, name.clone(), source.clone()));
                part
            };
            *self = Self::file_id(format!("attach://{part}"));
        }
    }
}

crate::visit::containers!(PrepareFiles, collect_files, files: &mut Vec<MultipartFile>);

pub(crate) fn prepare<T: PrepareFiles + Serialize>(
    mut payload: T,
) -> Result<HttpBody, serde_json::Error> {
    let mut files = Vec::new();
    payload.collect_files(&mut files);
    if files.is_empty() {
        return serde_json::to_vec(&payload).map(HttpBody::Json);
    }
    let serde_json::Value::Object(parameters) = serde_json::to_value(payload)? else {
        return Err(<serde_json::Error as serde::ser::Error>::custom(
            "multipart method payload must be an object",
        ));
    };
    let mut fields = Vec::new();
    for (name, value) in parameters {
        let value = if let serde_json::Value::String(value) = value {
            value
        } else {
            serde_json::to_string(&value)?
        };
        fields.push((name, value));
    }
    Ok(HttpBody::Multipart(Multipart::new(fields, files)))
}

include!("generated/uploads.rs");
