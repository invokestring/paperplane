use std::process::Command;

#[test]
fn version_command_reports_the_snapshot_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["spec", "version"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let snapshot: xtask::spec::ir::Spec =
        serde_json::from_str(include_str!("../../spec/bot-api.json")).unwrap();
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        snapshot.version
    );
}

#[test]
fn invalid_command_returns_a_failure_and_usage() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("invalid-command")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8(output.stderr).unwrap().contains("usage:"));
}
