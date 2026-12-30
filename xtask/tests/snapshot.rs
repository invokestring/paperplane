use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::spec::ir::Spec;
use xtask::spec::snapshot::{load, run};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}

fn fixture(name: &str) -> PathBuf {
    let root = workspace()
        .join("target/snapshot-tests")
        .join(format!("{}-{name}", std::process::id()));
    std::fs::create_dir_all(root.join("spec")).unwrap();
    std::fs::create_dir_all(root.join("codegen")).unwrap();
    std::fs::write(
        root.join("spec/bot-api.html"),
        include_str!("../../spec/bot-api.html"),
    )
    .unwrap();
    std::fs::write(
        root.join("codegen/overrides.toml"),
        include_str!("../../codegen/overrides.toml"),
    )
    .unwrap();
    root
}

#[test]
fn committed_ir_matches_the_complete_parser_and_analysis_pipeline() {
    let root = workspace();
    let parsed = load(&root).unwrap();
    let committed: Spec =
        serde_json::from_slice(&std::fs::read(root.join("spec/bot-api.json")).unwrap()).unwrap();
    assert_eq!(committed, parsed.spec);
    run(&root, true).unwrap();
}

#[test]
fn writes_deterministic_ir_and_the_free_string_field_report() {
    let root = fixture("determinism");
    run(&root, false).unwrap();
    let json = std::fs::read(root.join("spec/bot-api.json")).unwrap();
    let report = std::fs::read_to_string(root.join("spec/analysis.md")).unwrap();
    let spec: Spec = serde_json::from_slice(&json).unwrap();
    assert!(spec.methods.iter().all(|method| method.returns.is_some()));
    assert!(report.contains("`Message.text`"));
    assert!(!report.contains("`sendChatAction.action`"));
    assert!(json.ends_with(b"\n"));
    run(&root, false).unwrap();
    assert_eq!(std::fs::read(root.join("spec/bot-api.json")).unwrap(), json);
    assert_eq!(
        std::fs::read_to_string(root.join("spec/analysis.md")).unwrap(),
        report
    );
}

#[test]
fn check_reports_all_drift_and_never_rewrites_outputs() {
    let root = fixture("drift");
    std::fs::write(root.join("spec/bot-api.json"), "outdated IR").unwrap();
    std::fs::write(root.join("spec/analysis.md"), "outdated report").unwrap();
    let error = run(&root, true).unwrap_err().to_string();
    assert!(error.contains("bot-api.json"));
    assert!(error.contains("analysis.md"));
    assert!(error.contains("cargo xtask spec parse"));
    assert_eq!(
        std::fs::read_to_string(root.join("spec/bot-api.json")).unwrap(),
        "outdated IR"
    );
    assert_eq!(
        std::fs::read_to_string(root.join("spec/analysis.md")).unwrap(),
        "outdated report"
    );
}

#[test]
fn invalid_override_prevents_output_changes_and_preserves_the_error_source() {
    use std::error::Error;
    let root = fixture("invalid-override");
    std::fs::write(
        root.join("codegen/overrides.toml"),
        "manual_types=[\"MissingType\"]",
    )
    .unwrap();
    std::fs::write(root.join("spec/bot-api.json"), "previous IR").unwrap();
    let error = run(&root, false).unwrap_err();
    assert!(error.to_string().contains("MissingType"));
    assert!(error.source().is_some());
    assert_eq!(
        std::fs::read_to_string(root.join("spec/bot-api.json")).unwrap(),
        "previous IR"
    );
    assert!(!root.join("spec/analysis.md").exists());
}

#[test]
fn parse_check_cli_uses_the_workspace_root_and_succeeds_without_mutation() {
    let root = workspace();
    let before = std::fs::read(root.join("spec/bot-api.json")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["spec", "parse", "--check"])
        .current_dir(std::env::temp_dir())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        std::fs::read(root.join("spec/bot-api.json")).unwrap(),
        before
    );
}
