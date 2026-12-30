use std::path::Path;
use std::process::Command;

use xtask::codegen::render::{RustItem, render, write_generated};

pub(crate) fn run(name: &str, items: &[RustItem], tests: &str) {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let root = workspace
        .join("target/type-fixtures")
        .join(format!("{}-{name}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let source: toml::Value =
        toml::from_str(&std::fs::read_to_string(workspace.join("Cargo.toml")).unwrap()).unwrap();
    let mut manifest: toml::Value = toml::from_str(
        r#"
        [package]
        name="paperplane-type-fixture"
        version="0.0.0"
        edition="2024"
        rust-version="1.94"
        [lib]
        path="lib.rs"
        [workspace.dependencies]
        [workspace.lints]
        [dependencies]
        serde.workspace=true
        serde_json.workspace=true
        paperplane-types.workspace=true
        [lints]
        workspace=true
    "#,
    )
    .unwrap();
    manifest["package"]["name"] = toml::Value::String(format!("paperplane-{name}-fixture"));
    let dependencies = manifest["workspace"]["dependencies"]
        .as_table_mut()
        .unwrap();
    for dependency in ["serde", "serde_json", "paperplane-types"] {
        dependencies.insert(
            dependency.into(),
            source["workspace"]["dependencies"][dependency].clone(),
        );
    }
    dependencies["paperplane-types"]["path"] = toml::Value::String(
        workspace
            .join("crates/paperplane-types")
            .to_string_lossy()
            .into_owned(),
    );
    manifest["workspace"]["lints"] = source["workspace"]["lints"].clone();
    std::fs::write(root.join("Cargo.toml"), toml::to_string(&manifest).unwrap()).unwrap();
    write_generated(&root.join("generated"), &render(items).unwrap(), false).unwrap();
    std::fs::write(root.join("lib.rs"), format!("pub use paperplane_types::{{ChatId, UserId, Recipient}};\nmod generated;\npub use generated::*;\n{tests}\n")).unwrap();
    for arguments in [
        vec!["test", "--all-targets"],
        vec!["clippy", "--all-targets", "--", "-D", "warnings"],
    ] {
        let output = Command::new("cargo")
            .arg(arguments[0])
            .args(["--offline", "--manifest-path"])
            .arg(root.join("Cargo.toml"))
            .args(&arguments[1..])
            .env(
                "CARGO_TARGET_DIR",
                workspace.join("target/type-fixture-build"),
            )
            .env("VSLANG", "1033")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "fixture {}: cargo {arguments:?}\nstdout: {}\nstderr: {}",
            root.display(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
