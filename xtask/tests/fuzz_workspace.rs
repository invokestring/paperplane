use std::path::Path;
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn metadata(manifest: &Path) -> serde_json::Value {
    let output = Command::new("cargo")
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--manifest-path",
        ])
        .arg(manifest)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn fuzzing_is_an_isolated_workspace_using_the_actual_library() {
    let main = metadata(&root().join("Cargo.toml"));
    assert!(
        main["packages"]
            .as_array()
            .unwrap()
            .iter()
            .all(|package| package["name"] != "paperplane-fuzz")
    );
    let fuzz = metadata(&root().join("fuzz/Cargo.toml"));
    assert_eq!(fuzz["workspace_members"].as_array().unwrap().len(), 1);
    let package = &fuzz["packages"][0];
    assert_eq!(package["name"], "paperplane-fuzz");
    assert_eq!(package["publish"], serde_json::json!([]));
    let types = package["dependencies"]
        .as_array()
        .unwrap()
        .iter()
        .find(|dependency| dependency["name"] == "paperplane-types")
        .unwrap();
    assert_eq!(
        Path::new(types["path"].as_str().unwrap())
            .canonicalize()
            .unwrap(),
        root()
            .join("crates/paperplane-types")
            .canonicalize()
            .unwrap()
    );
    assert!(
        package["targets"]
            .as_array()
            .unwrap()
            .iter()
            .any(|target| target["name"] == "parse_update")
    );
}

#[test]
fn independent_fuzz_workspace_keeps_shared_dependencies_and_lints_in_sync() {
    let main: toml::Value =
        toml::from_str(&std::fs::read_to_string(root().join("Cargo.toml")).unwrap()).unwrap();
    let fuzz: toml::Value =
        toml::from_str(&std::fs::read_to_string(root().join("fuzz/Cargo.toml")).unwrap()).unwrap();
    assert_eq!(main["workspace"]["lints"], fuzz["workspace"]["lints"]);
    assert_eq!(
        main["workspace"]["dependencies"]["serde_json"],
        fuzz["workspace"]["dependencies"]["serde_json"]
    );
    for dependency in fuzz["dependencies"].as_table().unwrap().values() {
        assert_eq!(dependency["workspace"].as_bool(), Some(true));
    }
    assert_eq!(
        fuzz["package"]["metadata"]["cargo-fuzz"].as_bool(),
        Some(true)
    );
}
