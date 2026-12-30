use std::fmt;
use std::io::Write;
use std::path::Path;
use std::process::{Command, ExitStatus, Output};

use serde_json::Value;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SemverError {
    #[error("cannot run {program}: {source}")]
    Launch {
        program: &'static str,
        #[source]
        source: std::io::Error,
    },
    #[error("{program} failed ({status}):\n{output}")]
    Command {
        program: &'static str,
        status: ExitStatus,
        output: String,
    },
    #[error(
        "cargo-semver-checks is not available: {details}\ninstall it with: cargo install --locked cargo-semver-checks"
    )]
    Tool { details: String },
    #[error("cargo metadata does not describe the workspace packages")]
    Metadata,
    #[error(
        "the public API is not compatible with release {release}: a breaking change requires a major release, see docs/versioning.md"
    )]
    Incompatible { release: String },
    #[error("cannot decode cargo metadata: {0}")]
    Json(#[from] serde_json::Error),
    #[error("cannot write the compatibility report: {0}")]
    Output(#[source] std::io::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Release {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl fmt::Display for Release {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "v{}.{}.{}", self.major, self.minor, self.patch)
    }
}

fn release(tag: &str) -> Option<Release> {
    let mut parts = tag.strip_prefix('v')?.split('.');
    let release = Release {
        major: parts.next()?.parse().ok()?,
        minor: parts.next()?.parse().ok()?,
        patch: parts.next()?.parse().ok()?,
    };
    parts.next().is_none().then_some(release)
}

#[must_use]
pub fn latest_release(tags: &str) -> Option<Release> {
    tags.lines().filter_map(|line| release(line.trim())).max()
}

fn capture(root: &Path, program: &'static str, arguments: &[&str]) -> Result<Output, SemverError> {
    let output = Command::new(program)
        .args(arguments)
        .current_dir(root)
        .output()
        .map_err(|source| SemverError::Launch { program, source })?;
    if !output.status.success() {
        return Err(SemverError::Command {
            program,
            status: output.status,
            output: format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ),
        });
    }
    Ok(output)
}

pub fn tags(root: &Path) -> Result<String, SemverError> {
    let output = capture(root, "git", &["tag", "--list", "v*"])?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn metadata(root: &Path) -> Result<Value, SemverError> {
    let output = capture(
        root,
        "cargo",
        &["metadata", "--format-version", "1", "--no-deps", "--locked"],
    )?;
    Ok(serde_json::from_slice(&output.stdout)?)
}

pub fn publishable(metadata: &Value) -> Result<Vec<String>, SemverError> {
    let packages = metadata["packages"]
        .as_array()
        .ok_or(SemverError::Metadata)?;
    let mut names = Vec::new();
    for package in packages {
        let name = package["name"].as_str().ok_or(SemverError::Metadata)?;
        let unpublished = package["publish"].as_array().is_some_and(Vec::is_empty);
        if !unpublished {
            names.push(name.to_owned());
        }
    }
    if names.is_empty() {
        return Err(SemverError::Metadata);
    }
    names.sort();
    Ok(names)
}

#[must_use]
pub fn command(root: &Path, release: Release, packages: &[String]) -> Command {
    let mut command = Command::new("cargo");
    command
        .current_dir(root)
        .args([
            "semver-checks",
            "check-release",
            "--all-features",
            "--baseline-rev",
        ])
        .arg(release.to_string())
        .env("CARGO_TARGET_DIR", root.join("target/semver-checks"));
    for package in packages {
        command.args(["--package", package]);
    }
    command
}

fn installed(root: &Path) -> Result<(), SemverError> {
    match Command::new("cargo")
        .args(["semver-checks", "--version"])
        .current_dir(root)
        .output()
    {
        Ok(output) if output.status.success() => Ok(()),
        Ok(output) => Err(SemverError::Tool {
            details: format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
            .trim()
            .to_owned(),
        }),
        Err(source) => Err(SemverError::Tool {
            details: source.to_string(),
        }),
    }
}

pub fn compare(root: &Path, tags: &str, output: &mut impl Write) -> Result<(), SemverError> {
    let Some(release) = latest_release(tags) else {
        writeln!(
            output,
            "no release tag v<major>.<minor>.<patch> exists: paperplane has no published release, so cargo semver-checks has no baseline to compare against; the gate starts comparing with the first release tag (docs/versioning.md)"
        )
        .map_err(SemverError::Output)?;
        return Ok(());
    };
    let packages = publishable(&metadata(root)?)?;
    writeln!(
        output,
        "comparing {} publishable packages against {release}: {}",
        packages.len(),
        packages.join(", ")
    )
    .map_err(SemverError::Output)?;
    output.flush().map_err(SemverError::Output)?;
    let status = command(root, release, &packages)
        .status()
        .map_err(|source| SemverError::Launch {
            program: "cargo",
            source,
        })?;
    if status.success() {
        Ok(())
    } else {
        Err(SemverError::Incompatible {
            release: release.to_string(),
        })
    }
}

pub fn run(root: &Path, output: &mut impl Write) -> Result<(), SemverError> {
    installed(root)?;
    let tags = tags(root)?;
    compare(root, &tags, output)
}
