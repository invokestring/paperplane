use std::path::Path;

use serde_json::json;
use xtask::semver::{Release, SemverError, command, compare, latest_release, publishable, tags};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

#[test]
fn the_baseline_is_the_highest_released_version_tag() {
    let listing = "v0.9.0\nv1.0.0\nv0.10.0\nv1.0.0-rc.1\nnightly\nv1.0\nv1.0.0.1\nv1.2.0\n";
    assert_eq!(
        latest_release(listing),
        Some(Release {
            major: 1,
            minor: 2,
            patch: 0
        })
    );
    assert_eq!(latest_release(listing).unwrap().to_string(), "v1.2.0");
    for empty in ["", "\n", "v1.0.0-rc.1\n", "release-1.0.0\n"] {
        assert_eq!(latest_release(empty), None, "{empty:?}");
    }
}

#[test]
fn only_packages_that_reach_a_registry_are_compared() {
    let metadata = json!({
        "packages": [
            {"name": "paperplane-tg", "publish": Option::<Vec<String>>::None},
            {"name": "paperplane-types", "publish": ["crates-io"]},
            {"name": "xtask", "publish": []},
        ]
    });
    assert_eq!(
        publishable(&metadata).unwrap(),
        vec!["paperplane-tg".to_owned(), "paperplane-types".to_owned()]
    );
    assert!(publishable(&json!({})).is_err());
    assert!(publishable(&json!({"packages": [{"publish": []}]})).is_err());
    assert!(
        publishable(&json!({"packages": [{"name": "xtask", "publish": []}]})).is_err(),
        "a workspace without publishable packages cannot be compared"
    );
}

#[test]
fn the_workspace_tools_stay_out_of_the_compatibility_gate() {
    let output = std::process::Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps", "--locked"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let packages = publishable(&serde_json::from_slice(&output.stdout).unwrap()).unwrap();
    for published in ["paperplane-tg", "paperplane-types", "paperplane-client"] {
        assert!(packages.iter().any(|name| name == published), "{published}");
    }
    for internal in ["xtask", "paperplane-load"] {
        assert!(!packages.iter().any(|name| name == internal), "{internal}");
    }
}

#[test]
fn the_comparison_runs_against_the_release_tag_in_an_isolated_target_directory() {
    let release = Release {
        major: 1,
        minor: 4,
        patch: 2,
    };
    let packages = vec!["paperplane-tg".to_owned(), "paperplane-types".to_owned()];
    let command = command(root(), release, &packages);
    let arguments: Vec<_> = command
        .get_args()
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    assert_eq!(command.get_program(), "cargo");
    assert_eq!(command.get_current_dir(), Some(root()));
    assert_eq!(
        arguments,
        [
            "semver-checks",
            "check-release",
            "--all-features",
            "--baseline-rev",
            "v1.4.2",
            "--package",
            "paperplane-tg",
            "--package",
            "paperplane-types",
        ]
    );
    let target = command
        .get_envs()
        .find(|(name, _)| *name == "CARGO_TARGET_DIR")
        .and_then(|(_, value)| value)
        .unwrap();
    assert_eq!(Path::new(target), root().join("target/semver-checks"));
}

#[test]
fn without_a_release_tag_the_gate_explains_the_skip_and_stays_green() {
    let mut output = Vec::new();
    compare(root(), "", &mut output).unwrap();
    let report = String::from_utf8(output).unwrap();
    assert!(report.contains("no release tag"), "{report}");
    assert!(report.contains("docs/versioning.md"), "{report}");
}

#[test]
fn the_gate_checks_the_required_tool_before_reading_the_baseline() {
    const CHILD: &str = "PAPERPLANE_SEMVER_MISSING_TOOL_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let error = xtask::semver::run(root(), &mut Vec::new()).unwrap_err();
        assert!(matches!(error, SemverError::Tool { .. }), "{error}");
        assert!(
            error
                .to_string()
                .contains("cargo install --locked cargo-semver-checks")
        );
        return;
    }
    let isolated = tempfile::tempdir().unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "the_gate_checks_the_required_tool_before_reading_the_baseline",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .env("PATH", isolated.path())
        .env("CARGO_HOME", isolated.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_missing_tool_names_the_installation_command() {
    let error = SemverError::Tool {
        details: "no such command: `semver-checks`".to_owned(),
    }
    .to_string();
    assert!(
        error.contains("cargo install --locked cargo-semver-checks"),
        "{error}"
    );
}

#[test]
fn release_tags_are_read_from_the_local_git_history() {
    let listing = tags(root()).unwrap();
    for line in listing.lines() {
        assert!(line.starts_with('v'), "{line}");
    }
}

fn job(workflow: &str, name: &str) -> String {
    let header = format!("  {name}:");
    let mut found = false;
    let mut body = Vec::new();
    for line in workflow.lines() {
        if line == header {
            found = true;
            continue;
        }
        if found {
            let next_job = line.starts_with("  ")
                && !line.starts_with("   ")
                && line.trim_end().ends_with(':');
            if next_job {
                break;
            }
            body.push(line);
        }
    }
    assert!(found, "ci.yml must define a {name} job");
    body.join("\n")
}

#[test]
fn github_checks_compatibility_with_the_full_history_and_an_installed_tool() {
    let workflow = include_str!("../../.github/workflows/ci.yml");
    let semver = job(workflow, "semver");
    for required in [
        "fetch-depth: 0",
        "cargo-semver-checks",
        "cargo xtask semver",
    ] {
        assert!(
            semver.contains(required),
            "missing {required} in:\n{semver}"
        );
    }
}

#[test]
fn github_measures_coverage_and_checks_single_features() {
    let workflow = include_str!("../../.github/workflows/ci.yml");
    let coverage = job(workflow, "coverage");
    for required in [
        "cargo-llvm-cov",
        "llvm-tools-preview",
        "--fail-under-lines",
        "85",
        "generated",
    ] {
        assert!(
            coverage.contains(required),
            "missing {required} in:\n{coverage}"
        );
    }
    let features = job(workflow, "features");
    for required in ["cargo-hack", "--each-feature", "--workspace"] {
        assert!(
            features.contains(required),
            "missing {required} in:\n{features}"
        );
    }
}
