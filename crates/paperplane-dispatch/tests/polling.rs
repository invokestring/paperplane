use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::Poll;
use std::time::Duration;

use paperplane_client::{
    Bot, DeleteWebhook, GetUpdates, HttpRequest, HttpResponse, Retry, Transport, TransportError,
    TransportFuture,
};
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{Polling, PollingError, Router};
use paperplane_test::{MockResponse, MockTransport};
use paperplane_types::Update;
use serde_json::json;
use tokio::sync::Notify;
use tokio::time::Instant;

fn update(id: i64) -> Update {
    serde_json::from_value(json!({"update_id":id,"message":{"message_id":1,"date":1,"chat":{"id":7,"type":"private"}}})).unwrap()
}

fn source(
    responses: impl IntoIterator<Item = MockResponse>,
) -> (Polling, paperplane_test::Journal) {
    let transport = MockTransport::new(responses);
    let journal = transport.journal();
    let bot = Bot::with_transport("42:polling-secret".parse().unwrap(), transport)
        .retry(Retry::disabled())
        .build();
    let router = Router::new()
        .include(Router::new().message(any(), || async { Ok(()) }))
        .chat_member(any(), || async { Ok(()) });
    (Polling::new(bot, &router), journal)
}

#[tokio::test(start_paused = true)]
async fn polling_deletes_webhook_once_and_uses_the_router_and_received_offset() {
    let (mut polling, journal) = source([
        MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
        MockResponse::ok::<GetUpdates>(&vec![update(17), update(19)]).unwrap(),
        MockResponse::ok::<GetUpdates>(&vec![update(20)]).unwrap(),
        MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
    ]);
    assert_eq!(polling.next_update().await.unwrap().update_id, 17);
    assert_eq!(polling.next_update().await.unwrap().update_id, 19);
    assert_eq!(polling.next_update().await.unwrap().update_id, 20);
    polling.confirm().await.unwrap();
    assert_eq!(journal.snapshot().unwrap().len(), 4);
    assert_eq!(
        journal.expect::<DeleteWebhook>().drop_pending_updates,
        Some(false)
    );
    let request = journal.expect::<GetUpdates>();
    assert_eq!(request.offset, None);
    assert_eq!(request.timeout, Some(30));
    assert_eq!(request.limit, Some(100));
    assert_eq!(
        request.allowed_updates.as_deref(),
        Some(["chat_member".to_owned(), "message".to_owned()].as_slice())
    );
    assert_eq!(journal.expect::<GetUpdates>().offset, Some(20));
    let request = journal.expect::<GetUpdates>();
    assert_eq!(request.offset, Some(21));
    assert_eq!(request.timeout, Some(0));
    assert_eq!(request.limit, Some(1));
}

#[tokio::test(start_paused = true)]
async fn polling_honors_drop_pending_and_timeout_without_polling_before_webhook_deletion() {
    let (polling, journal) = source([
        MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
        MockResponse::ok::<GetUpdates>(&vec![update(1)]).unwrap(),
    ]);
    let mut polling = polling.drop_pending_updates(true).timeout(15_u32);
    polling.next_update().await.unwrap();
    assert_eq!(
        journal.expect::<DeleteWebhook>().drop_pending_updates,
        Some(true)
    );
    assert_eq!(journal.expect::<GetUpdates>().timeout, Some(15));
}

#[tokio::test(start_paused = true)]
async fn empty_batches_continue_without_an_invented_offset_and_confirm_without_updates_does_nothing()
 {
    let (mut polling, journal) = source([
        MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
        MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        MockResponse::ok::<GetUpdates>(&vec![update(7)]).unwrap(),
    ]);
    polling.confirm().await.unwrap();
    assert_eq!(journal.snapshot().unwrap(), []);
    assert_eq!(polling.next_update().await.unwrap().update_id, 7);
    journal.expect::<DeleteWebhook>();
    for _ in 0..2 {
        assert_eq!(journal.expect::<GetUpdates>().offset, None);
    }
}

#[tokio::test(start_paused = true)]
async fn transient_polling_errors_wait_with_exponential_jitter_and_preserve_the_offset() {
    let failure = || {
        MockResponse::failure::<GetUpdates>(TransportError::new(io::Error::new(
            io::ErrorKind::ConnectionReset,
            "offline",
        )))
    };
    let (mut polling, journal) = source([
        MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
        MockResponse::ok::<GetUpdates>(&vec![update(7)]).unwrap(),
        failure(),
        failure(),
        MockResponse::ok::<GetUpdates>(&vec![update(9)]).unwrap(),
        failure(),
        MockResponse::ok::<GetUpdates>(&vec![update(11)]).unwrap(),
    ]);
    polling.next_update().await.unwrap();
    let started = Instant::now();
    assert_eq!(polling.next_update().await.unwrap().update_id, 9);
    assert!(
        (Duration::from_millis(750)..=Duration::from_millis(1500)).contains(&started.elapsed())
    );
    let reset = Instant::now();
    assert_eq!(polling.next_update().await.unwrap().update_id, 11);
    assert!((Duration::from_millis(250)..=Duration::from_millis(500)).contains(&reset.elapsed()));
    journal.expect::<DeleteWebhook>();
    assert_eq!(journal.expect::<GetUpdates>().offset, None);
    for _ in 0..3 {
        assert_eq!(journal.expect::<GetUpdates>().offset, Some(8));
    }
    for _ in 0..2 {
        assert_eq!(journal.expect::<GetUpdates>().offset, Some(10));
    }
}

#[tokio::test(start_paused = true)]
async fn flood_wait_is_respected_and_server_failures_use_backoff() {
    let (mut polling, _) = source([
        MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
        MockResponse::json::<GetUpdates>(429, &json!({"ok":false,"error_code":429,"description":"Too Many Requests","parameters":{"retry_after":3}})).unwrap(),
        MockResponse::json::<GetUpdates>(502, &json!({"ok":false,"error_code":502,"description":"Bad Gateway"})).unwrap(),
        MockResponse::ok::<GetUpdates>(&vec![update(1)]).unwrap(),
    ]);
    let started = Instant::now();
    polling.next_update().await.unwrap();
    assert!(
        (Duration::from_millis(3250)..=Duration::from_millis(3500)).contains(&started.elapsed())
    );
}

#[tokio::test(start_paused = true)]
async fn startup_and_permanent_polling_failures_preserve_their_sources() {
    let (mut polling, journal) = source([MockResponse::ok::<DeleteWebhook>(&false).unwrap()]);
    assert!(matches!(
        polling.next_update().await.unwrap_err(),
        PollingError::WebhookNotDeleted
    ));
    assert_eq!(journal.snapshot().unwrap().len(), 1);
    let (mut polling, _) = source([
        MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
        MockResponse::json::<GetUpdates>(
            401,
            &json!({"ok":false,"error_code":401,"description":"Unauthorized"}),
        )
        .unwrap(),
    ]);
    let error = polling.next_update().await.unwrap_err();
    let PollingError::Request { source } = &error else {
        panic!("expected request error")
    };
    assert_eq!(source.as_api().unwrap().code, 401);
    assert!(!format!("{error:?} {error}").contains("polling-secret"));
}

#[tokio::test(start_paused = true)]
async fn confirm_only_acknowledges_delivered_updates_and_preserves_request_errors() {
    let (mut polling, journal) = source([
        MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
        MockResponse::ok::<GetUpdates>(&vec![update(7), update(9)]).unwrap(),
        MockResponse::failure::<GetUpdates>(TransportError::permanent(io::Error::other(
            "confirm failed",
        ))),
    ]);
    polling.next_update().await.unwrap();
    assert!(matches!(
        polling.confirm().await.unwrap_err(),
        PollingError::Confirm { .. }
    ));
    assert_eq!(polling.next_update().await.unwrap().update_id, 9);
    journal.expect::<DeleteWebhook>();
    journal.expect::<GetUpdates>();
    assert_eq!(journal.expect::<GetUpdates>().offset, Some(8));
}

#[tokio::test(start_paused = true)]
async fn invalid_update_ids_are_errors_without_overflow_or_confirmation() {
    let (mut polling, journal) = source([
        MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
        MockResponse::ok::<GetUpdates>(&vec![update(i64::MAX)]).unwrap(),
    ]);
    assert!(matches!(
        polling.next_update().await.unwrap_err(),
        PollingError::InvalidUpdateId {
            update_id: i64::MAX
        }
    ));
    polling.confirm().await.unwrap();
    assert_eq!(journal.snapshot().unwrap().len(), 2);
}

#[tokio::test(start_paused = true)]
async fn unstructured_server_errors_retry_but_client_errors_do_not() {
    let (mut polling, _) = source([
        MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
        MockResponse::new(
            "getUpdates",
            Ok(HttpResponse {
                status: 503,
                body: b"gateway unavailable".to_vec(),
            }),
        ),
        MockResponse::ok::<GetUpdates>(&vec![update(1)]).unwrap(),
        MockResponse::new(
            "getUpdates",
            Ok(HttpResponse {
                status: 400,
                body: b"invalid request".to_vec(),
            }),
        ),
    ]);
    let started = Instant::now();
    polling.next_update().await.unwrap();
    assert!((Duration::from_millis(250)..=Duration::from_millis(500)).contains(&started.elapsed()));
    let started = Instant::now();
    assert!(matches!(
        polling.next_update().await.unwrap_err(),
        PollingError::Request { .. }
    ));
    assert_eq!(started.elapsed(), Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn cancelling_backoff_stops_all_future_requests() {
    let (mut polling, journal) = source([
        MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
        MockResponse::failure::<GetUpdates>(TransportError::new(io::Error::other("offline"))),
    ]);
    let mut next = Box::pin(polling.next_update());
    std::future::poll_fn(|cx| {
        assert!(next.as_mut().poll(cx).is_pending());
        Poll::Ready(())
    })
    .await;
    assert_eq!(journal.snapshot().unwrap().len(), 2);
    drop(next);
    tokio::time::advance(Duration::from_secs(60)).await;
    assert_eq!(journal.snapshot().unwrap().len(), 2);
}

#[derive(Debug)]
struct StallingTransport {
    startup: MockTransport,
    started: Arc<Notify>,
    cancelled: Arc<AtomicBool>,
}

struct RequestDrop<'a>(&'a AtomicBool);

impl Drop for RequestDrop<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

impl Transport for StallingTransport {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        Box::pin(async move {
            if request.method == "getUpdates" {
                let _drop = RequestDrop(&self.cancelled);
                self.started.notify_one();
                std::future::pending().await
            } else {
                self.startup.send(request).await
            }
        })
    }
}

#[tokio::test(start_paused = true)]
async fn cancelling_next_update_drops_the_inflight_transport_future() {
    let started = Arc::new(Notify::new());
    let cancelled = Arc::new(AtomicBool::new(false));
    let transport = StallingTransport {
        startup: MockTransport::new([MockResponse::ok::<DeleteWebhook>(&true).unwrap()]),
        started: Arc::clone(&started),
        cancelled: Arc::clone(&cancelled),
    };
    let bot = Bot::with_transport("42:polling-secret".parse().unwrap(), transport).build();
    let mut polling = Polling::new(bot, &Router::new());
    let mut next = Box::pin(polling.next_update());
    tokio::select! {
        result = &mut next => panic!("pending request completed: {result:?}"),
        () = started.notified() => {}
    }
    drop(next);
    assert!(cancelled.load(Ordering::SeqCst));
}

#[tokio::test(start_paused = true)]
async fn startup_network_failure_keeps_the_original_source_and_does_not_poll() {
    let (mut polling, journal) = source([MockResponse::failure::<DeleteWebhook>(
        TransportError::permanent(io::Error::other("startup failure")),
    )]);
    let error = polling.next_update().await.unwrap_err();
    let PollingError::Startup { source } = error else {
        panic!("expected startup failure")
    };
    assert!(matches!(source, paperplane_client::Error::Transport { .. }));
    assert_eq!(journal.snapshot().unwrap().len(), 1);
}
