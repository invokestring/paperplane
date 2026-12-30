use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::overrides::{OverrideError, Overrides, ResolvedOverrides};
use crate::spec::analyze::{AnalysisError, FieldReport, analyze};
use crate::spec::ir::{Spec, TypeKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedSpec {
    pub spec: Spec,
    pub overrides: ResolvedOverrides,
    pub report: FieldReport,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SnapshotError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot parse Bot API HTML: {0}")]
    Html(#[source] Box<dyn std::error::Error>),
    #[error("overrides failed: {0}")]
    Overrides(#[from] OverrideError),
    #[error("specification analysis failed: {0}")]
    Analysis(#[from] AnalysisError),
    #[error("cannot serialize IR: {0}")]
    Serialize(#[from] serde_json::Error),
    #[error("cannot write {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("snapshots are outdated: {paths:?}; run cargo xtask spec parse")]
    Outdated { paths: Vec<PathBuf> },
    #[error("cannot write command output: {0}")]
    Output(#[from] io::Error),
}

pub fn load(root: &Path) -> Result<ParsedSpec, SnapshotError> {
    let path = root.join("spec/bot-api.html");
    let html =
        std::fs::read_to_string(&path).map_err(|source| SnapshotError::Read { path, source })?;
    let mut spec = super::parse::parse(&html).map_err(SnapshotError::Html)?;
    let overrides = Overrides::load(root)?.resolve(&mut spec)?;
    let report = analyze(&mut spec)?;
    Ok(ParsedSpec {
        spec,
        overrides,
        report,
    })
}

pub fn run(root: &Path, check: bool) -> Result<(), SnapshotError> {
    let parsed = load(root)?;
    let mut json = serde_json::to_string_pretty(&parsed.spec)?;
    json.push('\n');
    let outputs = [
        (root.join("spec/bot-api.json"), json),
        (root.join("spec/analysis.md"), report(&parsed)),
    ];
    if check {
        let mut paths = Vec::new();
        for (path, expected) in &outputs {
            match std::fs::read_to_string(path) {
                Ok(actual) if actual == *expected => {}
                Ok(_) => paths.push(path.clone()),
                Err(error) if error.kind() == io::ErrorKind::NotFound => paths.push(path.clone()),
                Err(source) => {
                    return Err(SnapshotError::Read {
                        path: path.clone(),
                        source,
                    });
                }
            }
        }
        if !paths.is_empty() {
            return Err(SnapshotError::Outdated { paths });
        }
    } else {
        for (path, contents) in &outputs {
            std::fs::write(path, contents).map_err(|source| SnapshotError::Write {
                path: path.clone(),
                source,
            })?;
        }
    }
    writeln!(
        io::stdout(),
        "Bot API {}: {} types, {} methods; snapshots {}",
        parsed.spec.version,
        parsed.spec.types.len(),
        parsed.spec.methods.len(),
        if check { "are current" } else { "written" }
    )?;
    Ok(())
}

fn report(parsed: &ParsedSpec) -> String {
    let objects = parsed
        .spec
        .types
        .iter()
        .filter(|definition| matches!(definition.kind, TypeKind::Object { .. }))
        .count();
    let unions = parsed
        .spec
        .types
        .iter()
        .filter(|definition| matches!(definition.kind, TypeKind::Union { .. }))
        .count();
    let markers = parsed.spec.types.len() - objects - unions;
    let mut report = format!(
        "# Bot API analysis\n\nVersion: {} ({})\n\nTypes: {} ({objects} objects, {unions} unions, {markers} markers)\n\nMethods with resolved results: {}\n\nString fields without an enum: {}\n\n",
        parsed.spec.version,
        parsed.spec.release_date,
        parsed.spec.types.len(),
        parsed.spec.methods.len(),
        parsed.report.strings_without_enum.len()
    );
    for field in &parsed.report.strings_without_enum {
        report.push_str("- `");
        report.push_str(field);
        report.push_str("`\n");
    }
    report
}
