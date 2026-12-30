use std::path::Path;

use xtask::codegen::mapping::{FieldLocation, TypeMapping};
use xtask::overrides::Overrides;
use xtask::spec::ir::{TypeExpr, TypeKind};

#[test]
fn every_string_field_describing_an_attachment_is_explicitly_mapped_to_input_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let mapping = TypeMapping::new(&parsed.spec, &parsed.overrides).unwrap();
    let mut checked = 0;
    for definition in &parsed.spec.types {
        let TypeKind::Object { fields } = &definition.kind else {
            continue;
        };
        for field in fields
            .iter()
            .filter(|field| field.ty == TypeExpr::String && field.description.contains("attach://"))
        {
            let target = format!("{}.{}", definition.name, field.name);
            assert_eq!(
                parsed.overrides.fields.get(&target).map(String::as_str),
                Some("InputFile"),
                "{target}"
            );
            assert_eq!(
                mapping
                    .field(&definition.name, field, FieldLocation::Object)
                    .unwrap()
                    .value_ty
                    .to_string(),
                "crate :: InputFile",
                "{target}"
            );
            checked += 1;
        }
    }
    assert!(checked > 0);
}

#[test]
fn input_file_bindings_reject_numeric_fields_and_conflicting_enum_annotations() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let invalid = Overrides::from_toml("[fields]\n\"User.id\" = \"InputFile\"").unwrap();
    assert!(
        invalid
            .resolve(&mut parsed.spec.clone())
            .unwrap_err()
            .to_string()
            .contains("User.id")
    );
    let conflict = Overrides::from_toml(
        r#"
        [fields]
        "InputMediaPhoto.media" = "InputFile"
        [enums."InputMediaPhoto.media"]
        name = "MediaKind"
        values = ["photo", "video"]
    "#,
    )
    .unwrap();
    let mut spec = parsed.spec.clone();
    let error = conflict.resolve(&mut spec).unwrap_err().to_string();
    assert!(error.contains("field and enum"), "{error}");
    assert!(error.contains("InputMediaPhoto.media"), "{error}");
    assert_eq!(spec, parsed.spec);
}
