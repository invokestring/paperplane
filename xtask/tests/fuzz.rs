use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::fuzz::{TARGETS, command, duration, prepare, target_command};

fn fixture(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("target/fuzz-driver-tests")
        .join(format!("{}-{name}", std::process::id()));
    std::fs::create_dir_all(root.join("fixtures/updates/generated")).unwrap();
    root
}

#[test]
fn corpus_preparation_preserves_discoveries_and_excludes_recorded_updates() {
    let root = fixture("corpus");
    let corpus = root.join("target/fuzz/corpus/parse_update");
    std::fs::create_dir_all(&corpus).unwrap();
    std::fs::write(corpus.join("discovered.json"), "discovery").unwrap();
    std::fs::create_dir_all(root.join("fixtures/updates/recorded")).unwrap();
    std::fs::write(root.join("fixtures/updates/recorded/private.json"), "owner").unwrap();
    std::fs::write(
        root.join("fixtures/updates/generated/update.json"),
        include_str!("../../fixtures/updates/generated/update_message.json"),
    )
    .unwrap();
    assert_eq!(prepare(&root).unwrap(), 1);
    let expected = std::fs::read(root.join("fixtures/updates/generated/update.json")).unwrap();
    assert_eq!(
        std::fs::read(corpus.join("seed-update.json")).unwrap(),
        expected
    );
    assert_eq!(
        std::fs::read_to_string(corpus.join("discovered.json")).unwrap(),
        "discovery"
    );
    assert!(!corpus.join("seed-private.json").exists());
    assert!(root.join("target/fuzz/artifacts/parse_update").is_dir());
    assert_eq!(prepare(&root).unwrap(), 1);
}

#[test]
fn missing_and_empty_seed_sets_are_errors() {
    let root = fixture("empty");
    assert!(prepare(&root).is_err());
    assert!(prepare(&root.join("absent")).is_err());
}

#[test]
fn fuzz_command_keeps_asan_and_bounds_time_memory_and_input_size() {
    let root = fixture("command");
    for seconds in [60, 600] {
        let command = command(&root, duration(&seconds.to_string()).unwrap());
        let arguments: Vec<_> = command
            .get_args()
            .map(|argument| argument.to_string_lossy().into_owned())
            .collect();
        for required in [
            "+nightly",
            "fuzz",
            "run",
            "parse_update",
            "--sanitizer",
            "address",
            "--codegen-units",
            "16",
            "-max_len=65536",
            "-timeout=10",
            "-rss_limit_mb=2048",
        ] {
            assert!(
                arguments.iter().any(|argument| argument == required),
                "{required}: {arguments:?}"
            );
        }
        assert!(arguments.contains(&format!("-max_total_time={seconds}")));
        assert!(
            arguments
                .iter()
                .any(|argument| argument.starts_with("-artifact_prefix="))
        );
        assert_eq!(command.get_program(), "cargo");
        assert_eq!(command.get_current_dir(), Some(root.as_path()));
    }
    for invalid in ["0", "-1", "abc", "4294967295"] {
        assert!(duration(invalid).is_err());
    }
}

#[test]
fn every_target_gets_its_own_corpus_artifacts_and_seeds() {
    let root = fixture("targets");
    std::fs::write(
        root.join("fixtures/updates/generated/update.json"),
        include_str!("../../fixtures/updates/generated/update_message.json"),
    )
    .unwrap();
    for target in TARGETS
        .into_iter()
        .filter(|target| *target != "parse_update")
    {
        let seeds = root.join("fuzz/seeds").join(target);
        std::fs::create_dir_all(&seeds).unwrap();
        std::fs::write(seeds.join("seed"), target).unwrap();
    }
    assert_eq!(prepare(&root).unwrap(), 1);
    for target in TARGETS {
        assert!(
            root.join("target/fuzz/artifacts").join(target).is_dir(),
            "{target}"
        );
        let corpus = root.join("target/fuzz/corpus").join(target);
        let expected = if target == "parse_update" {
            std::fs::read_to_string(root.join("fixtures/updates/generated/update.json")).unwrap()
        } else {
            target.to_owned()
        };
        let name = if target == "parse_update" {
            "seed-update.json"
        } else {
            "seed-seed"
        };
        assert_eq!(
            std::fs::read_to_string(corpus.join(name)).unwrap(),
            expected,
            "{target}"
        );
        let arguments: Vec<_> = target_command(&root, target, duration("60").unwrap())
            .get_args()
            .map(|argument| argument.to_string_lossy().into_owned())
            .collect();
        assert!(arguments.contains(&target.to_owned()), "{target}");
        assert!(
            arguments.contains(&corpus.to_string_lossy().into_owned()),
            "{target}"
        );
    }
    std::fs::remove_dir_all(root.join("fuzz/seeds").join(TARGETS[1])).unwrap();
    assert!(prepare(&root).is_err());
}

#[test]
fn invalid_cli_duration_fails_before_launching_tools() {
    for value in ["0", "-1", "abc"] {
        let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["fuzz", "--seconds", value])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("fuzz duration"));
    }
}

#[test]
fn nightly_ci_fuzzes_for_ten_minutes_and_keeps_corpus_and_failures() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let workflow = std::fs::read_to_string(root.join(".github/workflows/fuzz.yml")).unwrap();
    for required in [
        "schedule:",
        "workflow_dispatch:",
        "shell: bash",
        "cargo xtask fuzz --seconds 600",
        "actions/cache/restore@",
        "target/fuzz/corpus",
        "target/fuzz/artifacts",
        "if: always()",
    ] {
        assert!(workflow.contains(required), "{required}");
    }
    let timeout_minutes: usize = workflow
        .lines()
        .find_map(|line| line.trim().strip_prefix("timeout-minutes:"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert!(
        timeout_minutes > TARGETS.len() * 10,
        "the nightly timeout must leave time for all ten-minute targets and compilation"
    );
    assert!(!workflow.contains("continue-on-error"));
}
