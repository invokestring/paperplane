use std::fmt;
use std::future::pending;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use paperplane_client::{
    Bot, CopyMessage, HttpRequest, Retry, SendMessage, Transport, TransportFuture,
};
use paperplane_fsm::{
    Broadcast, BroadcastError, BroadcastReport, MemoryStorage, Storage, StorageKey,
};
use paperplane_test::{Journal, MockResponse, MockTransport};
use paperplane_types::{ChatId, Message, MessageId, UserId};
use serde_json::json;
use tokio::sync::Notify;
use tokio::time::Instant;

fn message() -> Message {
    serde_json::from_value(
        json!({"message_id": 1, "date": 1, "chat": {"id": 7, "type": "private"}}),
    )
    .unwrap()
}

fn sent() -> MockResponse {
    MockResponse::ok::<SendMessage>(&message()).unwrap()
}

fn rejected(code: i32, description: &str) -> MockResponse {
    MockResponse::json::<SendMessage>(
        u16::try_from(code).unwrap(),
        &json!({"ok": false, "error_code": code, "description": description}),
    )
    .unwrap()
}

fn bot(responses: impl IntoIterator<Item = MockResponse>) -> (Bot, Journal) {
    let transport = MockTransport::new(responses);
    let journal = transport.journal();
    let bot = Bot::with_transport("42:broadcast-secret".parse().unwrap(), transport)
        .retry(Retry::disabled())
        .build();
    (bot, journal)
}

fn texts_sent_to(journal: &Journal) -> Vec<i64> {
    let mut chats = Vec::new();
    while journal.remaining_requests().unwrap() > 0 {
        let request = journal.expect::<SendMessage>();
        let chat = serde_json::to_value(&request.chat_id).unwrap();
        chats.push(chat.as_i64().unwrap());
    }
    chats
}

#[tokio::test]
async fn every_recipient_gets_the_message_and_the_report_sorts_the_outcomes() {
    let (bot, journal) = bot([
        sent(),
        rejected(403, "Forbidden: bot was blocked by the user"),
        rejected(403, "Forbidden: user is deactivated"),
        rejected(400, "Bad Request: chat not found"),
        sent(),
    ]);
    let report = Broadcast::new(bot, [1, 2, 3, 4, 5].map(ChatId))
        .concurrency(1)
        .send(|bot, chat| bot.send_message(chat, "sale"))
        .await
        .unwrap();
    assert_eq!(report.delivered, 2);
    assert_eq!(report.blocked, [ChatId(2), ChatId(3)]);
    assert_eq!(report.failed.len(), 1);
    assert_eq!(report.failed[0].chat_id, ChatId(4));
    assert!(report.failed[0].error.contains("chat not found"));
    assert!(!report.failed[0].error.contains("broadcast-secret"));
    assert_eq!(texts_sent_to(&journal), [1, 2, 3, 4, 5]);
}

#[tokio::test]
async fn a_copy_broadcast_copies_one_message_to_everyone() {
    let copied = || {
        let id: MessageId = serde_json::from_value(json!({"message_id": 9})).unwrap();
        MockResponse::ok::<CopyMessage>(&id).unwrap()
    };
    let (bot, journal) = bot([copied(), copied()]);
    let report = Broadcast::new(bot, [ChatId(1), ChatId(2)])
        .copy(ChatId(-100_500), 77)
        .await
        .unwrap();
    assert_eq!(report.delivered, 2);
    for chat in [1, 2] {
        assert_eq!(
            serde_json::to_value(journal.expect::<CopyMessage>()).unwrap(),
            json!({"chat_id": chat, "from_chat_id": -100_500, "message_id": 77})
        );
    }
}

struct Gate {
    inner: MockTransport,
    allowed: usize,
    seen: AtomicUsize,
    reached: Arc<Notify>,
}

impl fmt::Debug for Gate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Gate")
    }
}

impl Transport for Gate {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        if self.seen.fetch_add(1, Ordering::SeqCst) >= self.allowed {
            self.reached.notify_one();
            return Box::pin(pending());
        }
        self.inner.send(request)
    }
}

#[tokio::test]
async fn an_interrupted_broadcast_resumes_from_its_checkpoint() {
    let storage = Arc::new(MemoryStorage::new());
    let recipients = [10, 20, 30, 40, 50].map(ChatId);
    let reached = Arc::new(Notify::new());
    let first = MockTransport::new([
        sent(),
        rejected(403, "Forbidden: bot was blocked by the user"),
    ]);
    let gate = Gate {
        inner: first.clone(),
        allowed: 2,
        seen: AtomicUsize::new(0),
        reached: Arc::clone(&reached),
    };
    let gated = Bot::with_transport("42:broadcast-secret".parse().unwrap(), gate)
        .retry(Retry::disabled())
        .build();
    let interrupted = Broadcast::new(gated, recipients)
        .concurrency(1)
        .checkpoint(Arc::clone(&storage), "spring-sale")
        .send(|bot, chat| bot.send_message(chat, "sale"));
    tokio::select! {
        result = interrupted => panic!("the broadcast should still be waiting: {result:?}"),
        () = reached.notified() => {}
    }
    first.assert_finished();
    let (bot, journal) = bot([sent(), sent(), sent()]);
    let report = Broadcast::new(bot, recipients)
        .concurrency(1)
        .checkpoint(Arc::clone(&storage), "spring-sale")
        .send(|bot, chat| bot.send_message(chat, "sale"))
        .await
        .unwrap();
    assert_eq!(texts_sent_to(&journal), [30, 40, 50]);
    assert_eq!(report.delivered, 4);
    assert_eq!(report.blocked, [ChatId(20)]);
    assert_eq!(report.failed, []);
}

#[tokio::test]
async fn a_finished_broadcast_is_not_sent_again() {
    let storage = Arc::new(MemoryStorage::new());
    let (bot, _journal) = bot([sent(), sent()]);
    let finished = Broadcast::new(bot.clone(), [ChatId(1), ChatId(2)])
        .checkpoint(Arc::clone(&storage), "news")
        .send(|bot, chat| bot.send_message(chat, "news"))
        .await
        .unwrap();
    let again = Broadcast::new(bot, [ChatId(1), ChatId(2)])
        .checkpoint(Arc::clone(&storage), "news")
        .send(|bot, chat| bot.send_message(chat, "news"))
        .await
        .unwrap();
    assert_eq!(again, finished);
    assert_eq!(again.delivered, 2);
    let key = StorageKey::new(UserId(42)).destiny("broadcast:news");
    assert!(storage.get_data(&key).await.unwrap().is_some());
}

#[derive(Debug)]
struct DelayedSend {
    inner: MockTransport,
    started: Arc<Notify>,
    release: Arc<Notify>,
}

impl Transport for DelayedSend {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        Box::pin(async move {
            self.started.notify_one();
            self.release.notified().await;
            self.inner.send(request).await
        })
    }
}

#[tokio::test(start_paused = true)]
async fn simultaneous_runs_of_one_checkpoint_send_to_each_recipient_once() {
    let storage = MemoryStorage::new();
    let started = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let transport = MockTransport::new([sent()]);
    let first = Bot::with_transport(
        "42:broadcast-secret".parse().unwrap(),
        DelayedSend {
            inner: transport.clone(),
            started: Arc::clone(&started),
            release: Arc::clone(&release),
        },
    )
    .build();
    let (second, journal) = bot([sent()]);
    let send = |bot, storage: MemoryStorage| {
        Broadcast::new(bot, [ChatId(1)])
            .checkpoint(storage, "news")
            .send(|bot, chat| bot.send_message(chat, "news"))
    };
    let first = tokio::spawn(send(first, storage.clone()));
    started.notified().await;
    let second = send(second, storage);
    tokio::pin!(second);
    tokio::select! {
        biased;
        result = &mut second => panic!("another sender already owns this checkpoint: {result:?}"),
        () = tokio::task::yield_now() => {}
    }
    assert_eq!(journal.snapshot().unwrap(), []);
    release.notify_one();
    assert_eq!(second.await.unwrap(), first.await.unwrap().unwrap());
    assert_eq!(texts_sent_to(&transport.journal()), [1]);
    assert_eq!(journal.snapshot().unwrap(), []);
}

#[tokio::test]
async fn a_checkpoint_refuses_a_different_list_of_recipients() {
    let storage = Arc::new(MemoryStorage::new());
    let (bot, journal) = bot([sent(), sent(), sent()]);
    Broadcast::new(bot.clone(), [ChatId(1), ChatId(2)])
        .checkpoint(Arc::clone(&storage), "news")
        .send(|bot, chat| bot.send_message(chat, "news"))
        .await
        .unwrap();
    for changed in [
        vec![ChatId(2), ChatId(1)],
        vec![ChatId(1)],
        vec![ChatId(1), ChatId(3)],
    ] {
        let error = Broadcast::new(bot.clone(), changed)
            .checkpoint(Arc::clone(&storage), "news")
            .send(|bot, chat| bot.send_message(chat, "news"))
            .await
            .unwrap_err();
        assert!(matches!(error, BroadcastError::RecipientsChanged { ref id } if id == "news"));
    }
    let other = Broadcast::new(bot, [ChatId(1)])
        .checkpoint(Arc::clone(&storage), "other")
        .send(|bot, chat| bot.send_message(chat, "news"))
        .await
        .unwrap();
    assert_eq!(other.delivered, 1);
    assert_eq!(journal.snapshot().unwrap().len(), 3);
}

#[tokio::test]
async fn a_broken_checkpoint_or_zero_concurrency_is_an_error_before_sending() {
    let storage = Arc::new(MemoryStorage::new());
    let key = StorageKey::new(UserId(42)).destiny("broadcast:news");
    storage
        .set_data(&key, Some(json!({"next": "broken"})))
        .await
        .unwrap();
    let (bot, journal) = bot([]);
    let broken = Broadcast::new(bot.clone(), [ChatId(1)])
        .checkpoint(Arc::clone(&storage), "news")
        .send(|bot, chat| bot.send_message(chat, "news"))
        .await
        .unwrap_err();
    assert!(matches!(broken, BroadcastError::Checkpoint { .. }));
    let zero = Broadcast::new(bot, [ChatId(1)])
        .concurrency(0)
        .send(|bot, chat| bot.send_message(chat, "news"))
        .await
        .unwrap_err();
    assert!(matches!(zero, BroadcastError::ZeroConcurrency));
    assert_eq!(journal.snapshot().unwrap(), []);
}

struct Slow {
    inner: MockTransport,
}

impl fmt::Debug for Slow {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Slow")
    }
}

impl Transport for Slow {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        Box::pin(async move {
            tokio::time::sleep(Duration::from_secs(1)).await;
            self.inner.send(request).await
        })
    }
}

#[tokio::test(start_paused = true)]
async fn requests_run_side_by_side_up_to_the_concurrency_limit() {
    let inner = MockTransport::new((0..6).map(|_| sent()));
    let bot = Bot::with_transport("42:broadcast-secret".parse().unwrap(), Slow { inner })
        .retry(Retry::disabled())
        .build();
    let started = Instant::now();
    let report = Broadcast::new(bot, (1..=6).map(ChatId))
        .concurrency(3)
        .send(|bot, chat| bot.send_message(chat, "hi"))
        .await
        .unwrap();
    assert_eq!(report.delivered, 6);
    assert_eq!(started.elapsed(), Duration::from_secs(2));
}

#[test]
fn an_empty_report_has_nothing_delivered_blocked_or_failed() {
    let report = BroadcastReport::default();
    assert_eq!(report.delivered, 0);
    assert_eq!(report.blocked, []);
    assert_eq!(report.failed, []);
}
