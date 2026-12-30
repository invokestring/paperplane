use std::future::{pending, ready};
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use paperplane_client::{Bot, DeleteWebhook, GetUpdates, Retry, TransportError};
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{
    Concurrency, HandlerResult, Polling, PollingRunError, Router, UpdateExecutor,
};
use paperplane_test::{Journal, MockResponse, MockTransport};
use paperplane_types::Update;
use serde_json::json;
use tokio::sync::{Notify, mpsc};

fn update(id: i64) -> Update {
    serde_json::from_value(json!({"update_id":id,"message":{"message_id":id,"date":1,"chat":{"id":7,"type":"private"}}})).unwrap()
}

#[test]
fn a_stopped_executor_never_acknowledges_updates_it_did_not_process() {
    let router = Router::new();
    let executor = UpdateExecutor::new(router.clone(), Concurrency::default()).unwrap();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let bot = Bot::with_transport(
            "42:shutdown-secret".parse().unwrap(),
            MockTransport::new([]),
        )
        .build();
        executor
            .submit(paperplane_dispatch::Context::new(bot, update(0)))
            .await
            .unwrap();
    });
    drop(runtime);
    let (polling, journal) = polling(
        &router,
        [
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update(7)]).unwrap(),
        ],
    );
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let error = runtime
        .block_on(polling.run_until(&executor, pending()))
        .unwrap_err();
    assert!(matches!(
        error,
        PollingRunError::Handler { update_id: 7, .. }
    ));
    assert_eq!(journal.snapshot().unwrap().len(), 2);
}

fn polling(
    router: &Router,
    responses: impl IntoIterator<Item = MockResponse>,
) -> (Polling, Journal) {
    let transport = MockTransport::new(responses);
    let journal = transport.journal();
    let bot = Bot::with_transport("42:shutdown-secret".parse().unwrap(), transport)
        .retry(Retry::disabled())
        .build();
    (Polling::new(bot, router), journal)
}

struct DropProbe {
    count: Arc<AtomicUsize>,
    signal: Arc<Notify>,
}

impl Drop for DropProbe {
    fn drop(&mut self) {
        self.count.fetch_add(1, Ordering::SeqCst);
        self.signal.notify_one();
    }
}

#[tokio::test(start_paused = true)]
async fn shutdown_stops_reading_and_waits_for_the_handler_before_confirming() {
    let started = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let start = Arc::clone(&started);
    let wait = Arc::clone(&release);
    let router = Router::new().message(any(), move || {
        let start = Arc::clone(&start);
        let wait = Arc::clone(&wait);
        async move {
            start.notify_one();
            wait.notified().await;
            Ok(()) as HandlerResult
        }
    });
    let (polling, journal) = polling(
        &router,
        [
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update(7)]).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ],
    );
    let executor = Arc::new(UpdateExecutor::new(router, Concurrency::Sequential).unwrap());
    let execution = Arc::clone(&executor);
    let shutdown = Arc::new(Notify::new());
    let stop = Arc::clone(&shutdown);
    let task = tokio::spawn(async move { polling.run_until(&execution, stop.notified()).await });
    started.notified().await;
    assert_eq!(journal.snapshot().unwrap().len(), 2);
    shutdown.notify_one();
    tokio::task::yield_now().await;
    assert!(!task.is_finished());
    assert_eq!(journal.snapshot().unwrap().len(), 2);
    release.notify_one();
    task.await.unwrap().unwrap();
    assert_eq!(executor.active(), 0);
    journal.expect::<DeleteWebhook>();
    journal.expect::<GetUpdates>();
    let confirm = journal.expect::<GetUpdates>();
    assert_eq!(confirm.offset, Some(8));
    assert_eq!(confirm.timeout, Some(0));
}

#[tokio::test(start_paused = true)]
async fn timeout_cancels_and_joins_handlers_but_does_not_acknowledge_an_incomplete_prefix() {
    let (started, mut starts) = mpsc::unbounded_channel();
    let count = Arc::new(AtomicUsize::new(0));
    let dropped = Arc::new(Notify::new());
    let observed = Arc::clone(&count);
    let drop_signal = Arc::clone(&dropped);
    let router = Router::new().message(any(), move |update: Update| {
        let observed = Arc::clone(&observed);
        let drop_signal = Arc::clone(&drop_signal);
        let started = started.clone();
        async move {
            let _probe = DropProbe {
                count: observed,
                signal: drop_signal,
            };
            started.send(update.update_id).unwrap();
            if update.update_id == 11 {
                pending::<()>().await;
            }
            Ok(()) as HandlerResult
        }
    });
    let (polling, journal) = polling(
        &router,
        [
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update(10), update(11), update(12)]).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ],
    );
    let executor =
        Arc::new(UpdateExecutor::new(router, Concurrency::Unordered { limit: 3 }).unwrap());
    let execution = Arc::clone(&executor);
    let shutdown = Arc::new(Notify::new());
    let stop = Arc::clone(&shutdown);
    let task = tokio::spawn(async move {
        polling
            .shutdown_timeout(Duration::from_secs(2))
            .run_until(&execution, stop.notified())
            .await
    });
    for _ in 0..3 {
        starts.recv().await.unwrap();
    }
    shutdown.notify_one();
    let error = task.await.unwrap().unwrap_err();
    assert!(
        matches!(&error, PollingRunError::ShutdownTimeout { timeout, .. } if *timeout == Duration::from_secs(2))
    );
    assert!(
        std::error::Error::source(&error)
            .unwrap()
            .is::<tokio::time::error::Elapsed>()
    );
    assert_eq!(count.load(Ordering::SeqCst), 3);
    assert_eq!(executor.active(), 0);
    assert_eq!(executor.pending(), 0);
    journal.expect::<DeleteWebhook>();
    journal.expect::<GetUpdates>();
    assert_eq!(journal.expect::<GetUpdates>().offset, Some(11));
    assert!(!format!("{error:?} {error}").contains("shutdown-secret"));
}

#[tokio::test(start_paused = true)]
async fn already_requested_shutdown_never_starts_the_source() {
    let router = Router::new();
    let (polling, journal) = polling(&router, []);
    let executor = UpdateExecutor::new(router, Concurrency::default()).unwrap();
    polling.run_until(&executor, ready(())).await.unwrap();
    assert_eq!(journal.snapshot().unwrap(), []);
}

#[tokio::test(start_paused = true)]
async fn submitted_work_is_bounded_and_a_cancelled_first_update_is_not_confirmed() {
    let started = Arc::new(Notify::new());
    let start = Arc::clone(&started);
    let router = Router::new().message(any(), move || {
        let start = Arc::clone(&start);
        async move {
            start.notify_one();
            pending::<HandlerResult>().await
        }
    });
    let (polling, journal) = polling(
        &router,
        [
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&(0..100).map(update).collect()).unwrap(),
        ],
    );
    let executor = Arc::new(UpdateExecutor::new(router, Concurrency::per_chat(2)).unwrap());
    let execution = Arc::clone(&executor);
    let stop = Arc::new(Notify::new());
    let shutdown = Arc::clone(&stop);
    let task = tokio::spawn(async move {
        polling
            .shutdown_timeout(Duration::from_secs(1))
            .run_until(&execution, shutdown.notified())
            .await
    });
    started.notified().await;
    assert_eq!(executor.active(), 1);
    assert_eq!(executor.pending(), 1);
    stop.notify_one();
    assert!(matches!(
        task.await.unwrap().unwrap_err(),
        PollingRunError::ShutdownTimeout { .. }
    ));
    assert_eq!(executor.active(), 0);
    assert_eq!(executor.pending(), 0);
    assert_eq!(journal.snapshot().unwrap().len(), 2);
}

#[tokio::test(start_paused = true)]
async fn handler_and_confirmation_failures_are_both_preserved() {
    let stop = Arc::new(Notify::new());
    let shutdown = Arc::clone(&stop);
    let router = Router::new().message(any(), move || {
        shutdown.notify_one();
        async { Err(io::Error::other("handler failure").into()) as HandlerResult }
    });
    let (polling, journal) = polling(
        &router,
        [
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update(7)]).unwrap(),
            MockResponse::failure::<GetUpdates>(TransportError::permanent(io::Error::other(
                "confirmation failure",
            ))),
        ],
    );
    let executor = UpdateExecutor::new(router, Concurrency::default()).unwrap();
    let error = polling
        .run_until(&executor, stop.notified())
        .await
        .unwrap_err();
    let PollingRunError::Multiple {
        source,
        other_errors,
    } = error
    else {
        panic!("expected both errors")
    };
    let PollingRunError::Handler { update_id, source } = source.as_ref() else {
        panic!("expected handler error")
    };
    assert_eq!(*update_id, 7);
    assert_eq!(
        source.downcast_ref::<io::Error>().unwrap().to_string(),
        "handler failure"
    );
    assert!(matches!(
        other_errors.as_slice(),
        [PollingRunError::Source { .. }]
    ));
    journal.expect::<DeleteWebhook>();
    journal.expect::<GetUpdates>();
    assert_eq!(journal.expect::<GetUpdates>().offset, Some(8));
}

#[tokio::test(start_paused = true)]
async fn source_failure_still_confirms_completed_work_and_preserves_the_source() {
    let router = Router::new();
    let (polling, journal) = polling(
        &router,
        [
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update(7)]).unwrap(),
            MockResponse::failure::<GetUpdates>(TransportError::permanent(io::Error::other(
                "source failure",
            ))),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ],
    );
    let executor = UpdateExecutor::new(router, Concurrency::default()).unwrap();
    assert!(matches!(
        polling.run_until(&executor, pending()).await.unwrap_err(),
        PollingRunError::Source { .. }
    ));
    journal.expect::<DeleteWebhook>();
    journal.expect::<GetUpdates>();
    assert_eq!(journal.expect::<GetUpdates>().offset, Some(8));
    let confirm = journal.expect::<GetUpdates>();
    assert_eq!(confirm.offset, Some(8));
    assert_eq!(confirm.timeout, Some(0));
}

#[tokio::test(start_paused = true)]
async fn dropping_the_runner_cancels_its_handler_without_confirming_the_offset() {
    let started = Arc::new(Notify::new());
    let dropped = Arc::new(Notify::new());
    let count = Arc::new(AtomicUsize::new(0));
    let start = Arc::clone(&started);
    let drop_signal = Arc::clone(&dropped);
    let observed = Arc::clone(&count);
    let router = Router::new().message(any(), move || {
        let start = Arc::clone(&start);
        let drop_signal = Arc::clone(&drop_signal);
        let observed = Arc::clone(&observed);
        async move {
            let _probe = DropProbe {
                count: observed,
                signal: drop_signal,
            };
            start.notify_one();
            pending::<HandlerResult>().await
        }
    });
    let (polling, journal) = polling(
        &router,
        [
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update(7)]).unwrap(),
        ],
    );
    let executor = UpdateExecutor::new(router, Concurrency::default()).unwrap();
    let task = tokio::spawn(async move { polling.run_until(&executor, pending()).await });
    started.notified().await;
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    dropped.notified().await;
    assert_eq!(count.load(Ordering::SeqCst), 1);
    assert_eq!(journal.snapshot().unwrap().len(), 2);
}
