#[path = "support/compile.rs"]
mod compile;

use xtask::codegen::types::objects;
use xtask::overrides::ResolvedOverrides;
use xtask::spec::ir::{Constraint, Field, MethodDef, Spec, TypeDef, TypeExpr, TypeKind};

fn field(name: &str, ty: TypeExpr, required: bool) -> Field {
    Field {
        name: name.into(),
        ty,
        required,
        description: "A field.".into(),
        constraints: vec![],
    }
}

fn object(name: &str, fields: Vec<Field>) -> TypeDef {
    TypeDef {
        name: name.into(),
        section: "Available types".into(),
        description: "An object.".into(),
        kind: TypeKind::Object { fields },
    }
}

fn spec(types: Vec<TypeDef>, outgoing: Option<&str>) -> Spec {
    let methods = outgoing
        .into_iter()
        .map(|name| MethodDef {
            name: "send".into(),
            section: "methods".into(),
            description: String::new(),
            params: vec![field("value", TypeExpr::Named(name.into()), true)],
            returns: None,
        })
        .collect();
    Spec {
        version: "10.3".into(),
        release_date: "2026-08-24".into(),
        sections: vec![],
        types,
        methods,
    }
}

#[test]
fn incoming_objects_compile_round_trip_unknown_fields_and_presence_defaults() {
    let spec = spec(
        vec![object(
            "Node",
            vec![
                field("id", TypeExpr::Integer, true),
                field("type", TypeExpr::String, true),
                field("match", TypeExpr::Integer, false),
                field("values", TypeExpr::Array(Box::new(TypeExpr::String)), false),
                field("flag", TypeExpr::True, false),
                field("child", TypeExpr::Named("Node".into()), false),
            ],
        )],
        None,
    );
    let mut overrides = ResolvedOverrides::default();
    overrides.fields.insert("Node.id".into(), "UserId".into());
    let items = objects(&spec, &overrides).unwrap();
    assert!(!items[0].body.to_string().contains("fn new"));
    compile::run(
        "incoming-objects",
        &items,
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn incoming_defaults_and_round_trip() {
                let node: Node = serde_json::from_value(serde_json::json!({"id":7,"type":"future","unknown":true})).unwrap();
                assert_eq!(node.id, UserId(7));
                assert_eq!(node.kind, "future");
                assert_eq!(node.values, Vec::<String>::new());
                assert!(!node.flag);
                assert!(node.r#match.is_none());
                let value = serde_json::to_value(&node).unwrap();
                assert_eq!(value, serde_json::json!({"id":7,"type":"future"}));
                assert_eq!(serde_json::from_value::<Node>(value).unwrap(), node);
                let recursive: Node = serde_json::from_value(serde_json::json!({"id":1,"type":"parent","child":{"id":2,"type":"child"}})).unwrap();
                assert_eq!(recursive.child.unwrap().id, UserId(2));
            }
            #[test]
            fn equatable_objects_can_be_hashed() {
                let node: Node = serde_json::from_value(serde_json::json!({"id":1,"type":"item"})).unwrap();
                let set = std::collections::HashSet::from([node.clone()]);
                assert!(set.contains(&node));
            }
        }
    "#,
    );
}

#[test]
fn recursive_objects_copy_scalars_and_clone_owned_fields() {
    let mut fields = vec![
        field("id", TypeExpr::Integer, true),
        field("score", TypeExpr::Float, false),
        field("active", TypeExpr::Boolean, false),
        field("label", TypeExpr::String, true),
        field("child", TypeExpr::Named("Node".into()), false),
        field("link", TypeExpr::Named("Link".into()), false),
    ];
    fields.extend((0..100).map(|i| field(&format!("value_{i}"), TypeExpr::Integer, false)));
    let link = object(
        "Link",
        vec![
            field("flag", TypeExpr::True, false),
            field(
                "values",
                TypeExpr::Array(Box::new(TypeExpr::Integer)),
                false,
            ),
            field("target", TypeExpr::Named("Node".into()), false),
        ],
    );
    let spec = spec(vec![object("Node", fields), link], None);
    let mut overrides = ResolvedOverrides::default();
    overrides.fields.insert("Node.id".into(), "UserId".into());
    let items = objects(&spec, &overrides).unwrap();
    compile::run(
        "recursive-clone",
        &items,
        r#"
        #[test]
        fn cloning_preserves_nested_values() {
            let node: Node = serde_json::from_value(serde_json::json!({
                "id": 7, "label": "root", "score": 1.5, "active": false, "value_99": 42,
                "link": {"flag": true, "values": [1, 2], "target": {"id": 8, "label": "leaf"}}
            })).unwrap();
            let mut copy = node.clone();
            assert_eq!(copy, node);
            copy.link.as_mut().unwrap().values.clear();
            assert_eq!(node.link.unwrap().values, [1, 2]);
        }
    "#,
    );
}

#[test]
fn outgoing_constructors_and_setters_support_nested_iterators_and_explicit_empty_arrays() {
    let spec = spec(
        vec![
            object(
                "Button",
                vec![
                    field("text", TypeExpr::String, true),
                    field("callback_data", TypeExpr::String, false),
                ],
            ),
            object(
                "Keyboard",
                vec![
                    field(
                        "rows",
                        TypeExpr::Array(Box::new(TypeExpr::Array(Box::new(TypeExpr::Named(
                            "Button".into(),
                        ))))),
                        true,
                    ),
                    field("flags", TypeExpr::Array(Box::new(TypeExpr::Integer)), false),
                ],
            ),
        ],
        Some("Keyboard"),
    );
    let items = objects(&spec, &ResolvedOverrides::default()).unwrap();
    compile::run(
        "outgoing-objects",
        &items,
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn constructors_preserve_absence_and_explicit_empty_arrays() {
                let keyboard = Keyboard::new([[Button::new("press")]]);
                assert!(keyboard.flags.is_none());
                let keyboard = keyboard.flags(Vec::<i64>::new());
                assert_eq!(keyboard.flags, Some(vec![]));
                let value = serde_json::to_value(keyboard).unwrap();
                assert_eq!(value["flags"], serde_json::json!([]));
                let button = Button::new("press").callback_data("data").text(String::from("other"));
                assert_eq!(button.text, "other");
            }
        }
    "#,
    );
}

#[test]
fn constants_true_fields_and_empty_markers_have_valid_defaults() {
    let mut kind = field("type", TypeExpr::String, true);
    kind.constraints.push(Constraint::Constant("photo".into()));
    let spec = spec(
        vec![
            object(
                "Options",
                vec![
                    kind,
                    field("enabled", TypeExpr::True, true),
                    field("title", TypeExpr::String, false),
                    field("marker", TypeExpr::Named("Marker".into()), false),
                ],
            ),
            TypeDef {
                name: "Marker".into(),
                section: "Available types".into(),
                description: "An empty object.".into(),
                kind: TypeKind::Marker,
            },
        ],
        Some("Options"),
    );
    let items = objects(&spec, &ResolvedOverrides::default()).unwrap();
    compile::run(
        "object-defaults",
        &items,
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn defaults_set_constant_and_true_fields() {
                let options = Options::default().title("title").marker(Marker::new());
                assert_eq!(options.kind, "photo");
                assert!(options.enabled);
                let value = serde_json::to_value(options).unwrap();
                assert_eq!(value["type"], "photo");
                assert_eq!(value["marker"], serde_json::json!({}));
                assert_eq!(serde_json::to_value(Marker::default()).unwrap(), serde_json::json!({}));
            }
        }
    "#,
    );
}

#[test]
fn floating_point_objects_and_their_parents_do_not_derive_eq_or_hash() {
    let spec = spec(
        vec![
            object("Position", vec![field("latitude", TypeExpr::Float, true)]),
            object(
                "Envelope",
                vec![field("position", TypeExpr::Named("Position".into()), true)],
            ),
        ],
        None,
    );
    let items = objects(&spec, &ResolvedOverrides::default()).unwrap();
    for item in &items {
        let parsed: syn::File = syn::parse2(item.body.clone()).unwrap();
        let syn::Item::Struct(data) = &parsed.items[0] else {
            panic!("expected struct")
        };
        let derive = data
            .attrs
            .iter()
            .find(|attribute| attribute.path().is_ident("derive"))
            .unwrap();
        let syn::Meta::List(list) = &derive.meta else {
            panic!("expected derive")
        };
        assert!(
            !list
                .tokens
                .to_string()
                .split(',')
                .map(str::trim)
                .any(|name| name == "Eq" || name == "Hash")
        );
    }
    compile::run(
        "float-objects",
        &items,
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn floats_round_trip() {
                let data: Envelope = serde_json::from_value(serde_json::json!({"position":{"latitude":1.25}})).unwrap();
                assert_eq!(data.position.latitude.to_bits(), 1.25_f64.to_bits());
                assert_eq!(serde_json::to_value(data).unwrap(), serde_json::json!({"position":{"latitude":1.25}}));
            }
        }
    "#,
    );
}

#[test]
fn snapshot_objects_are_complete_and_actual_user_and_rights_compile() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let items = objects(&parsed.spec, &parsed.overrides).unwrap();
    let expected: Vec<_> = parsed
        .spec
        .types
        .iter()
        .filter(|definition| {
            !matches!(definition.kind, TypeKind::Union { .. })
                && definition.name != "Update"
                && !parsed.overrides.manual_types.contains(&definition.name)
        })
        .collect();
    assert_eq!(items.len(), expected.len());
    for definition in expected {
        let item = items
            .iter()
            .find(|item| item.name == definition.name)
            .unwrap();
        let parsed: syn::File = syn::parse2(item.body.clone()).unwrap();
        let syn::Item::Struct(data) = &parsed.items[0] else {
            panic!("expected struct")
        };
        let fields = if let TypeKind::Object { fields } = &definition.kind {
            fields.as_slice()
        } else {
            &[]
        };
        let names: std::collections::BTreeSet<_> = fields
            .iter()
            .map(|field| {
                if field.name == "type" {
                    "kind"
                } else {
                    field.name.as_str()
                }
            })
            .collect();
        let actual: std::collections::BTreeSet<_> = data
            .fields
            .iter()
            .map(|field| {
                field
                    .ident
                    .as_ref()
                    .unwrap()
                    .to_string()
                    .trim_start_matches("r#")
                    .to_owned()
            })
            .collect();
        assert_eq!(
            actual
                .iter()
                .map(String::as_str)
                .collect::<std::collections::BTreeSet<_>>(),
            names,
            "{}",
            definition.name
        );
        assert!(
            data.attrs
                .iter()
                .any(|attribute| attribute.path().is_ident("non_exhaustive"))
        );
    }
    let selection: Vec<_> = items
        .into_iter()
        .filter(|item| ["User", "ChatAdministratorRights"].contains(&item.name.as_str()))
        .collect();
    assert_eq!(selection.len(), 2);
    compile::run(
        "snapshot-objects",
        &selection,
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn user_presence_flags_remain_boolean_in_both_directions() {
                let user = User::new(UserId(7), false, "name").is_premium(true);
                assert!(user.is_premium);
                let user: User = serde_json::from_value(serde_json::json!({"id":7,"is_bot":false,"first_name":"name"})).unwrap();
                assert!(!user.is_premium);
            }
        }
    "#,
    );
}

#[test]
fn optional_constants_remain_unset_until_the_setter_is_called() {
    let mut flag = field("flag", TypeExpr::Boolean, false);
    flag.constraints.push(Constraint::Constant("False".into()));
    let spec = spec(vec![object("Options", vec![flag])], Some("Options"));
    let items = objects(&spec, &ResolvedOverrides::default()).unwrap();
    compile::run(
        "optional-constants",
        &items,
        r#"
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn absence_and_explicit_false_are_distinct() {
                let options = Options::new();
                assert_eq!(serde_json::to_value(options).unwrap(), serde_json::json!({}));
                let options = Options::new().flag(false);
                assert_eq!(serde_json::to_value(options).unwrap(), serde_json::json!({"flag":false}));
            }
        }
    "#,
    );
}

#[test]
fn rejects_rust_field_collisions_and_invalid_required_constants() {
    let collision = spec(
        vec![object(
            "Collision",
            vec![
                field("type", TypeExpr::String, true),
                field("kind", TypeExpr::String, true),
            ],
        )],
        None,
    );
    assert!(
        objects(&collision, &ResolvedOverrides::default())
            .unwrap_err()
            .to_string()
            .contains("kind")
    );
    let mut invalid = field("value", TypeExpr::Integer, true);
    invalid
        .constraints
        .push(Constraint::Constant("not-an-integer".into()));
    let invalid = spec(vec![object("Invalid", vec![invalid])], Some("Invalid"));
    assert!(
        objects(&invalid, &ResolvedOverrides::default())
            .unwrap_err()
            .to_string()
            .contains("Invalid.value")
    );
}
