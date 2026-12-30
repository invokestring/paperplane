use std::path::Path;

use serde_json::{Value, json};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn renovate() -> Value {
    let source = std::fs::read_to_string(root().join("renovate.json")).unwrap();
    serde_json::from_str(&source).unwrap()
}

#[test]
fn renovate_updates_cargo_weekly_with_the_workspace_msrv() {
    let config = renovate();
    let manifest: toml::Value =
        toml::from_str(&std::fs::read_to_string(root().join("Cargo.toml")).unwrap()).unwrap();
    let msrv = manifest["workspace"]["package"]["rust-version"]
        .as_str()
        .unwrap();
    assert_eq!(
        config["$schema"],
        "https://docs.renovatebot.com/renovate-schema.json"
    );
    assert_eq!(config["enabledManagers"], json!(["cargo"]));
    assert_eq!(config["schedule"], json!(["* * * * 1"]));
    assert_eq!(config["constraints"]["rust"], msrv);
    assert_eq!(config["constraintsFiltering"], "strict");
    assert_ne!(config.get("automerge"), Some(&json!(true)));
}

#[test]
fn sqlx_core_and_postgres_updates_share_one_cargo_group() {
    let config = renovate();
    let rules = config["packageRules"].as_array().unwrap();
    let group = rules
        .iter()
        .find(|rule| rule["matchDepNames"] == json!(["sqlx-core", "sqlx-postgres"]))
        .unwrap();
    assert_eq!(group["matchManagers"], json!(["cargo"]));
    assert_ne!(group["groupName"].as_str().unwrap(), "");
    assert_ne!(group.get("automerge"), Some(&json!(true)));
}

#[test]
fn daily_dependency_checks_keep_read_only_permissions_and_check_both_workspaces() {
    let source = std::fs::read_to_string(root().join(".github/workflows/dependencies.yml"))
        .unwrap()
        .replace("\r\n", "\n");
    let cron = source
        .lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix("- cron:"))
        .unwrap();
    let fields: Vec<_> = cron
        .trim()
        .trim_matches(['\'', '"'])
        .split_whitespace()
        .collect();
    assert_eq!(fields.len(), 5);
    assert!(fields[0].parse::<u8>().unwrap() < 60);
    assert!(fields[1].parse::<u8>().unwrap() < 24);
    assert_eq!(&fields[2..], ["*", "*", "*"]);
    let permissions: Vec<_> = source
        .split_once("permissions:\n")
        .unwrap()
        .1
        .lines()
        .take_while(|line| line.is_empty() || line.starts_with(' '))
        .filter(|line| !line.is_empty())
        .map(str::trim)
        .collect();
    assert_eq!(permissions, ["contents: read"]);
    for required in [
        "schedule:",
        "workflow_dispatch:",
        "runs-on: ubuntu-latest",
        "actions/checkout@v5",
        "rust-version: stable",
        "manifest-path: fuzz/Cargo.toml",
        "arguments: --all-features --config deny.toml",
    ] {
        assert!(source.contains(required), "missing {required}");
    }
    assert_eq!(
        source.matches("EmbarkStudios/cargo-deny-action@v2").count(),
        2
    );
    assert_eq!(source.matches("manifest-path:").count(), 1);
    assert!(!source.contains("continue-on-error"));
    assert!(!source.contains("secrets."));
    assert!(!source.contains("git push"));
}
