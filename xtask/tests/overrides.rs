use xtask::overrides::Overrides;
use xtask::spec::analyze::analyze;
use xtask::spec::ir::{Constraint, Discriminator, TypeKind};
use xtask::spec::parse::parse;

fn snapshot() -> xtask::spec::ir::Spec {
    parse(include_str!("../../spec/bot-api.html")).unwrap()
}

#[test]
fn shortcut_paths_must_exist_on_native_union_forms_too() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let mut parsed = xtask::spec::snapshot::load(root).unwrap();
    let overrides = xtask::overrides::Overrides::from_toml(
        r#"
        [shortcuts."RichText.invalid"]
        method = "sendChatAction"
        bindings = { action = { field = "type" } }
    "#,
    )
    .unwrap();
    let error = overrides.resolve(&mut parsed.spec).unwrap_err().to_string();
    assert!(error.contains("RichText.type"), "{error}");
}

#[test]
fn resolves_checked_in_overrides_and_completes_snapshot_analysis() {
    let mut spec = snapshot();
    let overrides = Overrides::from_toml(include_str!("../../codegen/overrides.toml")).unwrap();
    let resolved = overrides.resolve(&mut spec).unwrap();
    let report = analyze(&mut spec).unwrap();
    assert_eq!(resolved.fields["User.id"], "UserId");
    assert_eq!(resolved.fields["BotFullInfo.id"], "UserId");
    assert_eq!(resolved.fields["Message.date"], "UnixTime");
    assert_eq!(resolved.enums["MessageEntity.type"], "MessageEntityType");
    assert_eq!(
        resolved.enums["setMySettings.callback_query_mode"],
        "CallbackQueryMode"
    );
    assert!(resolved.manual_types.contains("InputFile"));
    assert!(resolved.manual_types.contains("ResponseParameters"));
    assert!(resolved.message_content.iter().any(|name| name == "text"));
    assert_eq!(resolved.shortcuts["Message.answer"].method, "sendMessage");
    assert!(
        !report
            .strings_without_enum
            .iter()
            .any(|name| name == "sendChatAction.action")
    );
    assert!(spec.methods.iter().all(|method| method.returns.is_some()));
    for definition in &spec.types {
        if let TypeKind::Union { discriminator, .. } = &definition.kind {
            assert!(discriminator.is_some(), "{}", definition.name);
        }
    }
    let TypeKind::Union { discriminator, .. } = &spec
        .types
        .iter()
        .find(|definition| definition.name == "InputMessageContent")
        .unwrap()
        .kind
    else {
        panic!("expected union")
    };
    assert_eq!(discriminator, &Some(Discriminator::Untagged));
}

#[test]
fn reports_all_stale_selectors_and_leaves_the_specification_unchanged() {
    let overrides = Overrides::from_toml(
        r#"
        manual_types = ["MissingType"]
        message_content = ["missing_content"]
        [fields]
        "Usr.id" = "UserId"
        "Message.missing" = "UnixTime"
        "*.never_a_field" = "UserId"
        [results.missingMethod]
        kind = "true"
    "#,
    )
    .unwrap();
    let mut spec = snapshot();
    let original = spec.clone();
    let error = overrides.resolve(&mut spec).unwrap_err().to_string();
    for target in [
        "MissingType",
        "missing_content",
        "Usr.id",
        "Message.missing",
        "*.never_a_field",
        "missingMethod",
    ] {
        assert!(error.contains(target), "{error}");
    }
    assert_eq!(spec, original);
}

#[test]
fn rejects_unknown_configuration_keys_instead_of_ignoring_an_override() {
    assert!(Overrides::from_toml("[fileds]\n\"User.id\" = \"UserId\"").is_err());
    assert!(Overrides::from_toml("[enums.\"Chat.type\"]\nname=\"ChatType\"\nunused=true").is_err());
    assert!(
        Overrides::from_toml("[unions.InputMessageContent]\nkind=\"untagged\"\nunused=true")
            .is_err()
    );
    assert!(Overrides::from_toml("[results.getMe]\nkind=\"true\"\nunused=true").is_err());
    assert!(Overrides::from_toml("[shortcuts.\"Message.answer\"]\nmethod=\"sendMessage\"\nbindings={chat_id={field=\"chat.id\",value=1}}").is_err());
}

#[test]
fn load_errors_preserve_the_file_path_and_underlying_source() {
    use std::error::Error;
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/missing-overrides-fixture");
    let error = Overrides::load(&root).unwrap_err();
    assert!(error.to_string().contains("overrides.toml"));
    assert!(error.source().is_some());
}

#[test]
fn rejects_wrong_target_kinds_invalid_names_and_conflicting_selectors() {
    for (source, expected) in [
        ("[fields]\n\"Message.text\" = \"UnixTime\"", "Message.text"),
        ("[fields]\n\"User.id\" = \"ArbitraryType\"", "ArbitraryType"),
        (
            "[fields]\n\"User.id\" = \"UserId\"\n\"*.id\" = \"ChatId\"",
            "User.id",
        ),
        ("[enums.\"Chat.type\"]\nname=\"bad name\"", "bad name"),
        ("[enums.\"User.id\"]\nname=\"UserKind\"", "User.id"),
        ("[unions.Message]\nkind=\"untagged\"", "Message"),
        (
            "[results.getMe]\nkind=\"named\"\nvalue=\"Absent\"",
            "Absent",
        ),
    ] {
        let overrides = Overrides::from_toml(source).unwrap();
        let error = overrides.resolve(&mut snapshot()).unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn wildcard_enum_values_are_applied_to_every_matching_string_field() {
    let overrides = Overrides::from_toml(
        r#"[enums."*.*parse_mode"]
        name="ParseMode"
        values=["HTML", "MarkdownV2", "Markdown"]
    "#,
    )
    .unwrap();
    let mut spec = snapshot();
    let resolved = overrides.resolve(&mut spec).unwrap();
    assert_eq!(resolved.enums["sendMessage.parse_mode"], "ParseMode");
    assert_eq!(resolved.enums["sendPoll.question_parse_mode"], "ParseMode");
    let method = spec
        .methods
        .iter()
        .find(|method| method.name == "sendMessage")
        .unwrap();
    let field = method
        .params
        .iter()
        .find(|field| field.name == "parse_mode")
        .unwrap();
    assert!(field.constraints.contains(&Constraint::Values(
        ["HTML", "MarkdownV2", "Markdown"].map(String::from).into()
    )));
}

#[test]
fn validates_shortcut_methods_parameters_event_paths_and_constant_types() {
    for (source, expected) in [
        (
            "[shortcuts.\"Message.answer\"]\nmethod=\"absent\"",
            "absent",
        ),
        (
            "[shortcuts.\"Absent.answer\"]\nmethod=\"sendMessage\"",
            "Absent",
        ),
        (
            "[shortcuts.\"Message.answer\"]\nmethod=\"sendMessage\"\nbindings={missing={field=\"chat.id\"}}",
            "missing",
        ),
        (
            "[shortcuts.\"Message.answer\"]\nmethod=\"sendMessage\"\nbindings={chat_id={field=\"chat.missing\"}}",
            "chat.missing",
        ),
        (
            "[shortcuts.\"Message.answer\"]\nmethod=\"sendMessage\"\nbindings={chat_id={value=true}}",
            "chat_id",
        ),
        (
            "[shortcuts.\"Message.answer\"]\nmethod=\"sendMessage\"\nbindings={chat_id={field=\"chat.type\"}}",
            "chat_id",
        ),
    ] {
        let overrides = Overrides::from_toml(source).unwrap();
        let error = overrides.resolve(&mut snapshot()).unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn validates_numeric_discriminator_fields_and_union_variant_references() {
    for (field, matching, otherwise) in [
        ("missing", "InaccessibleMessage", "Message"),
        ("date", "Absent", "Message"),
        ("date", "Message", "Message"),
    ] {
        let source = format!(
            "[unions.MaybeInaccessibleMessage]\nkind=\"value\"\nfield=\"{field}\"\nvalue=0\nmatching=\"{matching}\"\notherwise=\"{otherwise}\""
        );
        let overrides = Overrides::from_toml(&source).unwrap();
        assert!(overrides.resolve(&mut snapshot()).is_err(), "{source}");
    }
}
