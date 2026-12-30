#![cfg(feature = "macros")]

use std::num::ParseIntError;
use std::sync::{Arc, Mutex};

use paperplane::prelude::*;
use paperplane_test::{MockTransport, fake};

#[derive(Debug, Clone, PartialEq, Eq, BotCommands)]
#[commands(rename_all = "lowercase")]
enum Action {
    #[command(description = "begin", aliases("go", "begin"))]
    Start,
    #[command(description = "mute a user")]
    Mute { username: String, minutes: u32 },
    #[command(description = "record text", rename = "note")]
    SaveText(u64, #[command(rest)] String),
    #[command(description = "internal", hidden, aliases("secret"))]
    Internal,
}

fn matched(name: &str, args: &str) -> CommandMatch {
    CommandMatch {
        prefix: '/',
        name: name.into(),
        mention: None,
        args: args.into(),
    }
}

#[test]
fn named_and_tuple_arguments_aliases_and_raw_rest_are_parsed() {
    assert_eq!(
        Action::parse(&matched("mute", "\"Иван Петров\" 30"), false).unwrap(),
        Some(Action::Mute {
            username: "Иван Петров".into(),
            minutes: 30
        })
    );
    assert_eq!(
        Action::parse(&matched("note", "7 don't remove \"quotes\"  "), false).unwrap(),
        Some(Action::SaveText(7, "don't remove \"quotes\"  ".into()))
    );
    assert_eq!(
        Action::parse(&matched("BEGIN", ""), true).unwrap(),
        Some(Action::Start)
    );
    assert_eq!(
        Action::parse(&matched("secret", ""), false).unwrap(),
        Some(Action::Internal)
    );
    assert_eq!(
        Action::parse(&matched("unknown", "\"unclosed"), false).unwrap(),
        None
    );
}

#[test]
fn only_visible_canonical_names_are_published_and_shown_in_help() {
    assert_eq!(
        Action::commands()
            .iter()
            .map(|item| item.command.as_str())
            .collect::<Vec<_>>(),
        ["start", "mute", "note"]
    );
    assert_eq!(
        Action::help_text(),
        "/start — begin\n/mute — mute a user\n/note — record text"
    );
}

#[test]
fn parse_errors_keep_the_field_and_integer_source() {
    let error = Action::parse(&matched("mute", "user not-a-number"), false).unwrap_err();
    let error = error.downcast_ref::<CommandParseError>().unwrap();
    assert!(matches!(
        error,
        CommandParseError::InvalidArgument {
            argument: "minutes",
            ..
        }
    ));
    assert!(
        std::error::Error::source(error)
            .unwrap()
            .downcast_ref::<ParseIntError>()
            .is_some()
    );
    for args in ["", "user", "user 12 extra", "\"unterminated"] {
        assert!(
            Action::parse(&matched("mute", args), false).is_err(),
            "{args}"
        );
    }
}

#[tokio::test]
async fn structured_commands_flow_through_the_real_filter_and_handler() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let observed = Arc::clone(&seen);
    let router = Router::new().message(
        commands::<Action>().ignore_case(true),
        move |action: Action| {
            let observed = Arc::clone(&observed);
            async move {
                observed.lock().unwrap().push(action);
                Ok(()) as HandlerResult
            }
        },
    );
    let bot =
        Bot::with_transport("42:command-secret".parse().unwrap(), MockTransport::new([])).build();
    let dispatcher = Dispatcher::new(router);
    assert_eq!(
        dispatcher
            .feed(
                bot.clone(),
                fake::message().text("/MUTE \"Иван Петров\" 30").update(1)
            )
            .await
            .unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        dispatcher
            .feed(bot, fake::message().text("/secret").update(2))
            .await
            .unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        *seen.lock().unwrap(),
        [
            Action::Mute {
                username: "Иван Петров".into(),
                minutes: 30
            },
            Action::Internal
        ]
    );
}

#[tokio::test]
async fn large_arguments_are_parsed_once_and_extracted_with_a_small_future() {
    use std::str::FromStr;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static PARSES: AtomicUsize = AtomicUsize::new(0);

    #[derive(Debug, Clone)]
    struct Payload([u8; 4096]);

    impl FromStr for Payload {
        type Err = String;

        fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
            PARSES.fetch_add(1, Ordering::SeqCst);
            if value == "payload" {
                Ok(Self([7; 4096]))
            } else {
                Err("expected payload".into())
            }
        }
    }

    #[derive(Debug, Clone, BotCommands)]
    enum Large {
        #[command(description = "receive a payload")]
        Receive(Payload),
    }

    let router = Router::new().message(
        commands::<Large>(),
        |first: Large, second: Large| async move {
            let Large::Receive(first) = first;
            let Large::Receive(second) = second;
            assert_eq!(first.0, [7; 4096]);
            assert_eq!(second.0, first.0);
            Ok(()) as HandlerResult
        },
    );
    let bot =
        Bot::with_transport("42:command-secret".parse().unwrap(), MockTransport::new([])).build();
    assert_eq!(
        Dispatcher::new(router)
            .feed(
                bot.clone(),
                fake::message().text("/receive payload").update(1)
            )
            .await
            .unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(PARSES.load(Ordering::SeqCst), 1);
    let mut context = Context::new(bot, fake::message().update(2));
    context
        .extensions_mut()
        .insert(Large::Receive(Payload([7; 4096])));
    let future = Large::from_context(&context);
    assert!(std::mem::size_of_val(&future) <= 128);
    assert!(matches!(future.await.unwrap(), Large::Receive(_)));
    assert_eq!(PARSES.load(Ordering::SeqCst), 1);
    let error = Large::parse(&matched("receive", "invalid"), false).unwrap_err();
    assert!(
        std::error::Error::source(error.downcast_ref::<CommandParseError>().unwrap())
            .unwrap()
            .to_string()
            .contains("expected payload")
    );
}

#[test]
fn lowercase_and_hidden_without_description_work_for_empty_variant_shapes() {
    #[derive(Debug, Clone, PartialEq, Eq, BotCommands)]
    #[commands(rename_all = "lowercase")]
    enum Shapes {
        #[command(description = "empty tuple")]
        EmptyTuple(),
        #[command(description = "empty named")]
        EmptyNamed {},
        #[command(hidden)]
        Hidden,
    }

    assert_eq!(
        Shapes::parse(&matched("emptytuple", ""), false).unwrap(),
        Some(Shapes::EmptyTuple())
    );
    assert_eq!(
        Shapes::parse(&matched("emptynamed", ""), false).unwrap(),
        Some(Shapes::EmptyNamed {})
    );
    assert_eq!(
        Shapes::parse(&matched("hidden", ""), false).unwrap(),
        Some(Shapes::Hidden)
    );
    assert_eq!(Shapes::commands().len(), 2);
}
