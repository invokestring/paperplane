use std::collections::VecDeque;
use std::future::IntoFuture;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use paperplane_client::{
    Bot, DownloadFuture, DownloadRequest, Error, GetUpdates, HttpRequest, HttpResponse, Method,
    Request, Retry, Transport, TransportFuture,
};
use serde::Serialize;
use serde_json::{Value, json};
use tokio::io::{AsyncWrite, AsyncWriteExt};
use tokio::time::{Instant, advance};

const TOKEN: &str = "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw";

#[derive(Debug)]
struct State {
    delays: Mutex<VecDeque<Duration>>,
    requests: Mutex<Vec<HttpRequest>>,
    dropped: AtomicUsize,
    flood_first: bool,
}

struct Sending(Arc<State>);

impl Drop for Sending {
    fn drop(&mut self) {
        self.0.dropped.fetch_add(1, Ordering::SeqCst);
    }
}

#[derive(Debug)]
struct Delayed(Arc<State>);

impl Transport for Delayed {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        let delay = self
            .0
            .delays
            .lock()
            .unwrap()
            .pop_front()
            .expect("every allowed attempt is scripted");
        let updates = request.method == "getUpdates";
        let mut requests = self.0.requests.lock().unwrap();
        let flood = self.0.flood_first && requests.is_empty();
        requests.push(request);
        let sending = Sending(Arc::clone(&self.0));
        Box::pin(async move {
            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
            drop(sending);
            Ok(HttpResponse {
                status:if flood { 429 } else { 200 },
                body:serde_json::to_vec(&if flood {
                    json!({"ok":false,"error_code":429,"description":"flood","parameters":{"retry_after":5}})
                } else if updates {
                    json!({"ok":true,"result":[]})
                } else {
                    json!({"ok":true,"result":true})
                }).unwrap(),
            })
        })
    }

    fn download<'a>(
        &'a self,
        _: DownloadRequest,
        writer: &'a mut (dyn AsyncWrite + Unpin + Send),
    ) -> DownloadFuture<'a> {
        Box::pin(async move {
            writer
                .write_all(b"prefix")
                .await
                .map_err(paperplane_client::TransportError::permanent)?;
            tokio::time::sleep(Duration::from_secs(10)).await;
            writer
                .write_all(b"tail")
                .await
                .map_err(paperplane_client::TransportError::permanent)
        })
    }
}

fn state(delays: &[u64]) -> Arc<State> {
    Arc::new(State {
        delays: Mutex::new(
            delays
                .iter()
                .map(|seconds| Duration::from_secs(*seconds))
                .collect(),
        ),
        requests: Mutex::new(Vec::new()),
        dropped: AtomicUsize::new(0),
        flood_first: false,
    })
}

fn bot(state: &Arc<State>, timeout: u64, retry: Retry) -> Bot {
    Bot::with_transport(TOKEN.parse().unwrap(), Delayed(Arc::clone(state)))
        .timeout(Duration::from_secs(timeout))
        .retry(retry)
        .build()
}

#[derive(Clone, Serialize)]
struct Write;

impl Method for Write {
    const NAME: &'static str = "sendTest";
    type Response = Value;
}

#[derive(Serialize)]
struct Read;

impl Method for Read {
    const NAME: &'static str = "getTest";
    const IDEMPOTENT: bool = true;
    type Response = Value;
}

fn assert_timeout(error: &Error, method: &str, seconds: u64) {
    let Error::Timeout {
        method: actual,
        timeout,
        source,
    } = error
    else {
        panic!("expected timeout, got {error:?}")
    };
    assert_eq!(*actual, method);
    assert_eq!(*timeout, Duration::from_secs(seconds));
    assert_eq!(
        std::error::Error::source(error).unwrap().to_string(),
        source.to_string()
    );
    assert!(!format!("{error:?}{error}{source}").contains(TOKEN));
}

#[tokio::test(start_paused = true)]
async fn the_default_timeout_is_thirty_seconds() {
    let state = state(&[31]);
    let bot = Bot::with_transport(TOKEN.parse().unwrap(), Delayed(Arc::clone(&state)))
        .retry(Retry::disabled())
        .build();
    let start = Instant::now();
    let error = bot.execute(&Write).await.unwrap_err();
    assert_timeout(&error, "sendTest", 30);
    assert_eq!(
        Instant::now().duration_since(start),
        Duration::from_secs(30)
    );
    assert_eq!(state.dropped.load(Ordering::SeqCst), 1);
}

#[tokio::test(start_paused = true)]
async fn a_configured_timeout_cancels_the_transport_future_and_preserves_its_source() {
    let state = state(&[5]);
    let start = Instant::now();
    let error = bot(&state, 2, Retry::disabled())
        .execute(&Write)
        .await
        .unwrap_err();
    assert_timeout(&error, "sendTest", 2);
    assert_eq!(error.method(), "sendTest");
    assert_eq!(Instant::now().duration_since(start), Duration::from_secs(2));
    assert_eq!(state.dropped.load(Ordering::SeqCst), 1);
}

#[tokio::test(start_paused = true)]
async fn per_request_timeouts_can_shorten_or_extend_the_bot_default() {
    let short = state(&[3]);
    let error = Request::new(bot(&short, 10, Retry::disabled()), Write)
        .request_timeout(Duration::from_secs(2))
        .await
        .unwrap_err();
    assert_timeout(&error, "sendTest", 2);
    let long = state(&[3]);
    let request = Request::new(bot(&long, 2, Retry::disabled()), Write)
        .request_timeout(Duration::from_secs(5));
    assert_eq!(request.clone().await.unwrap(), true);
    assert_eq!(long.requests.lock().unwrap().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn long_polling_extends_the_effective_timeout_without_changing_the_telegram_parameter() {
    let state = state(&[5]);
    let bot = bot(&state, 2, Retry::disabled());
    let start = Instant::now();
    let updates = bot
        .get_updates()
        .timeout(4)
        .request_timeout(Duration::from_secs(1))
        .await
        .unwrap();
    assert_eq!(updates, []);
    assert_eq!(Instant::now().duration_since(start), Duration::from_secs(5));
    assert_eq!(
        serde_json::from_slice::<Value>(state.requests.lock().unwrap()[0].body.as_json().unwrap())
            .unwrap(),
        json!({"timeout":4})
    );
}

#[tokio::test(start_paused = true)]
async fn long_polling_has_a_five_second_network_margin_and_still_times_out() {
    let state = state(&[10]);
    let start = Instant::now();
    let error = bot(&state, 2, Retry::disabled())
        .get_updates()
        .timeout(4)
        .await
        .unwrap_err();
    assert_timeout(&error, "getUpdates", 9);
    assert_eq!(Instant::now().duration_since(start), Duration::from_secs(9));
}

#[tokio::test(start_paused = true)]
async fn a_larger_explicit_timeout_is_not_shortened_by_long_polling() {
    let state = state(&[10]);
    assert_eq!(
        bot(&state, 20, Retry::disabled())
            .get_updates()
            .timeout(4)
            .await
            .unwrap(),
        []
    );
}

#[tokio::test(start_paused = true)]
async fn direct_payload_execution_uses_the_same_long_poll_hint_and_handles_extreme_values() {
    let regular = state(&[5]);
    assert_eq!(
        bot(&regular, 2, Retry::disabled())
            .execute(&GetUpdates::new().timeout(4))
            .await
            .unwrap(),
        []
    );
    let negative = state(&[5]);
    let error = bot(&negative, 2, Retry::disabled())
        .get_updates()
        .timeout(-1)
        .await
        .unwrap_err();
    assert_timeout(&error, "getUpdates", 2);
    let huge = state(&[0]);
    assert_eq!(
        bot(&huge, 2, Retry::disabled())
            .get_updates()
            .timeout(i64::MAX)
            .await
            .unwrap(),
        []
    );
}

#[tokio::test(start_paused = true)]
async fn flood_wait_is_not_cut_short_by_the_per_attempt_timeout() {
    let mut state = state(&[0, 0]);
    Arc::get_mut(&mut state).unwrap().flood_first = true;
    let start = Instant::now();
    assert_eq!(
        bot(&state, 1, Retry::default().max_attempts(2))
            .execute(&Write)
            .await
            .unwrap(),
        true
    );
    assert_eq!(Instant::now().duration_since(start), Duration::from_secs(5));
    assert_eq!(state.requests.lock().unwrap().len(), 2);
}

#[tokio::test(start_paused = true)]
async fn timed_out_idempotent_methods_can_retry_and_writes_cannot() {
    let read = state(&[5, 0]);
    let retry = Retry::default()
        .max_attempts(2)
        .initial_backoff(Duration::ZERO);
    assert_eq!(
        bot(&read, 2, retry.clone()).execute(&Read).await.unwrap(),
        true
    );
    assert_eq!(read.requests.lock().unwrap().len(), 2);
    assert_eq!(read.dropped.load(Ordering::SeqCst), 2);
    let write = state(&[5]);
    let error = bot(&write, 2, retry).execute(&Write).await.unwrap_err();
    assert_timeout(&error, "sendTest", 2);
    assert_eq!(write.requests.lock().unwrap().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn an_unpolled_request_does_not_start_its_timeout_clock() {
    let state = state(&[1]);
    let future = Request::new(bot(&state, 2, Retry::disabled()), Write)
        .request_timeout(Duration::from_secs(2))
        .into_future();
    advance(Duration::from_secs(100)).await;
    assert!(state.requests.lock().unwrap().is_empty());
    assert_eq!(future.await.unwrap(), true);
}

#[tokio::test(start_paused = true)]
async fn downloads_use_the_bot_timeout_without_repeating_partially_written_bytes() {
    let state = state(&[]);
    let file: paperplane_types::File = serde_json::from_value(
        json!({"file_id":"file-id","file_unique_id":"unique","file_path":"documents/file.bin"}),
    )
    .unwrap();
    let mut writer = Vec::new();
    let error = bot(&state, 2, Retry::default())
        .download(&file, &mut writer)
        .await
        .unwrap_err();
    assert_timeout(&error, "download", 2);
    assert_eq!(writer, b"prefix");
}

#[tokio::test(start_paused = true)]
async fn zero_and_maximum_timeout_durations_never_panic() {
    let immediate = state(&[5]);
    let error = bot(&immediate, 0, Retry::disabled())
        .execute(&Write)
        .await
        .unwrap_err();
    assert_timeout(&error, "sendTest", 0);
    let unlimited = state(&[0]);
    let bot = Bot::with_transport(TOKEN.parse().unwrap(), Delayed(Arc::clone(&unlimited)))
        .timeout(Duration::MAX)
        .retry(Retry::disabled())
        .build();
    assert_eq!(bot.execute(&Write).await.unwrap(), true);
}

#[derive(Debug)]
struct OutsideTransport(Arc<State>);

impl Transport for OutsideTransport {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        self.0.requests.lock().unwrap().push(request);
        let sending = Sending(Arc::clone(&self.0));
        Box::pin(async move {
            let _sending = sending;
            std::future::pending().await
        })
    }
}

struct Unpark(std::thread::Thread);

impl std::task::Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

#[test]
fn custom_transport_timeouts_work_without_a_tokio_runtime() {
    let state = state(&[]);
    let bot = Bot::with_transport(TOKEN.parse().unwrap(), OutsideTransport(Arc::clone(&state)))
        .timeout(Duration::from_millis(10))
        .retry(Retry::disabled())
        .build();
    let error = execute_without_runtime(bot.execute(&Write)).unwrap_err();
    let Error::Timeout {
        timeout, source, ..
    } = error
    else {
        panic!("expected a runtime-independent timeout")
    };
    assert_eq!(timeout, Duration::from_millis(10));
    assert_eq!(source.to_string(), "deadline has elapsed");
    assert_eq!(state.dropped.load(Ordering::SeqCst), 1);
}

fn execute_without_runtime<T>(operation: impl std::future::Future<Output = T>) -> T {
    let mut future = std::pin::pin!(operation);
    let waker = std::task::Waker::from(Arc::new(Unpark(std::thread::current())));
    let mut context = std::task::Context::from_waker(&waker);
    loop {
        match std::future::Future::poll(future.as_mut(), &mut context) {
            std::task::Poll::Ready(result) => break result,
            std::task::Poll::Pending => std::thread::park(),
        }
    }
}

#[test]
fn runtime_independent_retries_keep_the_backoff_and_attempt_limit() {
    for backoff in [Duration::ZERO, Duration::from_millis(3)] {
        let state = state(&[]);
        let bot = Bot::with_transport(TOKEN.parse().unwrap(), OutsideTransport(Arc::clone(&state)))
            .timeout(Duration::from_millis(10))
            .retry(
                Retry::default()
                    .max_attempts(2)
                    .initial_backoff(backoff)
                    .jitter(false),
            )
            .build();
        let error = execute_without_runtime(bot.execute(&Read)).unwrap_err();
        assert_eq!(error.method(), "getTest");
        assert!(matches!(error, Error::Timeout { .. }));
        assert_eq!(state.requests.lock().unwrap().len(), 2);
        assert_eq!(state.dropped.load(Ordering::SeqCst), 2);
    }
}
