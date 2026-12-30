use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use quote::quote;
use xtask::codegen::render::{RustItem, documentation, render, write_generated};

fn items() -> Vec<RustItem> {
    vec![
        RustItem {
            name: "B".into(),
            anchor: "B".into(),
            section: "Telegram Passport".into(),
            description: "A **passport** using [A](https://core.telegram.org/bots/api#a).".into(),
            body: quote! { pub struct B(pub crate::A); },
        },
        RustItem {
            name: "A".into(),
            anchor: "A".into(),
            section: "Available types".into(),
            description: "An _item_ with `code`.".into(),
            body: quote! { pub struct A; },
        },
    ]
}

fn directory(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("target/render-tests")
        .join(format!("{}-{name}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn renders_one_file_per_section_with_reexports_and_stable_order() {
    let mut items = items();
    let rendered = render(&items).unwrap();
    assert_eq!(
        rendered
            .keys()
            .map(|path| path.to_str().unwrap())
            .collect::<Vec<_>>(),
        ["available_types.rs", "mod.rs", "passport.rs"]
    );
    assert!(rendered[Path::new("mod.rs")].contains("pub use available_types::*;"));
    assert!(rendered[Path::new("mod.rs")].contains("pub use passport::*;"));
    items.reverse();
    assert_eq!(render(&items).unwrap(), rendered);
    for source in rendered.values() {
        syn::parse_file(source).unwrap();
        assert!(!source.contains("// generated"));
    }
}

#[test]
fn emits_markdown_rustdoc_and_a_canonical_bot_api_link_without_banners() {
    let rendered = render(&items()).unwrap();
    let source = &rendered[Path::new("available_types.rs")];
    assert!(source.contains("/// An _item_ with `code`."), "{source}");
    assert!(source.contains("https://core.telegram.org/bots/api#a"));
    let docs = documentation(
        "_Optional_. **Text** [User](https://core.telegram.org/bots/api#user)",
        "Message",
    );
    let source = prettyplease::unparse(&syn::parse2(quote! { #docs pub struct Message; }).unwrap());
    assert!(
        source.contains("_Optional_. **Text** [User](https://core.telegram.org/bots/api#user)")
    );
    assert!(source.contains("https://core.telegram.org/bots/api#message"));
}

#[test]
fn rustdoc_quotes_identifiers_without_changing_existing_markdown() {
    let docs = documentation(
        "_Optional_. A WebApp with custom_emoji, `UserId`, [SomeType](https://example.org/some_path), and _is_premium_.",
        "ReactionType",
    );
    let source =
        prettyplease::unparse(&syn::parse2(quote! { #docs pub struct ReactionType; }).unwrap());
    assert!(source.contains("_Optional_. A `WebApp` with `custom_emoji`, `UserId`, [SomeType](https://example.org/some_path), and _`is_premium`_."), "{source}");
}

#[test]
fn rustdoc_quotes_literal_html_tag_names_and_preserves_autolinks_and_code() {
    let docs = documentation(
        "The HTML tag <cite> and `<b>`; <https://example.org/some_path>.",
        "Message",
    );
    let source = prettyplease::unparse(&syn::parse2(quote! { #docs pub struct Message; }).unwrap());
    assert!(
        source.contains("The HTML tag `<cite>` and `<b>`; <https://example.org/some_path>."),
        "{source}"
    );
}

#[test]
fn rustdoc_separates_an_outdented_paragraph_after_a_list_and_preserves_code_blocks() {
    let docs = documentation(
        "Limitations:\n- first\n  continued\n- second\nReturns _True_ on success.\n\n```text\n- code\nnot a list continuation\n```",
        "deleteMessage",
    );
    let source =
        prettyplease::unparse(&syn::parse2(quote! { #docs pub struct DeleteMessage; }).unwrap());
    assert!(
        source.contains("/// - second\n///\n/// Returns _True_ on success."),
        "{source}"
    );
    assert!(source.contains("/// - first\n///   continued"), "{source}");
    assert!(
        source.contains("/// - code\n/// not a list continuation"),
        "{source}"
    );
}

#[test]
fn rendered_rust_is_a_fixed_point_of_the_workspace_formatter() {
    use std::io::Write;
    use std::process::Stdio;

    let item = RustItem {
        name: "Value".into(),
        anchor: "Value".into(),
        section: "Available types".into(),
        description: String::new(),
        body: quote! {
            pub struct Value;
            impl Value {
                fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
                    match value.get("type").and_then(serde_json::Value::as_str) {
                        Some("freeform_gradient") => serde_json::from_value(value).map(Self::FreeformGradient),
                        _ => Ok(Self),
                    }
                }
            }
        },
    };
    let files = render(&[item]).unwrap();
    let source = &files[Path::new("available_types.rs")];
    let mut formatter = Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout"])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    formatter
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = formatter.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), *source);
}

#[test]
fn rejects_duplicate_names_section_collisions_and_invalid_rust() {
    let mut duplicates = items();
    duplicates.push(duplicates[0].clone());
    assert!(render(&duplicates).unwrap_err().to_string().contains('B'));
    let mut collision = items();
    collision[0].section = "Available Types".into();
    assert!(
        render(&collision)
            .unwrap_err()
            .to_string()
            .contains("available_types")
    );
    let mut invalid = items();
    invalid[0].body = quote! { pub struct ; };
    assert!(render(&invalid).is_err());
    invalid[0].name = "invalid name".into();
    assert!(render(&invalid).is_err());
}

#[test]
fn generated_module_tree_compiles_and_exports_cross_section_references() {
    let root = directory("compile");
    write_generated(&root.join("generated"), &render(&items()).unwrap(), false).unwrap();
    std::fs::write(
        root.join("lib.rs"),
        "mod generated;\npub use generated::*;\n",
    )
    .unwrap();
    let output = Command::new("rustc")
        .args([
            "--edition=2024",
            "--crate-type=lib",
            "-D",
            "warnings",
            "--crate-name",
            "render_fixture",
        ])
        .arg(root.join("lib.rs"))
        .arg("--out-dir")
        .arg(&root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn check_detects_modified_and_stale_files_without_writing_and_regeneration_removes_stale_rust() {
    let root = directory("drift").join("generated");
    let rendered = render(&items()).unwrap();
    write_generated(&root, &rendered, false).unwrap();
    std::fs::write(root.join("available_types.rs"), "outdated").unwrap();
    std::fs::write(root.join("stale.rs"), "stale").unwrap();
    std::fs::write(root.join("notes.txt"), "keep").unwrap();
    let error = write_generated(&root, &rendered, true)
        .unwrap_err()
        .to_string();
    assert!(error.contains("available_types.rs"));
    assert!(error.contains("stale.rs"));
    assert_eq!(
        std::fs::read_to_string(root.join("available_types.rs")).unwrap(),
        "outdated"
    );
    assert!(root.join("stale.rs").exists());
    write_generated(&root, &rendered, false).unwrap();
    assert!(!root.join("stale.rs").exists());
    assert_eq!(
        std::fs::read_to_string(root.join("notes.txt")).unwrap(),
        "keep"
    );
    write_generated(&root, &rendered, true).unwrap();
}

#[test]
fn check_does_not_create_directories_and_writer_rejects_paths_outside_its_directory() {
    let root = directory("paths").join("missing-generated");
    assert!(write_generated(&root, &render(&items()).unwrap(), true).is_err());
    assert!(!root.exists());
    let rendered = BTreeMap::from([(
        PathBuf::from("../outside.rs"),
        "pub struct Outside;\n".into(),
    )]);
    assert!(write_generated(&root, &rendered, false).is_err());
    assert!(!root.parent().unwrap().join("outside.rs").exists());
}
