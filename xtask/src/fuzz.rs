use std::ffi::OsString;
use std::io::Write;
use std::num::{NonZeroU32, ParseIntError};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

pub const TARGETS: [&str; 8] = [
    "parse_update",
    "parse_markup",
    "render_entities",
    "parse_command",
    "callback_data",
    "deep_link",
    "init_data",
    "webhook_request",
];

const UPDATES: &str = "parse_update";

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum FuzzError {
    #[error("invalid fuzz duration {value:?}: {source}")]
    Duration {
        value: String,
        #[source]
        source: ParseIntError,
    },
    #[error("fuzz duration {value:?} exceeds libFuzzer's signed 32-bit limit")]
    DurationRange { value: String },
    #[error("cannot access {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("fuzz seed {0} must be a regular file")]
    Seed(PathBuf),
    #[error("no fuzzing seeds are available in {0}")]
    EmptyCorpus(PathBuf),
    #[error("cannot start fuzzing: {0}")]
    Launch(#[source] std::io::Error),
    #[error(
        "fuzz tools failed ({status}): {details}\ninstall with: rustup toolchain install nightly\ncargo install --locked cargo-fuzz"
    )]
    Tools { status: ExitStatus, details: String },
    #[error("fuzzing {target} failed ({status}); reproductions are in {artifacts}")]
    Failed {
        target: &'static str,
        status: ExitStatus,
        artifacts: PathBuf,
    },
    #[error("cannot write fuzz report: {0}")]
    Output(#[source] std::io::Error),
    #[cfg(windows)]
    #[error("MSVC tools not found; install Visual Studio C++ Build Tools and C++ AddressSanitizer")]
    Msvc,
    #[cfg(windows)]
    #[error("{0} not found; install Visual Studio C++ AddressSanitizer for this architecture")]
    Asan(String),
    #[cfg(windows)]
    #[error("cannot construct the MSVC AddressSanitizer PATH: {0}")]
    Path(#[source] std::env::JoinPathsError),
}

pub fn duration(value: &str) -> Result<NonZeroU32, FuzzError> {
    let seconds: NonZeroU32 = value.parse().map_err(|source| FuzzError::Duration {
        value: value.into(),
        source,
    })?;
    if seconds.get() > i32::MAX.unsigned_abs() {
        return Err(FuzzError::DurationRange {
            value: value.into(),
        });
    }
    Ok(seconds)
}

fn corpus(root: &Path, target: &str) -> PathBuf {
    root.join("target/fuzz/corpus").join(target)
}

fn artifacts(root: &Path, target: &str) -> PathBuf {
    root.join("target/fuzz/artifacts").join(target)
}

fn regular_files(
    directory: &Path,
    accept: impl Fn(&Path) -> bool,
) -> Result<Vec<PathBuf>, FuzzError> {
    let entries = std::fs::read_dir(directory).map_err(|source| FuzzError::Io {
        path: directory.into(),
        source,
    })?;
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| FuzzError::Io {
            path: directory.into(),
            source,
        })?;
        let path = entry.path();
        if !accept(&path) {
            continue;
        }
        let file_type = entry.file_type().map_err(|source| FuzzError::Io {
            path: path.clone(),
            source,
        })?;
        if !file_type.is_file() {
            return Err(FuzzError::Seed(path));
        }
        files.push(path);
    }
    if files.is_empty() {
        return Err(FuzzError::EmptyCorpus(directory.into()));
    }
    files.sort();
    Ok(files)
}

fn create(directory: &Path) -> Result<(), FuzzError> {
    std::fs::create_dir_all(directory).map_err(|source| FuzzError::Io {
        path: directory.into(),
        source,
    })
}

fn copy(files: &[PathBuf], corpus: &Path) -> Result<(), FuzzError> {
    for path in files {
        let mut name = OsString::from("seed-");
        name.push(
            path.file_name()
                .expect("directory entries always have file names"),
        );
        let destination = corpus.join(name);
        match std::fs::symlink_metadata(&destination) {
            Ok(metadata) if !metadata.is_file() || metadata.file_type().is_symlink() => {
                return Err(FuzzError::Seed(destination));
            }
            Err(source) if source.kind() != std::io::ErrorKind::NotFound => {
                return Err(FuzzError::Io {
                    path: destination,
                    source,
                });
            }
            _ => {}
        }
        std::fs::copy(path, &destination).map_err(|source| FuzzError::Io {
            path: destination,
            source,
        })?;
    }
    Ok(())
}

pub fn prepare(root: &Path) -> Result<usize, FuzzError> {
    let updates = regular_files(&root.join("fixtures/updates/generated"), |path| {
        path.extension()
            .is_some_and(|extension| extension == "json")
    })?;
    for target in TARGETS {
        create(&corpus(root, target))?;
        create(&artifacts(root, target))?;
    }
    copy(&updates, &corpus(root, UPDATES))?;
    let seeds = root.join("fuzz/seeds");
    if seeds.is_dir() {
        for target in TARGETS.into_iter().filter(|target| *target != UPDATES) {
            let files = regular_files(&seeds.join(target), |_| true)?;
            copy(&files, &corpus(root, target))?;
        }
    }
    Ok(updates.len())
}

pub fn command(root: &Path, seconds: NonZeroU32) -> Command {
    target_command(root, UPDATES, seconds)
}

pub fn target_command(root: &Path, target: &str, seconds: NonZeroU32) -> Command {
    let mut artifact_prefix = OsString::from("-artifact_prefix=");
    artifact_prefix.push(artifacts(root, target));
    artifact_prefix.push(std::path::MAIN_SEPARATOR_STR);
    let mut command = Command::new("cargo");
    command
        .current_dir(root)
        .args(["+nightly", "fuzz", "run", target])
        .arg(corpus(root, target))
        .arg("--fuzz-dir")
        .arg(root.join("fuzz"))
        .args([
            "--codegen-units",
            "16",
            "--sanitizer",
            "address",
            "--target-dir",
        ])
        .arg(root.join("fuzz/target"))
        .arg("--")
        .arg(format!("-max_total_time={seconds}"))
        .args(["-max_len=65536", "-timeout=10", "-rss_limit_mb=2048"])
        .arg(artifact_prefix);
    command
}

#[cfg(windows)]
fn configure_asan(command: &mut Command) -> Result<(), FuzzError> {
    let name = match std::env::consts::ARCH {
        "x86_64" => "clang_rt.asan_dynamic-x86_64.dll",
        "x86" => "clang_rt.asan_dynamic-i386.dll",
        architecture => {
            return Err(FuzzError::Asan(format!(
                "MSVC AddressSanitizer for {architecture}"
            )));
        }
    };
    let current = std::env::var_os("PATH").unwrap_or_default();
    if std::env::split_paths(&current).any(|directory| directory.join(name).is_file()) {
        return Ok(());
    }
    let tool =
        find_msvc_tools::find_tool(std::env::consts::ARCH, "cl.exe").ok_or(FuzzError::Msvc)?;
    let directory = tool.path().parent().ok_or(FuzzError::Msvc)?;
    if !directory.join(name).is_file() {
        return Err(FuzzError::Asan(name.into()));
    }
    let path = std::env::join_paths(
        std::iter::once(directory.to_path_buf()).chain(std::env::split_paths(&current)),
    )
    .map_err(FuzzError::Path)?;
    command.env("PATH", path);
    Ok(())
}

fn tools(root: &Path) -> Result<(), FuzzError> {
    let tools = Command::new("cargo")
        .args(["+nightly", "fuzz", "--version"])
        .current_dir(root)
        .output()
        .map_err(FuzzError::Launch)?;
    if tools.status.success() {
        return Ok(());
    }
    Err(FuzzError::Tools {
        status: tools.status,
        details: format!(
            "{}{}",
            String::from_utf8_lossy(&tools.stdout),
            String::from_utf8_lossy(&tools.stderr)
        ),
    })
}

pub fn run(root: &Path, seconds: NonZeroU32, output: &mut impl Write) -> Result<(), FuzzError> {
    tools(root)?;
    let seeds = prepare(root)?;
    writeln!(
        output,
        "fuzz {} targets: {seeds} generated update seeds, {seconds} seconds each, AddressSanitizer",
        TARGETS.len()
    )
    .map_err(FuzzError::Output)?;
    for target in TARGETS {
        writeln!(output, "fuzz {target}").map_err(FuzzError::Output)?;
        output.flush().map_err(FuzzError::Output)?;
        let mut command = target_command(root, target, seconds);
        #[cfg(windows)]
        configure_asan(&mut command)?;
        let status = command.status().map_err(FuzzError::Launch)?;
        if !status.success() {
            return Err(FuzzError::Failed {
                target,
                status,
                artifacts: artifacts(root, target),
            });
        }
    }
    Ok(())
}
