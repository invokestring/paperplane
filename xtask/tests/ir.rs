use std::collections::BTreeMap;

use xtask::spec::ir::{
    Constraint, Discriminator, Field, LengthUnit, MethodDef, Spec, TypeDef, TypeExpr, TypeKind,
};

#[test]
fn native_union_forms_extend_ir_without_changing_legacy_union_json() {
    let old = r#"{"kind":"union","variants":["Wrapped"],"discriminator":{"kind":"untagged"}}"#;
    let mut kind: TypeKind = serde_json::from_str(old).unwrap();
    assert_eq!(serde_json::to_string(&kind).unwrap(), old);
    let TypeKind::Union { native_forms, .. } = &mut kind else {
        panic!("expected union")
    };
    assert_eq!(native_forms.as_slice(), []);
    *native_forms = vec![
        TypeExpr::String,
        TypeExpr::Array(Box::new(TypeExpr::Named("Union".into()))),
    ];
    let json = serde_json::to_string(&kind).unwrap();
    assert!(json.contains("native_forms"));
    assert_eq!(serde_json::from_str::<TypeKind>(&json).unwrap(), kind);
}

#[test]
fn spec_round_trip_preserves_order_descriptions_and_all_definition_kinds() {
    let field = Field {
        name: "text".into(),
        ty: TypeExpr::String,
        required: false,
        description:
            "_Optional_. **Text**, see [Message](https://core.telegram.org/bots/api#message)."
                .into(),
        constraints: vec![Constraint::Length {
            min: 1,
            max: 4096,
            unit: LengthUnit::Characters,
        }],
    };
    let spec = Spec {
        version: "10.3".into(),
        release_date: "2026-08-24".into(),
        sections: vec!["Available types".into(), "Available methods".into()],
        types: vec![
            TypeDef {
                name: "Message".into(),
                section: "Available types".into(),
                description: "A message.".into(),
                kind: TypeKind::Object {
                    fields: vec![field.clone()],
                },
            },
            TypeDef {
                name: "Content".into(),
                section: "Available types".into(),
                description: "One of the following.".into(),
                kind: TypeKind::Union {
                    native_forms: vec![],
                    variants: vec!["Message".into(), "CallbackGame".into()],
                    discriminator: Some(Discriminator::Untagged),
                },
            },
            TypeDef {
                name: "CallbackGame".into(),
                section: "Available types".into(),
                description: "A placeholder.".into(),
                kind: TypeKind::Marker,
            },
        ],
        methods: vec![MethodDef {
            name: "sendMessage".into(),
            section: "Available methods".into(),
            description: "Returns the sent Message.".into(),
            params: vec![field],
            returns: Some(TypeExpr::Named("Message".into())),
        }],
    };
    let json = serde_json::to_string_pretty(&spec).unwrap();
    let restored: Spec = serde_json::from_str(&json).unwrap();
    assert_eq!(restored, spec);
    assert_eq!(serde_json::to_string_pretty(&restored).unwrap(), json);
    assert_eq!(restored.types[0].name, "Message");
    assert_eq!(restored.types[1].name, "Content");
}

#[test]
fn spec_has_a_stable_json_key_order() {
    let spec = Spec {
        version: "10.3".into(),
        release_date: "2026-08-24".into(),
        sections: vec![],
        types: vec![],
        methods: vec![],
    };
    assert_eq!(
        serde_json::to_string(&spec).unwrap(),
        r#"{"version":"10.3","release_date":"2026-08-24","sections":[],"types":[],"methods":[]}"#
    );
    let field = Field {
        name: "id".into(),
        ty: TypeExpr::Integer,
        required: true,
        description: "Identifier".into(),
        constraints: vec![],
    };
    assert_eq!(
        serde_json::to_string(&field).unwrap(),
        r#"{"name":"id","ty":{"kind":"integer"},"required":true,"description":"Identifier","constraints":[]}"#
    );
}

#[test]
fn every_type_expression_round_trips_including_nested_arrays_and_unions() {
    let expressions = [
        TypeExpr::Integer,
        TypeExpr::Float,
        TypeExpr::Boolean,
        TypeExpr::True,
        TypeExpr::String,
        TypeExpr::InputFile,
        TypeExpr::Named("Message".into()),
        TypeExpr::Array(Box::new(TypeExpr::Array(Box::new(TypeExpr::Named(
            "PhotoSize".into(),
        ))))),
        TypeExpr::OneOf(vec![TypeExpr::Integer, TypeExpr::String]),
    ];
    for expression in expressions {
        let json = serde_json::to_string(&expression).unwrap();
        assert_eq!(serde_json::from_str::<TypeExpr>(&json).unwrap(), expression);
    }
}

#[test]
fn discriminator_values_are_sorted_and_untagged_is_explicit() {
    let discriminator = Discriminator::Tagged {
        field: "type".into(),
        mapping: BTreeMap::from([
            ("video".into(), "InputMediaVideo".into()),
            ("photo".into(), "InputMediaPhoto".into()),
        ]),
    };
    let json = serde_json::to_string(&discriminator).unwrap();
    assert_eq!(
        json,
        r#"{"kind":"tagged","field":"type","mapping":{"photo":"InputMediaPhoto","video":"InputMediaVideo"}}"#
    );
    assert_eq!(
        serde_json::from_str::<Discriminator>(&json).unwrap(),
        discriminator
    );
    assert_ne!(
        serde_json::to_value(Discriminator::Untagged).unwrap(),
        serde_json::Value::Null
    );
}

#[test]
fn constraints_round_trip_without_discarding_units_defaults_or_constants() {
    let constraints = vec![
        Constraint::Length {
            min: 1,
            max: 64,
            unit: LengthUnit::Bytes,
        },
        Constraint::Length {
            min: 1,
            max: 10,
            unit: LengthUnit::Items,
        },
        Constraint::Range {
            min: -100,
            max: 100,
        },
        Constraint::Default("100".into()),
        Constraint::Values(vec!["private".into(), "group".into()]),
        Constraint::Constant("creator".into()),
    ];
    let json = serde_json::to_string(&constraints).unwrap();
    assert_eq!(
        serde_json::from_str::<Vec<Constraint>>(&json).unwrap(),
        constraints
    );
}

#[test]
fn unknown_ir_expression_is_rejected_instead_of_becoming_a_different_type() {
    assert!(serde_json::from_str::<TypeExpr>(r#"{"kind":"future"}"#).is_err());
}
