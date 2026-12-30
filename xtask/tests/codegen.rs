use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::codegen::{generate, run};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}

fn fixture(name: &str) -> PathBuf {
    let root = workspace()
        .join("target/codegen-tests")
        .join(format!("{}-{name}", std::process::id()));
    std::fs::create_dir_all(root.join("spec")).unwrap();
    std::fs::create_dir_all(root.join("codegen")).unwrap();
    std::fs::write(
        root.join("spec/bot-api.html"),
        include_str!("../../spec/bot-api.html"),
    )
    .unwrap();
    std::fs::write(
        root.join("codegen/overrides.toml"),
        include_str!("../../codegen/overrides.toml"),
    )
    .unwrap();
    root
}

#[test]
fn complete_pipeline_renders_every_nonmanual_type_and_special_view_deterministically() {
    let parsed = xtask::spec::snapshot::load(&workspace()).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let mut names = std::collections::BTreeSet::new();
    for source in files.values() {
        let syntax = syn::parse_file(source).unwrap();
        for item in syntax.items {
            match item {
                syn::Item::Struct(data) => assert!(names.insert(data.ident.to_string())),
                syn::Item::Enum(data) => assert!(names.insert(data.ident.to_string())),
                _ => {}
            }
        }
    }
    for definition in &parsed.spec.types {
        if parsed.overrides.manual_types.contains(&definition.name) {
            assert!(!names.contains(&definition.name));
        } else {
            assert!(names.contains(&definition.name), "{}", definition.name);
        }
    }
    for special in [
        "UpdateKind",
        "MessageContent",
        "ParseMode",
        "InputRichMessageMediaMedia",
        "RichBlockExpandableBlockQuotationWithBlocks",
        "InputRichBlockExpandableBlockQuotationWithBlocks",
        "CallbackQueryMode",
    ] {
        assert!(names.contains(special));
    }
    assert_eq!(files, generate(&parsed.spec, &parsed.overrides).unwrap());
}

#[test]
fn regeneration_is_deterministic_and_check_does_not_mutate_drifted_files() {
    let root = fixture("drift");
    let output = root.join("crates/paperplane-types/src/generated");
    run(&root, false).unwrap();
    let before = std::fs::read(output.join("available_types.rs")).unwrap();
    run(&root, false).unwrap();
    assert_eq!(
        std::fs::read(output.join("available_types.rs")).unwrap(),
        before
    );
    run(&root, true).unwrap();
    std::fs::write(output.join("available_types.rs"), "drifted").unwrap();
    let error = run(&root, true).unwrap_err().to_string();
    assert!(error.contains("available_types.rs"));
    assert_eq!(
        std::fs::read_to_string(output.join("available_types.rs")).unwrap(),
        "drifted"
    );
}

#[test]
fn bad_inputs_prevent_any_output_changes_and_preserve_the_source_error() {
    use std::error::Error;

    let root = fixture("invalid");
    let output = root.join("crates/paperplane-types/src/generated");
    std::fs::create_dir_all(&output).unwrap();
    std::fs::write(output.join("previous.rs"), "previous").unwrap();
    std::fs::write(
        root.join("codegen/overrides.toml"),
        "manual_types=['Absent']",
    )
    .unwrap();
    let error = run(&root, false).unwrap_err();
    assert!(error.to_string().contains("Absent"));
    assert!(error.source().is_some());
    assert_eq!(
        std::fs::read_to_string(output.join("previous.rs")).unwrap(),
        "previous"
    );
    assert_eq!(std::fs::read_dir(&output).unwrap().count(), 1);
}

#[test]
fn committed_generated_tree_passes_cli_check_from_another_working_directory() {
    let before =
        std::fs::read(workspace().join("crates/paperplane-types/src/generated/mod.rs")).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["codegen", "--check"])
        .current_dir(std::env::temp_dir())
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        std::fs::read(workspace().join("crates/paperplane-types/src/generated/mod.rs")).unwrap(),
        before
    );
}
