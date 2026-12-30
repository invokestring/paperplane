#![cfg(feature = "macros")]

use std::sync::{Arc, Mutex};

use paperplane::prelude::*;
use paperplane_test::{MockTransport, fake};

#[derive(Debug, Clone, PartialEq, Eq, BotCommands)]
enum Menu {
    #[command(description = "запустить бота")]
    Start,
    #[command(description = "список команд")]
    HelpNow,
}

fn command(name: &str, args: &str) -> CommandMatch {
    CommandMatch {
        prefix: '/',
        name: name.into(),
        mention: None,
        args: args.into(),
    }
}

#[test]
fn derived_commands_expose_real_metadata_and_parse_known_names() {
    let metadata = Menu::commands();
    assert_eq!(metadata.len(), 2);
    assert_eq!(metadata[0].command, "start");
    assert_eq!(metadata[0].description, "запустить бота");
    assert_eq!(metadata[1].command, "help_now");
    assert_eq!(
        Menu::help_text(),
        "/start — запустить бота\n/help_now — список команд"
    );
    assert_eq!(
        Menu::parse(&command("start", ""), false).unwrap(),
        Some(Menu::Start)
    );
    assert_eq!(Menu::parse(&command("HELP_NOW", ""), false).unwrap(), None);
    assert_eq!(
        Menu::parse(&command("HELP_NOW", ""), true).unwrap(),
        Some(Menu::HelpNow)
    );
    assert_eq!(Menu::parse(&command("unknown", ""), false).unwrap(), None);
    assert!(Menu::parse(&command("start", "extra"), false).is_err());
}

#[tokio::test]
async fn derived_command_is_extracted_from_the_real_typed_filter_data() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let observed = Arc::clone(&seen);
    let router = Router::new().message(commands::<Menu>().ignore_case(true), move |menu: Menu| {
        let observed = Arc::clone(&observed);
        async move {
            observed.lock().unwrap().push(menu);
            Ok(()) as HandlerResult
        }
    });
    let transport = MockTransport::new([]);
    let bot = Bot::with_transport("42:derive-secret".parse().unwrap(), transport.clone()).build();
    let dispatcher = Dispatcher::new(router);
    assert_eq!(
        dispatcher
            .feed(bot.clone(), fake::message().text("/HELP_NOW").update(1))
            .await
            .unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        dispatcher
            .feed(bot, fake::message().text("/unknown").update(2))
            .await
            .unwrap(),
        RouteOutcome::Unhandled
    );
    assert_eq!(*seen.lock().unwrap(), [Menu::HelpNow]);
    assert_eq!(transport.journal().snapshot().unwrap(), []);
}

#[tokio::test]
async fn derived_extractor_rejects_missing_data_and_keeps_a_small_future() {
    let bot =
        Bot::with_transport("42:derive-secret".parse().unwrap(), MockTransport::new([])).build();
    let context = Context::new(bot, fake::message().update(1));
    let future = Menu::from_context(&context);
    assert!(std::mem::size_of_val(&future) <= 128);
    assert!(matches!(
        future.await,
        Err(Rejection::MissingField {
            field: "typed command"
        })
    ));
}
