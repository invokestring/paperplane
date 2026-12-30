#[path = "support/compile.rs"]
mod compile;

use xtask::codegen::{types::objects, updates::updates};
use xtask::overrides::ResolvedOverrides;
use xtask::spec::ir::{Field, Spec, TypeDef, TypeExpr, TypeKind};

fn field(name: &str, ty: TypeExpr, required: bool) -> Field {
    Field {
        name: name.into(),
        ty,
        required,
        description: String::new(),
        constraints: vec![],
    }
}

fn object(name: &str, fields: Vec<Field>) -> TypeDef {
    TypeDef {
        name: name.into(),
        section: "Getting updates".into(),
        description: String::new(),
        kind: TypeKind::Object { fields },
    }
}

fn spec() -> Spec {
    Spec {
        version: "10.3".into(),
        release_date: "2026-08-24".into(),
        sections: vec![],
        types: vec![
            object("Message", vec![field("text", TypeExpr::String, true)]),
            object(
                "Update",
                vec![
                    field("update_id", TypeExpr::Integer, true),
                    field("message", TypeExpr::Named("Message".into()), false),
                    field("edited_message", TypeExpr::Named("Message".into()), false),
                ],
            ),
        ],
        methods: vec![],
    }
}

#[test]
fn update_dispatches_one_known_key_and_preserves_unknown_or_ambiguous_updates() {
    let spec = spec();
    let overrides = ResolvedOverrides::default();
    let mut items = objects(&spec, &overrides).unwrap();
    items.extend(updates(&spec, &overrides).unwrap());
    compile::run(
        "updates",
        &items,
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn each_known_key_has_its_own_variant_even_with_the_same_payload_type() {
                for (json, edited) in [
                    (serde_json::json!({"update_id":5,"message":{"text":"hi"}}), false),
                    (serde_json::json!({"update_id":6,"edited_message":{"text":"edit"}}), true),
                ] {
                    let update: Update = serde_json::from_value(json.clone()).unwrap();
                    assert_eq!(matches!(update.kind, UpdateKind::EditedMessage(_)), edited);
                    let text = match &update.kind {
                        UpdateKind::Message(message) | UpdateKind::EditedMessage(message) => &message.text,
                        _ => panic!("expected known message"),
                    };
                    assert_eq!(text, if edited { "edit" } else { "hi" });
                    assert_eq!(serde_json::to_value(&update).unwrap(), json);
                    let set = std::collections::HashSet::from([update.clone()]);
                    assert!(set.contains(&update));
                }
                assert!(std::mem::size_of::<Update>() <= 80);
            }
            #[test]
            fn future_and_ambiguous_shapes_round_trip_without_data_loss() {
                for json in [
                    serde_json::json!({"update_id":7,"future":{"new":[1,true]}}),
                    serde_json::json!({"update_id":7}),
                    serde_json::json!({"update_id":7,"message":{"text":"hi"},"edited_message":{"text":"edit"}}),
                ] {
                    let mut update: Update = serde_json::from_value(json.clone()).unwrap();
                    assert!(matches!(&update.kind, UpdateKind::Unknown(value) if value == &json));
                    assert_eq!(serde_json::to_value(&update).unwrap(), json);
                    update.update_id = 8;
                    let serialized = serde_json::to_value(&update).unwrap();
                    assert_eq!(serialized["update_id"], 8);
                    assert_eq!(serialized.as_object().unwrap().len(), json.as_object().unwrap().len());
                }
                let update: Update = serde_json::from_value(serde_json::json!({
                    "update_id":9,"message":{"text":"hi","new":true},"future":1
                })).unwrap();
                assert!(matches!(update.kind, UpdateKind::Message(_)));
            }
            #[test]
            fn malformed_required_data_returns_errors_and_unknown_kind_is_raw_json() {
                for value in [
                    serde_json::json!({}),
                    serde_json::json!({"update_id":null}),
                    serde_json::json!({"update_id":"wrong"}),
                    serde_json::json!({"update_id":1.5}),
                    serde_json::json!({"update_id":7,"message":null}),
                    serde_json::json!({"update_id":7,"message":{"text":17}}),
                    serde_json::json!([]),
                    serde_json::Value::Null,
                ] {
                    assert!(serde_json::from_value::<Update>(value).is_err());
                }
                let raw = serde_json::json!({"future":17});
                let kind: UpdateKind = serde_json::from_value(raw.clone()).unwrap();
                assert!(matches!(&kind, UpdateKind::Unknown(value) if value == &raw));
                assert_eq!(serde_json::to_value(kind).unwrap(), raw);
                let mut update: Update = serde_json::from_value(serde_json::json!({"update_id":1})).unwrap();
                update.kind = UpdateKind::Unknown(serde_json::json!([]));
                assert!(serde_json::to_value(update).is_err());
            }
        }
        "#,
    );
}

#[test]
fn snapshot_update_kind_covers_all_29_fields_and_uses_float_compatible_derives() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let items = updates(&parsed.spec, &parsed.overrides).unwrap();
    assert_eq!(items.len(), 2);
    let definition = parsed
        .spec
        .types
        .iter()
        .find(|definition| definition.name == "Update")
        .unwrap();
    let TypeKind::Object { fields } = &definition.kind else {
        panic!("expected Update object")
    };
    assert_eq!(fields.len(), 30);
    let kind = items.iter().find(|item| item.name == "UpdateKind").unwrap();
    let syntax: syn::File = syn::parse2(kind.body.clone()).unwrap();
    let syn::Item::Enum(data) = &syntax.items[0] else {
        panic!("expected enum")
    };
    assert_eq!(data.variants.len(), 30);
    for name in ["WidgetQuery", "SharedWidgetQuery"] {
        assert!(data.variants.iter().any(|variant| variant.ident == name));
    }
    for field in fields.iter().filter(|field| field.name != "update_id") {
        assert!(
            data.variants.iter().any(|variant| {
                variant.attrs.iter().any(|attribute| {
                    attribute.path().is_ident("serde")
                        && quote::ToTokens::to_token_stream(attribute)
                            .to_string()
                            .contains(&format!("\"{}\"", field.name))
                })
            }),
            "{}",
            field.name
        );
    }
    for item in items {
        let syntax: syn::File = syn::parse2(item.body.clone()).unwrap();
        let attrs = match &syntax.items[0] {
            syn::Item::Struct(data) => &data.attrs,
            syn::Item::Enum(data) => &data.attrs,
            _ => panic!("expected data type"),
        };
        assert!(
            attrs
                .iter()
                .any(|attribute| attribute.path().is_ident("non_exhaustive"))
        );
        for attr in attrs
            .iter()
            .filter(|attribute| attribute.path().is_ident("derive"))
        {
            let tokens = quote::ToTokens::to_token_stream(attr).to_string();
            assert!(
                !tokens
                    .split(|character: char| !character.is_alphanumeric())
                    .any(|part| part == "Eq" || part == "Hash")
            );
        }
    }
}

#[test]
fn invalid_update_layouts_and_variant_collisions_fail_generation() {
    let overrides = ResolvedOverrides::default();
    let mut spec = spec();
    let TypeKind::Object { fields } = &mut spec.types[1].kind else {
        panic!("expected Update")
    };
    fields[0].ty = TypeExpr::String;
    assert!(
        updates(&spec, &overrides)
            .unwrap_err()
            .to_string()
            .contains("update_id")
    );
    let TypeKind::Object { fields } = &mut spec.types[1].kind else {
        panic!("expected Update")
    };
    fields[0].ty = TypeExpr::Integer;
    fields.push(field("unknown", TypeExpr::Named("Message".into()), false));
    assert!(
        updates(&spec, &overrides)
            .unwrap_err()
            .to_string()
            .contains("Unknown")
    );
}
