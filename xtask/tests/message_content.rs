#[path = "support/compile.rs"]
mod compile;

use xtask::codegen::{content::message_content, types::objects};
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
        section: "Available types".into(),
        description: String::new(),
        kind: TypeKind::Object { fields },
    }
}

fn spec() -> (Spec, ResolvedOverrides) {
    let spec = Spec {
        version: "10.3".into(),
        release_date: "2026-08-24".into(),
        sections: vec![],
        types: vec![
            object("Photo", vec![field("file_id", TypeExpr::String, true)]),
            object(
                "Message",
                vec![
                    field("message_id", TypeExpr::Integer, true),
                    field("text", TypeExpr::String, false),
                    field(
                        "photo",
                        TypeExpr::Array(Box::new(TypeExpr::Named("Photo".into()))),
                        false,
                    ),
                    field("delete_chat_photo", TypeExpr::True, false),
                    field("migrate_to_chat_id", TypeExpr::Integer, false),
                    field("pinned_message", TypeExpr::Named("Message".into()), false),
                ],
            ),
        ],
        methods: vec![],
    };
    let mut overrides = ResolvedOverrides {
        message_content: [
            "text",
            "photo",
            "delete_chat_photo",
            "migrate_to_chat_id",
            "pinned_message",
        ]
        .map(str::to_owned)
        .into(),
        ..ResolvedOverrides::default()
    };
    overrides
        .fields
        .insert("Message.migrate_to_chat_id".into(), "ChatId".into());
    (spec, overrides)
}

#[test]
fn content_borrows_strings_arrays_and_recursive_payloads_without_copying() {
    let (spec, overrides) = spec();
    let mut items = objects(&spec, &overrides).unwrap();
    items.extend(message_content(&spec, &overrides).unwrap());
    compile::run(
        "message-content",
        &items,
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn content_views_borrow_the_original_message_storage() {
                let message: Message = serde_json::from_value(serde_json::json!({"message_id":1,"text":"hi"})).unwrap();
                let content = message.content();
                let copied = content;
                assert_eq!(content, copied);
                let MessageContent::Text(text) = content else { panic!("expected text") };
                assert_eq!(text.as_ptr(), message.text.as_ref().unwrap().as_ptr());
                let message: Message = serde_json::from_value(serde_json::json!({"message_id":1,"photo":[{"file_id":"p"}]})).unwrap();
                let MessageContent::Photo(photo) = message.content() else { panic!("expected photo") };
                assert_eq!(photo.as_ptr(), message.photo.as_ptr());
                assert_eq!(photo[0].file_id, "p");
                let message: Message = serde_json::from_value(serde_json::json!({"message_id":1,"pinned_message":{"message_id":2,"text":"pin"}})).unwrap();
                let MessageContent::PinnedMessage(pinned) = message.content() else { panic!("expected pin") };
                assert!(std::ptr::eq(pinned, message.pinned_message.as_deref().unwrap()));
                let set = std::collections::HashSet::from([message.content()]);
                assert!(set.contains(&message.content()));
            }
            #[test]
            fn content_selection_obeys_override_priority_and_presence_rules() {
                let message: Message = serde_json::from_value(serde_json::json!({"message_id":1,"text":"","photo":[{"file_id":"p"}]})).unwrap();
                assert_eq!(message.content(), MessageContent::Text(""));
                assert_eq!(message.content_type(), ContentType::Text);
                let message: Message = serde_json::from_value(serde_json::json!({"message_id":1,"delete_chat_photo":true})).unwrap();
                assert!(matches!(message.content(), MessageContent::DeleteChatPhoto));
                assert_eq!(message.content_type(), ContentType::DeleteChatPhoto);
                let message: Message = serde_json::from_value(serde_json::json!({"message_id":1,"migrate_to_chat_id":-100})).unwrap();
                assert!(matches!(message.content(), MessageContent::MigrateToChatId(id) if *id == ChatId(-100)));
                assert_eq!(message.content_type(), ContentType::MigrateToChatId);
                let message: Message = serde_json::from_value(serde_json::json!({"message_id":1,"photo":[],"delete_chat_photo":false,"future_content":{"x":1}})).unwrap();
                let MessageContent::Unknown(original) = message.content() else { panic!("expected unknown") };
                assert!(std::ptr::eq(original, std::ptr::from_ref(&message)));
                assert_eq!(message.content_type(), ContentType::Unknown);
            }
        }
        "#,
    );
}

#[test]
fn snapshot_content_exposes_every_override_field_with_a_borrowed_lifetime() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let items = message_content(&parsed.spec, &parsed.overrides).unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].name, "MessageContent");
    assert_eq!(items[1].name, "ContentType");
    let syntax: syn::File = syn::parse2(items[0].body.clone()).unwrap();
    let syn::Item::Enum(data) = &syntax.items[0] else {
        panic!("expected enum")
    };
    assert_eq!(data.generics.lifetimes().count(), 1);
    assert_eq!(
        data.variants.len(),
        parsed.overrides.message_content.len() + 1
    );
    let expected: Vec<_> = parsed
        .overrides
        .message_content
        .iter()
        .map(|name| heck::ToUpperCamelCase::to_upper_camel_case(name.as_str()))
        .chain(["Unknown".into()])
        .collect();
    assert_eq!(
        data.variants
            .iter()
            .map(|variant| variant.ident.to_string())
            .collect::<Vec<_>>(),
        expected
    );
    for variant in &data.variants {
        for field in &variant.fields {
            assert!(
                matches!(field.ty, syn::Type::Reference(_)),
                "{}",
                variant.ident
            );
        }
    }
}

#[test]
fn content_configuration_rejects_missing_duplicate_and_required_fields() {
    let (spec, mut overrides) = spec();
    overrides.message_content.push("absent".into());
    assert!(
        message_content(&spec, &overrides)
            .unwrap_err()
            .to_string()
            .contains("Message.absent")
    );
    overrides.message_content.pop();
    overrides.message_content.push("text".into());
    assert!(
        message_content(&spec, &overrides)
            .unwrap_err()
            .to_string()
            .contains("Text")
    );
    overrides.message_content.pop();
    overrides.message_content.push("message_id".into());
    assert!(
        message_content(&spec, &overrides)
            .unwrap_err()
            .to_string()
            .contains("Message.message_id")
    );
}

#[test]
fn owned_content_kinds_follow_every_configured_view_variant() {
    use heck::ToUpperCamelCase as _;
    use std::collections::BTreeSet;

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let items = message_content(&parsed.spec, &parsed.overrides).unwrap();
    let item = items
        .iter()
        .find(|item| item.name == "ContentType")
        .unwrap();
    let syntax: syn::File = syn::parse2(item.body.clone()).unwrap();
    let data = syntax
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Enum(data) if data.ident == "ContentType" => Some(data),
            _ => None,
        })
        .unwrap();
    let actual: BTreeSet<_> = data
        .variants
        .iter()
        .map(|variant| {
            assert!(variant.fields.is_empty());
            variant.ident.to_string()
        })
        .collect();
    let mut expected: BTreeSet<_> = parsed
        .overrides
        .message_content
        .iter()
        .map(|name| name.to_upper_camel_case())
        .collect();
    expected.insert("Unknown".into());
    assert_eq!(actual, expected);
}
