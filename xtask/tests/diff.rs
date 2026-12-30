use std::path::Path;
use std::process::Command;

use xtask::spec::diff::{compare, run};
use xtask::spec::ir::{Constraint, Field, MethodDef, Spec, TypeDef, TypeExpr, TypeKind};

fn field(name: &str, ty: TypeExpr, required: bool) -> Field {
    Field {
        name: name.into(),
        ty,
        required,
        description: String::new(),
        constraints: vec![],
    }
}

fn definition(name: &str, kind: TypeKind) -> TypeDef {
    TypeDef {
        name: name.into(),
        section: "types".into(),
        description: String::new(),
        kind,
    }
}

fn spec() -> Spec {
    Spec {
        version: "10.2".into(),
        release_date: "2026-07-14".into(),
        sections: vec![],
        types: vec![
            definition(
                "Message",
                TypeKind::Object {
                    fields: vec![
                        field("text", TypeExpr::String, false),
                        field("obsolete", TypeExpr::Integer, true),
                    ],
                },
            ),
            definition("RemovedType", TypeKind::Marker),
        ],
        methods: vec![
            MethodDef {
                name: "sendMessage".into(),
                section: "methods".into(),
                description: String::new(),
                params: vec![
                    field("text", TypeExpr::String, true),
                    field("obsolete", TypeExpr::Boolean, false),
                ],
                returns: Some(TypeExpr::True),
            },
            MethodDef {
                name: "removedMethod".into(),
                section: "methods".into(),
                description: String::new(),
                params: vec![],
                returns: Some(TypeExpr::True),
            },
        ],
    }
}

#[test]
fn native_union_forms_are_reported_as_schema_changes() {
    let mut old = spec();
    old.types.push(definition(
        "Content",
        TypeKind::Union {
            variants: vec!["Message".into()],
            native_forms: vec![],
            discriminator: None,
        },
    ));
    let mut new = old.clone();
    let TypeKind::Union { native_forms, .. } = &mut new.types.last_mut().unwrap().kind else {
        panic!("expected union")
    };
    native_forms.push(TypeExpr::String);
    let diff = compare(&old, &new).unwrap();
    assert!(
        diff.contains("Content") && diff.contains("added native form") && diff.contains("String"),
        "{diff}"
    );
}

#[test]
fn reports_added_removed_and_changed_types_fields_methods_and_parameters() {
    let old = spec();
    let mut new = old.clone();
    new.version = "10.3".into();
    new.types.remove(1);
    new.types.push(definition("NewType", TypeKind::Marker));
    new.types[0].kind = TypeKind::Object {
        fields: vec![
            field("text", TypeExpr::Integer, true),
            field("added", TypeExpr::Array(Box::new(TypeExpr::String)), false),
        ],
    };
    new.methods.remove(1);
    new.methods[0].params = vec![
        field("text", TypeExpr::Integer, false),
        field("added", TypeExpr::String, true),
    ];
    new.methods.push(MethodDef {
        name: "addedMethod".into(),
        section: "methods".into(),
        description: String::new(),
        params: vec![],
        returns: Some(TypeExpr::True),
    });
    let markdown = compare(&old, &new).unwrap();
    for expected in [
        "# Bot API 10.2 → 10.3",
        "added type `NewType`",
        "removed type `RemovedType`",
        "`Message.added`: added field",
        "`Message.obsolete`: removed field",
        "`Message.text`: type `String` → `Integer`",
        "`Message.text`: optional → required",
        "added method `addedMethod`",
        "removed method `removedMethod`",
        "`sendMessage.added`: added parameter",
        "`sendMessage.obsolete`: removed parameter",
        "`sendMessage.text`: type `String` → `Integer`",
        "`sendMessage.text`: required → optional",
    ] {
        assert!(
            markdown.contains(expected),
            "missing {expected}: {markdown}"
        );
    }
}

#[test]
fn report_is_independent_of_definition_and_field_order() {
    let old = spec();
    let mut new = old.clone();
    let TypeKind::Object { fields } = &mut new.types[0].kind else {
        panic!("expected object")
    };
    fields.push(field("added", TypeExpr::Integer, false));
    let expected = compare(&old, &new).unwrap();
    new.types.reverse();
    new.methods.reverse();
    let TypeKind::Object { fields } = &mut new.types[1].kind else {
        panic!("expected object")
    };
    fields.reverse();
    assert_eq!(compare(&old, &new).unwrap(), expected);
}

#[test]
fn includes_union_variants_definition_kinds_results_and_constraint_changes() {
    let mut old = spec();
    old.types.push(definition(
        "Union",
        TypeKind::Union {
            native_forms: vec![],
            variants: vec!["Message".into()],
            discriminator: None,
        },
    ));
    let mut new = old.clone();
    new.types[1].kind = TypeKind::Object {
        fields: vec![field("value", TypeExpr::Integer, true)],
    };
    new.types[2].kind = TypeKind::Union {
        native_forms: vec![],
        variants: vec!["RemovedType".into()],
        discriminator: None,
    };
    new.methods[0].returns = Some(TypeExpr::Array(Box::new(TypeExpr::OneOf(vec![
        TypeExpr::Integer,
        TypeExpr::String,
    ]))));
    let TypeKind::Object { fields } = &mut new.types[0].kind else {
        panic!("expected object")
    };
    fields[0]
        .constraints
        .push(Constraint::Values(vec!["new".into()]));
    let markdown = compare(&old, &new).unwrap();
    for expected in [
        "`RemovedType`: kind marker → object",
        "`Union`: added variant `RemovedType`",
        "`Union`: removed variant `Message`",
        "`sendMessage`: result `True` → `Array of Integer or String`",
        "`Message.text`: constraints",
    ] {
        assert!(
            markdown.contains(expected),
            "missing {expected}: {markdown}"
        );
    }
}

#[test]
fn unchanged_structure_has_an_explicit_empty_diff() {
    let old = spec();
    let mut new = old.clone();
    new.types[0].description = "Updated prose.".into();
    assert_eq!(
        compare(&old, &new).unwrap(),
        "# Bot API 10.2 → 10.2\n\n- no structural changes.\n"
    );
}

#[test]
fn rejects_duplicate_definitions_instead_of_silently_overwriting_them() {
    let old = spec();
    let mut new = old.clone();
    new.types.push(new.types[0].clone());
    let error = compare(&old, &new).unwrap_err().to_string();
    assert!(error.contains("Message"));
    assert!(error.contains("duplicate"));
}

#[test]
fn cli_reads_both_paths_with_spaces_and_emits_the_same_markdown() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("target/diff-tests")
        .join(std::process::id().to_string());
    std::fs::create_dir_all(&root).unwrap();
    let old = spec();
    let mut new = old.clone();
    new.version = "10.3".into();
    new.types.push(definition("Added", TypeKind::Marker));
    let old_path = root.join("old version.json");
    let new_path = root.join("new version.json");
    std::fs::write(&old_path, serde_json::to_vec(&old).unwrap()).unwrap();
    std::fs::write(&new_path, serde_json::to_vec(&new).unwrap()).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["spec", "diff"])
        .arg(&old_path)
        .arg(&new_path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        compare(&old, &new).unwrap()
    );
}

#[test]
fn file_errors_include_the_path_and_preserve_the_underlying_source() {
    use std::error::Error;
    let missing = Path::new("paperplane-missing-diff-fixture.json");
    let error = run(missing, missing).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("paperplane-missing-diff-fixture.json")
    );
    assert!(error.source().is_some());
}
