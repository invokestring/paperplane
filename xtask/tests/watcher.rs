use std::process::Command;

#[test]
fn synthetic_watcher_pipeline_prepares_success_and_failure_pull_requests() {
    python_scenarios(".github/scripts/test_bot_api_watch.py");
}

#[test]
fn live_smoke_credentials_gate_handles_missing_and_present_secrets_without_exposing_them() {
    python_scenarios(".github/scripts/test_live_smoke_gate.py");
}

fn python_scenarios(script: &str) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let output = Command::new("python")
        .args(["-B", script])
        .current_dir(root)
        .output()
        .expect("Python 3.11+ is required for workflow tests; install Python and add it to PATH");
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
