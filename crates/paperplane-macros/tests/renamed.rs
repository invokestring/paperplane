use std::path::Path;
use std::process::Command;

#[test]
fn a_consumer_can_rename_the_facade_without_a_paperplane_dependency_name() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path();
    std::fs::create_dir(project.join("tests")).unwrap();
    let facade = root.join("crates/paperplane-tg").display().to_string();
    let macros = root.join("crates/paperplane-macros").display().to_string();
    let manifest = format!(
        "[package]\nname=\"paperplane-renamed-consumer\"\nversion=\"0.0.0\"\nedition=\"2024\"\n[workspace]\n[dependencies]\nrenamed={{package=\"paperplane-tg\",path={facade:?},default-features=false,features=[\"dispatch\",\"fsm\"]}}\npaperplane-macros={{path={macros:?}}}\n"
    );
    std::fs::write(project.join("Cargo.toml"), manifest).unwrap();
    std::fs::write(
        project.join("tests/renamed.rs"),
        include_str!("fixtures/renamed.rs"),
    )
    .unwrap();
    let output = Command::new("cargo")
        .args(["test", "--offline", "--manifest-path"])
        .arg(project.join("Cargo.toml"))
        .current_dir(root)
        .env("CARGO_TARGET_DIR", root.join("target/ci"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
