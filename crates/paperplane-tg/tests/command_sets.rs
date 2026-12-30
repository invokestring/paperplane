#![cfg(feature = "macros")]

use std::future::pending;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use paperplane::client::{
    DeleteWebhook, GetMe, HttpRequest, SetMyCommands, Transport, TransportFuture,
};
use paperplane::prelude::*;
use paperplane_test::{MockResponse, MockTransport, fake};
use serde_json::json;
use tokio::sync::Notify;

#[derive(Debug, Clone, BotCommands)]
enum Menu {
    #[command(
        description = "begin",
        description_for(language_code = "ru", text = "начать"),
        description_for(scope = "all_private_chats", text = "private begin")
    )]
    Start,
    #[command(
        description = "help",
        description_for(language_code = "ru", text = "помощь")
    )]
    Help,
    #[command(description_for(
        scope = "all_private_chats",
        language_code = "ru",
        text = "личный кабинет"
    ))]
    Profile,
    #[command(description_for(scope = "all_chat_administrators", text = "moderate"))]
    Admin,
    #[command(hidden, description_for(language_code = "en", text = "secret"))]
    Internal,
}

#[test]
fn localized_scoped_menus_keep_explicit_membership_order_and_help() {
    let sets = Menu::command_sets();
    assert_eq!(sets.len(), 5);
    assert_eq!(sets[0].commands, Menu::commands());
    assert_eq!(sets[0].scope, None);
    assert_eq!(sets[0].language_code, None);
    assert_eq!(sets[0].help_text(), "/start — begin\n/help — help");
    assert_eq!(sets[1].scope, None);
    assert_eq!(sets[1].language_code.as_deref(), Some("ru"));
    assert_eq!(sets[1].help_text(), "/start — начать\n/help — помощь");
    assert!(matches!(
        sets[2].scope,
        Some(BotCommandScope::AllPrivateChats(_))
    ));
    assert_eq!(sets[2].language_code, None);
    assert_eq!(sets[2].help_text(), "/start — private begin");
    assert_eq!(sets[3].scope, sets[2].scope);
    assert_eq!(sets[3].language_code.as_deref(), Some("ru"));
    assert_eq!(sets[3].help_text(), "/profile — личный кабинет");
    assert!(matches!(
        sets[4].scope,
        Some(BotCommandScope::AllChatAdministrators(_))
    ));
    assert_eq!(sets[4].help_text(), "/admin — moderate");
    assert!(
        sets.iter()
            .flat_map(|set| &set.commands)
            .all(|command| command.command != "internal")
    );
    assert_eq!(Menu::help_text(), "/start — begin\n/help — help");
    assert!(matches!(
        Menu::parse(
            &CommandMatch {
                prefix: '/',
                name: "admin".into(),
                mention: None,
                args: String::new()
            },
            false
        )
        .unwrap(),
        Some(Menu::Admin)
    ));
}

#[test]
fn every_known_scope_keeps_numeric_and_username_recipients() {
    #[derive(Debug, Clone, BotCommands)]
    enum Scopes {
        #[command(
            description = "default",
            description_for(scope = "all_private_chats", text = "private"),
            description_for(scope = "all_group_chats", text = "groups"),
            description_for(scope = "all_chat_administrators", text = "administrators"),
            description_for(scope = "chat", chat_id = "-100", text = "chat"),
            description_for(
                scope = "chat_administrators",
                chat_id = "@group",
                text = "chat administrators"
            ),
            description_for(
                scope = "chat_member",
                chat_id = "-101",
                user_id = 42,
                text = "member"
            )
        )]
        Start,
    }

    let sets = Scopes::command_sets();
    assert_eq!(sets.len(), 7);
    let scopes = sets
        .iter()
        .filter_map(|set| set.scope.as_ref())
        .map(|scope| serde_json::to_value(scope).unwrap())
        .collect::<Vec<_>>();
    assert!(scopes.contains(&json!({"type":"chat","chat_id":-100})));
    assert!(scopes.contains(&json!({"type":"chat_administrators","chat_id":"@group"})));
    assert!(scopes.contains(&json!({"type":"chat_member","chat_id":-101,"user_id":42})));
    assert!(scopes.contains(&json!({"type":"all_private_chats"})));
    assert!(scopes.contains(&json!({"type":"all_group_chats"})));
    assert!(scopes.contains(&json!({"type":"all_chat_administrators"})));
}

#[test]
fn manual_commands_keep_a_default_publication_and_empty_menus_clear_the_default() {
    struct Manual;

    impl BotCommands for Manual {
        fn parse(_: &CommandMatch, _: bool) -> std::result::Result<Option<Self>, HandlerError> {
            Ok(None)
        }
        fn commands() -> Vec<BotCommand> {
            vec![BotCommand::new("manual", "manual description")]
        }
    }

    #[derive(Clone, BotCommands)]
    enum Hidden {
        #[command(hidden)]
        Secret,
    }

    assert_eq!(
        Manual::command_sets(),
        vec![CommandSet::new(Manual::commands())]
    );
    assert_eq!(Hidden::command_sets(), vec![CommandSet::new([])]);
}

#[derive(Debug)]
struct AwaitRequest {
    inner: MockTransport,
    waiting: Arc<Notify>,
    method: &'static str,
    ready_requests: usize,
    requests: AtomicUsize,
}

impl Transport for AwaitRequest {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        if request.method == self.method
            && self.requests.fetch_add(1, Ordering::SeqCst) >= self.ready_requests
        {
            Box::pin(async {
                self.waiting.notify_one();
                pending().await
            })
        } else {
            self.inner.send(request)
        }
    }
}

fn responses() -> Vec<MockResponse> {
    let user = fake::user().id(UserId(42)).is_bot(true).build();
    std::iter::once(MockResponse::ok::<GetMe>(&user).unwrap())
        .chain(
            Menu::command_sets()
                .iter()
                .map(|_| MockResponse::ok::<SetMyCommands>(&true).unwrap()),
        )
        .collect()
}

#[tokio::test]
async fn derived_sets_are_published_as_real_bot_requests_before_startup() {
    let polling = Arc::new(Notify::new());
    let mut responses = responses();
    responses.push(MockResponse::ok::<DeleteWebhook>(&true).unwrap());
    let inner = MockTransport::new(responses);
    let journal = inner.journal();
    let transport = AwaitRequest {
        inner,
        waiting: Arc::clone(&polling),
        method: "getUpdates",
        ready_requests: 0,
        requests: AtomicUsize::new(0),
    };
    let bot = Bot::with_transport("42:menu-secret".parse().unwrap(), transport).build();
    let started = Arc::new(AtomicBool::new(false));
    let observed = Arc::clone(&started);
    let startup_journal = journal.clone();
    let router = Router::new().on_startup(move || {
        let observed = Arc::clone(&observed);
        let startup_journal = startup_journal.clone();
        async move {
            assert_eq!(
                startup_journal.snapshot().unwrap().len(),
                1 + Menu::command_sets().len()
            );
            observed.store(true, Ordering::SeqCst);
            Ok(()) as HandlerResult
        }
    });
    Dispatcher::new(router)
        .publish_commands::<Menu>()
        .run_polling_until(bot, polling.notified())
        .await
        .unwrap();
    assert!(started.load(Ordering::SeqCst));
    journal.expect::<GetMe>();
    for set in Menu::command_sets() {
        let request = journal.expect::<SetMyCommands>();
        assert_eq!(request.commands, set.commands);
        assert_eq!(request.scope, set.scope);
        assert_eq!(request.language_code, set.language_code);
    }
    journal.expect::<DeleteWebhook>();
    assert_eq!(journal.remaining_requests().unwrap(), 0);
}

#[tokio::test]
async fn a_failed_later_publication_stops_before_startup_and_other_sets() {
    let mut responses = responses();
    responses.truncate(2);
    responses.push(MockResponse::ok::<SetMyCommands>(&false).unwrap());
    let transport = MockTransport::new(responses);
    let journal = transport.journal();
    let bot = Bot::with_transport("42:menu-secret".parse().unwrap(), transport).build();
    let started = Arc::new(AtomicBool::new(false));
    let observed = Arc::clone(&started);
    let router = Router::new().on_startup(move || {
        let observed = Arc::clone(&observed);
        async move {
            observed.store(true, Ordering::SeqCst);
            Ok(()) as HandlerResult
        }
    });
    let error = Dispatcher::new(router)
        .publish_commands::<Menu>()
        .run_polling(bot)
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        DispatcherError::CommandsNotPublished { .. }
    ));
    assert!(!started.load(Ordering::SeqCst));
    journal.expect::<GetMe>();
    journal.expect::<SetMyCommands>();
    journal.expect::<SetMyCommands>();
    assert_eq!(journal.remaining_requests().unwrap(), 0);
}

#[tokio::test]
async fn shutdown_cancels_a_pending_publication_before_other_sets_or_startup() {
    let mut responses = responses();
    responses.truncate(2);
    let inner = MockTransport::new(responses);
    let journal = inner.journal();
    let waiting = Arc::new(Notify::new());
    let transport = AwaitRequest {
        inner,
        waiting: Arc::clone(&waiting),
        method: "setMyCommands",
        ready_requests: 1,
        requests: AtomicUsize::new(0),
    };
    let bot = Bot::with_transport("42:menu-secret".parse().unwrap(), transport).build();
    let started = Arc::new(AtomicBool::new(false));
    let observed = Arc::clone(&started);
    let router = Router::new().on_startup(move || {
        let observed = Arc::clone(&observed);
        async move {
            observed.store(true, Ordering::SeqCst);
            Ok(()) as HandlerResult
        }
    });
    Dispatcher::new(router)
        .publish_commands::<Menu>()
        .run_polling_until(bot, waiting.notified())
        .await
        .unwrap();
    assert!(!started.load(Ordering::SeqCst));
    journal.expect::<GetMe>();
    assert_eq!(journal.expect::<SetMyCommands>().commands, Menu::commands());
    assert_eq!(journal.remaining_requests().unwrap(), 0);
}
