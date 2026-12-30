use std::future::pending;
use std::time::Duration;

use paperplane_client::Bot;
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{
    Concurrency, Context, ExecutionError, HandlerResult, Router, UpdateExecutor,
};
use paperplane_test::MockTransport;
use paperplane_types::Update;
use serde_json::json;

#[derive(Debug, Clone, Copy)]
struct Seconds(u64);

impl From<Seconds> for Duration {
    fn from(value: Seconds) -> Self {
        Self::from_secs(value.0)
    }
}

fn context() -> Context {
    let bot = Bot::with_transport(
        "42:executor-timeout-secret".parse().unwrap(),
        MockTransport::new([]),
    )
    .build();
    Context::new(
        bot,
        serde_json::from_value(json!({
            "update_id": 1,
            "message": {
                "message_id": 1, "date": 1,
                "chat": {"id": 10, "type": "private"}, "text": "wait"
            }
        }))
        .unwrap(),
    )
}

#[tokio::test(start_paused = true)]
async fn executor_timeouts_accept_every_conversion_into_a_duration() {
    let router = Router::new().message(any(), |_: Update| async move {
        pending::<()>().await;
        Ok(()) as HandlerResult
    });
    let executor = UpdateExecutor::new(router, Concurrency::Sequential)
        .unwrap()
        .handler_timeout(Seconds(3))
        .media_group_timeout(Seconds(1));
    let error = executor.submit(context()).await.unwrap_err();
    assert!(error.source().unwrap().is::<tokio::time::error::Elapsed>());
    assert!(matches!(
        error.downcast_ref::<ExecutionError>(),
        Some(ExecutionError::TimedOut { timeout, .. }) if *timeout == Duration::from_secs(3)
    ));
}

#[tokio::test(start_paused = true)]
async fn plain_durations_still_configure_the_executor() {
    let router = Router::new().message(any(), |_: Update| async move {
        pending::<()>().await;
        Ok(()) as HandlerResult
    });
    let executor = UpdateExecutor::new(router, Concurrency::Sequential)
        .unwrap()
        .handler_timeout(Duration::from_millis(250))
        .media_group_timeout(Duration::from_millis(500));
    let error = executor.submit(context()).await.unwrap_err();
    assert!(matches!(
        error.downcast_ref::<ExecutionError>(),
        Some(ExecutionError::TimedOut { timeout, .. }) if *timeout == Duration::from_millis(250)
    ));
}
