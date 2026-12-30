use proc_macro2::TokenStream;
use quote::ToTokens;
use xtask::codegen::mapping::{FieldLocation, FieldShape, TypeMapping, field_ident};
use xtask::overrides::ResolvedOverrides;
use xtask::spec::ir::{Field, MethodDef, Spec, TypeDef, TypeExpr, TypeKind};

fn field(name: &str, ty: TypeExpr, required: bool) -> Field {
    Field {
        name: name.into(),
        ty,
        required,
        description: String::new(),
        constraints: vec![],
    }
}

fn spec(outgoing: bool) -> Spec {
    let node = TypeDef {
        name: "Node".into(),
        section: "types".into(),
        description: String::new(),
        kind: TypeKind::Object {
            fields: vec![field("child", TypeExpr::Named("Node".into()), false)],
        },
    };
    let methods = if outgoing {
        vec![MethodDef {
            name: "send".into(),
            section: "methods".into(),
            description: String::new(),
            params: vec![field("node", TypeExpr::Named("Node".into()), true)],
            returns: None,
        }]
    } else {
        vec![]
    };
    Spec {
        version: "10.3".into(),
        release_date: "2026-08-24".into(),
        sections: vec![],
        types: vec![node],
        methods,
    }
}

fn compact(tokens: TokenStream) -> String {
    syn::parse2::<syn::Type>(tokens)
        .unwrap()
        .into_token_stream()
        .to_string()
        .replace(' ', "")
}

#[test]
fn maps_all_scalar_types_and_optional_fields() {
    let spec = spec(false);
    let overrides = ResolvedOverrides::default();
    let mapping = TypeMapping::new(&spec, &overrides).unwrap();
    for (ty, expected) in [
        (TypeExpr::Integer, "i64"),
        (TypeExpr::Float, "f64"),
        (TypeExpr::Boolean, "bool"),
        (TypeExpr::String, "String"),
        (TypeExpr::InputFile, "crate::InputFile"),
    ] {
        let mapped = mapping
            .field(
                "Node",
                &field("value", ty.clone(), true),
                FieldLocation::Object,
            )
            .unwrap();
        assert_eq!(compact(mapped.ty), expected);
        let mapped = mapping
            .field("Node", &field("value", ty, false), FieldLocation::Object)
            .unwrap();
        assert_eq!(compact(mapped.ty), format!("Option<{expected}>"));
    }
}

#[test]
fn incoming_arrays_and_true_flags_have_presence_defaults() {
    let spec = spec(false);
    let overrides = ResolvedOverrides::default();
    let mapping = TypeMapping::new(&spec, &overrides).unwrap();
    let array = field(
        "values",
        TypeExpr::Array(Box::new(TypeExpr::Array(Box::new(TypeExpr::Integer)))),
        false,
    );
    let mapped = mapping
        .field("Node", &array, FieldLocation::Object)
        .unwrap();
    assert_eq!(compact(mapped.ty.clone()), "Vec<Vec<i64>>");
    assert_eq!(mapped.shape, FieldShape::Sequence);
    assert!(
        mapped
            .serde_attributes("values")
            .to_string()
            .contains("Vec::is_empty")
    );
    let mapped = mapping
        .field(
            "Node",
            &field("flag", TypeExpr::True, false),
            FieldLocation::Object,
        )
        .unwrap();
    assert_eq!(compact(mapped.ty.clone()), "bool");
    assert_eq!(mapped.shape, FieldShape::Flag);
    assert!(
        mapped
            .serde_attributes("flag")
            .to_string()
            .contains("std::ops::Not::not")
    );
}

#[test]
fn outgoing_arrays_and_parameters_preserve_absent_versus_empty() {
    let spec = spec(true);
    let overrides = ResolvedOverrides::default();
    let mapping = TypeMapping::new(&spec, &overrides).unwrap();
    for location in [FieldLocation::Object, FieldLocation::MethodParameter] {
        let mapped = mapping
            .field(
                "Node",
                &field("values", TypeExpr::Array(Box::new(TypeExpr::String)), false),
                location,
            )
            .unwrap();
        assert_eq!(compact(mapped.ty), "Option<Vec<String>>");
        assert_eq!(mapped.shape, FieldShape::Optional);
        let mapped = mapping
            .field(
                "Node",
                &field("values", TypeExpr::Array(Box::new(TypeExpr::String)), true),
                location,
            )
            .unwrap();
        assert_eq!(compact(mapped.ty), "Vec<String>");
    }
}

#[test]
fn required_incoming_arrays_preserve_their_key_when_empty() {
    let spec = spec(false);
    let overrides = ResolvedOverrides::default();
    let mapping = TypeMapping::new(&spec, &overrides).unwrap();
    let mapped = mapping
        .field(
            "Node",
            &field(
                "children",
                TypeExpr::Array(Box::new(TypeExpr::Named("Node".into()))),
                true,
            ),
            FieldLocation::Object,
        )
        .unwrap();
    let attributes = mapped.serde_attributes("children").to_string();
    assert!(attributes.contains("default"));
    assert!(!attributes.contains("skip_serializing_if"));
}

#[test]
fn boxes_recursive_values_without_boxing_values_inside_vectors() {
    let spec = spec(false);
    let overrides = ResolvedOverrides::default();
    let mapping = TypeMapping::new(&spec, &overrides).unwrap();
    let mapped = mapping
        .field(
            "Node",
            &field("child", TypeExpr::Named("Node".into()), false),
            FieldLocation::Object,
        )
        .unwrap();
    assert_eq!(compact(mapped.ty), "Option<Box<crate::Node>>");
    let mapped = mapping
        .field(
            "Node",
            &field(
                "children",
                TypeExpr::Array(Box::new(TypeExpr::Named("Node".into()))),
                false,
            ),
            FieldLocation::Object,
        )
        .unwrap();
    assert_eq!(compact(mapped.ty), "Vec<crate::Node>");
}

#[test]
fn applies_newtype_and_enum_names_and_normalizes_primitive_unions() {
    let spec = spec(false);
    let mut overrides = ResolvedOverrides::default();
    overrides.fields.insert("Node.id".into(), "UserId".into());
    overrides
        .fields
        .insert("Node.date".into(), "UnixTime".into());
    overrides
        .enums
        .insert("Node.mode".into(), "ParseMode".into());
    let mapping = TypeMapping::new(&spec, &overrides).unwrap();
    for (name, ty, expected) in [
        ("id", TypeExpr::Integer, "crate::UserId"),
        ("date", TypeExpr::Integer, "crate::UnixTime"),
        ("mode", TypeExpr::String, "crate::ParseMode"),
        (
            "chat_id",
            TypeExpr::OneOf(vec![TypeExpr::Integer, TypeExpr::String]),
            "crate::Recipient",
        ),
        (
            "file",
            TypeExpr::OneOf(vec![TypeExpr::String, TypeExpr::InputFile]),
            "crate::InputFile",
        ),
    ] {
        assert_eq!(
            compact(
                mapping
                    .field("Node", &field(name, ty, true), FieldLocation::Object)
                    .unwrap()
                    .ty
            ),
            expected
        );
    }
}

#[test]
fn keywords_use_kind_for_type_and_raw_identifiers_for_other_keywords() {
    assert_eq!(field_ident("type").unwrap().to_string(), "kind");
    assert_eq!(field_ident("match").unwrap().to_string(), "r#match");
    assert_eq!(field_ident("async").unwrap().to_string(), "r#async");
    assert!(field_ident("invalid field").is_err());
    let spec = spec(false);
    let overrides = ResolvedOverrides::default();
    let mapping = TypeMapping::new(&spec, &overrides).unwrap();
    let mapped = mapping
        .field(
            "Node",
            &field("type", TypeExpr::String, true),
            FieldLocation::Object,
        )
        .unwrap();
    assert!(
        mapped
            .serde_attributes("type")
            .to_string()
            .contains("rename = \"type\"")
    );
}

#[test]
fn snapshot_maps_user_identifier_arrays_to_user_id_elements() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let method = parsed
        .spec
        .methods
        .iter()
        .find(|method| method.name == "setManagedBotAccessSettings")
        .unwrap();
    let field = method
        .params
        .iter()
        .find(|field| field.name == "added_user_ids")
        .unwrap();
    let mapping = TypeMapping::new(&parsed.spec, &parsed.overrides).unwrap();
    let mapped = mapping
        .field(&method.name, field, FieldLocation::MethodParameter)
        .unwrap();
    assert_eq!(compact(mapped.ty), "Option<Vec<crate::UserId>>");
}

#[test]
fn reuses_named_unions_or_assigns_a_unique_field_union_name() {
    let mut spec = spec(false);
    for name in ["A", "B"] {
        spec.types.push(TypeDef {
            name: name.into(),
            section: "types".into(),
            description: String::new(),
            kind: TypeKind::Marker,
        });
    }
    spec.types.push(TypeDef {
        name: "Choice".into(),
        section: "types".into(),
        description: String::new(),
        kind: TypeKind::Union {
            native_forms: vec![],
            variants: vec!["A".into(), "B".into()],
            discriminator: None,
        },
    });
    let overrides = ResolvedOverrides::default();
    let mapping = TypeMapping::new(&spec, &overrides).unwrap();
    let choice = field(
        "choice",
        TypeExpr::OneOf(vec![
            TypeExpr::Named("B".into()),
            TypeExpr::Named("A".into()),
        ]),
        true,
    );
    assert_eq!(
        compact(
            mapping
                .field("Node", &choice, FieldLocation::Object)
                .unwrap()
                .ty
        ),
        "crate::Choice"
    );
    let other = field(
        "other",
        TypeExpr::OneOf(vec![TypeExpr::Integer, TypeExpr::Boolean]),
        true,
    );
    assert_eq!(
        compact(
            mapping
                .field("Node", &other, FieldLocation::Object)
                .unwrap()
                .ty
        ),
        "crate::NodeOther"
    );
    assert!(
        mapping
            .field(
                "Node",
                &field("invalid", TypeExpr::OneOf(vec![TypeExpr::Integer]), true),
                FieldLocation::Object
            )
            .is_err()
    );
}

#[test]
fn dual_direction_types_keep_the_incoming_presence_representation() {
    let mut spec = spec(true);
    spec.methods[0].returns = Some(TypeExpr::Named("Node".into()));
    let overrides = ResolvedOverrides::default();
    let mapping = TypeMapping::new(&spec, &overrides).unwrap();
    let mapped = mapping
        .field(
            "Node",
            &field("flag", TypeExpr::True, false),
            FieldLocation::Object,
        )
        .unwrap();
    assert_eq!(compact(mapped.ty), "bool");
    let mapped = mapping
        .field(
            "Node",
            &field("items", TypeExpr::Array(Box::new(TypeExpr::String)), false),
            FieldLocation::Object,
        )
        .unwrap();
    assert_eq!(compact(mapped.ty), "Vec<String>");
}

#[test]
fn every_snapshot_object_field_has_a_valid_rust_type_and_serde_shape() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let mapping = TypeMapping::new(&parsed.spec, &parsed.overrides).unwrap();
    for definition in &parsed.spec.types {
        if let TypeKind::Object { fields } = &definition.kind {
            for field in fields {
                field_ident(&field.name).unwrap();
                let mapped = mapping
                    .field(&definition.name, field, FieldLocation::Object)
                    .unwrap();
                syn::parse2::<syn::Type>(mapped.ty).unwrap();
            }
        }
    }
}
