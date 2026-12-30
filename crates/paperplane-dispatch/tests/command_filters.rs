use std::future::Future;

use paperplane_client::Bot;
use paperplane_dispatch::filters::{command, commands, deep_link};
use paperplane_dispatch::{
    BotCommands, BotUser, CommandMatch, Context, DeepLink, DeepLinkKind, Filter, FilterOutcome,
    FilterResult, FromContext, Handler, HandlerError, HandlerResult, Rejection,
};
use paperplane_test::MockTransport;
use paperplane_types::{BotCommand, Message, UpdateKind};
use serde_json::json;

fn context(text: &str) -> Context {
    context_in_chat(text, "private")
}

fn context_in_chat(text: &str, chat_kind: &str) -> Context {
    let bot =
        Bot::with_transport("42:command-secret".parse().unwrap(), MockTransport::new([])).build();
    Context::new(
        bot,
        serde_json::from_value(json!({
            "update_id":1,"message":{"message_id":1,"date":1,
        "chat":{"id":7,"type":chat_kind},"text":text}
        }))
        .unwrap(),
    )
}

fn bot_user(id: i64, username: Option<&str>) -> BotUser {
    BotUser(
        serde_json::from_value(
            json!({"id":id,"is_bot":true,"first_name":"bot","username":username}),
        )
        .unwrap(),
    )
}

fn message(context: &Context) -> &Message {
    let UpdateKind::Message(message) = &context.update().kind else {
        panic!("expected message")
    };
    message
}

async fn check(filter: impl Filter<Message>, text: &str) -> FilterResult {
    let context = context(text);
    filter.check(message(&context), &context).await
}

fn matched(outcome: FilterOutcome) -> paperplane_dispatch::Extensions {
    let FilterOutcome::Matched(data) = outcome else {
        panic!("expected match")
    };
    data
}

#[tokio::test]
async fn commands_match_exact_names_and_preserve_the_argument_remainder() {
    let data = matched(
        check(command("start"), "/start  \t\"hello world\"  🦀  ")
            .await
            .unwrap(),
    );
    let parsed = data.get::<CommandMatch>().unwrap();
    assert_eq!(parsed.prefix, '/');
    assert_eq!(parsed.name, "start");
    assert_eq!(parsed.mention, None);
    assert_eq!(parsed.args, "\"hello world\"  🦀  ");
    for text in [
        "start",
        " /start",
        "/starter",
        "/start@",
        "/start@@bot",
        "/",
        "/старт",
        "/start-extra",
    ] {
        assert!(
            matches!(
                check(command("start"), text).await.unwrap(),
                FilterOutcome::Rejected
            ),
            "{text}"
        );
    }
    assert_eq!(
        matched(check(command("start"), "/start").await.unwrap())
            .get::<CommandMatch>()
            .unwrap()
            .args,
        ""
    );
}

#[tokio::test]
async fn command_prefixes_and_case_are_explicit_and_unicode_prefixes_are_supported() {
    assert!(matches!(
        check(command("start"), "/START").await.unwrap(),
        FilterOutcome::Rejected
    ));
    assert!(matches!(
        check(command("start").ignore_case(true), "/START")
            .await
            .unwrap(),
        FilterOutcome::Matched(_)
    ));
    assert!(matches!(
        check(command("start").prefixes(['!']), "/start")
            .await
            .unwrap(),
        FilterOutcome::Rejected
    ));
    let data = matched(
        check(command("start").prefixes(['!', '🦀']), "🦀start\narg")
            .await
            .unwrap(),
    );
    assert_eq!(data.get::<CommandMatch>().unwrap().prefix, '🦀');
    assert_eq!(data.get::<CommandMatch>().unwrap().args, "arg");
    assert!(matches!(
        check(command("start").prefixes([]), "/start")
            .await
            .unwrap(),
        FilterOutcome::Rejected
    ));
}

#[tokio::test]
async fn addressed_commands_use_the_current_bot_username_without_network_requests() {
    let mut context = context("/start@PaPeRpLaNe_BoT arg");
    context
        .extensions_mut()
        .insert(bot_user(42, Some("paperplane_bot")));
    let transport_context = context.clone();
    let data = matched(
        command("start")
            .check(message(&context), &context)
            .await
            .unwrap(),
    );
    assert_eq!(
        data.get::<CommandMatch>().unwrap().mention.as_deref(),
        Some("PaPeRpLaNe_BoT")
    );
    let mut other = self::context("/start@other_bot");
    other
        .extensions_mut()
        .insert(bot_user(42, Some("paperplane_bot")));
    assert!(matches!(
        command("start")
            .check(message(&other), &other)
            .await
            .unwrap(),
        FilterOutcome::Rejected
    ));
    assert!(
        transport_context
            .extensions()
            .get::<CommandMatch>()
            .is_none()
    );
}

#[tokio::test]
async fn addressed_commands_accept_active_usernames_and_respect_an_explicit_target() {
    let mut context = context("/start@SeCoNd_Ai");
    context.extensions_mut().insert(BotUser(
        serde_json::from_value(json!({
            "id":42, "is_bot":true, "first_name":"bot", "username":"primary_bot",
            "active_usernames":["primary_bot", "second_ai"]
        }))
        .unwrap(),
    ));
    let data = matched(
        command("start")
            .check(message(&context), &context)
            .await
            .unwrap(),
    );
    assert_eq!(
        data.get::<CommandMatch>().unwrap().mention.as_deref(),
        Some("SeCoNd_Ai")
    );
    assert!(matches!(
        command("start")
            .bot_username("primary_bot")
            .check(message(&context), &context)
            .await
            .unwrap(),
        FilterOutcome::Rejected
    ));
}

#[tokio::test]
async fn missing_or_wrong_bot_metadata_does_not_guess_the_mention_target() {
    let mut context = context("/start@paperplane_bot");
    let error = command("start")
        .check(message(&context), &context)
        .await
        .unwrap_err();
    assert!(matches!(
        error.downcast_ref::<Rejection>(),
        Some(Rejection::MissingData { .. })
    ));
    context
        .extensions_mut()
        .insert(bot_user(99, Some("paperplane_bot")));
    assert!(
        command("start")
            .check(message(&context), &context)
            .await
            .is_err()
    );
    context.extensions_mut().insert(bot_user(42, None));
    assert!(matches!(
        command("start")
            .check(message(&context), &context)
            .await
            .unwrap(),
        FilterOutcome::Rejected
    ));
    assert!(matches!(
        check(
            command("start").bot_username("paperplane_bot"),
            "/start@PAPERPLANE_BOT"
        )
        .await
        .unwrap(),
        FilterOutcome::Matched(_)
    ));
    assert!(matches!(
        check(command("start").ignore_mention(true), "/start@other_bot")
            .await
            .unwrap(),
        FilterOutcome::Matched(_)
    ));
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum TestCommand {
    Start,
    Number(u32),
}

impl BotCommands for TestCommand {
    fn parse(command: &CommandMatch, ignore_case: bool) -> Result<Option<Self>, HandlerError> {
        let name = if ignore_case {
            command.name.to_ascii_lowercase()
        } else {
            command.name.clone()
        };
        match name.as_str() {
            "start" if command.args.is_empty() => Ok(Some(Self::Start)),
            "number" => Ok(Some(Self::Number(command.args.parse()?))),
            _ => Ok(None),
        }
    }

    fn commands() -> Vec<BotCommand> {
        vec![
            BotCommand::new("start", "begin"),
            BotCommand::new("number", "read a number"),
        ]
    }
}

impl FromContext for TestCommand {
    fn from_context(context: &Context) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(context.extensions().get::<Self>().cloned().ok_or(
            Rejection::MissingField {
                field: "test command",
            },
        ))
    }
}

#[tokio::test]
async fn typed_commands_provide_the_parsed_value_and_command_match_to_a_handler() {
    let mut context = context("!NUMBER 42");
    let filter = commands::<TestCommand>().prefixes(['!']).ignore_case(true);
    let data = matched(filter.check(message(&context), &context).await.unwrap());
    assert_eq!(data.get::<TestCommand>(), Some(&TestCommand::Number(42)));
    assert_eq!(data.get::<CommandMatch>().unwrap().name, "NUMBER");
    context.extensions_mut().extend(data);
    let handler = (|command: TestCommand, parsed: CommandMatch| async move {
        assert_eq!(command, TestCommand::Number(42));
        assert_eq!(parsed.args, "42");
        Ok(()) as HandlerResult
    })
    .erase();
    handler.call(context).await.unwrap();
    assert_eq!(
        TestCommand::help_text(),
        "/start — begin\n/number — read a number"
    );
}

#[tokio::test]
async fn typed_parse_errors_preserve_their_source_and_unknown_names_reject() {
    let error = check(commands::<TestCommand>(), "/number nope")
        .await
        .unwrap_err();
    assert!(error.downcast_ref::<std::num::ParseIntError>().is_some());
    assert!(matches!(
        check(commands::<TestCommand>(), "/unknown").await.unwrap(),
        FilterOutcome::Rejected
    ));
    assert!(matches!(
        check(commands::<TestCommand>(), "/START").await.unwrap(),
        FilterOutcome::Rejected
    ));
    assert_eq!(
        matched(check(commands::<TestCommand>(), "/start").await.unwrap()).get::<TestCommand>(),
        Some(&TestCommand::Start)
    );
}

#[tokio::test]
async fn command_extractors_report_absence_without_reparsing_the_update() {
    let context = context("/start token");
    assert!(matches!(
        CommandMatch::from_context(&context).await,
        Err(Rejection::MissingField { field: "command" })
    ));
    assert_eq!(
        Option::<CommandMatch>::from_context(&context)
            .await
            .unwrap(),
        None
    );
    assert_eq!(
        Option::<DeepLink>::from_context(&context).await.unwrap(),
        None
    );
}

#[tokio::test]
async fn deep_links_accept_only_start_commands_with_a_valid_payload_and_keep_the_kind() {
    for (text, chat_kind, kind) in [
        ("/start abc_DEF-123", "private", DeepLinkKind::Start),
        (
            "/start@paperplane_bot invite",
            "group",
            DeepLinkKind::StartGroup,
        ),
        (
            "/start@paperplane_bot invite",
            "supergroup",
            DeepLinkKind::StartGroup,
        ),
    ] {
        let context = context_in_chat(text, chat_kind);
        let data = matched(
            deep_link()
                .bot_username("paperplane_bot")
                .check(message(&context), &context)
                .await
                .unwrap(),
        );
        let link = data.get::<DeepLink>().unwrap();
        assert_eq!(link.kind, kind);
        assert_eq!(link.payload, text.split_once(' ').unwrap().1);
        assert!(data.get::<CommandMatch>().is_some());
    }
    for text in [
        "/start",
        "/start ",
        "/help token",
        "/startgroup token",
        "/start a b",
        "/start 🦀",
        "/start a=",
        "/start a/",
        "/start a+",
    ] {
        assert!(
            matches!(
                check(deep_link(), text).await.unwrap(),
                FilterOutcome::Rejected
            ),
            "{text}"
        );
    }
    let valid = format!("/start {}", "a".repeat(64));
    assert_eq!(
        matched(check(deep_link(), &valid).await.unwrap())
            .get::<DeepLink>()
            .unwrap()
            .payload
            .len(),
        64
    );
    let invalid = format!("/start {}", "a".repeat(65));
    assert!(matches!(
        check(deep_link(), &invalid).await.unwrap(),
        FilterOutcome::Rejected
    ));
}

#[tokio::test]
async fn command_names_respect_the_telegram_length_limit() {
    let valid = "a".repeat(32);
    assert!(matches!(
        check(command(&valid), &format!("/{valid}")).await.unwrap(),
        FilterOutcome::Matched(_)
    ));
    let invalid = "a".repeat(33);
    assert!(matches!(
        check(command(&invalid), &format!("/{invalid}"))
            .await
            .unwrap(),
        FilterOutcome::Rejected
    ));
}

#[tokio::test]
async fn deep_links_do_not_infer_a_start_destination_from_channels_or_unknown_chat_types() {
    for kind in ["channel", "future_chat"] {
        let context = context_in_chat("/start token", kind);
        assert!(matches!(
            deep_link()
                .check(message(&context), &context)
                .await
                .unwrap(),
            FilterOutcome::Rejected
        ));
    }
}

#[tokio::test]
async fn deep_link_extraction_uses_matched_data_and_respects_addressing() {
    let mut context = context("/START@PAPERPLANE_BOT token");
    let filter = deep_link().ignore_case(true).bot_username("paperplane_bot");
    let data = matched(filter.check(message(&context), &context).await.unwrap());
    context.extensions_mut().extend(data);
    assert_eq!(
        DeepLink::from_context(&context).await.unwrap().payload,
        "token"
    );
    assert!(matches!(
        check(
            deep_link().bot_username("paperplane_bot"),
            "/start@other_bot token"
        )
        .await
        .unwrap(),
        FilterOutcome::Rejected
    ));
}
