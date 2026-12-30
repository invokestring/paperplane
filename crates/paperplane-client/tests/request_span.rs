use std::future::IntoFuture;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use paperplane_client::{Bot, SendMessage};
use paperplane_test::{MockResponse, MockTransport};
use paperplane_types::{ChatId, Message};
use serde_json::json;
use tracing::instrument::WithSubscriber;
use tracing_subscriber::fmt::format::FmtSpan;

const TOKEN: &str = "42:request-span-secret";

#[derive(Clone)]
struct Output(Arc<Mutex<Vec<u8>>>);

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn sent() -> MockResponse {
    let message: Message = serde_json::from_value(
        json!({"message_id": 1, "date": 1, "chat": {"id": 7, "type": "private"}}),
    )
    .unwrap();
    MockResponse::ok::<SendMessage>(&message).unwrap()
}

#[tokio::test(start_paused = true)]
async fn every_request_runs_in_a_span_named_after_its_method_that_covers_its_retries() {
    let flood = MockResponse::json::<SendMessage>(
        429,
        &json!({
            "ok": false,
            "error_code": 429,
            "description": "Too Many Requests: retry after 1",
            "parameters": {"retry_after": 1}
        }),
    )
    .unwrap();
    let bot =
        Bot::with_transport(TOKEN.parse().unwrap(), MockTransport::new([flood, sent()])).build();
    let output = Output(Arc::new(Mutex::new(Vec::new())));
    let writer = output.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .without_time()
        .with_ansi(false)
        .with_span_events(FmtSpan::CLOSE)
        .with_writer(move || writer.clone())
        .finish();
    bot.send_message(ChatId(7), "private words")
        .into_future()
        .with_subscriber(subscriber)
        .await
        .unwrap();
    let printed = String::from_utf8(output.0.lock().unwrap().clone()).unwrap();
    let retry = printed
        .lines()
        .find(|line| line.contains("retrying Telegram request"))
        .unwrap();
    assert!(
        retry.contains("request{method=\"sendMessage\""),
        "{printed}"
    );
    let close = printed.lines().find(|line| line.contains("close")).unwrap();
    assert!(
        close.contains("request{method=\"sendMessage\""),
        "{printed}"
    );
    assert!(close.contains("attempts=2"), "{printed}");
    assert!(close.contains("outcome=\"ok\""), "{printed}");
    assert!(!printed.contains("request-span-secret"), "{printed}");
    assert!(!printed.contains("private words"), "{printed}");
}
