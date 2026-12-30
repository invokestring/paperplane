#![cfg(feature = "metrics")]

use paperplane_client::{Bot, Retry, SendMessage, TransportError};
use paperplane_test::metrics::record_metrics;
use paperplane_test::{MockResponse, MockTransport};
use paperplane_types::{ChatId, Message};
use serde_json::json;

fn sent() -> MockResponse {
    let message: Message = serde_json::from_value(
        json!({"message_id": 1, "date": 1, "chat": {"id": 7, "type": "private"}}),
    )
    .unwrap();
    MockResponse::ok::<SendMessage>(&message).unwrap()
}

fn rejected(body: &serde_json::Value) -> MockResponse {
    let status = u16::try_from(body["error_code"].as_i64().unwrap()).unwrap();
    MockResponse::json::<SendMessage>(status, body).unwrap()
}

fn bot(responses: impl IntoIterator<Item = MockResponse>) -> Bot {
    Bot::with_transport(
        "42:metrics-secret".parse().unwrap(),
        MockTransport::new(responses),
    )
    .build()
}

#[test]
fn a_successful_request_is_counted_and_timed_by_method() {
    let bot = bot([sent()]);
    let recorded = record_metrics(async {
        bot.send_message(ChatId(7), "hi").await.unwrap();
    });
    assert_eq!(
        recorded.counter("paperplane_requests_total{method=sendMessage,outcome=ok}"),
        Some(1)
    );
    assert_eq!(
        recorded
            .histogram("paperplane_request_duration_seconds{method=sendMessage}")
            .map(|values| values.len()),
        Some(1)
    );
    assert!(!recorded.series().any(|series| {
        series.starts_with("paperplane_api_errors_total")
            || series.starts_with("paperplane_flood_wait")
    }));
}

#[test]
fn flood_waits_and_final_api_errors_are_counted_separately() {
    let flood = json!({
        "ok": false,
        "error_code": 429,
        "description": "Too Many Requests: retry after 3",
        "parameters": {"retry_after": 3}
    });
    let missing =
        json!({"ok": false, "error_code": 400, "description": "Bad Request: chat not found"});
    let bot = bot([rejected(&flood), sent(), rejected(&missing)]);
    let recorded = record_metrics(async {
        bot.send_message(ChatId(7), "hi").await.unwrap();
        bot.send_message(ChatId(8), "hi").await.unwrap_err();
    });
    assert_eq!(
        recorded.counter("paperplane_flood_wait_total{method=sendMessage}"),
        Some(1)
    );
    assert_eq!(
        recorded.histogram("paperplane_flood_wait_seconds{method=sendMessage}"),
        Some(vec![3.0])
    );
    assert_eq!(
        recorded.counter("paperplane_requests_total{method=sendMessage,outcome=ok}"),
        Some(1)
    );
    assert_eq!(
        recorded.counter("paperplane_requests_total{method=sendMessage,outcome=api_error}"),
        Some(1)
    );
    assert_eq!(
        recorded.counter("paperplane_api_errors_total{code=400,method=sendMessage}"),
        Some(1)
    );
    assert_eq!(
        recorded.counter("paperplane_api_errors_total{code=429,method=sendMessage}"),
        None
    );
}

#[test]
fn a_request_that_never_reached_telegram_has_a_transport_outcome() {
    let failure = MockResponse::failure::<SendMessage>(TransportError::permanent(
        std::io::Error::other("connection refused"),
    ));
    let transport = MockTransport::new([failure]);
    let bot = Bot::with_transport("42:metrics-secret".parse().unwrap(), transport)
        .retry(Retry::disabled())
        .build();
    let recorded = record_metrics(async {
        bot.send_message(ChatId(7), "hi").await.unwrap_err();
    });
    assert_eq!(
        recorded.counter("paperplane_requests_total{method=sendMessage,outcome=transport_error}"),
        Some(1)
    );
    assert!(
        recorded
            .series()
            .all(|series| !series.contains("metrics-secret"))
    );
}
