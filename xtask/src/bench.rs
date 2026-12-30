use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::num::{ParseFloatError, TryFromIntError};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::time::{Duration, TryFromFloatSecsError};

use serde::{Deserialize, Serialize};

const CASES: [&str; 4] = ["callback_query", "photo", "text", "unknown"];
pub const DEFAULT_TOLERANCE_PERCENT: u32 = 10;
pub const NOISY_TOLERANCE_PERCENT: u32 = 20;
const NOISY_MEDIAN_NS: u64 = 1_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Measurements {
    pub host: String,
    pub compiler: String,
    pub sample_count: u32,
    pub sample_size: u32,
    pub medians_ns: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Baseline {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tolerance_percent: BTreeMap<String, u32>,
    #[serde(flatten)]
    pub measurements: Measurements,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Regression {
    pub name: String,
    pub baseline_ns: u64,
    pub current_ns: u64,
    pub tolerance_percent: u32,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum BenchError {
    #[error("invalid benchmark measurement: {0}")]
    Invalid(String),
    #[error("cannot parse benchmark time {value:?}: {source}")]
    Float {
        value: String,
        #[source]
        source: ParseFloatError,
    },
    #[error("invalid benchmark duration {value:?}: {source}")]
    Duration {
        value: String,
        #[source]
        source: TryFromFloatSecsError,
    },
    #[error("benchmark duration does not fit nanosecond representation: {0}")]
    Range(#[from] TryFromIntError),
    #[error("benchmark baseline uses a different target, compiler or sampling configuration")]
    Incompatible,
    #[error(
        "no release baseline for {host}: record one on this platform with `cargo xtask bench --record <version>` and commit {path}"
    )]
    MissingBaseline { host: String, path: PathBuf },
    #[error("benchmark regressions against release baseline {release}:\n{details}")]
    Regressed { release: String, details: String },
    #[error("invalid release version {0:?}: expected major.minor.patch")]
    Version(String),
    #[error("cannot access {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot encode or decode benchmark JSON: {0}")]
    Json(#[from] serde_json::Error),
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
    #[error("benchmark command returned invalid UTF-8: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),
    #[error("cannot write benchmark report: {0}")]
    Output(#[source] std::io::Error),
}

pub fn parse(output: &str) -> Result<BTreeMap<String, u64>, BenchError> {
    let mut medians = BTreeMap::new();
    for line in output.lines() {
        let columns: Vec<_> = line.split('│').collect();
        if columns.len() < 4 {
            continue;
        }
        let Some(name) = columns[0]
            .split_whitespace()
            .nth(1)
            .filter(|name| CASES.contains(name))
        else {
            continue;
        };
        let value = nanoseconds(columns[2].trim())?;
        if medians.insert(name.into(), value).is_some() {
            return Err(BenchError::Invalid(format!("duplicate case {name}")));
        }
    }
    validate_medians(&medians)?;
    Ok(medians)
}

fn nanoseconds(value: &str) -> Result<u64, BenchError> {
    let mut parts = value.split_whitespace();
    let number = parts
        .next()
        .ok_or_else(|| BenchError::Invalid(value.into()))?;
    let multiplier = match parts.next() {
        Some("ns") => 1e-9,
        Some("µs" | "μs" | "us") => 1e-6,
        Some("ms") => 1e-3,
        Some("s") => 1.0,
        _ => return Err(BenchError::Invalid(value.into())),
    };
    if parts.next().is_some() {
        return Err(BenchError::Invalid(value.into()));
    }
    let number: f64 = number.parse().map_err(|source| BenchError::Float {
        value: value.into(),
        source,
    })?;
    let duration = Duration::try_from_secs_f64(number * multiplier).map_err(|source| {
        BenchError::Duration {
            value: value.into(),
            source,
        }
    })?;
    let nanoseconds = u64::try_from(duration.as_nanos())?;
    if nanoseconds == 0 {
        return Err(BenchError::Invalid(format!("nonpositive median {value}")));
    }
    Ok(nanoseconds)
}

fn validate_medians(medians: &BTreeMap<String, u64>) -> Result<(), BenchError> {
    if medians.keys().map(String::as_str).collect::<BTreeSet<_>>() != CASES.into()
        || medians.values().any(|value| *value == 0)
    {
        return Err(BenchError::Invalid(
            "expected four positive parse_update medians".into(),
        ));
    }
    Ok(())
}

impl Baseline {
    #[must_use]
    pub fn recorded(release: String, measurements: Measurements) -> Self {
        let tolerance_percent = measurements
            .medians_ns
            .iter()
            .map(|(name, median)| (name.clone(), tolerance_for(*median)))
            .collect();
        Self {
            release: Some(release),
            tolerance_percent,
            measurements,
        }
    }

    #[must_use]
    pub fn release_name(&self) -> &str {
        self.release.as_deref().unwrap_or("unrecorded")
    }

    fn tolerance(&self, name: &str) -> u32 {
        self.tolerance_percent
            .get(name)
            .copied()
            .unwrap_or(DEFAULT_TOLERANCE_PERCENT)
    }
}

impl From<Measurements> for Baseline {
    fn from(measurements: Measurements) -> Self {
        Self {
            release: None,
            tolerance_percent: BTreeMap::new(),
            measurements,
        }
    }
}

fn tolerance_for(median_ns: u64) -> u32 {
    if median_ns < NOISY_MEDIAN_NS {
        NOISY_TOLERANCE_PERCENT
    } else {
        DEFAULT_TOLERANCE_PERCENT
    }
}

impl Regression {
    #[must_use]
    pub fn excess_tenths_percent(&self) -> u128 {
        let baseline = u128::from(self.baseline_ns);
        u128::from(self.current_ns).saturating_sub(baseline) * 1000 / baseline
    }

    #[must_use]
    pub fn describe(&self) -> String {
        let tenths = self.excess_tenths_percent();
        format!(
            "parse_update::{}: median {} ns exceeds the baseline {} ns by {}.{}% (tolerance {}%)",
            self.name,
            self.current_ns,
            self.baseline_ns,
            tenths / 10,
            tenths % 10,
            self.tolerance_percent
        )
    }
}

impl Measurements {
    fn validate(&self) -> Result<(), BenchError> {
        validate_medians(&self.medians_ns)?;
        if self.host.is_empty()
            || self.compiler.is_empty()
            || self.sample_count == 0
            || self.sample_size == 0
        {
            return Err(BenchError::Invalid(
                "missing compiler, target or sampling metadata".into(),
            ));
        }
        Ok(())
    }
}

pub fn compare(current: &Measurements, baseline: &Baseline) -> Result<Vec<Regression>, BenchError> {
    current.validate()?;
    baseline.measurements.validate()?;
    if current.host != baseline.measurements.host
        || current.sample_count != baseline.measurements.sample_count
        || current.sample_size != baseline.measurements.sample_size
    {
        return Err(BenchError::Incompatible);
    }
    Ok(current
        .medians_ns
        .iter()
        .filter_map(|(name, measured)| {
            let tolerance_percent = baseline.tolerance(name);
            let reference = baseline.measurements.medians_ns[name];
            let limit = u128::from(reference) * u128::from(100 + tolerance_percent);
            (u128::from(*measured) * 100 > limit).then(|| Regression {
                name: name.clone(),
                baseline_ns: reference,
                current_ns: *measured,
                tolerance_percent,
            })
        })
        .collect())
}

pub fn regressions(
    current: &Measurements,
    baseline: &Measurements,
) -> Result<Vec<Regression>, BenchError> {
    if current.compiler != baseline.compiler {
        return Err(BenchError::Incompatible);
    }
    compare(current, &Baseline::from(baseline.clone()))
}

#[must_use]
pub fn confirmed(first: &[Regression], second: &[Regression]) -> Vec<Regression> {
    second
        .iter()
        .filter(|regression| first.iter().any(|earlier| earlier.name == regression.name))
        .cloned()
        .collect()
}

fn command(root: &Path, program: &'static str, arguments: &[&str]) -> Result<Output, BenchError> {
    let output = Command::new(program)
        .args(arguments)
        .current_dir(root)
        .env("CARGO_TARGET_DIR", root.join("target/ci"))
        .output()
        .map_err(|source| BenchError::Launch { program, source })?;
    if !output.status.success() {
        return Err(BenchError::Command {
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

fn metadata(root: &Path) -> Result<(String, String), BenchError> {
    let output = command(root, "rustc", &["--version", "--verbose"])?;
    let text = String::from_utf8(output.stdout)?;
    let compiler = text
        .lines()
        .next()
        .filter(|line| line.starts_with("rustc "));
    let host = text.lines().find_map(|line| line.strip_prefix("host: "));
    match (compiler, host) {
        (Some(compiler), Some(host)) => Ok((compiler.into(), host.into())),
        _ => Err(BenchError::Invalid(
            "rustc did not report its version and host".into(),
        )),
    }
}

fn baseline_path(root: &Path, host: &str) -> PathBuf {
    root.join("benches/baselines").join(format!("{host}.json"))
}

fn read_baseline(path: &Path) -> Result<Option<Baseline>, BenchError> {
    match std::fs::read(path) {
        Ok(source) => Ok(Some(serde_json::from_slice(&source)?)),
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(BenchError::Io {
            path: path.into(),
            source,
        }),
    }
}

pub fn release_baseline(root: &Path, host: &str) -> Result<Option<Baseline>, BenchError> {
    read_baseline(&baseline_path(root, host))
}

fn baseline(root: &Path, host: &str) -> Result<Option<Baseline>, BenchError> {
    match read_baseline(&root.join("target/benchmarks/baseline.json"))? {
        Some(cached) => Ok(Some(cached)),
        None => release_baseline(root, host),
    }
}

fn write(path: &Path, contents: &[u8]) -> Result<(), BenchError> {
    std::fs::write(path, contents).map_err(|source| BenchError::Io {
        path: path.into(),
        source,
    })
}

fn warn(output: &mut impl Write, message: &str) -> Result<(), BenchError> {
    writeln!(output, "::warning::{message}").map_err(BenchError::Output)
}

fn save_report(
    root: &Path,
    name: &str,
    result: &Output,
    output: &mut impl Write,
) -> Result<PathBuf, BenchError> {
    let directory = root.join("target/benchmarks");
    std::fs::create_dir_all(&directory).map_err(|source| BenchError::Io {
        path: directory.clone(),
        source,
    })?;
    let log: Vec<_> = result
        .stdout
        .iter()
        .chain(&result.stderr)
        .copied()
        .collect();
    write(&directory.join(name), &log)?;
    output.write_all(&log).map_err(BenchError::Output)?;
    Ok(directory)
}

pub fn dispatch(root: &Path, output: &mut impl Write) -> Result<(), BenchError> {
    let (compiler, host) = metadata(root)?;
    let mut result = command(
        root,
        "cargo",
        &[
            "bench",
            "--locked",
            "-p",
            "paperplane-dispatch",
            "--bench",
            "dispatch",
            "--",
            "--sample-count",
            "1000",
            "--sample-size",
            "100",
        ],
    )?;
    let mut report =
        format!("{compiler}; {host}; one update per iteration; input preparation excluded\n")
            .into_bytes();
    report.extend_from_slice(&result.stdout);
    result.stdout = report;
    save_report(root, "dispatch.txt", &result, output)?;
    Ok(())
}

fn measure(root: &Path, suffix: &str, output: &mut impl Write) -> Result<Measurements, BenchError> {
    let (compiler, host) = metadata(root)?;
    let result = command(
        root,
        "cargo",
        &[
            "bench",
            "--locked",
            "-p",
            "paperplane-types",
            "--bench",
            "parse_update",
            "--",
            "--sample-count",
            "1000",
            "--sample-size",
            "100",
        ],
    )?;
    let directory = save_report(root, &format!("divan{suffix}.txt"), &result, output)?;
    let text = String::from_utf8(result.stdout)?;
    let current = Measurements {
        host,
        compiler,
        sample_count: 1000,
        sample_size: 100,
        medians_ns: parse(&text)?,
    };
    current.validate()?;
    let mut encoded = serde_json::to_vec_pretty(&current)?;
    encoded.push(b'\n');
    write(&directory.join(format!("latest{suffix}.json")), &encoded)?;
    Ok(current)
}

pub fn run(root: &Path, output: &mut impl Write) -> Result<Measurements, BenchError> {
    let current = measure(root, "", output)?;
    match baseline(root, &current.host)? {
        Some(baseline) => match regressions(&current, &baseline.measurements) {
            Ok(regressions) => {
                for regression in regressions {
                    warn(output, &regression.describe())?;
                }
            }
            Err(BenchError::Incompatible) => warn(
                output,
                "benchmark baseline has different target/compiler/sampling metadata; save latest.json as the new baseline",
            )?,
            Err(error) => return Err(error),
        },
        None => warn(
            output,
            "no benchmark baseline exists; record a release baseline with cargo xtask bench --record <version> or save target/benchmarks/latest.json as baseline.json for the next comparison",
        )?,
    }
    Ok(current)
}

pub fn check(root: &Path, output: &mut impl Write) -> Result<(), BenchError> {
    let current = measure(root, "", output)?;
    let Some(baseline) = release_baseline(root, &current.host)? else {
        return Err(BenchError::MissingBaseline {
            host: current.host.clone(),
            path: baseline_path(root, &current.host),
        });
    };
    if current.compiler != baseline.measurements.compiler {
        warn(
            output,
            &format!(
                "release baseline {} was recorded with {}, the current run uses {}",
                baseline.release_name(),
                baseline.measurements.compiler,
                current.compiler
            ),
        )?;
    }
    let first = compare(&current, &baseline)?;
    if first.is_empty() {
        writeln!(
            output,
            "no parse_update regressions against release baseline {} on {}",
            baseline.release_name(),
            current.host
        )
        .map_err(BenchError::Output)?;
        return Ok(());
    }
    for regression in &first {
        warn(output, &format!("{} [first run]", regression.describe()))?;
    }
    let repeated = measure(root, "-confirmation", output)?;
    let confirmed = confirmed(&first, &compare(&repeated, &baseline)?);
    if confirmed.is_empty() {
        warn(
            output,
            "no regression reproduced in the confirmation run; treating the first run as runner noise",
        )?;
        return Ok(());
    }
    Err(BenchError::Regressed {
        release: baseline.release_name().into(),
        details: confirmed
            .iter()
            .map(Regression::describe)
            .collect::<Vec<_>>()
            .join("\n"),
    })
}

pub fn release_version(value: &str) -> Result<String, BenchError> {
    let parts: Vec<&str> = value.split('.').collect();
    let numeric = parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()));
    if numeric {
        Ok(value.into())
    } else {
        Err(BenchError::Version(value.into()))
    }
}

pub fn record(root: &Path, version: &str, output: &mut impl Write) -> Result<PathBuf, BenchError> {
    let release = release_version(version)?;
    let measurements = measure(root, "", output)?;
    let path = baseline_path(root, &measurements.host);
    let directory = path
        .parent()
        .expect("a baseline path always has its baselines directory as parent");
    std::fs::create_dir_all(directory).map_err(|source| BenchError::Io {
        path: directory.into(),
        source,
    })?;
    let baseline = Baseline::recorded(release, measurements);
    let mut encoded = serde_json::to_vec_pretty(&baseline)?;
    encoded.push(b'\n');
    write(&path, &encoded)?;
    writeln!(
        output,
        "recorded release baseline {} for {} in {}",
        baseline.release_name(),
        baseline.measurements.host,
        path.display()
    )
    .map_err(BenchError::Output)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_root(name: &str) -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("target/bench-tests")
            .join(format!("{}-{name}-{nonce}", std::process::id()))
    }

    const COMMITTED: &str = include_str!("../../benches/baselines/x86_64-pc-windows-msvc.json");

    #[test]
    fn cached_baselines_take_priority_and_corruption_never_falls_back_to_another_file() {
        let root = fixture_root("priority");
        let committed: Baseline = serde_json::from_str(COMMITTED).unwrap();
        let host = committed.measurements.host.clone();
        assert!(baseline(&root, &host).unwrap().is_none());
        let directory = root.join("benches/baselines");
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join(format!("{host}.json")), COMMITTED).unwrap();
        assert_eq!(baseline(&root, &host).unwrap(), Some(committed.clone()));
        let directory = root.join("target/benchmarks");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("baseline.json");
        let mut cached = committed.clone();
        cached.measurements.medians_ns.insert("photo".into(), 7000);
        std::fs::write(&path, serde_json::to_vec(&cached).unwrap()).unwrap();
        assert_eq!(baseline(&root, &host).unwrap(), Some(cached));
        std::fs::write(&path, "corrupted").unwrap();
        assert!(matches!(baseline(&root, &host), Err(BenchError::Json(_))));
    }

    #[test]
    fn the_release_comparison_reads_only_the_committed_platform_baseline() {
        let root = fixture_root("release");
        let committed: Baseline = serde_json::from_str(COMMITTED).unwrap();
        let host = committed.measurements.host.clone();
        let cache = root.join("target/benchmarks");
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::write(cache.join("baseline.json"), COMMITTED).unwrap();
        assert!(release_baseline(&root, &host).unwrap().is_none());
        assert_eq!(baseline_path(&root, &host), {
            let mut expected = root.join("benches/baselines");
            expected.push(format!("{host}.json"));
            expected
        });
        let directory = root.join("benches/baselines");
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join(format!("{host}.json")), COMMITTED).unwrap();
        assert_eq!(release_baseline(&root, &host).unwrap(), Some(committed));
    }

    #[test]
    fn a_missing_platform_baseline_names_the_target_and_the_recording_command() {
        let root = fixture_root("missing");
        let error = BenchError::MissingBaseline {
            host: "aarch64-unknown-linux-gnu".into(),
            path: baseline_path(&root, "aarch64-unknown-linux-gnu"),
        }
        .to_string();
        assert!(error.contains("aarch64-unknown-linux-gnu"));
        assert!(error.contains("cargo xtask bench --record <version>"));
    }

    #[test]
    fn recorded_baselines_keep_the_release_and_widen_only_submicrosecond_cases() {
        let committed: Baseline = serde_json::from_str(COMMITTED).unwrap();
        let recorded = Baseline::recorded("1.0.0".into(), committed.measurements.clone());
        assert_eq!(recorded.release_name(), "1.0.0");
        assert_eq!(recorded.tolerance("unknown"), NOISY_TOLERANCE_PERCENT);
        for case in ["callback_query", "photo", "text"] {
            assert_eq!(recorded.tolerance(case), DEFAULT_TOLERANCE_PERCENT);
        }
        let encoded = serde_json::to_string(&recorded).unwrap();
        assert_eq!(
            serde_json::from_str::<Baseline>(&encoded).unwrap(),
            recorded
        );
        let legacy: Baseline =
            serde_json::from_value(serde_json::to_value(&committed.measurements).unwrap()).unwrap();
        assert_eq!(legacy.release_name(), "unrecorded");
        assert_eq!(
            legacy.tolerance("unknown"),
            DEFAULT_TOLERANCE_PERCENT,
            "a baseline without recorded tolerances uses the uniform default"
        );
    }
}
