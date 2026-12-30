use std::collections::BTreeSet;
use std::path::Path;

use xtask::codegen::shortcuts::generate;
use xtask::overrides::Overrides;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

#[test]
fn every_override_gets_a_public_context_shortcut_deterministically() {
    let parsed = xtask::spec::snapshot::load(root()).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    assert_eq!(files, generate(&parsed.spec, &parsed.overrides).unwrap());
    let mut names = BTreeSet::new();
    for item in syn::parse_file(&files[Path::new("shortcuts.rs")])
        .unwrap()
        .items
    {
        let syn::Item::Impl(item) = item else {
            panic!("expected context implementation")
        };
        let syn::Type::Path(path) = *item.self_ty else {
            panic!("expected context type")
        };
        let syn::PathArguments::AngleBracketed(arguments) =
            &path.path.segments.last().unwrap().arguments
        else {
            panic!("expected event argument")
        };
        let syn::GenericArgument::Type(syn::Type::Path(event)) = &arguments.args[0] else {
            panic!("expected event type")
        };
        let event = &event.path.segments.last().unwrap().ident;
        for item in item.items {
            let syn::ImplItem::Fn(method) = item else {
                panic!("expected shortcut")
            };
            assert!(matches!(method.vis, syn::Visibility::Public(_)));
            assert!(names.insert(format!("{event}.{}", method.sig.ident)));
        }
    }
    assert_eq!(names, parsed.overrides.shortcuts.keys().cloned().collect());
}

#[test]
fn new_shortcuts_use_the_table_without_a_manual_method_list() {
    let mut parsed = xtask::spec::snapshot::load(root()).unwrap();
    let overrides = Overrides::from_toml(
        r#"[shortcuts."InlineQuery.confirm"]
method = "answerInlineQuery"
bindings = { inline_query_id = { field = "id" } }
"#,
    )
    .unwrap()
    .resolve(&mut parsed.spec)
    .unwrap();
    let files = generate(&parsed.spec, &overrides).unwrap();
    assert!(files[Path::new("shortcuts.rs")].contains("pub fn confirm("));
    assert!(files[Path::new("shortcuts.rs")].contains("IntoIterator"));
}

#[test]
fn widget_query_answers_bind_the_query_identifier_without_arguments() {
    let parsed = xtask::spec::snapshot::load(root()).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let source: String = files[Path::new("shortcuts.rs")]
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    for event in ["WidgetQuery", "SharedWidgetQuery"] {
        let target = format!("{event}.answer");
        let shortcut = parsed
            .overrides
            .shortcuts
            .get(&target)
            .unwrap_or_else(|| panic!("missing {target}"));
        assert_eq!(shortcut.method, "answerWidgetQuery");
        assert_eq!(shortcut.parameters, Vec::<String>::new());
        let implementation = source
            .split(&format!("implcrate::Ctx<paperplane_types::{event}>{{"))
            .nth(1)
            .unwrap();
        let implementation = implementation.split("implcrate::Ctx<").next().unwrap();
        assert!(implementation.contains("pubfnanswer(&self)->paperplane_client::Request<paperplane_client::AnswerWidgetQuery>{self.bot().answer_widget_query(self.id.clone())}"), "{event}");
    }
}

#[test]
fn optional_event_paths_cannot_supply_required_method_parameters() {
    let mut parsed = xtask::spec::snapshot::load(root()).unwrap();
    let overrides = Overrides::from_toml(
        r#"[shortcuts."Message.invalid"]
method = "answerCallbackQuery"
bindings = { callback_query_id = { field = "business_connection_id" } }
"#,
    )
    .unwrap()
    .resolve(&mut parsed.spec)
    .unwrap();
    let error = generate(&parsed.spec, &overrides).unwrap_err().to_string();
    assert!(error.contains("callback_query_id"), "{error}");
    assert!(error.contains("optional"), "{error}");
}

#[test]
fn promoted_optional_parameters_use_the_public_type_crate() {
    let mut parsed = xtask::spec::snapshot::load(root()).unwrap();
    let overrides = Overrides::from_toml(
        r#"[shortcuts."Message.formatted"]
method = "sendMessage"
parameters = ["parse_mode"]
bindings = { chat_id = { field = "chat.id" } }
"#,
    )
    .unwrap()
    .resolve(&mut parsed.spec)
    .unwrap();
    parsed.overrides.shortcuts = overrides.shortcuts;
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    assert!(files[Path::new("shortcuts.rs")].contains("paperplane_types::ParseMode"));
}

#[test]
fn shortcut_parameters_and_reply_settings_are_validated() {
    for (settings, expected) in [
        ("parameters = [\"absent\"]", "unknown parameter absent"),
        (
            "parameters = [\"text\", \"text\"]",
            "duplicate parameter text",
        ),
        (
            "parameters = [\"chat_id\"]\nbindings = { chat_id = { field = \"chat.id\" } }",
            "duplicate parameter chat_id",
        ),
        (
            "reply = true\nparameters = [\"reply_parameters\"]",
            "reply requires",
        ),
    ] {
        let mut parsed = xtask::spec::snapshot::load(root()).unwrap();
        let source =
            format!("[shortcuts.\"Message.invalid\"]\nmethod = \"sendMessage\"\n{settings}");
        let error = Overrides::from_toml(&source)
            .unwrap()
            .resolve(&mut parsed.spec)
            .unwrap_err()
            .to_string();
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn message_sends_and_inline_capable_edits_have_context_shortcuts() {
    let parsed = xtask::spec::snapshot::load(root()).unwrap();
    for method in &parsed.spec.methods {
        if method.name == "sendChecklist" || method.name == "editMessageChecklist" {
            continue;
        }
        let sends_message = method.name.starts_with("send")
            && method
                .params
                .iter()
                .any(|field| field.name == "reply_parameters");
        let edits_message =
            method.name.starts_with("editMessage") || method.name == "stopMessageLiveLocation";
        if !sends_message && !edits_message {
            continue;
        }
        for event in if sends_message {
            &["Message"][..]
        } else {
            &["Message", "CallbackQuery"][..]
        } {
            let shortcuts: Vec<_> = parsed
                .overrides
                .shortcuts
                .iter()
                .filter(|(target, shortcut)| {
                    target.starts_with(&format!("{event}.")) && shortcut.method == method.name
                })
                .map(|(_, shortcut)| shortcut)
                .collect();
            assert!(
                shortcuts.iter().any(|shortcut| !shortcut.reply),
                "{event}: {}",
                method.name
            );
            if sends_message {
                assert!(
                    shortcuts.iter().any(|shortcut| shortcut.reply),
                    "reply: {}",
                    method.name
                );
            }
        }
    }
}

#[test]
fn special_shortcuts_cover_checklists_guests_and_every_ephemeral_send_and_edit() {
    let parsed = xtask::spec::snapshot::load(root()).unwrap();
    for (event, name, method) in [
        ("Message", "answer_checklist", "sendChecklist"),
        ("Message", "reply_checklist", "sendChecklist"),
        ("Message", "edit_checklist", "editMessageChecklist"),
        ("CallbackQuery", "edit_checklist", "editMessageChecklist"),
        ("Message", "answer_guest", "answerGuestQuery"),
    ] {
        assert_eq!(
            parsed.overrides.shortcuts[&format!("{event}.{name}")].method,
            method
        );
    }
    for method in &parsed.spec.methods {
        let sends_ephemeral = method
            .params
            .iter()
            .any(|field| field.name == "ephemeral_message_parameters");
        if !sends_ephemeral && !method.name.contains("EphemeralMessage") {
            continue;
        }
        for event in ["Message", "CallbackQuery"] {
            assert!(
                parsed.overrides.shortcuts.iter().any(|(target, shortcut)| {
                    target.starts_with(&format!("{event}."))
                        && shortcut.method == method.name
                        && (!sends_ephemeral || target.contains("answer_ephemeral"))
                }),
                "{event}: {}",
                method.name
            );
        }
    }
}

#[test]
fn explicitly_fallible_shortcuts_check_required_optional_bindings() {
    let mut parsed = xtask::spec::snapshot::load(root()).unwrap();
    let overrides = Overrides::from_toml(
        r#"
[shortcuts."Message.guest"]
method = "answerGuestQuery"
fallible = true
bindings = { guest_query_id = { field = "guest_query_id" } }
"#,
    )
    .unwrap()
    .resolve(&mut parsed.spec)
    .unwrap();
    let files = generate(&parsed.spec, &overrides).unwrap();
    let source = &files[Path::new("shortcuts.rs")];
    assert!(source.contains("Result<"));
    assert!(source.contains("crate::Rejection::MissingField"));
    assert!(source.contains("Message.guest_query_id"));
    assert!(!source.contains("unwrap("));
}

#[test]
fn ephemeral_generation_rejects_incompatible_event_method_and_conflicting_parameters() {
    for (event, method, extra) in [
        ("InlineQuery", "sendMessage", ""),
        ("Message", "sendDice", ""),
        (
            "Message",
            "sendMessage",
            "parameters = [\"ephemeral_message_parameters\"]",
        ),
        (
            "Message",
            "sendMessage",
            "bindings = { ephemeral_message_parameters = { field = \"chat\" } }",
        ),
    ] {
        let mut parsed = xtask::spec::snapshot::load(root()).unwrap();
        let source = format!(
            "[shortcuts.\"{event}.invalid\"]\nmethod = \"{method}\"\nephemeral = true\nfallible = true\n{extra}"
        );
        let error = Overrides::from_toml(&source)
            .unwrap()
            .resolve(&mut parsed.spec)
            .unwrap_err()
            .to_string();
        assert!(error.contains("ephemeral requires"), "{error}");
    }
}
