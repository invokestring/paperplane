use std::collections::VecDeque;
use std::future::Future;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use paperplane_client::{
    Bot, Error, HttpRequest, HttpResponse, Method, Retry, Transport, TransportError,
    TransportFuture,
};
use serde::Serialize;
use serde_json::{Value, json};
use tokio::sync::Notify;
use tokio::time::{Instant, advance};

const TOKEN: &str = "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw";

#[derive(Debug)]
enum Outcome {
    Response(HttpResponse),
    Network,
    Permanent,
}

#[derive(Debug, Default)]
struct State {
    script: Mutex<VecDeque<Outcome>>,
    requests: Mutex<Vec<(Instant, HttpRequest)>>,
    sent: Notify,
}

#[derive(Debug)]
struct Scripted(Arc<State>);

impl Transport for Scripted {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        self.0
            .requests
            .lock()
            .unwrap()
            .push((Instant::now(), request));
        self.0.sent.notify_one();
        let outcome = self
            .0
            .script
            .lock()
            .unwrap()
            .pop_front()
            .expect("test must script every allowed attempt");
        Box::pin(async move {
            match outcome {
                Outcome::Response(response) => Ok(response),
                Outcome::Network => Err(TransportError::new(io::Error::new(
                    io::ErrorKind::ConnectionReset,
                    "connection reset",
                ))),
                Outcome::Permanent => Err(TransportError::permanent(io::Error::new(
                    io::ErrorKind::NotFound,
                    "missing upload",
                ))),
            }
        })
    }
}

fn response(status: u16, body: &Value) -> Outcome {
    Outcome::Response(HttpResponse {
        status,
        body: serde_json::to_vec(body).unwrap(),
    })
}

fn success() -> Outcome {
    response(200, &json!({"ok":true,"result":true}))
}

fn flood(seconds: i64) -> Outcome {
    response(
        429,
        &json!({"ok":false,"error_code":429,"description":"Too Many Requests","parameters":{"retry_after":seconds}}),
    )
}

fn bot(script: Vec<Outcome>, retry: Retry) -> (Bot, Arc<State>) {
    let state = Arc::new(State {
        script: Mutex::new(script.into()),
        ..State::default()
    });
    let bot = Bot::with_transport(TOKEN.parse().unwrap(), Scripted(Arc::clone(&state)))
        .retry(retry)
        .build();
    (bot, state)
}

#[derive(Serialize)]
struct Read {
    value: i64,
}

impl Method for Read {
    const NAME: &'static str = "getTest";
    const IDEMPOTENT: bool = true;
    type Response = Value;
}

#[derive(Serialize)]
struct Write {
    value: i64,
}

impl Method for Write {
    const NAME: &'static str = "sendTest";
    type Response = Value;
}

#[derive(Serialize)]
struct Answer;

impl Method for Answer {
    const NAME: &'static str = "answerTest";
    type Response = Value;
}

#[tokio::test(start_paused = true)]
async fn flood_wait_retries_writes_after_the_server_delay_with_identical_payloads() {
    let (bot, state) = bot(vec![flood(3), success()], Retry::default().max_attempts(3));
    let start = Instant::now();
    assert_eq!(bot.execute(&Write { value: 7 }).await.unwrap(), true);
    let requests = state.requests.lock().unwrap();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].0, start);
    assert_eq!(requests[1].0.duration_since(start), Duration::from_secs(3));
    assert_eq!(requests[0].1.body, requests[1].1.body);
}

#[tokio::test(start_paused = true)]
async fn retry_limit_returns_the_last_api_error_and_counts_the_first_attempt() {
    let (bot, state) = bot(
        vec![flood(1), flood(2), flood(3)],
        Retry::default().max_attempts(3),
    );
    let start = Instant::now();
    let error = bot.execute(&Write { value: 7 }).await.unwrap_err();
    assert_eq!(
        error.as_api().unwrap().retry_after(),
        Some(Duration::from_secs(3))
    );
    assert_eq!(state.requests.lock().unwrap().len(), 3);
    assert_eq!(Instant::now().duration_since(start), Duration::from_secs(3));
}

#[tokio::test(start_paused = true)]
async fn network_failures_retry_only_idempotent_methods_with_capped_exponential_backoff() {
    let retry = Retry::default()
        .max_attempts(4)
        .initial_backoff(Duration::from_secs(2))
        .max_backoff(Duration::from_secs(3))
        .jitter(false);
    let (bot, state) = bot(vec![Outcome::Network, Outcome::Network, success()], retry);
    let start = Instant::now();
    bot.execute(&Read { value: 7 }).await.unwrap();
    let requests = state.requests.lock().unwrap();
    assert_eq!(
        requests
            .iter()
            .map(|(time, _)| time.duration_since(start))
            .collect::<Vec<_>>(),
        [
            Duration::ZERO,
            Duration::from_secs(2),
            Duration::from_secs(5)
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn send_and_answer_network_errors_are_not_retried() {
    let (writer, journal) = bot(vec![Outcome::Network], Retry::default().max_attempts(5));
    assert!(matches!(
        writer.execute(&Write { value: 7 }).await,
        Err(Error::Transport { .. })
    ));
    assert_eq!(journal.requests.lock().unwrap().len(), 1);
    let (answerer, answers) = bot(vec![Outcome::Network], Retry::default().max_attempts(5));
    assert!(matches!(
        answerer.execute(&Answer).await,
        Err(Error::Transport { .. })
    ));
    assert_eq!(answers.requests.lock().unwrap().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn permanent_transport_api_and_decode_errors_are_returned_without_retries() {
    for outcome in [
        Outcome::Permanent,
        response(
            400,
            &json!({"ok":false,"error_code":400,"description":"Bad Request"}),
        ),
        Outcome::Response(HttpResponse {
            status: 502,
            body: b"<html>Bad Gateway</html>".to_vec(),
        }),
    ] {
        let (bot, state) = bot(vec![outcome], Retry::default().max_attempts(5));
        assert!(bot.execute(&Read { value: 7 }).await.is_err());
        assert_eq!(state.requests.lock().unwrap().len(), 1);
    }
}

#[tokio::test(start_paused = true)]
async fn missing_negative_and_unrepresentable_retry_delays_never_panic_or_loop() {
    for outcome in [
        response(
            429,
            &json!({"ok":false,"error_code":429,"description":"missing delay"}),
        ),
        flood(-1),
        flood(i64::MAX),
    ] {
        let (bot, state) = bot(vec![outcome], Retry::default().max_attempts(5));
        let error = bot.execute(&Write { value: 7 }).await.unwrap_err();
        assert_eq!(error.as_api().unwrap().code, 429);
        assert_eq!(state.requests.lock().unwrap().len(), 1);
    }
}

#[tokio::test(start_paused = true)]
async fn nonpositive_attempt_limits_and_disabled_policy_make_only_one_attempt() {
    for retry in [
        Retry::disabled(),
        Retry::default().max_attempts(0),
        Retry::default().max_attempts(-1),
    ] {
        let (bot, state) = bot(vec![flood(1)], retry);
        assert!(bot.execute(&Write { value: 7 }).await.is_err());
        assert_eq!(state.requests.lock().unwrap().len(), 1);
    }
}

#[tokio::test(start_paused = true)]
async fn cancellation_during_flood_wait_prevents_every_later_attempt() {
    let (bot, state) = bot(vec![flood(60)], Retry::default().max_attempts(5));
    let task = tokio::spawn(bot.execute(&Write { value: 7 }));
    state.sent.notified().await;
    tokio::task::yield_now().await;
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    advance(Duration::from_secs(120)).await;
    assert_eq!(state.requests.lock().unwrap().len(), 1);
}

struct Counted(Arc<AtomicUsize>);

impl Serialize for Counted {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.fetch_add(1, Ordering::SeqCst);
        serde::Serialize::serialize(&json!({"body":"encoded once"}), serializer)
    }
}

impl Method for Counted {
    const NAME: &'static str = "getCounted";
    const IDEMPOTENT: bool = true;
    type Response = Value;
}

#[tokio::test(start_paused = true)]
async fn retry_does_not_serialize_or_prepare_the_method_again() {
    fn sendable<T: Future + Send + 'static>(future: T) -> T {
        future
    }

    let calls = Arc::new(AtomicUsize::new(0));
    let (bot, state) = bot(
        vec![Outcome::Network, success()],
        Retry::default().initial_backoff(Duration::ZERO),
    );
    let future = bot.execute(&Counted(Arc::clone(&calls)));
    sendable(future).await.unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let requests = state.requests.lock().unwrap();
    assert_eq!(requests[0].1.body, requests[1].1.body);
}

#[tokio::test(start_paused = true)]
async fn generated_get_methods_retry_network_errors_by_default() {
    let user = json!({"id":42,"is_bot":true,"first_name":"paperplane"});
    let (bot, state) = bot(
        vec![
            Outcome::Network,
            response(200, &json!({"ok":true,"result":user})),
        ],
        Retry::default().initial_backoff(Duration::ZERO),
    );
    assert_eq!(bot.get_me().await.unwrap().id.0, 42);
    let requests = state.requests.lock().unwrap();
    assert_eq!(requests.len(), 2);
    assert!(
        requests
            .iter()
            .all(|(_, request)| request.method == "getMe")
    );
}

#[derive(Clone)]
struct TraceWriter(Arc<Mutex<Vec<u8>>>);

impl io::Write for TraceWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        io::Write::write(&mut *self.0.lock().unwrap(), bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        io::Write::flush(&mut *self.0.lock().unwrap())
    }
}

#[tokio::test(start_paused = true)]
async fn retry_tracing_contains_policy_fields_without_tokens_or_urls() {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let output = Arc::clone(&bytes);
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .without_time()
        .with_ansi(false)
        .with_writer(move || TraceWriter(Arc::clone(&output)))
        .finish();
    tracing::subscriber::set_global_default(subscriber).unwrap();
    let (bot, _) = bot(
        vec![Outcome::Network, flood(2), success()],
        Retry::default().initial_backoff(Duration::ZERO),
    );
    bot.execute(&Read { value: 7 }).await.unwrap();
    let output = String::from_utf8(bytes.lock().unwrap().clone()).unwrap();
    assert!(output.contains("method=\"getTest\""), "{output}");
    assert!(output.contains("attempt=1"), "{output}");
    assert!(output.contains("attempt=2"), "{output}");
    assert!(output.contains("delay_ms=2000"), "{output}");
    assert!(output.contains("reason=\"network\""), "{output}");
    assert!(output.contains("reason=\"flood_wait\""), "{output}");
    assert!(!output.contains(TOKEN), "{output}");
    assert!(!output.contains("https://"), "{output}");
    assert!(!output.contains("value"), "{output}");
}

#[derive(Serialize)]
struct LocalRead;

struct LocalResponse(std::rc::Rc<Value>);

impl<'de> serde::Deserialize<'de> for LocalResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Value::deserialize(deserializer).map(|value| Self(std::rc::Rc::new(value)))
    }
}

impl Method for LocalRead {
    const NAME: &'static str = "getLocal";
    const IDEMPOTENT: bool = true;
    type Response = LocalResponse;
}

#[tokio::test(start_paused = true)]
async fn retry_future_stays_send_with_a_response_that_is_not_send() {
    fn assert_send<T: Send>(_: &T) {}

    let (bot, _) = bot(
        vec![Outcome::Network, success()],
        Retry::default().initial_backoff(Duration::ZERO),
    );
    let future = bot.execute(&LocalRead);
    assert_send(&future);
    assert_eq!(*future.await.unwrap().0, true);
}
