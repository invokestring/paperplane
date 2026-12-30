use std::collections::BTreeMap;

use xtask::spec::analyze::{analyze, analyze_fields, analyze_unions};
use xtask::spec::ir::{Constraint, Discriminator, Field, Spec, TypeDef, TypeExpr, TypeKind};

fn union_spec(tags: &[(&str, &str)]) -> Spec {
    let mut types = vec![TypeDef {
        name: "Union".into(),
        section: "types".into(),
        description: String::new(),
        kind: TypeKind::Union {
            native_forms: vec![],
            variants: tags.iter().map(|(name, _)| (*name).into()).collect(),
            discriminator: None,
        },
    }];
    types.extend(tags.iter().map(|(name, tag)| TypeDef {
        name: (*name).into(),
        section: "types".into(),
        description: String::new(),
        kind: TypeKind::Object {
            fields: vec![Field {
                name: "type".into(),
                ty: TypeExpr::String,
                required: true,
                description: format!("Always “{tag}”"),
                constraints: vec![Constraint::Constant((*tag).into())],
            }],
        },
    }));
    Spec {
        version: "10.3".into(),
        release_date: "2026-08-24".into(),
        sections: vec![],
        types,
        methods: vec![],
    }
}

#[test]
fn infers_common_constant_discriminators_in_stable_tag_order() {
    let mut spec = union_spec(&[("Video", "video"), ("Photo", "photo")]);
    analyze_unions(&mut spec).unwrap();
    let TypeKind::Union { discriminator, .. } = &spec.types[0].kind else {
        panic!("expected union")
    };
    assert_eq!(
        discriminator.as_ref(),
        Some(&Discriminator::Tagged {
            field: "type".into(),
            mapping: BTreeMap::from([
                ("photo".into(), "Photo".into()),
                ("video".into(), "Video".into())
            ])
        })
    );
}

#[test]
fn discovers_native_string_and_recursive_array_forms_without_losing_tagged_objects() {
    let mut spec = union_spec(&[("Wrapped", "wrapped")]);
    spec.types[0].description = "Currently, it can be either a String for plain text, an Array of [Union](https://example.org/union), or any of the following types:".into();
    analyze_unions(&mut spec).unwrap();
    let TypeKind::Union {
        variants,
        native_forms,
        discriminator,
    } = &spec.types[0].kind
    else {
        panic!("expected union")
    };
    assert_eq!(variants, &["Wrapped"]);
    assert_eq!(
        native_forms,
        &[
            TypeExpr::String,
            TypeExpr::Array(Box::new(TypeExpr::Named("Union".into())))
        ]
    );
    assert!(matches!(discriminator, Some(Discriminator::Tagged { .. })));
    let once = spec.clone();
    analyze_unions(&mut spec).unwrap();
    assert_eq!(spec, once);
}

#[test]
fn unrecognized_native_forms_fail_without_partially_annotating_the_union() {
    let mut spec = union_spec(&[("Wrapped", "wrapped")]);
    spec.types[0].description = "It can be either an Integer or any of the following types.".into();
    let before = spec.clone();
    let error = analyze_unions(&mut spec).unwrap_err();
    assert!(error.to_string().contains("Union") && error.to_string().contains("native"));
    assert_eq!(spec, before);
}

#[test]
fn preserves_every_variant_when_multiple_variants_share_one_tag() {
    let mut spec = union_spec(&[
        ("Photo", "photo"),
        ("CachedPhoto", "photo"),
        ("Video", "video"),
    ]);
    analyze_unions(&mut spec).unwrap();
    let TypeKind::Union { discriminator, .. } = &spec.types[0].kind else {
        panic!("expected union")
    };
    assert_eq!(
        discriminator.as_ref(),
        Some(&Discriminator::TaggedAlternatives {
            field: "type".into(),
            mapping: BTreeMap::from([
                ("photo".into(), vec!["Photo".into(), "CachedPhoto".into()]),
                ("video".into(), vec!["Video".into()])
            ])
        })
    );
}

#[test]
fn unresolved_unions_do_not_silently_become_untagged_or_partially_modify_ir() {
    let mut spec = union_spec(&[("Photo", "photo"), ("Video", "video")]);
    let TypeKind::Object { fields } = &mut spec.types[1].kind else {
        panic!("expected object")
    };
    fields[0].constraints.clear();
    spec.types.push(TypeDef {
        name: "MissingVariant".into(),
        section: "types".into(),
        description: String::new(),
        kind: TypeKind::Union {
            native_forms: vec![],
            variants: vec!["Absent".into()],
            discriminator: None,
        },
    });
    let original = spec.clone();
    let error = analyze_unions(&mut spec).unwrap_err().to_string();
    assert!(error.contains("Union"));
    assert!(error.contains("MissingVariant"));
    assert!(error.contains("Absent"));
    assert_eq!(spec, original);
}

#[test]
fn explicit_untagged_and_numeric_discriminators_round_trip_and_are_preserved() {
    for explicit in [
        Discriminator::Untagged,
        Discriminator::Value {
            field: "date".into(),
            value: serde_json::json!(0),
            matching: "InaccessibleMessage".into(),
            otherwise: "Message".into(),
        },
    ] {
        let mut spec = union_spec(&[("Photo", "photo"), ("Video", "video")]);
        let TypeKind::Union { discriminator, .. } = &mut spec.types[0].kind else {
            panic!("expected union")
        };
        *discriminator = Some(explicit.clone());
        let json = serde_json::to_string(&explicit).unwrap();
        assert_eq!(
            serde_json::from_str::<Discriminator>(&json).unwrap(),
            explicit
        );
        let original = spec.clone();
        analyze_unions(&mut spec).unwrap();
        assert_eq!(spec, original);
    }
}

#[test]
fn snapshot_resolves_tagged_unions_and_reports_only_the_two_documented_exceptions() {
    let mut spec = xtask::spec::parse::parse(include_str!("../../spec/bot-api.html")).unwrap();
    analyze_fields(&mut spec).unwrap();
    let error = analyze_unions(&mut spec).unwrap_err();
    assert_eq!(error.issues.len(), 2, "{error}");
    assert!(error.to_string().contains("MaybeInaccessibleMessage"));
    assert!(error.to_string().contains("InputMessageContent"));
    for definition in &mut spec.types {
        let explicit = match definition.name.as_str() {
            "MaybeInaccessibleMessage" => Some(Discriminator::Value {
                field: "date".into(),
                value: serde_json::json!(0),
                matching: "InaccessibleMessage".into(),
                otherwise: "Message".into(),
            }),
            "InputMessageContent" => Some(Discriminator::Untagged),
            _ => None,
        };
        if let TypeKind::Union { discriminator, .. } = &mut definition.kind {
            *discriminator = explicit;
        }
    }
    analyze_unions(&mut spec).unwrap();
    for definition in &spec.types {
        if let TypeKind::Union {
            variants,
            discriminator,
            ..
        } = &definition.kind
        {
            assert!(discriminator.is_some(), "{}", definition.name);
            if let Some(Discriminator::TaggedAlternatives { mapping, .. }) = discriminator {
                let preserved: Vec<_> = mapping.values().flatten().collect();
                assert_eq!(preserved.len(), variants.len(), "{}", definition.name);
                assert!(variants.iter().all(|variant| preserved.contains(&variant)));
            }
        }
    }
}

#[test]
fn complete_analysis_collects_errors_from_all_layers_without_partial_changes() {
    let mut spec = union_spec(&[("Photo", "photo"), ("Video", "video")]);
    let TypeKind::Object { fields } = &mut spec.types[1].kind else {
        panic!("expected object")
    };
    fields[0].constraints.clear();
    fields[0].description = "Can be one of an undocumented list.".into();
    spec.methods.push(xtask::spec::ir::MethodDef {
        name: "method".into(),
        section: "methods".into(),
        description: "No result description.".into(),
        params: vec![],
        returns: None,
    });
    let original = spec.clone();
    let error = analyze(&mut spec).unwrap_err().to_string();
    assert!(error.contains("method"));
    assert!(error.contains("Photo.type"));
    assert!(error.contains("Union"));
    assert_eq!(spec, original);
}

#[test]
fn complete_analysis_returns_the_free_string_report_with_all_annotations() {
    let mut spec = union_spec(&[("Photo", "photo"), ("Video", "video")]);
    let TypeKind::Object { fields } = &mut spec.types[1].kind else {
        panic!("expected object")
    };
    fields.push(Field {
        name: "caption".into(),
        ty: TypeExpr::String,
        required: false,
        description: "A caption.".into(),
        constraints: vec![],
    });
    spec.methods.push(xtask::spec::ir::MethodDef {
        name: "method".into(),
        section: "methods".into(),
        description: "Returns True on success.".into(),
        params: vec![],
        returns: None,
    });
    let report = analyze(&mut spec).unwrap();
    assert_eq!(report.strings_without_enum, ["Photo.caption"]);
    assert_eq!(spec.methods[0].returns, Some(TypeExpr::True));
    assert!(matches!(
        &spec.types[0].kind,
        TypeKind::Union {
            discriminator: Some(_),
            ..
        }
    ));
}
