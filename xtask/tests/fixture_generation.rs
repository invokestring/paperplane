use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::fixtures::generate::{CaseKind, cases, run};
use xtask::spec::ir::{TypeExpr, TypeKind};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .into()
}

fn fixture(name: &str) -> PathBuf {
    let root = workspace()
        .join("target/fixture-generation-tests")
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
fn cases_cover_every_update_content_and_concrete_union_variant() {
    let parsed = xtask::spec::snapshot::load(&workspace()).unwrap();
    let cases = cases(&parsed.spec, &parsed.overrides).unwrap();
    assert_eq!(
        cases
            .iter()
            .map(|case| &case.path)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        cases.len()
    );
    assert_eq!(
        cases
            .iter()
            .filter(|case| matches!(case.kind, CaseKind::Update { .. }))
            .count(),
        29
    );
    assert_eq!(
        cases
            .iter()
            .filter(|case| matches!(case.kind, CaseKind::MessageContent { .. }))
            .count(),
        parsed.overrides.message_content.len()
    );
    for name in &parsed.overrides.message_content {
        assert!(
            cases.iter().any(
                |case| matches!(&case.kind, CaseKind::MessageContent { field, .. } if field == name)
                    && case.value["message"].get(name).is_some()
            ),
            "{name}"
        );
    }
    for definition in &parsed.spec.types {
        if let TypeKind::Union { variants, .. } = &definition.kind {
            for variant in variants {
                assert!(cases.iter().any(|case| case.ty == definition.name
                    && matches!(&case.kind, CaseKind::Union { source, .. } if source == variant)), "{}.{variant}", definition.name);
            }
        }
    }
}

#[test]
fn future_cases_cover_unknown_fields_variants_and_update_kinds() {
    let parsed = xtask::spec::snapshot::load(&workspace()).unwrap();
    let cases = cases(&parsed.spec, &parsed.overrides).unwrap();
    assert!(
        cases
            .iter()
            .any(|case| matches!(case.kind, CaseKind::UnknownUpdate))
    );
    assert!(
        cases
            .iter()
            .any(|case| matches!(case.kind, CaseKind::ExtraFields))
    );
    for definition in &parsed.spec.types {
        if matches!(definition.kind, TypeKind::Union { .. }) {
            assert!(
                cases.iter().any(
                    |case| case.ty == definition.name && matches!(case.kind, CaseKind::Unknown)
                ),
                "{}",
                definition.name
            );
        }
    }
}

#[test]
fn maximum_cases_cover_every_type_and_all_object_fields() {
    let parsed = xtask::spec::snapshot::load(&workspace()).unwrap();
    let cases = cases(&parsed.spec, &parsed.overrides).unwrap();
    for definition in &parsed.spec.types {
        let case = cases
            .iter()
            .find(|case| {
                case.ty == definition.name
                    && case.path == Path::new(&format!("generated/types/{}.json", definition.name))
            })
            .unwrap_or_else(|| panic!("missing maximum for {}", definition.name));
        if let TypeKind::Object { fields } = &definition.kind {
            let expected: std::collections::BTreeSet<_> =
                fields.iter().map(|field| field.name.as_str()).collect();
            let actual = case
                .value
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect();
            assert_eq!(expected, actual, "{}", definition.name);
        }
    }
}

#[test]
fn rich_text_native_forms_have_dedicated_known_fixtures() {
    let parsed = xtask::spec::snapshot::load(&workspace()).unwrap();
    let cases = cases(&parsed.spec, &parsed.overrides).unwrap();
    for variant in ["String", "Array"] {
        assert!(cases.iter().any(|case| case.ty == "RichText"
            && matches!(&case.kind, CaseKind::Native { variant: actual } if actual == variant)));
    }
}

#[test]
fn widget_query_fixtures_cover_both_updates_and_every_query_kind() {
    let parsed = xtask::spec::snapshot::load(&workspace()).unwrap();
    let cases = cases(&parsed.spec, &parsed.overrides).unwrap();
    for key in ["widget_query", "shared_widget_query"] {
        let path = PathBuf::from(format!("updates/generated/update_{key}.json"));
        let case = cases.iter().find(|case| case.path == path).unwrap();
        assert!(matches!(case.kind, CaseKind::Update { .. }));
        assert_eq!(case.value[key]["type"]["type"], "data");
        assert!(case.value[key]["from"].is_object());
        assert!(case.value[key].get("chat").is_none());
        assert!(case.value[key].get("widget_id").is_some() || key == "widget_query");
    }
    for (source, tag) in [
        ("WidgetQueryTypeData", "data"),
        ("WidgetQueryTypeSignData", "sign_data"),
        ("WidgetQueryTypeSentTransaction", "sent_transaction"),
    ] {
        let case = cases.iter().find(|case| {
            case.ty == "WidgetQueryType"
                && matches!(&case.kind, CaseKind::Union { source: actual, .. } if actual == source)
        }).unwrap();
        assert_eq!(case.value["type"], tag);
    }
    assert!(
        cases
            .iter()
            .any(|case| case.ty == "WidgetQueryType" && case.kind == CaseKind::Unknown)
    );
    assert!(
        cases
            .iter()
            .any(|case| case.ty == "AreaPosition" && case.kind == CaseKind::Maximum)
    );
    assert!(!cases.iter().any(|case| case.ty == "StoryAreaPosition"));
}

#[test]
fn generated_fixtures_are_deterministic_and_check_preserves_drift_and_recorded_data() {
    let root = fixture("drift");
    run(&root, false).unwrap();
    let path = root.join("fixtures/updates/generated/update_message.json");
    let original = std::fs::read(&path).unwrap();
    run(&root, false).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), original);
    let recorded = root.join("fixtures/updates/recorded");
    std::fs::create_dir_all(&recorded).unwrap();
    std::fs::write(recorded.join("user.json"), "owner data").unwrap();
    std::fs::write(&path, "drifted").unwrap();
    let error = run(&root, true).unwrap_err().to_string();
    assert!(error.contains("update_message.json"));
    assert!(error.contains("cargo xtask fixtures generate"));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "drifted");
    run(&root, false).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), original);
    assert_eq!(
        std::fs::read_to_string(recorded.join("user.json")).unwrap(),
        "owner data"
    );
}

#[test]
fn committed_fixture_files_and_registry_pass_cli_check() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["fixtures", "generate", "--check"])
        .current_dir(std::env::temp_dir())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn maximum_method_cases_include_every_parameter_of_every_method() {
    let parsed = xtask::spec::snapshot::load(&workspace()).unwrap();
    let cases = cases(&parsed.spec, &parsed.overrides).unwrap();
    for method in &parsed.spec.methods {
        let case = cases.iter().find(|case| matches!(&case.kind, CaseKind::MethodMaximum { method: name } if name == &method.name))
            .unwrap_or_else(|| panic!("missing maximum payload for {}", method.name));
        let expected: std::collections::BTreeSet<_> = method
            .params
            .iter()
            .map(|field| field.name.as_str())
            .collect();
        let actual = case
            .value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(expected, actual, "{}", method.name);
    }
    assert_eq!(
        cases
            .iter()
            .filter(|case| matches!(case.kind, CaseKind::MethodMaximum { .. }))
            .count(),
        parsed.spec.methods.len()
    );
}

#[test]
fn extractor_registry_covers_all_events_and_typed_message_contents() {
    let root = fixture("extractors");
    run(&root, false).unwrap();
    let source =
        std::fs::read_to_string(root.join("fixtures/generated/check_extractors.rs")).unwrap();
    let syntax = syn::parse_file(&source).unwrap();
    let actual: std::collections::BTreeSet<_> = syntax
        .items
        .iter()
        .filter_map(|item| {
            let syn::Item::Fn(function) = item else {
                return None;
            };
            assert!(function.sig.asyncness.is_some());
            Some(function.sig.ident.to_string())
        })
        .collect();
    let parsed = xtask::spec::snapshot::load(&workspace()).unwrap();
    let TypeKind::Object { fields } = &parsed
        .spec
        .types
        .iter()
        .find(|definition| definition.name == "Message")
        .unwrap()
        .kind
    else {
        panic!("Message must be an object");
    };
    let expected: std::collections::BTreeSet<_> = cases(&parsed.spec, &parsed.overrides)
        .unwrap()
        .iter()
        .filter_map(|case| match &case.kind {
            CaseKind::Update { .. } => Some(format!(
                "extract_{}",
                case.path.file_stem().unwrap().to_str().unwrap()
            )),
            CaseKind::MessageContent { field, .. } => {
                let definition = fields
                    .iter()
                    .find(|candidate| candidate.name == *field)
                    .unwrap();
                let typed = match &definition.ty {
                    TypeExpr::Named(name) => name != "User",
                    TypeExpr::Array(_) => true,
                    _ => field == "text",
                };
                typed.then(|| format!("extract_content_{field}"))
            }
            _ => None,
        })
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn observer_registry_registers_every_update_with_its_typed_event() {
    let root = fixture("observers");
    run(&root, false).unwrap();
    let source =
        std::fs::read_to_string(root.join("fixtures/generated/check_observers.rs")).unwrap();
    let syntax = syn::parse_file(&source).unwrap();
    let actual: std::collections::BTreeSet<_> = syntax
        .items
        .iter()
        .filter_map(|item| {
            let syn::Item::Fn(function) = item else {
                return None;
            };
            assert!(function.sig.asyncness.is_some());
            Some(function.sig.ident.to_string())
        })
        .collect();
    let parsed = xtask::spec::snapshot::load(&workspace()).unwrap();
    let TypeKind::Object { fields } = &parsed
        .spec
        .types
        .iter()
        .find(|definition| definition.name == "Update")
        .unwrap()
        .kind
    else {
        panic!("expected update object")
    };
    let expected = fields
        .iter()
        .filter(|field| field.name != "update_id")
        .map(|field| {
            let TypeExpr::Named(name) = &field.ty else {
                panic!("expected named event")
            };
            assert!(source.contains(&format!("paperplane_types::{name}")));
            format!("observe_{}", field.name)
        })
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn request_registry_preserves_optional_positional_bot_arguments() {
    use heck::ToSnakeCase as _;

    let root = fixture("positional-requests");
    run(&root, false).unwrap();
    let source =
        std::fs::read_to_string(root.join("fixtures/generated/check_requests.rs")).unwrap();
    let compact: String = source
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    let parsed = xtask::spec::snapshot::load(&workspace()).unwrap();
    assert_eq!(parsed.overrides.positional_parameters.len(), 14);
    for path in &parsed.overrides.positional_parameters {
        let (method, parameter) = path.split_once('.').unwrap();
        let call = format!(
            "bot.{}(original.{parameter}.clone().unwrap(),",
            method.to_snake_case()
        );
        assert!(compact.contains(&call), "{path}");
    }
}
