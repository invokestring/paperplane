#![cfg(feature = "metrics")]

use std::time::Duration;

use paperplane_client::{AnswerCallbackQuery, Bot};
use paperplane_dispatch::filters::{any, command};
use paperplane_dispatch::{
    Concurrency, Context, Dispatcher, HandlerResult, RouteOutcome, Router, UpdateExecutor,
};
use paperplane_test::metrics::record_metrics;
use paperplane_test::{MockResponse, MockTransport};
use paperplane_types::Update;
use serde_json::json;

fn bot() -> Bot {
    Bot::with_transport("42:metrics-secret".parse().unwrap(), MockTransport::new([])).build()
}

fn message(id: i64, text: &str) -> Update {
    serde_json::from_value(json!({
        "update_id": id,
        "message": {"message_id": id, "date": 1, "chat": {"id": 7, "type": "private"}, "text": text}
    }))
    .unwrap()
}

fn callback(id: i64) -> Update {
    serde_json::from_value(json!({
        "update_id": id,
        "callback_query": {
            "id": "query",
            "from": {"id": 5, "is_bot": false, "first_name": "user"},
            "chat_instance": "instance",
            "data": "press"
        }
    }))
    .unwrap()
}

async fn slow() -> HandlerResult {
    tokio::time::sleep(Duration::from_secs(2)).await;
    Ok(())
}

async fn fail() -> HandlerResult {
    Err("handler failed".into())
}

async fn explode() -> HandlerResult {
    panic!("handler panicked")
}

#[test]
fn every_update_is_counted_by_kind_and_outcome_and_handlers_are_timed() {
    let router = Router::new()
        .message(command("fail"), fail)
        .message(command("panic"), explode)
        .message(any(), slow);
    let recorded = record_metrics(async {
        let dispatcher = Dispatcher::new(router);
        assert_eq!(
            dispatcher.feed(bot(), message(1, "hi")).await.unwrap(),
            RouteOutcome::Handled
        );
        let transport =
            MockTransport::new([MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap()]);
        let callback_bot =
            Bot::with_transport("42:metrics-secret".parse().unwrap(), transport.clone()).build();
        assert_eq!(
            dispatcher.feed(callback_bot, callback(2)).await.unwrap(),
            RouteOutcome::Unhandled
        );
        assert_eq!(
            transport
                .journal()
                .expect::<AnswerCallbackQuery>()
                .callback_query_id,
            "query"
        );
        transport.assert_finished();
        assert!(dispatcher.feed(bot(), message(3, "/fail")).await.is_err());
        assert!(dispatcher.feed(bot(), message(4, "/panic")).await.is_err());
    });
    assert_eq!(
        recorded.counter("paperplane_updates_total{kind=message,outcome=handled}"),
        Some(1)
    );
    assert_eq!(
        recorded.counter("paperplane_updates_total{kind=callback_query,outcome=unhandled}"),
        Some(1)
    );
    assert_eq!(
        recorded.counter("paperplane_updates_total{kind=message,outcome=error}"),
        Some(2)
    );
    let mut handlers = recorded
        .histogram("paperplane_handler_duration_seconds{kind=message}")
        .unwrap();
    handlers.sort_by(f64::total_cmp);
    assert_eq!(handlers, [0.0, 0.0, 2.0]);
    let mut updates = recorded
        .histogram("paperplane_update_duration_seconds{kind=message}")
        .unwrap();
    updates.sort_by(f64::total_cmp);
    assert_eq!(updates, [0.0, 0.0, 2.0]);
    assert_eq!(
        recorded
            .histogram("paperplane_update_duration_seconds{kind=callback_query}")
            .map(|values| values.len()),
        Some(1)
    );
    assert_eq!(
        recorded.histogram("paperplane_handler_duration_seconds{kind=callback_query}"),
        None
    );
}

#[test]
fn an_update_aborted_while_its_handler_runs_is_counted_as_cancelled() {
    async fn forever() -> HandlerResult {
        std::future::pending().await
    }
    let recorded = record_metrics(async {
        let router = Router::new().message(any(), forever);
        let executor = UpdateExecutor::new(router, Concurrency::default()).unwrap();
        let task = executor.submit(Context::new(bot(), message(1, "hi")));
        while executor.active() == 0 {
            tokio::task::yield_now().await;
        }
        task.abort();
        assert!(task.await.is_err());
    });
    assert_eq!(
        recorded.counter("paperplane_updates_total{kind=message,outcome=cancelled}"),
        Some(1)
    );
}
