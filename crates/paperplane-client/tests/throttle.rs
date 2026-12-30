#![cfg(feature = "throttle")]

use std::fmt;
use std::future::{Future, IntoFuture};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::FutureExt;
use futures_util::future::join_all;
use paperplane_client::{
    AnswerCallbackQuery, Bot, GetMe, HttpRequest, InvalidRate, Rate, SendChatAction, SendMessage,
    Throttle, Transport, TransportFuture,
};
use paperplane_test::{MockResponse, MockTransport};
use paperplane_types::{ChatAction, ChatId, Message, User};
use serde_json::json;
use tokio::time::Instant;

type Log = Arc<Mutex<Vec<(&'static str, u64)>>>;

type Outcome<'a> = Pin<Box<dyn Future<Output = bool> + 'a>>;

struct TimedTransport {
    inner: MockTransport,
    started: Instant,
    log: Log,
}

impl fmt::Debug for TimedTransport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("TimedTransport")
    }
}

impl Transport for TimedTransport {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        self.log
            .lock()
            .unwrap()
            .push((request.method, self.started.elapsed().as_secs()));
        self.inner.send(request)
    }
}

fn sent() -> MockResponse {
    let message: Message = serde_json::from_value(
        json!({"message_id": 1, "date": 1, "chat": {"id": 7, "type": "private"}}),
    )
    .unwrap();
    MockResponse::ok::<SendMessage>(&message).unwrap()
}

fn sent_times(count: usize) -> Vec<MockResponse> {
    (0..count).map(|_| sent()).collect()
}

fn bot(throttle: Throttle, responses: Vec<MockResponse>) -> (Bot, Log) {
    let log = Log::default();
    let transport = TimedTransport {
        inner: MockTransport::new(responses),
        started: Instant::now(),
        log: Arc::clone(&log),
    };
    let bot = Bot::with_transport("42:throttle-secret".parse().unwrap(), transport)
        .throttle(throttle)
        .build();
    (bot, log)
}

fn seconds(log: &Log) -> Vec<u64> {
    log.lock()
        .unwrap()
        .iter()
        .map(|(_, second)| *second)
        .collect()
}

fn sent_in_second(log: &Log, second: u64) -> usize {
    seconds(log)
        .into_iter()
        .filter(|sent| *sent == second)
        .count()
}

#[tokio::test(start_paused = true)]
async fn messages_to_one_chat_are_a_second_apart() {
    let (bot, log) = bot(Throttle::new(), sent_times(3));
    let requests = (0..3).map(|_| bot.send_message(ChatId(7), "hi").into_future());
    for result in join_all(requests).await {
        result.unwrap();
    }
    assert_eq!(seconds(&log), [0, 1, 2]);
}

#[tokio::test(start_paused = true)]
async fn different_chats_share_thirty_messages_a_second() {
    let (bot, log) = bot(Throttle::new(), sent_times(65));
    let requests = (1..=65).map(|chat| bot.send_message(ChatId(chat), "hi").into_future());
    for result in join_all(requests).await {
        result.unwrap();
    }
    assert_eq!(sent_in_second(&log, 0), 30);
    assert_eq!(sent_in_second(&log, 1), 30);
    assert_eq!(sent_in_second(&log, 2), 5);
}

#[tokio::test(start_paused = true)]
async fn a_group_gets_twenty_messages_a_minute() {
    let throttle = Throttle::new().chat(Rate::per_second(100).unwrap());
    let (bot, log) = bot(throttle, sent_times(21));
    let requests = (0..21).map(|_| bot.send_message(ChatId(-100_123), "hi").into_future());
    for result in join_all(requests).await {
        result.unwrap();
    }
    assert_eq!(sent_in_second(&log, 0), 20);
    assert_eq!(sent_in_second(&log, 60), 1);
}

#[tokio::test(start_paused = true)]
async fn a_group_is_also_held_to_the_chat_limit() {
    let (bot, log) = bot(Throttle::new(), sent_times(3));
    let requests = (0..3).map(|_| bot.send_message(ChatId(-100_123), "hi").into_future());
    for result in join_all(requests).await {
        result.unwrap();
    }
    assert_eq!(seconds(&log), [0, 1, 2]);
}

#[tokio::test(start_paused = true)]
async fn answers_to_queries_overtake_queued_messages() {
    let answered = MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap();
    let throttle = Throttle::new().global(Rate::per_second(1).unwrap());
    let (bot, log) = bot(throttle, vec![sent(), answered, sent(), sent()]);
    let message = |chat: i64| -> Outcome<'_> {
        let request = bot.send_message(ChatId(chat), "hi");
        Box::pin(async move { request.await.is_ok() })
    };
    let answer: Outcome<'_> =
        Box::pin(async { bot.answer_callback_query("query-1").await.is_ok() });
    let requests = vec![message(1), message(2), message(3), answer];
    assert_eq!(join_all(requests).await, [true; 4]);
    assert_eq!(
        *log.lock().unwrap(),
        [
            ("sendMessage", 0),
            ("answerCallbackQuery", 1),
            ("sendMessage", 2),
            ("sendMessage", 3),
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn paid_broadcasts_skip_the_chat_limit_and_have_their_own_rate() {
    let (bot, log) = bot(Throttle::new(), sent_times(5));
    let paid = |bot: &Bot| {
        bot.send_message(ChatId(7), "hi")
            .allow_paid_broadcast(true)
            .into_future()
    };
    for result in join_all((0..5).map(|_| paid(&bot))).await {
        result.unwrap();
    }
    assert_eq!(seconds(&log), [0, 0, 0, 0, 0]);
    let throttle = Throttle::new().paid_broadcast(Rate::per_second(2).unwrap());
    let (bot, log) = self::bot(throttle, sent_times(5));
    for result in join_all((0..5).map(|_| paid(&bot))).await {
        result.unwrap();
    }
    assert_eq!(seconds(&log), [0, 0, 1, 1, 2]);
}

#[tokio::test(start_paused = true)]
async fn chat_actions_and_reads_are_never_delayed() {
    let me: User =
        serde_json::from_value(json!({"id": 42, "is_bot": true, "first_name": "bot"})).unwrap();
    let mut responses: Vec<_> = (0..5)
        .map(|_| MockResponse::ok::<SendChatAction>(&true).unwrap())
        .collect();
    responses.push(MockResponse::ok::<GetMe>(&me).unwrap());
    let (bot, log) = bot(Throttle::new(), responses);
    for _ in 0..5 {
        bot.send_chat_action(ChatId(7), ChatAction::Typing)
            .await
            .unwrap();
    }
    bot.get_me().await.unwrap();
    assert_eq!(seconds(&log), [0, 0, 0, 0, 0, 0]);
}

#[tokio::test(start_paused = true)]
async fn an_abandoned_request_gives_its_place_to_the_next_one() {
    let (bot, log) = bot(Throttle::new(), sent_times(2));
    bot.send_message(ChatId(7), "first").await.unwrap();
    let abandoned = tokio::time::timeout(
        Duration::from_millis(10),
        bot.send_message(ChatId(7), "abandoned"),
    )
    .await;
    assert!(abandoned.is_err());
    bot.send_message(ChatId(7), "third").await.unwrap();
    assert_eq!(seconds(&log), [0, 1]);
}

#[tokio::test(start_paused = true)]
async fn a_bot_with_another_token_keeps_the_limits_but_counts_separately() {
    let (bot, log) = bot(Throttle::new(), sent_times(3));
    let other = bot.with_token("43:other-secret".parse().unwrap());
    let requests =
        [&bot, &other, &other].map(|bot| bot.send_message(ChatId(7), "hi").into_future());
    for result in join_all(requests).await {
        result.unwrap();
    }
    assert_eq!(seconds(&log), [0, 0, 1]);
}

#[test]
fn a_rate_needs_a_positive_count_and_a_window_of_at_most_a_day() {
    assert_eq!(Rate::new(0, Duration::from_secs(1)), Err(InvalidRate));
    assert_eq!(Rate::new(1, Duration::ZERO), Err(InvalidRate));
    assert_eq!(
        Rate::new(1, Duration::from_secs(24 * 60 * 60 + 1)),
        Err(InvalidRate)
    );
    assert_eq!(Rate::per_second(0), Err(InvalidRate));
    assert_eq!(Rate::per_minute(0), Err(InvalidRate));
    let rate = Rate::per_minute(20).unwrap();
    assert_eq!(rate.count(), 20);
    assert_eq!(rate.window(), Duration::from_secs(60));
    assert_eq!(
        Rate::per_second(30).unwrap(),
        Rate::new(30, Duration::from_secs(1)).unwrap()
    );
}

#[test]
fn without_a_tokio_runtime_requests_are_sent_without_waiting() {
    let transport = MockTransport::new(sent_times(2));
    let bot = Bot::with_transport("42:throttle-secret".parse().unwrap(), transport.clone())
        .throttle(Throttle::new())
        .build();
    for _ in 0..2 {
        let outcome = bot
            .send_message(ChatId(7), "hi")
            .into_future()
            .now_or_never();
        assert!(outcome.is_some_and(|sent| sent.is_ok()));
    }
    transport.assert_finished();
}
