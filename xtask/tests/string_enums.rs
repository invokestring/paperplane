#[path = "support/compile.rs"]
mod compile;

use xtask::codegen::enums::string_enums;
use xtask::codegen::mapping::{FieldLocation, TypeMapping};
use xtask::codegen::types::objects;
use xtask::overrides::ResolvedOverrides;
use xtask::spec::ir::{Constraint, Field, MethodDef, Spec, TypeDef, TypeExpr, TypeKind};

fn field(name: &str, values: &[&str]) -> Field {
    Field {
        name: name.into(),
        ty: TypeExpr::String,
        required: true,
        description: "A string value.".into(),
        constraints: vec![Constraint::Values(
            values.iter().map(|value| (*value).into()).collect(),
        )],
    }
}

fn object(name: &str, fields: Vec<Field>) -> TypeDef {
    TypeDef {
        name: name.into(),
        section: "Available types".into(),
        description: String::new(),
        kind: TypeKind::Object { fields },
    }
}

fn spec(types: Vec<TypeDef>) -> Spec {
    Spec {
        version: "10.3".into(),
        release_date: "2026-08-24".into(),
        sections: vec![],
        types,
        methods: vec![],
    }
}

#[test]
fn enum_strings_support_serde_display_parsing_and_lossless_unknown_values() {
    let mut spec = spec(vec![object(
        "Options",
        vec![field("parse_mode", &["HTML", "MarkdownV2", "Markdown"])],
    )]);
    spec.methods.push(MethodDef {
        name: "send".into(),
        section: "Available methods".into(),
        description: String::new(),
        params: vec![Field {
            ty: TypeExpr::Named("Options".into()),
            constraints: vec![],
            ..field("options", &[])
        }],
        returns: None,
    });
    let mut overrides = ResolvedOverrides::default();
    overrides
        .enums
        .insert("Options.parse_mode".into(), "ParseMode".into());
    let mut items = objects(&spec, &overrides).unwrap();
    items.extend(string_enums(&spec, &overrides).unwrap());
    compile::run(
        "string-enum-values",
        &items,
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            use std::str::FromStr;
            #[test]
            fn known_and_unknown_values_keep_the_exact_wire_string() {
                assert_eq!(ParseMode::Html.as_ref(), "HTML");
                assert_eq!(ParseMode::MarkdownV2.to_string(), "MarkdownV2");
                assert_eq!(ParseMode::from_str("Markdown").unwrap(), ParseMode::Markdown);
                for value in ["HTML", "Markdown", "MarkdownV2", "html", "", "new_mode_🚀"] {
                    let mode = ParseMode::from_str(value).unwrap();
                    assert_eq!(mode.as_ref(), value);
                    assert_eq!(mode.to_string(), value);
                    assert_eq!(ParseMode::from(value), mode);
                    assert_eq!(ParseMode::from(value.to_owned()), mode);
                    assert_eq!(serde_json::to_value(&mode).unwrap(), serde_json::json!(value));
                    assert_eq!(serde_json::from_value::<ParseMode>(serde_json::json!(value)).unwrap(), mode);
                    let set = std::collections::HashSet::from([mode.clone()]);
                    assert!(set.contains(&mode));
                }
                assert!(matches!(ParseMode::from("html"), ParseMode::Unknown(value) if value == "html"));
                assert!(serde_json::from_value::<ParseMode>(serde_json::json!(7)).is_err());
                let options = Options::new("HTML").parse_mode(ParseMode::MarkdownV2);
                assert_eq!(serde_json::to_value(options).unwrap(), serde_json::json!({"parse_mode":"MarkdownV2"}));
            }
        }
        "#,
    );
}

#[test]
fn equal_value_sets_share_one_named_type_across_objects_and_method_parameters() {
    let mut spec = spec(vec![
        object("Chat", vec![field("type", &["private", "group"])]),
        object("ChatFullInfo", vec![field("type", &["group", "private"])]),
    ]);
    spec.methods.push(MethodDef {
        name: "setKind".into(),
        section: "Available methods".into(),
        description: String::new(),
        params: vec![field("kind", &["private", "group"])],
        returns: None,
    });
    let mut overrides = ResolvedOverrides::default();
    overrides
        .enums
        .insert("Chat.type".into(), "ChatType".into());
    overrides
        .enums
        .insert("ChatFullInfo.type".into(), "ChatType".into());
    let generated = string_enums(&spec, &overrides).unwrap();
    assert_eq!(generated.len(), 1);
    assert_eq!(generated[0].name, "ChatType");
    let mapping = TypeMapping::new(&spec, &overrides).unwrap();
    for (parent, value, location) in [
        (
            "Chat",
            field("type", &["private", "group"]),
            FieldLocation::Object,
        ),
        (
            "ChatFullInfo",
            field("type", &["group", "private"]),
            FieldLocation::Object,
        ),
        (
            "setKind",
            field("kind", &["private", "group"]),
            FieldLocation::MethodParameter,
        ),
    ] {
        let mapped = mapping.field(parent, &value, location).unwrap();
        assert_eq!(mapped.ty.to_string(), "crate :: ChatType");
    }
    let original = xtask::codegen::render::render(&generated).unwrap();
    spec.types.reverse();
    for definition in &mut spec.types {
        if let TypeKind::Object { fields } = &mut definition.kind {
            for field in fields {
                if let Constraint::Values(values) = &mut field.constraints[0] {
                    values.reverse();
                }
            }
        }
    }
    assert_eq!(
        xtask::codegen::render::render(&string_enums(&spec, &overrides).unwrap()).unwrap(),
        original
    );
}

#[test]
fn emojis_keywords_and_colliding_rust_spellings_remain_distinct_wire_values() {
    let spec = spec(vec![object(
        "Options",
        vec![field(
            "value",
            &["👍", "❤", "👨‍💻", "unknown", "self", "1", "a_b", "a-b"],
        )],
    )]);
    let items = string_enums(&spec, &ResolvedOverrides::default()).unwrap();
    assert_eq!(items.len(), 1);
    let syntax: syn::File = syn::parse2(items[0].body.clone()).unwrap();
    let syn::Item::Enum(data) = &syntax.items[0] else {
        panic!("expected enum")
    };
    assert_eq!(data.variants.len(), 9);
    assert_eq!(
        data.variants
            .iter()
            .map(|variant| variant.ident.to_string())
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        9
    );
    compile::run(
        "unusual-string-enums",
        &items,
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn every_unusual_string_has_a_known_distinct_variant() {
                for value in ["👍", "❤", "👨‍💻", "unknown", "self", "1", "a_b", "a-b"] {
                    let parsed: OptionsValue = value.parse().unwrap();
                    assert!(!matches!(parsed, OptionsValue::Unknown(_)));
                    assert_eq!(parsed.as_ref(), value);
                    assert_eq!(serde_json::to_value(parsed).unwrap(), serde_json::json!(value));
                }
            }
        }
        "#,
    );
}

#[test]
fn snapshot_maps_every_enumerated_string_and_compiles_all_string_enum_definitions() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let mapping = TypeMapping::new(&parsed.spec, &parsed.overrides).unwrap();
    let items = string_enums(&parsed.spec, &parsed.overrides).unwrap();
    for expected in [
        "ParseMode",
        "ChatAction",
        "MessageEntityType",
        "ChatType",
        "CallbackQueryMode",
    ] {
        assert!(items.iter().any(|item| item.name == expected), "{expected}");
    }
    let mut fields = vec![];
    for definition in &parsed.spec.types {
        if let TypeKind::Object { fields: entries } = &definition.kind {
            fields.extend(
                entries
                    .iter()
                    .map(|field| (definition.name.as_str(), field, FieldLocation::Object)),
            );
        }
    }
    for method in &parsed.spec.methods {
        fields.extend(
            method
                .params
                .iter()
                .map(|field| (method.name.as_str(), field, FieldLocation::MethodParameter)),
        );
    }
    let mut count = 0;
    for (parent, field, location) in fields {
        if field.ty == TypeExpr::String
            && field
                .constraints
                .iter()
                .any(|constraint| matches!(constraint, Constraint::Values(_)))
        {
            let mapped = mapping.field(parent, field, location).unwrap();
            let source = mapped.value_ty.to_string();
            assert!(
                items
                    .iter()
                    .any(|item| source == format!("crate :: {}", item.name)),
                "{parent}.{} -> {source}",
                field.name
            );
            count += 1;
        }
    }
    assert_eq!(count, 91, "all object fields and method parameters");
    compile::run(
        "snapshot-string-enums",
        &items,
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn shared_named_enums_preserve_known_values() {
                assert_eq!(ParseMode::Html.as_ref(), "HTML");
                assert_eq!(ChatAction::UploadPhoto.as_ref(), "upload_photo");
                assert_eq!(MessageEntityType::CustomEmoji.as_ref(), "custom_emoji");
                assert_eq!(MessageEntityType::BankCardNumber.as_ref(), "bank_card_number");
                assert_eq!(MessageEntityType::TonAddress.as_ref(), "ton_address");
                assert_eq!(ChatType::Supergroup.as_ref(), "supergroup");
                assert_eq!(CallbackQueryMode::Inline.as_ref(), "inline");
            }
        }
        "#,
    );
}

#[test]
fn rejects_invalid_sets_and_conflicting_public_enum_names() {
    let overrides = ResolvedOverrides::default();
    for values in [vec![], vec!["a", "a"], vec![""]] {
        let spec = spec(vec![object("Options", vec![field("mode", &values)])]);
        assert!(
            string_enums(&spec, &overrides)
                .unwrap_err()
                .to_string()
                .contains("Options.mode")
        );
    }
    let spec = spec(vec![object(
        "Options",
        vec![field("one", &["a", "b"]), field("two", &["a", "c"])],
    )]);
    let mut overrides = ResolvedOverrides::default();
    overrides.enums.insert("Options.one".into(), "Mode".into());
    overrides.enums.insert("Options.two".into(), "Mode".into());
    assert!(
        string_enums(&spec, &overrides)
            .unwrap_err()
            .to_string()
            .contains("Mode")
    );
    let mut overrides = ResolvedOverrides::default();
    overrides
        .enums
        .insert("Options.one".into(), "String".into());
    assert!(
        string_enums(&spec, &overrides)
            .unwrap_err()
            .to_string()
            .contains("String")
    );
}
