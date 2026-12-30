#[path = "support/compile.rs"]
mod compile;

use std::collections::BTreeMap;

use xtask::codegen::{
    types::objects,
    unions::{field_unions, unions},
};
use xtask::overrides::ResolvedOverrides;
use xtask::spec::ir::{Constraint, Discriminator, Field, Spec, TypeDef, TypeExpr, TypeKind};

fn field(name: &str, ty: TypeExpr) -> Field {
    Field {
        name: name.into(),
        ty,
        required: true,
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

fn tagged_object(name: &str, tag: &str, mut fields: Vec<Field>) -> TypeDef {
    let mut kind = field("type", TypeExpr::String);
    kind.constraints.push(Constraint::Constant(tag.into()));
    fields.insert(0, kind);
    object(name, fields)
}

fn union(name: &str, variants: &[&str], discriminator: Discriminator) -> TypeDef {
    TypeDef {
        name: name.into(),
        section: "Available types".into(),
        description: String::new(),
        kind: TypeKind::Union {
            native_forms: vec![],
            variants: variants.iter().map(|name| (*name).into()).collect(),
            discriminator: Some(discriminator),
        },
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

fn items(spec: &Spec) -> Vec<xtask::codegen::render::RustItem> {
    let overrides = ResolvedOverrides::default();
    let mut items = objects(spec, &overrides).unwrap();
    items.extend(unions(spec, &overrides).unwrap());
    items
}

#[test]
fn tagged_unions_dispatch_preserve_unknown_json_and_convert_each_variant() {
    let mut child = field("child", TypeExpr::Named("Event".into()));
    child.required = false;
    let spec = spec(vec![
        tagged_object(
            "EventText",
            "text",
            vec![field("text", TypeExpr::String), child],
        ),
        tagged_object(
            "EventCount",
            "count",
            vec![field("count", TypeExpr::Integer)],
        ),
        union(
            "Event",
            &["EventText", "EventCount"],
            Discriminator::Tagged {
                field: "type".into(),
                mapping: BTreeMap::from([
                    ("text".into(), "EventText".into()),
                    ("count".into(), "EventCount".into()),
                ]),
            },
        ),
    ]);
    compile::run(
        "tagged-unions",
        &items(&spec),
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn typed_variants_keep_their_wire_shape() {
                let json = serde_json::json!({"type":"text","text":"hi","child":{"type":"count","count":7}});
                let event: Event = serde_json::from_value(json.clone()).unwrap();
                let Event::Text(text) = &event else { panic!("expected text") };
                let Some(child) = &text.child else { panic!("expected child") };
                assert!(matches!(child.as_ref(), Event::Count(_)));
                assert_eq!(serde_json::to_value(&event).unwrap(), json);
                let text: EventText = serde_json::from_value(serde_json::json!({"type":"text","text":"hi"})).unwrap();
                let converted: Event = text.into();
                assert!(matches!(converted, Event::Text(_)));
                let count: EventCount = serde_json::from_value(serde_json::json!({"type":"count","count":5})).unwrap();
                let converted: Event = count.into();
                assert!(matches!(converted, Event::Count(_)));
                let set = std::collections::HashSet::from([event.clone()]);
                assert!(set.contains(&event));
                assert!(std::mem::size_of::<Event>() <= 64);
            }
            #[test]
            fn unknown_shapes_round_trip_without_panicking() {
                for value in [
                    serde_json::json!({"type":"future","new":[1,{"x":true}]}),
                    serde_json::json!({"missing":true}),
                    serde_json::json!({"type":17}),
                    serde_json::json!([]),
                    serde_json::json!("future"),
                    serde_json::Value::Null,
                ] {
                    let event: Event = serde_json::from_value(value.clone()).unwrap();
                    assert!(matches!(&event, Event::Unknown(raw) if raw == &value));
                    assert_eq!(serde_json::to_value(event).unwrap(), value);
                }
                assert!(serde_json::from_value::<Event>(serde_json::json!({"type":"count","count":"wrong"})).is_err());
                let event: Event = serde_json::from_value(serde_json::json!({"type":"count","count":9,"future":1})).unwrap();
                assert!(matches!(event, Event::Count(_)));
            }
        }
        "#,
    );
}

#[test]
fn shared_tags_use_required_fields_and_keep_ambiguous_or_unrecognized_shapes_unknown() {
    let spec = spec(vec![
        tagged_object(
            "ResultCachedPhoto",
            "photo",
            vec![field("photo_file_id", TypeExpr::String)],
        ),
        tagged_object(
            "ResultPhoto",
            "photo",
            vec![field("photo_url", TypeExpr::String)],
        ),
        union(
            "Result",
            &["ResultCachedPhoto", "ResultPhoto"],
            Discriminator::TaggedAlternatives {
                field: "type".into(),
                mapping: BTreeMap::from([(
                    "photo".into(),
                    vec!["ResultCachedPhoto".into(), "ResultPhoto".into()],
                )]),
            },
        ),
    ]);
    compile::run(
        "shared-union-tags",
        &items(&spec),
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn required_field_signatures_select_exactly_one_variant() {
                for (json, cached) in [
                    (serde_json::json!({"type":"photo","photo_file_id":"id"}), true),
                    (serde_json::json!({"type":"photo","photo_url":"https://example.org/a.jpg"}), false),
                ] {
                    let result: Result = serde_json::from_value(json.clone()).unwrap();
                    assert_eq!(matches!(result, Result::CachedPhoto(_)), cached);
                    assert_eq!(serde_json::to_value(result).unwrap(), json);
                }
                for json in [
                    serde_json::json!({"type":"photo","photo_file_id":"id","photo_url":"url"}),
                    serde_json::json!({"type":"photo","future_source":"id"}),
                ] {
                    let result: Result = serde_json::from_value(json.clone()).unwrap();
                    assert!(matches!(&result, Result::Unknown(value) if value == &json));
                    assert_eq!(serde_json::to_value(result).unwrap(), json);
                }
                assert!(serde_json::from_value::<Result>(serde_json::json!({"type":"photo","photo_file_id":null})).is_err());
            }
        }
        "#,
    );
}

#[test]
fn numeric_discriminator_distinguishes_zero_and_preserves_unknown_shapes() {
    let spec = spec(vec![
        object(
            "Message",
            vec![
                field("date", TypeExpr::Integer),
                field("text", TypeExpr::String),
            ],
        ),
        object(
            "InaccessibleMessage",
            vec![field("date", TypeExpr::Integer)],
        ),
        union(
            "MaybeInaccessibleMessage",
            &["Message", "InaccessibleMessage"],
            Discriminator::Value {
                field: "date".into(),
                value: serde_json::json!(0),
                matching: "InaccessibleMessage".into(),
                otherwise: "Message".into(),
            },
        ),
    ]);
    compile::run(
        "numeric-union-tags",
        &items(&spec),
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn zero_date_is_inaccessible_and_nonzero_is_message() {
                let inaccessible: MaybeInaccessibleMessage = serde_json::from_value(serde_json::json!({"date":0})).unwrap();
                assert!(matches!(inaccessible, MaybeInaccessibleMessage::InaccessibleMessage(_)));
                assert_eq!(serde_json::to_value(inaccessible).unwrap(), serde_json::json!({"date":0}));
                for date in [-1, 1, i64::MAX] {
                    let json = serde_json::json!({"date":date,"text":"hi"});
                    let message: MaybeInaccessibleMessage = serde_json::from_value(json.clone()).unwrap();
                    assert!(matches!(message, MaybeInaccessibleMessage::Message(_)));
                    assert_eq!(serde_json::to_value(message).unwrap(), json);
                }
                for json in [serde_json::json!({}), serde_json::json!({"date":null}), serde_json::json!({"date":"future"})] {
                    let message: MaybeInaccessibleMessage = serde_json::from_value(json.clone()).unwrap();
                    assert!(matches!(&message, MaybeInaccessibleMessage::Unknown(value) if value == &json));
                }
                assert!(serde_json::from_value::<MaybeInaccessibleMessage>(serde_json::json!({"date":1})).is_err());
            }
        }
        "#,
    );
}

#[test]
fn outgoing_untagged_union_serializes_variants_without_guessing_on_read() {
    let spec = spec(vec![
        object("InputTextContent", vec![field("text", TypeExpr::String)]),
        object(
            "InputPositionContent",
            vec![field("latitude", TypeExpr::Float)],
        ),
        union(
            "InputContent",
            &["InputTextContent", "InputPositionContent"],
            Discriminator::Untagged,
        ),
    ]);
    compile::run(
        "untagged-unions",
        &items(&spec),
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn serialization_is_untagged_and_deserialization_retains_the_raw_value() {
                let text: InputTextContent = serde_json::from_value(serde_json::json!({"text":"hi"})).unwrap();
                let content: InputContent = text.into();
                let json = serde_json::to_value(content).unwrap();
                assert_eq!(json, serde_json::json!({"text":"hi"}));
                let decoded: InputContent = serde_json::from_value(json.clone()).unwrap();
                assert!(matches!(&decoded, InputContent::Unknown(value) if value == &json));
                assert_eq!(serde_json::to_value(decoded).unwrap(), json);
                let position: InputPositionContent = serde_json::from_value(serde_json::json!({"latitude":1.25})).unwrap();
                let content: InputContent = position.into();
                assert_eq!(serde_json::to_value(content).unwrap(), serde_json::json!({"latitude":1.25}));
            }
        }
        "#,
    );
}

#[test]
fn snapshot_contains_all_abstract_unions_and_actual_reactions_round_trip() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let generated = unions(&parsed.spec, &parsed.overrides).unwrap();
    assert_eq!(generated.len(), 29);
    for name in ["ChatShareTheme", "EmojiType", "WidgetQueryType"] {
        assert!(generated.iter().any(|item| item.name == name));
    }
    for definition in &parsed.spec.types {
        if let TypeKind::Union {
            variants,
            native_forms,
            ..
        } = &definition.kind
        {
            let item = generated
                .iter()
                .find(|item| item.name == definition.name)
                .unwrap();
            let syntax: syn::File = syn::parse2(item.body.clone()).unwrap();
            let syn::Item::Enum(data) = &syntax.items[0] else {
                panic!("expected enum")
            };
            assert_eq!(data.variants.len(), variants.len() + native_forms.len() + 1);
            assert!(
                data.attrs
                    .iter()
                    .any(|attr| attr.path().is_ident("non_exhaustive"))
            );
            assert!(
                data.variants
                    .iter()
                    .any(|variant| variant.ident == "Unknown")
            );
            let conversions = variants.len()
                + native_forms.len()
                + usize::from(native_forms.contains(&TypeExpr::String));
            assert_eq!(syntax.items.iter().filter(|item| matches!(item, syn::Item::Impl(data) if data.trait_.as_ref().is_some_and(|data| data.0.segments.last().unwrap().ident == "From"))).count(), conversions);
        }
    }
    let mut selection: Vec<_> = objects(&parsed.spec, &parsed.overrides)
        .unwrap()
        .into_iter()
        .chain(generated)
        .filter(|item| item.name.starts_with("ReactionType"))
        .collect();
    assert_eq!(selection.len(), 4);
    selection.extend(
        xtask::codegen::enums::string_enums(&parsed.spec, &parsed.overrides)
            .unwrap()
            .into_iter()
            .filter(|item| item.name == "ReactionTypeEmojiEmoji"),
    );
    assert_eq!(selection.len(), 5);
    compile::run(
        "actual-reaction-union",
        &selection,
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn all_current_reactions_and_a_future_reaction_round_trip() {
                for json in [
                    serde_json::json!({"type":"emoji","emoji":"👍"}),
                    serde_json::json!({"type":"custom_emoji","custom_emoji_id":"123"}),
                    serde_json::json!({"type":"paid"}),
                    serde_json::json!({"type":"future","new":[1,true]}),
                ] {
                    let reaction: ReactionType = serde_json::from_value(json.clone()).unwrap();
                    assert_eq!(serde_json::to_value(reaction).unwrap(), json);
                }
            }
        }
        "#,
    );
}

#[test]
fn incomplete_discriminators_and_conflicting_variant_names_fail_generation() {
    let mut spec = spec(vec![
        tagged_object("EventText", "text", vec![]),
        tagged_object("EventUnknown", "unknown", vec![]),
        union(
            "Event",
            &["EventText", "EventUnknown"],
            Discriminator::Untagged,
        ),
    ]);
    let overrides = ResolvedOverrides::default();
    assert!(
        unions(&spec, &overrides)
            .unwrap_err()
            .to_string()
            .contains("Unknown")
    );
    if let TypeKind::Union {
        variants,
        discriminator,
        ..
    } = &mut spec.types[2].kind
    {
        *variants = vec!["EventText".into()];
        *discriminator = None;
    }
    assert!(
        unions(&spec, &overrides)
            .unwrap_err()
            .to_string()
            .contains("discriminator")
    );
    if let TypeKind::Union { discriminator, .. } = &mut spec.types[2].kind {
        *discriminator = Some(Discriminator::Tagged {
            field: "type".into(),
            mapping: BTreeMap::new(),
        });
    }
    assert!(
        unions(&spec, &overrides)
            .unwrap_err()
            .to_string()
            .contains("EventText")
    );
}

#[test]
fn field_unions_infer_tags_and_compile_with_the_owning_object() {
    let spec = spec(vec![
        tagged_object("Photo", "photo", vec![field("file_id", TypeExpr::String)]),
        tagged_object("Video", "video", vec![field("file_id", TypeExpr::String)]),
        object(
            "Album",
            vec![field(
                "media",
                TypeExpr::Array(Box::new(TypeExpr::OneOf(vec![
                    TypeExpr::Named("Photo".into()),
                    TypeExpr::Named("Video".into()),
                ]))),
            )],
        ),
    ]);
    let overrides = ResolvedOverrides::default();
    let mut items = objects(&spec, &overrides).unwrap();
    let generated = field_unions(&spec, &overrides).unwrap();
    assert_eq!(generated.len(), 1);
    assert_eq!(generated[0].name, "AlbumMedia");
    let rendered = xtask::codegen::render::render(&generated).unwrap();
    let source = &rendered[std::path::Path::new("available_types.rs")];
    assert!(source.contains("https://core.telegram.org/bots/api#album"));
    assert!(!source.contains("https://core.telegram.org/bots/api#albummedia"));
    items.extend(generated);
    compile::run(
        "field-unions",
        &items,
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn field_alternatives_round_trip_and_convert_from_dtos() {
                let json = serde_json::json!({"media":[
                    {"type":"photo","file_id":"p"},
                    {"type":"video","file_id":"v"},
                    {"type":"future","new":true}
                ]});
                let album: Album = serde_json::from_value(json.clone()).unwrap();
                assert!(matches!(album.media[0], AlbumMedia::Photo(_)));
                assert!(matches!(album.media[1], AlbumMedia::Video(_)));
                assert!(matches!(album.media[2], AlbumMedia::Unknown(_)));
                assert_eq!(serde_json::to_value(album).unwrap(), json);
                let photo: Photo = serde_json::from_value(serde_json::json!({"type":"photo","file_id":"p"})).unwrap();
                let media: AlbumMedia = photo.into();
                assert!(matches!(media, AlbumMedia::Photo(_)));
            }
        }
        "#,
    );
}

#[test]
fn existing_unions_and_core_primitive_alternatives_are_reused_without_extra_definitions() {
    let mut spec = spec(vec![
        tagged_object("Photo", "photo", vec![]),
        tagged_object("Video", "video", vec![]),
        union(
            "Media",
            &["Photo", "Video"],
            Discriminator::Tagged {
                field: "type".into(),
                mapping: BTreeMap::from([
                    ("photo".into(), "Photo".into()),
                    ("video".into(), "Video".into()),
                ]),
            },
        ),
        object(
            "Album",
            vec![
                field(
                    "media",
                    TypeExpr::OneOf(vec![
                        TypeExpr::Named("Video".into()),
                        TypeExpr::Named("Photo".into()),
                    ]),
                ),
                field(
                    "chat_id",
                    TypeExpr::OneOf(vec![TypeExpr::Integer, TypeExpr::String]),
                ),
                field(
                    "file",
                    TypeExpr::OneOf(vec![TypeExpr::InputFile, TypeExpr::String]),
                ),
            ],
        ),
    ]);
    let overrides = ResolvedOverrides::default();
    assert!(field_unions(&spec, &overrides).unwrap().is_empty());
    if let TypeKind::Object { fields } = &mut spec.types[3].kind {
        fields[0].ty = TypeExpr::OneOf(vec![TypeExpr::Named("Photo".into()), TypeExpr::True]);
    }
    assert!(
        field_unions(&spec, &overrides)
            .unwrap_err()
            .to_string()
            .contains("Album.media")
    );
}

#[test]
fn actual_snapshot_emits_the_rich_message_media_field_union_without_mutating_ir() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let before = parsed.spec.clone();
    let items = field_unions(&parsed.spec, &parsed.overrides).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].name, "InputRichMessageMediaMedia");
    let syntax: syn::File = syn::parse2(items[0].body.clone()).unwrap();
    let syn::Item::Enum(data) = &syntax.items[0] else {
        panic!("expected enum")
    };
    assert_eq!(data.variants.len(), 7);
    assert_eq!(parsed.spec, before);
}
