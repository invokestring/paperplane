use xtask::spec::analyze::analyze_fields;
use xtask::spec::ir::{
    Constraint, Field, LengthUnit, MethodDef, Spec, TypeDef, TypeExpr, TypeKind,
};

fn field_spec(ty: TypeExpr, description: &str) -> Spec {
    Spec {
        version: "10.3".into(),
        release_date: "2026-08-24".into(),
        sections: vec![],
        methods: vec![],
        types: vec![TypeDef {
            name: "Object".into(),
            section: "types".into(),
            description: String::new(),
            kind: TypeKind::Object {
                fields: vec![Field {
                    name: "value".into(),
                    ty,
                    required: true,
                    description: description.into(),
                    constraints: vec![],
                }],
            },
        }],
    }
}

fn constraints(spec: &Spec) -> &[Constraint] {
    let TypeKind::Object { fields } = &spec.types[0].kind else {
        panic!("expected object")
    };
    &fields[0].constraints
}

#[test]
fn extracts_enum_values_from_supported_phrases_without_collecting_later_examples() {
    for description in [
        "The value can be one of “a”, “b” or “c”. For example, “other” is invalid.",
        "The value is either “a”, “b” or “c”.",
        "Currently, can be “a”, “b” or “c”.",
        "The value can be either “a”, “b” or “c”.",
    ] {
        let mut spec = field_spec(TypeExpr::String, description);
        let report = analyze_fields(&mut spec).unwrap();
        assert_eq!(report.strings_without_enum, Vec::<String>::new());
        assert_eq!(
            constraints(&spec),
            [Constraint::Values(vec!["a".into(), "b".into(), "c".into()])],
            "{description}"
        );
    }
}

#[test]
fn extracts_string_and_numeric_constants_for_discriminators() {
    for (ty, description, expected) in [
        (
            TypeExpr::String,
            "The member's status, always “creator”",
            "creator",
        ),
        (TypeExpr::String, "Type of media, must be _photo_", "photo"),
        (
            TypeExpr::Integer,
            "Always 0. Used to differentiate messages.",
            "0",
        ),
    ] {
        let mut spec = field_spec(ty, description);
        analyze_fields(&mut spec).unwrap();
        assert!(constraints(&spec).contains(&Constraint::Constant(expected.into())));
    }
}

#[test]
fn preserves_units_ranges_and_defaults_without_treating_examples_as_enums() {
    for (ty, description, expected) in [
        (
            TypeExpr::String,
            "Text, 1-4096 characters. Defaults to “hello”",
            vec![
                Constraint::Length {
                    min: 1,
                    max: 4096,
                    unit: LengthUnit::Characters,
                },
                Constraint::Default("hello".into()),
            ],
        ),
        (
            TypeExpr::String,
            "Payload, 1–64 bytes",
            vec![Constraint::Length {
                min: 1,
                max: 64,
                unit: LengthUnit::Bytes,
            }],
        ),
        (
            TypeExpr::Integer,
            "Must be 1-100. Defaults to 100.",
            vec![
                Constraint::Range { min: 1, max: 100 },
                Constraint::Default("100".into()),
            ],
        ),
        (
            TypeExpr::Array(Box::new(TypeExpr::Integer)),
            "A list of 2-10 items",
            vec![Constraint::Length {
                min: 2,
                max: 10,
                unit: LengthUnit::Items,
            }],
        ),
    ] {
        let mut spec = field_spec(ty, description);
        analyze_fields(&mut spec).unwrap();
        assert_eq!(constraints(&spec), expected, "{description}");
    }
    let mut free_text = field_spec(TypeExpr::String, "Text may contain “quoted examples”.");
    let report = analyze_fields(&mut free_text).unwrap();
    assert_eq!(constraints(&free_text), []);
    assert_eq!(report.strings_without_enum, ["Object.value"]);
}

#[test]
fn reports_every_unresolved_enum_location_and_does_not_commit_partial_annotations() {
    let mut spec = field_spec(
        TypeExpr::String,
        "Can be one of several values without a recognized literal list.",
    );
    let TypeKind::Object { fields } = &spec.types[0].kind else {
        panic!("expected object")
    };
    spec.methods.push(MethodDef {
        name: "method".into(),
        section: "methods".into(),
        description: String::new(),
        params: fields.clone(),
        returns: Some(TypeExpr::True),
    });
    let original = spec.clone();
    let error = analyze_fields(&mut spec).unwrap_err().to_string();
    assert!(error.contains("Object.value"));
    assert!(error.contains("method.value"));
    assert_eq!(spec, original);
}

#[test]
fn annotations_are_idempotent_and_preserve_explicit_enum_values() {
    let mut spec = field_spec(
        TypeExpr::String,
        "Can be one of several values without a recognized literal list.",
    );
    let TypeKind::Object { fields } = &mut spec.types[0].kind else {
        panic!("expected object")
    };
    fields[0]
        .constraints
        .push(Constraint::Values(vec!["explicit".into()]));
    analyze_fields(&mut spec).unwrap();
    let original = spec.clone();
    analyze_fields(&mut spec).unwrap();
    assert_eq!(spec, original);
}

#[test]
fn snapshot_field_annotations_include_enums_constants_lengths_and_a_sorted_report() {
    let mut spec = xtask::spec::parse::parse(include_str!("../../spec/bot-api.html")).unwrap();
    let report = analyze_fields(&mut spec).unwrap();
    assert!(
        report
            .strings_without_enum
            .windows(2)
            .all(|pair| pair[0] <= pair[1])
    );
    assert!(
        report
            .strings_without_enum
            .iter()
            .any(|location| location == "Message.text")
    );
    for (parent, name, expected) in [
        (
            "Chat",
            "type",
            Constraint::Values(
                ["private", "group", "supergroup", "channel"]
                    .map(String::from)
                    .into(),
            ),
        ),
        (
            "ChatMemberOwner",
            "status",
            Constraint::Constant("creator".into()),
        ),
        (
            "InaccessibleMessage",
            "date",
            Constraint::Constant("0".into()),
        ),
    ] {
        let definition = spec
            .types
            .iter()
            .find(|definition| definition.name == parent)
            .unwrap();
        let TypeKind::Object { fields } = &definition.kind else {
            panic!("expected object")
        };
        let field = fields.iter().find(|field| field.name == name).unwrap();
        assert!(
            field.constraints.contains(&expected),
            "{parent}.{name}: {:?}",
            field.constraints
        );
    }
}

#[test]
fn does_not_confuse_standard_identifiers_or_dice_results_with_field_ranges() {
    for (ty, description) in [
        (TypeExpr::String, "The ISO 3166-1 alpha-2 country code."),
        (
            TypeExpr::Array(Box::new(TypeExpr::String)),
            "A list of ISO 3166-1 country codes.",
        ),
        (
            TypeExpr::String,
            "Emoji can be either “🎲” or “🎯”. Dice can have values 1-6.",
        ),
    ] {
        let mut spec = field_spec(ty, description);
        analyze_fields(&mut spec).unwrap();
        assert!(
            !constraints(&spec).iter().any(|constraint| matches!(
                constraint,
                Constraint::Range { .. } | Constraint::Length { .. }
            )),
            "{description}"
        );
    }
}

#[test]
fn contextual_requirements_are_not_unconditional_constants() {
    for description in [
        "Pass _True_ if needed. Always _False_ for replies in another chat. Always _True_ for business accounts.",
        "A flag. Must be _False_ for ephemeral callbacks.",
        "The number of gifts. Always 0 for crafted gifts.",
        "Always _True_, if the file is part of an album.",
        "If a special mode is enabled, must be “special”.",
    ] {
        let ty = if description.contains("gifts") {
            TypeExpr::Integer
        } else {
            TypeExpr::String
        };
        let mut spec = field_spec(ty, description);
        analyze_fields(&mut spec).unwrap();
        assert!(
            !constraints(&spec)
                .iter()
                .any(|constraint| matches!(constraint, Constraint::Constant(_))),
            "{description}"
        );
    }
    let mut spec = field_spec(TypeExpr::String, "Currency code. Currently, always “XTR”.");
    analyze_fields(&mut spec).unwrap();
    assert!(constraints(&spec).contains(&Constraint::Constant("XTR".into())));
}
