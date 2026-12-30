use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use paperplane_dispatch::{Dispatcher, Router};
use paperplane_types::UserId;

const REPLACED: &str = "first-registration";
const WINNER: &str = "second-registration";

#[derive(Clone)]
struct Logs(Arc<Mutex<Vec<u8>>>);

impl Write for Logs {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.lock().unwrap().flush()
    }
}

fn captured(configure: impl FnOnce()) -> String {
    let logs = Logs(Arc::new(Mutex::new(Vec::new())));
    let writer = logs.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .without_time()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, configure);
    String::from_utf8(logs.0.lock().unwrap().clone()).unwrap()
}

#[test]
fn replacing_dispatcher_data_of_the_same_type_is_reported_without_the_value() {
    let logs = captured(|| {
        let _dispatcher = Dispatcher::new(Router::new())
            .data(REPLACED.to_owned())
            .data(WINNER.to_owned());
    });
    assert!(logs.contains("WARN"), "{logs}");
    assert!(logs.contains("has been replaced"), "{logs}");
    assert!(
        logs.contains("data_type=\"alloc::string::String\""),
        "{logs}"
    );
    assert!(!logs.contains("registration"), "{logs}");
}

#[test]
fn replacing_bot_data_of_the_same_type_names_the_bot_without_the_value() {
    let logs = captured(|| {
        let _dispatcher = Dispatcher::new(Router::new())
            .bot_data(UserId(42), REPLACED.to_owned())
            .bot_data(UserId(42), WINNER.to_owned());
    });
    assert!(logs.contains("WARN"), "{logs}");
    assert!(logs.contains("bot_id=42"), "{logs}");
    assert!(
        logs.contains("data_type=\"alloc::string::String\""),
        "{logs}"
    );
    assert!(!logs.contains("registration"), "{logs}");
}

#[test]
fn registering_distinct_types_and_distinct_bots_stays_quiet() {
    let logs = captured(|| {
        let _dispatcher = Dispatcher::new(Router::new())
            .data(REPLACED.to_owned())
            .data(7u32)
            .bot_data(UserId(42), WINNER.to_owned())
            .bot_data(UserId(43), WINNER.to_owned());
    });
    assert!(logs.is_empty(), "{logs}");
}

#[tokio::test]
async fn shutdown_requested_resolves_once_the_shutdown_is_asked_for() {
    let dispatcher = Dispatcher::new(Router::new());
    let requested = dispatcher.shutdown_requested();
    dispatcher.shutdown();
    requested.await;
}

#[tokio::test]
async fn shutdown_on_signal_resolves_on_an_explicit_shutdown_too() {
    let dispatcher = Dispatcher::new(Router::new());
    let signalled = tokio::spawn(dispatcher.shutdown_on_signal());
    dispatcher.shutdown();
    signalled.await.unwrap();
}

#[cfg(feature = "webhook")]
mod webhook {
    use paperplane_client::Bot;
    use paperplane_dispatch::{Dispatcher, DispatcherError, Router, Webhook, WebhookError};
    use paperplane_test::MockTransport;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn serving_a_dispatcher_that_is_shutting_down_reports_the_refusal() {
        let bot = Bot::with_transport(
            "42:webhook-shutdown-secret".parse().unwrap(),
            MockTransport::new([]),
        )
        .build();
        let router = Router::new().on_startup(|| async { panic!("startup must not run") });
        let dispatcher = Dispatcher::new(router);
        dispatcher.shutdown();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let error = dispatcher
            .serve_webhook(
                bot,
                Webhook::new("https://bot.example.com/hook"),
                listener,
                std::future::pending(),
            )
            .await
            .unwrap_err();
        assert!(
            matches!(
                error,
                WebhookError::Dispatcher {
                    source: DispatcherError::ShuttingDown
                }
            ),
            "{error:?}"
        );
    }
}
