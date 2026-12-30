pub mod generated;
pub mod readme;
pub mod version;

use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};

const CRATES_DIRECTORY: &str = "crates";
const SOURCE_DIRECTORY: &str = "src";
const GENERATED_DIRECTORY: &str = "generated";
const SPEC_SNAPSHOT: &str = "spec/bot-api.json";

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DocsError {
    #[error("cannot access {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot parse generated file {path}: {source}")]
    Syntax {
        path: PathBuf,
        #[source]
        source: syn::Error,
    },
    #[error("cannot parse manifest {path}: {source}")]
    Manifest {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("cannot parse the specification snapshot {path}: {source}")]
    Snapshot {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("the specification snapshot {0} has no version")]
    SnapshotVersion(PathBuf),
    #[error("cannot write the documentation report: {0}")]
    Output(#[source] std::io::Error),
    #[error("found {0} documentation problem(s)")]
    Violations(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub path: PathBuf,
    pub subject: String,
    pub problem: String,
}

impl fmt::Display for Violation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}: {}: {}",
            self.path.display(),
            self.subject,
            self.problem
        )
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub generated_items: usize,
    pub readmes: usize,
    pub versioned_documents: usize,
    pub violations: Vec<Violation>,
}

pub fn run(root: &Path, output: &mut impl Write) -> Result<(), DocsError> {
    let report = inspect(root)?;
    for violation in &report.violations {
        writeln!(output, "{violation}").map_err(DocsError::Output)?;
    }
    if !report.violations.is_empty() {
        return Err(DocsError::Violations(report.violations.len()));
    }
    writeln!(
        output,
        "checked {} generated items, {} package READMEs and {} documents naming the Bot API version, documentation is complete",
        report.generated_items, report.readmes, report.versioned_documents
    )
    .map_err(DocsError::Output)
}

pub fn inspect(root: &Path) -> Result<Report, DocsError> {
    let mut report = Report::default();
    for package in packages(root)? {
        inspect_generated(root, &package, &mut report)?;
        inspect_readme(root, &package, &mut report)?;
    }
    inspect_versions(root, &mut report)?;
    Ok(report)
}

fn inspect_generated(root: &Path, package: &Path, report: &mut Report) -> Result<(), DocsError> {
    let mut files = Vec::new();
    collect_generated(&package.join(SOURCE_DIRECTORY), false, &mut files)?;
    files.sort();
    for file in files {
        let source = read(&file)?;
        let parsed = syn::parse_file(&source).map_err(|source| DocsError::Syntax {
            path: file.clone(),
            source,
        })?;
        let inspection = generated::inspect(&parsed);
        report.generated_items += inspection.items;
        let path = relative(root, &file);
        report
            .violations
            .extend(inspection.problems.into_iter().map(|problem| Violation {
                path: path.clone(),
                subject: problem.item,
                problem: problem.kind.to_string(),
            }));
    }
    Ok(())
}

fn inspect_readme(root: &Path, package: &Path, report: &mut Report) -> Result<(), DocsError> {
    let manifest = package.join("Cargo.toml");
    let declared =
        readme::declared_path(&read(&manifest)?).map_err(|source| DocsError::Manifest {
            path: manifest.clone(),
            source,
        })?;
    if readme::shared(&declared) {
        return Ok(());
    }
    let path = readme::locate(root, package, &declared);
    report.readmes += 1;
    let Some(path) = path else {
        report.violations.push(Violation {
            path: relative(root, package).join(declared),
            subject: "README".into(),
            problem: readme::Problem::Missing.to_string(),
        });
        return Ok(());
    };
    let text = read(&root.join(&path))?;
    let problems = readme::problems(&path, &text, |chapter| root.join(chapter).is_file());
    report
        .violations
        .extend(problems.into_iter().map(|problem| Violation {
            path: path.clone(),
            subject: "README".into(),
            problem: problem.to_string(),
        }));
    Ok(())
}

fn inspect_versions(root: &Path, report: &mut Report) -> Result<(), DocsError> {
    let snapshot = root.join(SPEC_SNAPSHOT);
    let spec_version = version::snapshot_version(&read(&snapshot)?)
        .map_err(|source| DocsError::Snapshot {
            path: snapshot.clone(),
            source,
        })?
        .ok_or(DocsError::SnapshotVersion(snapshot))?;
    for document in version::DOCUMENTS {
        let text = read(&root.join(document))?;
        report.versioned_documents += 1;
        report
            .violations
            .extend(
                version::problems(&text, &spec_version)
                    .into_iter()
                    .map(|problem| Violation {
                        path: PathBuf::from(document),
                        subject: "Bot API version".into(),
                        problem,
                    }),
            );
    }
    Ok(())
}

fn packages(root: &Path) -> Result<Vec<PathBuf>, DocsError> {
    let mut packages: Vec<_> = entries(&root.join(CRATES_DIRECTORY))?
        .into_iter()
        .filter(|path| path.join("Cargo.toml").is_file())
        .collect();
    packages.sort();
    Ok(packages)
}

fn collect_generated(
    directory: &Path,
    generated: bool,
    files: &mut Vec<PathBuf>,
) -> Result<(), DocsError> {
    for path in entries(directory)? {
        if path.is_dir() {
            let generated = generated
                || path
                    .file_name()
                    .is_some_and(|name| name == GENERATED_DIRECTORY);
            collect_generated(&path, generated, files)?;
        } else if generated && path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    Ok(())
}

fn entries(directory: &Path) -> Result<Vec<PathBuf>, DocsError> {
    let failure = |source| DocsError::Io {
        path: directory.into(),
        source,
    };
    std::fs::read_dir(directory)
        .map_err(failure)?
        .map(|entry| entry.map(|entry| entry.path()).map_err(failure))
        .collect()
}

fn read(path: &Path) -> Result<String, DocsError> {
    std::fs::read_to_string(path).map_err(|source| DocsError::Io {
        path: path.into(),
        source,
    })
}

fn relative(root: &Path, path: &Path) -> PathBuf {
    path.strip_prefix(root).unwrap_or(path).to_path_buf()
}
