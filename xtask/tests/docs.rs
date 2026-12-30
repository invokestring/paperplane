use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::docs;

fn workspace() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask is a member of the workspace root")
}

fn fixture(name: &str, generated: &str, readme: &str) -> PathBuf {
    let root = workspace()
        .join("target/docs-tests")
        .join(format!("{}-{name}", std::process::id()));
    let package = root.join("crates/paperplane-fixture");
    let directory = package.join("src/generated");
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(
        package.join("Cargo.toml"),
        "[package]\nname = \"paperplane-fixture\"\n",
    )
    .unwrap();
    std::fs::write(directory.join("types.rs"), generated).unwrap();
    std::fs::write(package.join("README.md"), readme).unwrap();
    let chapter = root.join("docs/book/ru/src");
    std::fs::create_dir_all(&chapter).unwrap();
    std::fs::write(chapter.join("testing.md"), "# тесты\n").unwrap();
    std::fs::create_dir_all(root.join("spec")).unwrap();
    std::fs::write(root.join("spec/bot-api.json"), r#"{"version": "10.3"}"#).unwrap();
    for document in docs::version::DOCUMENTS {
        let path = root.join(document);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "Bot API 10.3\n").unwrap();
    }
    root
}

const DOCUMENTED: &str = r"
/// This object represents a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
pub struct Chat {}
";

const README: &str = "# fixture\n\n[Тестирование](../../docs/book/ru/src/testing.md)\n";

#[test]
fn a_documented_package_passes_the_check() {
    let root = fixture("documented", DOCUMENTED, README);
    let mut output = Vec::new();
    docs::run(&root, &mut output).unwrap();
    let output = String::from_utf8(output).unwrap();
    assert!(output.contains(&format!(
        "checked 1 generated items, 1 package READMEs and {} documents naming the Bot API version",
        docs::version::DOCUMENTS.len()
    )));
}

#[test]
fn an_undocumented_generated_type_is_reported_with_its_file() {
    let root = fixture("undocumented", "pub struct Chat {}\n", README);
    let mut output = Vec::new();
    let error = docs::run(&root, &mut output).unwrap_err();
    assert_eq!(error.to_string(), "found 2 documentation problem(s)");
    let output = String::from_utf8(output).unwrap();
    assert!(output.contains("generated\\types.rs") || output.contains("generated/types.rs"));
    assert!(output.contains("struct Chat: documentation has no description"));
    assert!(
        output.contains("struct Chat: documentation has no link to core.telegram.org/bots/api")
    );
}

#[test]
fn a_readme_without_a_book_chapter_is_reported() {
    let root = fixture("unlinked", DOCUMENTED, "# fixture\n\nникаких ссылок\n");
    let mut output = Vec::new();
    assert!(docs::run(&root, &mut output).is_err());
    assert!(
        String::from_utf8(output)
            .unwrap()
            .contains("the README links to no chapter of the book in docs/book")
    );
}

#[test]
fn a_book_chapter_that_does_not_exist_is_reported() {
    let root = fixture(
        "absent",
        DOCUMENTED,
        "# fixture\n\n[FAQ](../../docs/book/ru/src/faq.md)\n",
    );
    let mut output = Vec::new();
    assert!(docs::run(&root, &mut output).is_err());
    assert!(
        String::from_utf8(output)
            .unwrap()
            .contains("linked chapter docs/book/ru/src/faq.md does not exist")
    );
}

#[test]
fn the_workspace_documents_every_generated_item_and_links_the_book() {
    let report = docs::inspect(workspace()).unwrap();
    assert_eq!(report.violations, Vec::new());
    assert!(report.generated_items > 1_000);
}

#[test]
fn the_command_reports_the_inspected_packages() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["docs", "check"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("documentation is complete")
    );
}

#[test]
fn a_document_naming_another_bot_api_version_is_reported() {
    let root = fixture("stale-version", DOCUMENTED, README);
    std::fs::write(root.join("README.md"), "Bot API 9.4\n").unwrap();
    let mut output = Vec::new();
    let error = docs::run(&root, &mut output).unwrap_err();
    assert_eq!(error.to_string(), "found 1 documentation problem(s)");
    let output = String::from_utf8(output).unwrap();
    assert!(output.contains(
        "README.md: Bot API version: names Bot API 9.4, the specification snapshot is 10.3"
    ));
}
