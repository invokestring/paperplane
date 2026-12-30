use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context as TaskContext, Waker};
use std::time::Duration;

use paperplane_client::{Bot, Retry, SendChatAction};
use paperplane_dispatch::{ChatActionError, ChatActionSender};
use paperplane_test::{MockResponse, MockTransport};
use paperplane_types::{ChatAction, ChatId};
use serde_json::json;

fn bot(responses: Vec<MockResponse>) -> (Bot, MockTransport) {
    let transport = MockTransport::new(responses);
    let bot = Bot::with_transport("42:sender-secret".parse().unwrap(), transport.clone())
        .retry(Retry::disabled())
        .build();
    (bot, transport)
}

fn success() -> MockResponse {
    MockResponse::ok::<SendChatAction>(&true).unwrap()
}

fn sent(transport: &MockTransport) -> usize {
    transport.journal().snapshot().unwrap().len()
}

fn assert_pending(future: Pin<&mut impl Future>) {
    assert!(
        future
            .poll(&mut TaskContext::from_waker(Waker::noop()))
            .is_pending()
    );
}

struct DropFlag(Arc<AtomicBool>);

impl Drop for DropFlag {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

async fn slow_work(seconds: u64) -> &'static str {
    tokio::time::sleep(Duration::from_secs(seconds)).await;
    "готово"
}

#[tokio::test(start_paused = true)]
async fn the_action_is_repeated_every_four_and_a_half_seconds_while_the_work_runs() {
    let (bot, transport) = bot(vec![success(), success(), success()]);
    let request = bot
        .send_chat_action(ChatId(11), ChatAction::UploadPhoto)
        .message_thread_id(7);
    let mut work = Box::pin(ChatActionSender::new(request).run(slow_work(10)));
    assert_eq!(sent(&transport), 0);
    assert_pending(work.as_mut());
    assert_eq!(sent(&transport), 1);
    tokio::time::advance(Duration::from_millis(4_499)).await;
    assert_pending(work.as_mut());
    assert_eq!(sent(&transport), 1);
    tokio::time::advance(Duration::from_millis(1)).await;
    assert_pending(work.as_mut());
    assert_eq!(sent(&transport), 2);
    tokio::time::advance(Duration::from_millis(4_500)).await;
    assert_pending(work.as_mut());
    assert_eq!(sent(&transport), 3);
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_eq!(work.await.unwrap(), "готово");
    let journal = transport.journal();
    for _ in 0..3 {
        assert_eq!(
            serde_json::to_value(journal.expect::<SendChatAction>()).unwrap(),
            json!({"chat_id": 11, "action": "upload_photo", "message_thread_id": 7})
        );
    }
    transport.assert_finished();
}

#[tokio::test(start_paused = true)]
async fn the_interval_is_configurable_and_finished_work_sends_nothing() {
    let (bot, transport) = bot(vec![success(), success()]);
    let request = bot.send_chat_action(ChatId(11), ChatAction::Typing);
    let sender = ChatActionSender::new(request).interval(Duration::from_secs(1));
    assert_eq!(sender.clone().run(async { 5 }).await.unwrap(), 5);
    assert_eq!(sent(&transport), 0);
    let mut work = Box::pin(sender.run(slow_work(2)));
    assert_pending(work.as_mut());
    assert_eq!(sent(&transport), 1);
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_pending(work.as_mut());
    assert_eq!(sent(&transport), 2);
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_eq!(work.await.unwrap(), "готово");
    transport.assert_finished();
}

#[tokio::test(start_paused = true)]
async fn a_rejected_or_unconfirmed_action_cancels_the_work_and_is_returned() {
    let rejected = MockResponse::json::<SendChatAction>(
        400,
        &json!({"ok": false, "error_code": 400, "description": "Bad Request: chat not found"}),
    )
    .unwrap();
    let unconfirmed = MockResponse::ok::<SendChatAction>(&false).unwrap();
    for (response, expect_request_error) in [(rejected, true), (unconfirmed, false)] {
        let (bot, transport) = bot(vec![response]);
        let dropped = Arc::new(AtomicBool::new(false));
        let flag = DropFlag(Arc::clone(&dropped));
        let work = async move {
            let _flag = flag;
            slow_work(10).await
        };
        let request = bot.send_chat_action(ChatId(11), ChatAction::Typing);
        let error = ChatActionSender::new(request).run(work).await.unwrap_err();
        assert_eq!(
            matches!(error, ChatActionError::Request { .. }),
            expect_request_error
        );
        assert_eq!(
            matches!(error, ChatActionError::NotConfirmed),
            !expect_request_error
        );
        assert!(dropped.load(Ordering::SeqCst));
        transport.assert_finished();
    }
}
