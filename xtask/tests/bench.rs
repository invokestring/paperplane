use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use xtask::bench::{
    Baseline, BenchError, DEFAULT_TOLERANCE_PERCENT, Measurements, NOISY_TOLERANCE_PERCENT,
    Regression, compare, confirmed, parse, regressions, release_baseline, release_version,
};

const OUTPUT: &str = "Timer precision: 100 ns
parse_update       fastest       │ slowest       │ median        │ mean          │ samples │ iters
├─ callback_query  1.625 µs      │ 2.947 µs      │ 1.652 µs      │ 1.699 µs      │ 1000    │ 100000
├─ photo           4.337 µs      │ 18.96 µs      │ 4.411 µs      │ 6.02 µs       │ 1000    │ 100000
├─ text            3.263 µs      │ 11.66 µs      │ 3.342 µs      │ 3.5 µs        │ 1000    │ 100000
╰─ unknown         533.7 ns      │ 1.117 µs      │ 541.7 ns      │ 553.3 ns      │ 1000    │ 100000
";

fn measurements(value: u64) -> Measurements {
    Measurements {
        host: "x86_64-pc-windows-msvc".into(),
        compiler: "rustc 1.98.1".into(),
        sample_count: 1000,
        sample_size: 100,
        medians_ns: ["callback_query", "photo", "text", "unknown"]
            .map(|name| (name.into(), value))
            .into(),
    }
}

#[test]
fn parses_real_divan_medians_and_converts_units_to_nanoseconds() {
    assert_eq!(
        parse(OUTPUT).unwrap(),
        BTreeMap::from([
            ("callback_query".into(), 1652),
            ("photo".into(), 4411),
            ("text".into(), 3342),
            ("unknown".into(), 542),
        ])
    );
    let mixed = OUTPUT
        .replace("1.652 µs", "0.001652 ms")
        .replace("4.411 µs", "0.000004411 s")
        .replace("3.342 µs", "3.342 us");
    assert_eq!(parse(&mixed).unwrap(), parse(OUTPUT).unwrap());
}

#[test]
fn malformed_incomplete_duplicate_and_nonpositive_results_are_errors() {
    for output in [
        String::new(),
        OUTPUT.replace("│ 541.7 ns", "│ NaN ns"),
        OUTPUT.replace("│ 541.7 ns", "│ -1 ns"),
        OUTPUT.replace("│ 541.7 ns", "│ 0 ns"),
        OUTPUT.replace("│ 541.7 ns", "│ 1 hours"),
        OUTPUT.replace("╰─ unknown", "╰─ missing"),
        format!("{OUTPUT}{OUTPUT}"),
    ] {
        assert!(parse(&output).is_err(), "{output}");
    }
}

#[test]
fn warns_only_when_a_comparable_median_is_more_than_ten_percent_slower() {
    let baseline = measurements(1000);
    for (value, count) in [(900, 0), (1000, 0), (1100, 0), (1101, 4)] {
        let result = regressions(&measurements(value), &baseline).unwrap();
        assert_eq!(result.len(), count);
        for regression in result {
            assert_eq!(regression.baseline_ns, 1000);
            assert_eq!(regression.current_ns, value);
        }
    }
    assert_eq!(
        regressions(&measurements(u64::MAX), &measurements(u64::MAX - 1)).unwrap(),
        []
    );
}

#[test]
fn comparisons_reject_incompatible_metadata_or_invalid_baselines() {
    let current = measurements(1000);
    let mut host = current.clone();
    host.host = "aarch64-unknown-linux-gnu".into();
    let mut compiler = current.clone();
    compiler.compiler = "rustc 1.88.0".into();
    let mut sampling = current.clone();
    sampling.sample_size = 1;
    let mut missing = current.clone();
    missing.medians_ns.remove("photo");
    for baseline in [host, compiler, sampling, missing, measurements(0)] {
        assert!(regressions(&current, &baseline).is_err());
    }
    let encoded = serde_json::to_string(&current).unwrap();
    assert_eq!(
        serde_json::from_str::<Measurements>(&encoded).unwrap(),
        current
    );
}

#[test]
fn github_ci_measures_parsing_and_keeps_the_baseline_and_report() {
    let source = include_str!("../../.github/workflows/ci.yml");
    for required in [
        "cargo xtask bench",
        "actions/cache/restore@",
        "actions/cache/save@",
        "target/benchmarks/latest.json",
        "target/benchmarks/baseline.json",
        "github.ref == 'refs/heads/main'",
    ] {
        assert!(source.contains(required), "missing {required}");
    }
}

fn baseline(release: Option<&str>, value: u64, tolerances: &[(&str, u32)]) -> Baseline {
    Baseline {
        release: release.map(str::to_owned),
        tolerance_percent: tolerances
            .iter()
            .map(|(name, percent)| ((*name).to_owned(), *percent))
            .collect(),
        measurements: measurements(value),
    }
}

#[test]
fn release_comparisons_apply_the_tolerance_recorded_for_each_benchmark() {
    let baseline = baseline(Some("1.0.0"), 1000, &[("unknown", 25), ("photo", 5)]);
    let slower = measurements(1100);
    let found = compare(&slower, &baseline).unwrap();
    assert_eq!(
        found
            .iter()
            .map(|regression| (regression.name.as_str(), regression.tolerance_percent))
            .collect::<Vec<_>>(),
        vec![("photo", 5)]
    );
    assert_eq!(found[0].excess_tenths_percent(), 100);
    let description = found[0].describe();
    assert!(description.contains("parse_update::photo"), "{description}");
    assert!(description.contains("10.0%"), "{description}");
    assert!(description.contains("tolerance 5%"), "{description}");
    assert_eq!(compare(&measurements(1050), &baseline).unwrap(), []);
    assert!(
        compare(&measurements(1300), &baseline)
            .unwrap()
            .iter()
            .any(|regression| regression.name == "unknown")
    );
}

#[test]
fn a_release_comparison_survives_a_compiler_upgrade_but_not_another_platform() {
    let mut newer = measurements(1000);
    newer.compiler = "rustc 2.0.0".into();
    let baseline = baseline(Some("1.0.0"), 1000, &[]);
    assert_eq!(compare(&newer, &baseline).unwrap(), []);
    assert!(regressions(&newer, &baseline.measurements).is_err());
    let mut elsewhere = measurements(1000);
    elsewhere.host = "aarch64-apple-darwin".into();
    assert!(compare(&elsewhere, &baseline).is_err());
}

#[test]
fn only_regressions_reproduced_by_a_second_measurement_are_confirmed() {
    let baseline = baseline(Some("1.0.0"), 1000, &[]);
    let first = compare(&measurements(2000), &baseline).unwrap();
    assert_eq!(first.len(), 4);
    let mut quiet = measurements(1000);
    quiet.medians_ns.insert("photo".into(), 2000);
    let second = compare(&quiet, &baseline).unwrap();
    let reproduced = confirmed(&first, &second);
    assert_eq!(reproduced.len(), 1);
    assert_eq!(reproduced[0].name, "photo");
    assert_eq!(reproduced[0].current_ns, 2000);
    assert_eq!(confirmed(&second, &[]), []);
    assert_eq!(confirmed(&[], &second), []);
}

#[test]
fn recorded_baselines_name_the_release_and_the_platform_tolerances() {
    let recorded = Baseline::recorded("1.2.3".into(), measurements(500));
    assert_eq!(recorded.release_name(), "1.2.3");
    assert_eq!(recorded.tolerance_percent["text"], NOISY_TOLERANCE_PERCENT);
    for median in [1000, 5000] {
        let recorded = Baseline::recorded("1.2.3".into(), measurements(median));
        assert_eq!(
            recorded.tolerance_percent["text"], DEFAULT_TOLERANCE_PERCENT,
            "{median}"
        );
    }
    for invalid in ["", "1.0", "1.0.0.0", "v1.0.0", "1.0.0-rc.1", "one.0.0"] {
        assert!(release_version(invalid).is_err(), "{invalid}");
    }
    assert_eq!(release_version("10.20.30").unwrap(), "10.20.30");
}

#[test]
fn the_committed_platform_baseline_is_a_valid_release_baseline() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let changelog = std::fs::read_to_string(root.join("CHANGELOG.md")).unwrap();
    for host in ["x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu"] {
        let committed = release_baseline(root, host).unwrap().unwrap();
        let release = committed.release.as_deref().unwrap();
        assert_eq!(release_version(release).unwrap(), release);
        assert!(changelog.contains(&format!("\n## {release} — ")));
        assert_eq!(committed.measurements.sample_count, 1000);
        assert_eq!(committed.measurements.sample_size, 100);
        assert_eq!(committed.measurements.medians_ns.len(), 4);
        assert_eq!(compare(&committed.measurements, &committed).unwrap(), []);
    }
    assert!(
        release_baseline(root, "unsupported-target-triple")
            .unwrap()
            .is_none()
    );
}

#[test]
fn the_failure_names_the_release_and_every_confirmed_regression() {
    let baseline = baseline(Some("1.0.0"), 1000, &[]);
    let found = compare(&measurements(1500), &baseline).unwrap();
    let error = BenchError::Regressed {
        release: baseline.release_name().to_owned(),
        details: found
            .iter()
            .map(Regression::describe)
            .collect::<Vec<_>>()
            .join("\n"),
    }
    .to_string();
    assert!(error.contains("release baseline 1.0.0"), "{error}");
    for case in ["callback_query", "photo", "text", "unknown"] {
        assert!(error.contains(&format!("parse_update::{case}")), "{error}");
    }
    assert_eq!(error.matches("50.0%").count(), 4, "{error}");
}

#[test]
fn an_invalid_release_version_fails_before_any_measurement() {
    for value in ["1.0", "v1.0.0", "1.0.0-rc.1", "abc"] {
        let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["bench", "--record", value])
            .output()
            .unwrap();
        assert!(!output.status.success(), "{value}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("invalid release version"),
            "{value}"
        );
    }
}

#[test]
fn github_compares_release_benchmarks_on_a_fixed_runner_without_external_services() {
    let source = include_str!("../../.github/workflows/bench-regression.yml");
    for required in [
        "schedule:",
        "workflow_dispatch:",
        "runs-on: ubuntu-latest",
        "cargo xtask bench --check",
        "cargo xtask bench --record",
        "benches/baselines/",
        "actions/upload-artifact@",
        "if: always()",
    ] {
        assert!(source.contains(required), "missing {required}");
    }
    assert!(!source.contains("continue-on-error"));
}
