use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::overrides::ResolvedOverrides;
use xtask::spec::coverage::inspect;
use xtask::spec::ir::{Field, MethodDef, Spec, TypeDef, TypeExpr, TypeKind};

fn fixture(name: &str, types: &str, client: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("target/coverage-tests")
        .join(format!("{}-{name}", std::process::id()));
    for (package, source) in [("types", types), ("client", client)] {
        let directory = root.join(format!("crates/paperplane-{package}/src"));
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("lib.rs"), source).unwrap();
    }
    root
}

fn field(name: &str, ty: TypeExpr, required: bool) -> Field {
    Field {
        name: name.into(),
        ty,
        required,
        description: String::new(),
        constraints: vec![],
    }
}

fn spec() -> Spec {
    Spec {
        version: "10.3".into(),
        release_date: "2026-08-24".into(),
        sections: vec![],
        types: vec![TypeDef {
            name: "Entry".into(),
            section: "types".into(),
            description: String::new(),
            kind: TypeKind::Object {
                fields: vec![
                    field("id", TypeExpr::Integer, true),
                    field("type", TypeExpr::String, false),
                ],
            },
        }],
        methods: vec![MethodDef {
            name: "sendEntry".into(),
            section: "methods".into(),
            description: String::new(),
            params: vec![field("entry", TypeExpr::Named("Entry".into()), true)],
            returns: Some(TypeExpr::Named("Entry".into())),
        }],
    }
}

fn copy_sources(source: &Path, target: &Path) {
    std::fs::create_dir_all(target).unwrap();
    for entry in std::fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let destination = target.join(entry.file_name());
        if entry.path().is_dir() {
            copy_sources(&entry.path(), &destination);
        } else {
            std::fs::copy(entry.path(), destination).unwrap();
        }
    }
}

#[test]
fn audit_checks_fields_wire_names_visibility_and_exact_rust_types() {
    let spec = spec();
    let overrides = ResolvedOverrides::default();
    let correct =
        "pub struct Entry { pub id: i64, #[serde(rename = \"type\")] pub kind: Option<String> }";
    for (name, source, expected) in [
        ("correct", correct, 2),
        (
            "narrow-integer",
            "pub struct Entry { pub id: i32, #[serde(rename = \"type\")] pub kind: Option<String> }",
            1,
        ),
        (
            "wrong-wire-name",
            "pub struct Entry { pub id: i64, pub kind: Option<String> }",
            1,
        ),
        (
            "private",
            "pub struct Entry { id: i64, #[serde(rename = \"type\")] pub kind: Option<String> }",
            1,
        ),
        ("missing", "pub struct Entry { pub id: i64 }", 1),
    ] {
        let root = fixture(name, source, "");
        let report = inspect(&root, &spec, &overrides).unwrap();
        assert_eq!(report.types.covered, 1, "{name}");
        assert_eq!(report.fields.total, 2);
        assert_eq!(report.fields.covered, expected, "{name}");
        assert_eq!(report.complete(true), expected == 2, "{name}");
        assert!(!report.complete(false));
    }
}

#[test]
fn methods_require_the_wire_name_response_and_all_parameter_types() {
    let correct_types =
        "pub struct Entry { pub id: i64, #[serde(rename = \"type\")] pub kind: Option<String> }";
    let correct_client = "pub struct SendEntry { pub entry: paperplane_types::Entry } impl Method for SendEntry { const NAME: &'static str = \"sendEntry\"; type Response = paperplane_types::Entry; }";
    for (name, source, expected_methods, expected_parameters) in [
        ("method-correct", correct_client.to_owned(), 1, 1),
        (
            "method-wrong-name",
            correct_client.replace("\"sendEntry\"", "\"other\""),
            0,
            1,
        ),
        (
            "method-wrong-response",
            correct_client.replace(
                "type Response = paperplane_types::Entry",
                "type Response = bool",
            ),
            0,
            1,
        ),
        (
            "method-wrong-parameter",
            correct_client.replace("pub entry: paperplane_types::Entry", "pub entry: i64"),
            1,
            0,
        ),
        (
            "method-no-implementation",
            "pub struct SendEntry { pub entry: paperplane_types::Entry }".into(),
            0,
            1,
        ),
    ] {
        let report = inspect(
            &fixture(name, correct_types, &source),
            &spec(),
            &ResolvedOverrides::default(),
        )
        .unwrap();
        assert_eq!(report.methods.covered, expected_methods, "{name}");
        assert_eq!(report.parameters.covered, expected_parameters, "{name}");
        assert_eq!(
            report.complete(false),
            expected_methods == 1 && expected_parameters == 1,
            "{name}"
        );
    }
}

#[test]
fn snapshot_includes_manual_types_and_reports_missing_methods_without_claiming_full_coverage() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let isolated = fixture("snapshot-missing-methods", "", "");
    copy_sources(
        &root.join("crates/paperplane-types/src"),
        &isolated.join("crates/paperplane-types/src"),
    );
    let report = inspect(&isolated, &parsed.spec, &parsed.overrides).unwrap();
    assert_eq!(report.types.covered, parsed.spec.types.len());
    assert_eq!(
        report.fields.covered, report.fields.total,
        "{:?}",
        report.type_issues
    );
    assert!(report.complete(true));
    assert!(!report.complete(false));
    assert_eq!(report.methods.total, parsed.spec.methods.len());
    assert_eq!(report.methods.covered, 0);
}

#[test]
fn full_coverage_cli_reports_actual_counts_and_enforces_complete_coverage() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let report = inspect(root, &parsed.spec, &parsed.overrides).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["spec", "coverage"])
        .current_dir(std::env::temp_dir())
        .output()
        .unwrap();
    assert_eq!(output.status.success(), report.complete(false));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let type_count = parsed.spec.types.len();
    assert!(
        stdout.contains(&format!("types: {type_count}/{type_count}")),
        "{stdout}"
    );
    assert!(
        stdout.contains(&format!("methods: {}", report.methods)),
        "{stdout}"
    );
    if report.methods.covered == 0 {
        assert!(!output.status.success());
        assert!(
            stdout.contains(&format!("methods: 0/{}", parsed.spec.methods.len())),
            "{stdout}"
        );
        assert!(String::from_utf8_lossy(&output.stderr).contains("sendMessage"));
    }
    if report.complete(false) {
        assert!(
            stdout.contains(&format!(
                "test result: ok. {} passed;",
                parsed.spec.methods.len()
            )),
            "full coverage did not execute every maximum payload: {stdout}"
        );
    }
}

#[test]
fn union_audit_rejects_missing_unknown_and_wrong_payload_types() {
    let mut spec = spec();
    spec.methods.clear();
    spec.types.push(TypeDef {
        name: "Choice".into(),
        section: "types".into(),
        description: String::new(),
        kind: TypeKind::Union {
            variants: vec!["Entry".into()],
            native_forms: vec![],
            discriminator: None,
        },
    });
    let base =
        "pub struct Entry { pub id: i64, #[serde(rename = \"type\")] pub kind: Option<String> }";
    for (name, extra, valid) in [
        (
            "union-correct",
            "pub enum Choice { Entry(Box<crate::Entry>), Unknown(serde_json::Value) }",
            true,
        ),
        (
            "union-wrong-payload",
            "pub enum Choice { Entry(String), Unknown(serde_json::Value) }",
            false,
        ),
        (
            "union-no-unknown",
            "pub enum Choice { Entry(Box<crate::Entry>) }",
            false,
        ),
    ] {
        let report = inspect(
            &fixture(name, &format!("{base}\n{extra}"), ""),
            &spec,
            &ResolvedOverrides::default(),
        )
        .unwrap();
        assert_eq!(report.complete(true), valid, "{name}");
        assert_eq!(report.complete(false), valid, "{name}");
    }
}

#[test]
fn method_parameter_overrides_use_the_specification_method_name() {
    let mut spec = spec();
    spec.methods[0].params = vec![field("user_id", TypeExpr::Integer, true)];
    let mut overrides = ResolvedOverrides::default();
    overrides
        .fields
        .insert("sendEntry.user_id".into(), "UserId".into());
    let root = fixture(
        "method-override",
        "pub struct UserId(pub i64); pub struct Entry { pub id: i64, #[serde(rename = \"type\")] pub kind: Option<String> }",
        "pub struct SendEntry { pub user_id: paperplane_types::UserId } impl Method for SendEntry { const NAME: &'static str = \"sendEntry\"; type Response = paperplane_types::Entry; }",
    );
    let report = inspect(&root, &spec, &overrides).unwrap();
    assert!(report.complete(false), "{report:?}");
}

#[test]
fn manual_identifier_wrappers_must_keep_the_full_i64_representation() {
    let mut overrides = ResolvedOverrides::default();
    overrides.fields.insert("Entry.id".into(), "UserId".into());
    let base = "pub struct Entry { pub id: crate::UserId, #[serde(rename = \"type\")] pub kind: Option<String> }";
    for (name, wrapper, valid) in [
        ("wide-id", "pub struct UserId(pub i64);", true),
        ("narrow-id", "pub struct UserId(pub i32);", false),
        ("private-id-value", "pub struct UserId(i64);", false),
        ("missing-id", "", false),
    ] {
        let root = fixture(name, &format!("{base}\n{wrapper}"), "");
        let report = inspect(&root, &spec(), &overrides).unwrap();
        assert_eq!(report.complete(true), valid, "{name}: {report:?}");
    }
}
