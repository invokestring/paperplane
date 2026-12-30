use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn metadata() -> Value {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps", "--locked"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn publishable(package: &Value) -> bool {
    !package["publish"].as_array().is_some_and(Vec::is_empty)
}

#[test]
fn every_publishable_package_includes_both_original_license_texts() {
    let metadata = metadata();
    for package in metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|package| publishable(package))
    {
        let name = package["name"].as_str().unwrap();
        let output = Command::new("cargo")
            .args([
                "package",
                "--package",
                name,
                "--list",
                "--locked",
                "--allow-dirty",
            ])
            .current_dir(root())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let listing = String::from_utf8(output.stdout).unwrap();
        let directory = Path::new(package["manifest_path"].as_str().unwrap())
            .parent()
            .unwrap();
        for license in ["LICENSE-MIT", "LICENSE-APACHE"] {
            assert!(
                listing.lines().any(|line| line == license),
                "{name} is missing {license} from cargo package --list"
            );
            assert_eq!(
                std::fs::read(directory.join(license)).unwrap(),
                std::fs::read(root().join(license)).unwrap(),
                "{name}/{license}"
            );
        }
    }
}

#[test]
fn published_workspace_versions_and_internal_requirements_stay_aligned() {
    let manifest: toml::Value =
        toml::from_str(&std::fs::read_to_string(root().join("Cargo.toml")).unwrap()).unwrap();
    let version = manifest["workspace"]["package"]["version"]
        .as_str()
        .unwrap();
    let metadata = metadata();
    for package in metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|package| publishable(package))
    {
        assert_eq!(
            package["version"].as_str().unwrap(),
            version,
            "{}",
            package["name"]
        );
        for dependency in package["dependencies"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|dependency| dependency["path"].is_string())
            .filter(|dependency| dependency["kind"] != "dev" || dependency["req"] != "*")
        {
            assert_eq!(
                dependency["req"].as_str().unwrap().trim_start_matches('^'),
                version,
                "{} -> {}",
                package["name"],
                dependency["name"]
            );
        }
    }
}

fn assert_local_development_dependency(
    metadata: &Value,
    package_name: &str,
    dependency_name: &str,
) {
    let package = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|package| package["name"] == package_name)
        .unwrap();
    let dependency = package["dependencies"]
        .as_array()
        .unwrap()
        .iter()
        .find(|dependency| dependency["name"] == dependency_name)
        .unwrap();
    assert_eq!(dependency["kind"], "dev");
    assert!(dependency["path"].is_string());
    assert_eq!(dependency["req"], "*");
}

#[test]
fn the_client_mock_cycle_is_local_to_development() {
    assert_local_development_dependency(&metadata(), "paperplane-client", "paperplane-test");
}

#[test]
fn the_macro_facade_cycle_is_local_to_development() {
    assert_local_development_dependency(&metadata(), "paperplane-macros", "paperplane-tg");
}

fn code_block<'a>(markdown: &'a str, language: &str) -> &'a str {
    markdown
        .split_once(&format!("```{language}\n"))
        .unwrap()
        .1
        .split_once("```")
        .unwrap()
        .0
}

fn readme_project() -> PathBuf {
    let directory = root()
        .join("target/readme-tests")
        .join(std::process::id().to_string());
    std::fs::create_dir_all(directory.join("src")).unwrap();
    directory
}

#[test]
fn the_readme_client_examples_compile_without_running_any_bot_calls() {
    for name in ["README.md", "README.ru.md"] {
        check_readme_example(name);
    }
}

fn check_readme_example(name: &str) {
    let readme = std::fs::read_to_string(root().join(name))
        .unwrap()
        .replace("\r\n", "\n");
    let mut manifest: toml::Value = toml::from_str(code_block(&readme, "toml")).unwrap();
    let version = manifest["dependencies"]["paperplane-tg"]
        .as_str()
        .unwrap()
        .to_owned();
    let path = root()
        .join("crates/paperplane-tg")
        .to_str()
        .unwrap()
        .to_owned();
    manifest["dependencies"]["paperplane-tg"] = toml::Value::Table(toml::Table::from_iter([
        ("path".into(), toml::Value::String(path)),
        ("version".into(), toml::Value::String(version)),
    ]));
    manifest.as_table_mut().unwrap().insert(
        "package".into(),
        toml::Value::Table(toml::Table::from_iter([
            (
                "name".into(),
                toml::Value::String("paperplane-readme-check".into()),
            ),
            ("version".into(), toml::Value::String("0.0.0".into())),
            ("edition".into(), toml::Value::String("2024".into())),
        ])),
    );
    manifest
        .as_table_mut()
        .unwrap()
        .insert("workspace".into(), toml::Value::Table(toml::Table::new()));
    let directory = readme_project();
    std::fs::write(
        directory.join("Cargo.toml"),
        toml::to_string(&manifest).unwrap(),
    )
    .unwrap();
    std::fs::write(directory.join("src/main.rs"), code_block(&readme, "rust")).unwrap();
    let output = Command::new("cargo")
        .args(["check", "--offline", "--manifest-path"])
        .arg(directory.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", root().join("target/readme-build"))
        .env("RUSTFLAGS", "-D warnings")
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
