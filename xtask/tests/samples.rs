use xtask::fixtures::samples::Samples;
use xtask::spec::ir::{
    Constraint, Discriminator, Field, LengthUnit, MethodDef, Spec, TypeDef, TypeExpr, TypeKind,
};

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
fn samples_honor_constants_enumerations_and_primitive_bounds() {
    let mut tag = field("type", TypeExpr::String, true);
    tag.constraints.push(Constraint::Constant("photo".into()));
    let mut mode = field("mode", TypeExpr::String, true);
    mode.constraints
        .push(Constraint::Values(vec!["HTML".into(), "MarkdownV2".into()]));
    let mut count = field("count", TypeExpr::Integer, true);
    count.constraints.push(Constraint::Range { min: 3, max: 7 });
    let mut text = field("text", TypeExpr::String, true);
    text.constraints.push(Constraint::Length {
        min: 1,
        max: 4,
        unit: LengthUnit::Characters,
    });
    let spec = spec(vec![object(
        "Options",
        vec![tag, mode, count, text, field("flag", TypeExpr::True, true)],
    )]);
    let samples = Samples::new(&spec).unwrap();
    assert_eq!(
        samples.for_type("Options").unwrap(),
        serde_json::json!({
            "type":"photo","mode":"HTML","count":3,"text":"ssss","flag":true
        })
    );
}

#[test]
fn maximum_method_samples_fill_optional_arrays_and_nested_objects() {
    let spec = spec(vec![object(
        "Item",
        vec![field("name", TypeExpr::String, false)],
    )]);
    let method = MethodDef {
        name: "send".into(),
        section: "Available methods".into(),
        description: String::new(),
        params: vec![
            field("id", TypeExpr::Integer, true),
            field(
                "items",
                TypeExpr::Array(Box::new(TypeExpr::Named("Item".into()))),
                false,
            ),
        ],
        returns: Some(TypeExpr::True),
    };
    let samples = Samples::new(&spec).unwrap();
    assert_eq!(
        samples.maximal_method(&method).unwrap(),
        serde_json::json!({"id":1,"items":[{"name":"sample"}]})
    );
}

#[test]
fn maximal_samples_include_optional_fields_and_terminate_recursive_children() {
    let spec = spec(vec![
        object(
            "User",
            vec![
                field("id", TypeExpr::Integer, true),
                field("name", TypeExpr::String, false),
            ],
        ),
        object(
            "Message",
            vec![
                field("id", TypeExpr::Integer, true),
                field("user", TypeExpr::Named("User".into()), false),
                field("next", TypeExpr::Named("Message".into()), false),
                field(
                    "items",
                    TypeExpr::Array(Box::new(TypeExpr::Named("Message".into()))),
                    true,
                ),
            ],
        ),
    ]);
    let samples = Samples::new(&spec).unwrap();
    let value = samples.maximal_type("Message").unwrap();
    assert_eq!(
        value,
        serde_json::json!({
            "id":1, "user":{"id":1,"name":"sample"},
            "next":{"id":1,"items":[]}, "items":[{"id":1,"items":[]}]
        })
    );
    assert_eq!(
        samples.for_type("Message").unwrap(),
        serde_json::json!({"id":1,"items":[]})
    );
}

#[test]
fn every_maximal_snapshot_object_contains_all_its_declared_fields() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let samples = Samples::new(&parsed.spec).unwrap();
    for definition in &parsed.spec.types {
        let value = samples.maximal_type(&definition.name).unwrap();
        if let TypeKind::Object { fields } = &definition.kind {
            let expected: std::collections::BTreeSet<_> =
                fields.iter().map(|field| field.name.as_str()).collect();
            let actual = value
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
fn cyclic_unions_choose_a_finite_variant_and_recursive_arrays_terminate() {
    let spec = spec(vec![
        object(
            "Branch",
            vec![field("next", TypeExpr::Named("Tree".into()), true)],
        ),
        object("Leaf", vec![field("text", TypeExpr::String, true)]),
        TypeDef {
            name: "Tree".into(),
            section: "Available types".into(),
            description: String::new(),
            kind: TypeKind::Union {
                native_forms: vec![],
                variants: vec!["Branch".into(), "Leaf".into()],
                discriminator: Some(Discriminator::Untagged),
            },
        },
        object(
            "Node",
            vec![field(
                "children",
                TypeExpr::Array(Box::new(TypeExpr::Named("Node".into()))),
                true,
            )],
        ),
    ]);
    let samples = Samples::new(&spec).unwrap();
    assert_eq!(
        samples.for_type("Tree").unwrap(),
        serde_json::json!({"text":"sample"})
    );
    assert_eq!(
        samples.for_type("Node").unwrap(),
        serde_json::json!({"children":[]})
    );
    assert_eq!(
        samples.for_type("Branch").unwrap(),
        serde_json::json!({"next":{"text":"sample"}})
    );
}

#[test]
fn selecting_an_optional_field_does_not_force_it_in_recursive_children() {
    let spec = spec(vec![object(
        "Message",
        vec![
            field("message_id", TypeExpr::Integer, true),
            field("text", TypeExpr::String, false),
            field("pinned_message", TypeExpr::Named("Message".into()), false),
        ],
    )]);
    let samples = Samples::new(&spec).unwrap();
    assert_eq!(
        samples.for_type("Message").unwrap(),
        serde_json::json!({"message_id":1})
    );
    assert_eq!(
        samples.with_field("Message", "text").unwrap(),
        serde_json::json!({"message_id":1,"text":"sample"})
    );
    assert_eq!(
        samples.with_field("Message", "pinned_message").unwrap(),
        serde_json::json!({"message_id":1,"pinned_message":{"message_id":1}})
    );
    assert!(
        samples
            .with_field("Message", "missing")
            .unwrap_err()
            .to_string()
            .contains("Message.missing")
    );
}

#[test]
fn every_snapshot_type_has_a_finite_sample_and_representative_public_dtos_parse_it() {
    fn round_trip<T>(value: serde_json::Value)
    where
        T: serde::de::DeserializeOwned + serde::Serialize + PartialEq + std::fmt::Debug,
    {
        let typed: T = serde_json::from_value(value).unwrap();
        let reparsed: T = serde_json::from_value(serde_json::to_value(&typed).unwrap()).unwrap();
        assert_eq!(typed, reparsed);
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let samples = Samples::new(&parsed.spec).unwrap();
    for definition in &parsed.spec.types {
        samples
            .for_type(&definition.name)
            .unwrap_or_else(|error| panic!("{}: {error}", definition.name));
    }
    round_trip::<paperplane_types::User>(samples.for_type("User").unwrap());
    round_trip::<paperplane_types::Message>(samples.with_field("Message", "text").unwrap());
    round_trip::<paperplane_types::Update>(samples.with_field("Update", "message").unwrap());
    round_trip::<paperplane_types::RichText>(samples.for_type("RichText").unwrap());
    round_trip::<paperplane_types::InputMedia>(samples.for_type("InputMedia").unwrap());
    round_trip::<paperplane_types::InputFile>(samples.for_type("InputFile").unwrap());
    round_trip::<paperplane_types::MaybeInaccessibleMessage>(
        samples.for_type("MaybeInaccessibleMessage").unwrap(),
    );
}

#[test]
fn nonterminating_required_cycles_and_invalid_values_report_their_location() {
    let loop_spec = spec(vec![object(
        "Loop",
        vec![field("next", TypeExpr::Named("Loop".into()), true)],
    )]);
    let samples = Samples::new(&loop_spec).unwrap();
    assert!(
        samples
            .for_type("Loop")
            .unwrap_err()
            .to_string()
            .contains("Loop")
    );
    assert!(
        samples
            .for_type("Absent")
            .unwrap_err()
            .to_string()
            .contains("Absent")
    );
    let mut bad = field("count", TypeExpr::Integer, true);
    bad.constraints.push(Constraint::Constant("wrong".into()));
    let spec = spec(vec![object("Bad", vec![bad])]);
    assert!(
        Samples::new(&spec)
            .unwrap()
            .for_type("Bad")
            .unwrap_err()
            .to_string()
            .contains("Bad.count")
    );
}
