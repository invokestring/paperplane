use std::future::{Future, pending};
use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context as TaskContext, Waker};
use std::time::Duration;

use paperplane_client::{Bot, HttpRequest, Retry, SendChatAction, Transport, TransportFuture};
use paperplane_dispatch::filters::{any, text_eq};
use paperplane_dispatch::{
    ChatActionError, ChatActionMiddleware, Context, Data, Handler, HandlerResult, RouteOutcome,
    Router, Skip,
};
use paperplane_test::{MockResponse, MockTransport};
use paperplane_types::{ChatAction, ChatId, Recipient, UserId};
use serde_json::{Value, json};

fn bot(responses: Vec<MockResponse>) -> (Bot, MockTransport) {
    let transport = MockTransport::new(responses);
    let bot = Bot::with_transport("42:chat-action-secret".parse().unwrap(), transport.clone())
        .retry(Retry::disabled())
        .build();
    (bot, transport)
}

fn success() -> MockResponse {
    MockResponse::ok::<SendChatAction>(&true).unwrap()
}

fn message() -> Value {
    json!({
        "message_id":7,"date":1,"chat":{"id":11,"type":"private"},
        "from":{"id":5,"is_bot":false,"first_name":"actor"},"text":"hello"
    })
}

fn context(bot: Bot, kind: &str, event: Value) -> Context {
    let mut update = json!({"update_id":17});
    update[kind] = event;
    Context::new(bot, serde_json::from_value(update).unwrap())
}

fn assert_pending(future: Pin<&mut impl Future>) {
    assert!(
        future
            .poll(&mut TaskContext::from_waker(Waker::noop()))
            .is_pending()
    );
}

async fn slow_handler() -> HandlerResult {
    tokio::time::sleep(Duration::from_secs(10)).await;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn route_flag_refreshes_every_four_and_a_half_seconds_until_the_handler_finishes() {
    let (bot, transport) = bot(vec![success(), success(), success()]);
    let router = Router::new().message(any(), slow_handler.with(ChatAction::Typing));
    let mut future = Box::pin(router.dispatch(context(bot, "message", message())));
    assert_eq!(transport.journal().snapshot().unwrap(), []);
    assert_pending(future.as_mut());
    assert_eq!(transport.journal().snapshot().unwrap().len(), 1);
    tokio::time::advance(Duration::from_millis(4_499)).await;
    assert_pending(future.as_mut());
    assert_eq!(transport.journal().snapshot().unwrap().len(), 1);
    tokio::time::advance(Duration::from_millis(1)).await;
    assert_pending(future.as_mut());
    assert_eq!(transport.journal().snapshot().unwrap().len(), 2);
    tokio::time::advance(Duration::from_millis(4_500)).await;
    assert_pending(future.as_mut());
    assert_eq!(transport.journal().snapshot().unwrap().len(), 3);
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_eq!(future.await.unwrap(), RouteOutcome::Handled);
    tokio::time::advance(Duration::from_secs(20)).await;
    for _ in 0..3 {
        let request = transport.journal().expect::<SendChatAction>();
        assert_eq!(request.chat_id, Recipient::Id(ChatId(11)));
        assert_eq!(request.action, ChatAction::Typing);
        assert_eq!(request.message_thread_id, None);
        assert_eq!(request.business_connection_id, None);
    }
    assert_eq!(transport.journal().snapshot().unwrap().len(), 3);
    transport.assert_finished();
}

#[tokio::test(start_paused = true)]
async fn fast_success_error_and_skip_do_not_send_unnecessary_actions() {
    for outcome in 0..3 {
        let (bot, transport) = bot(vec![]);
        let router = Router::new().message(
            any(),
            (move || async move {
                match outcome {
                    0 => Ok(()),
                    1 => Err(io::Error::other("handler failure").into()),
                    _ => Err(Skip.into()),
                }
            })
            .with(ChatAction::Typing),
        );
        let result = router.dispatch(context(bot, "message", message())).await;
        match outcome {
            0 => assert_eq!(result.unwrap(), RouteOutcome::Handled),
            1 => assert_eq!(
                result
                    .unwrap_err()
                    .downcast::<io::Error>()
                    .unwrap()
                    .to_string(),
                "handler failure"
            ),
            _ => assert_eq!(result.unwrap(), RouteOutcome::Unhandled),
        }
        assert_eq!(transport.journal().snapshot().unwrap(), []);
        transport.assert_finished();
    }
}

#[tokio::test(start_paused = true)]
async fn rejected_and_unflagged_routes_do_not_send_actions() {
    let (bot, transport) = bot(vec![]);
    let router = Router::new()
        .message(text_eq("other"), slow_handler.with(ChatAction::Typing))
        .message(any(), slow_handler);
    assert_eq!(
        router
            .dispatch(context(bot, "message", message()))
            .await
            .unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(transport.journal().snapshot().unwrap(), []);
    transport.assert_finished();
}

#[tokio::test(start_paused = true)]
async fn message_and_callback_actions_preserve_the_topic_and_business_connection() {
    for kind in [
        "message",
        "edited_message",
        "business_message",
        "edited_business_message",
        "guest_message",
        "callback_query",
    ] {
        let (bot, transport) = bot(vec![success()]);
        let mut event = message();
        event["message_thread_id"] = json!(29);
        event["business_connection_id"] = json!("business");
        if kind == "callback_query" {
            event = json!({"id":"callback","from":{"id":5,"is_bot":false,"first_name":"actor"},"chat_instance":"instance","message":event});
        }
        let router = Router::new()
            .inner_event_layer(ChatActionMiddleware::new(ChatAction::UploadPhoto))
            .message(any(), slow_handler)
            .edited_message(any(), slow_handler)
            .business_message(any(), slow_handler)
            .edited_business_message(any(), slow_handler)
            .guest_message(any(), slow_handler)
            .callback_query(any(), slow_handler);
        let mut future = Box::pin(router.dispatch(context(bot, kind, event)));
        assert_pending(future.as_mut());
        let request = transport.journal().expect::<SendChatAction>();
        assert_eq!(request.chat_id, Recipient::Id(ChatId(11)));
        assert_eq!(request.action, ChatAction::UploadPhoto);
        assert_eq!(request.message_thread_id, Some(29));
        assert_eq!(request.business_connection_id.as_deref(), Some("business"));
        drop(future);
        transport.assert_finished();
    }
}

#[tokio::test(start_paused = true)]
async fn channels_direct_messages_and_updates_without_a_chat_pass_without_requests() {
    let mut channel = message();
    channel["chat"]["type"] = json!("channel");
    channel["chat"]["title"] = json!("channel");
    let mut direct = message();
    direct["direct_messages_topic"] = json!({"topic_id":3});
    let mut direct_chat = message();
    direct_chat["chat"]["is_direct_messages"] = json!(true);
    let inline = json!({"id":"callback","from":{"id":5,"is_bot":false,"first_name":"actor"},"chat_instance":"instance","inline_message_id":"inline"});
    for (kind, event) in [
        ("channel_post", channel),
        ("message", direct),
        ("message", direct_chat),
        ("callback_query", inline),
        ("future", json!({})),
    ] {
        let (bot, transport) = bot(vec![]);
        let router = Router::new()
            .inner_event_layer(ChatActionMiddleware::new(ChatAction::Typing))
            .channel_post(any(), slow_handler)
            .message(any(), slow_handler)
            .callback_query(any(), slow_handler)
            .unknown(any(), slow_handler);
        assert_eq!(
            router.dispatch(context(bot, kind, event)).await.unwrap(),
            RouteOutcome::Handled
        );
        assert_eq!(transport.journal().snapshot().unwrap(), []);
        transport.assert_finished();
    }
}

#[tokio::test(start_paused = true)]
async fn inaccessible_callback_uses_its_chat_without_fabricating_topic_information() {
    let (bot, transport) = bot(vec![success()]);
    let router = Router::new().callback_query(any(), slow_handler.with(ChatAction::Typing));
    let event = json!({"id":"callback","from":{"id":5,"is_bot":false,"first_name":"actor"},"chat_instance":"instance","message":{"message_id":7,"date":0,"chat":{"id":11,"type":"private"}}});
    let mut future = Box::pin(router.dispatch(context(bot, "callback_query", event)));
    assert_pending(future.as_mut());
    let request = transport.journal().expect::<SendChatAction>();
    assert_eq!(request.chat_id, Recipient::Id(ChatId(11)));
    assert_eq!(request.message_thread_id, None);
    assert_eq!(request.business_connection_id, None);
    drop(future);
    transport.assert_finished();
}

#[tokio::test(start_paused = true)]
async fn non_message_events_keep_their_business_connection_or_thread() {
    let deleted = json!({"business_connection_id":"business","chat":{"id":11,"type":"private"},"message_ids":[7]});
    let stopped = json!({"chat":{"id":11,"type":"private"},"message_thread_id":29,"draft_id":7});
    for (kind, event, connection, thread) in [
        ("deleted_business_messages", deleted, Some("business"), None),
        ("stopped_message_generation", stopped, None, Some(29)),
    ] {
        let (bot, transport) = bot(vec![success()]);
        let router = Router::new()
            .deleted_business_messages(any(), slow_handler.with(ChatAction::Typing))
            .stopped_message_generation(any(), slow_handler.with(ChatAction::Typing));
        let mut future = Box::pin(router.dispatch(context(bot, kind, event)));
        assert_pending(future.as_mut());
        let request = transport.journal().expect::<SendChatAction>();
        assert_eq!(request.chat_id, Recipient::Id(ChatId(11)));
        assert_eq!(request.business_connection_id.as_deref(), connection);
        assert_eq!(request.message_thread_id, thread);
        drop(future);
        transport.assert_finished();
    }
}

#[tokio::test(start_paused = true)]
async fn flag_preserves_extraction_and_does_not_require_clone_or_debug_for_the_handler() {
    struct Captured(Arc<AtomicUsize>);
    impl Captured {
        fn record(&self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }
    let calls = Arc::new(AtomicUsize::new(0));
    let captured = Captured(Arc::clone(&calls));
    let handler = (move |Data(value): Data<u32>, bot: Bot| {
        captured.record();
        async move {
            assert_eq!(*value, 31);
            assert_eq!(bot.id(), UserId(42));
            tokio::time::sleep(Duration::from_secs(1)).await;
            Ok(())
        }
    })
    .with(ChatAction::Typing);
    let (bot, transport) = bot(vec![success()]);
    let router = Router::new().message(any(), handler);
    let mut context = context(bot, "message", message());
    context.extensions_mut().insert(31_u32);
    assert_eq!(
        router.dispatch(context).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    transport.assert_finished();
}

#[tokio::test(start_paused = true)]
async fn skipped_route_stops_its_action_before_trying_the_next_handler() {
    let (bot, transport) = bot(vec![success()]);
    let router = Router::new()
        .message(
            any(),
            (|| async {
                tokio::time::sleep(Duration::from_secs(1)).await;
                Err(Skip.into())
            })
            .with(ChatAction::UploadPhoto),
        )
        .message(any(), slow_handler);
    assert_eq!(
        router
            .dispatch(context(bot, "message", message()))
            .await
            .unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(transport.journal().snapshot().unwrap().len(), 1);
    transport.assert_finished();
}

#[tokio::test(start_paused = true)]
async fn successful_actions_preserve_the_original_handler_error() {
    let (bot, transport) = bot(vec![success()]);
    let router = Router::new().message(
        any(),
        (|| async {
            tokio::time::sleep(Duration::from_secs(1)).await;
            Err(io::Error::other("original failure").into())
        })
        .with(ChatAction::Typing),
    );
    let error = router
        .dispatch(context(bot, "message", message()))
        .await
        .unwrap_err();
    assert_eq!(
        error.downcast::<io::Error>().unwrap().to_string(),
        "original failure"
    );
    transport.assert_finished();
}

#[tokio::test(start_paused = true)]
async fn concurrent_calls_of_the_same_flagged_handler_use_independent_destinations() {
    let (bot, transport) = bot(vec![success(), success()]);
    let router = Router::new().message(
        any(),
        (|| async {
            tokio::time::sleep(Duration::from_secs(1)).await;
            Ok(())
        })
        .with(ChatAction::Typing),
    );
    let first = context(bot.clone(), "message", message());
    let mut second = message();
    second["chat"]["id"] = json!(22);
    let second = context(bot, "message", second);
    let mut future =
        Box::pin(async { tokio::join!(router.dispatch(first), router.dispatch(second)) });
    assert_pending(future.as_mut());
    assert_eq!(
        transport.journal().expect::<SendChatAction>().chat_id,
        Recipient::Id(ChatId(11))
    );
    assert_eq!(
        transport.journal().expect::<SendChatAction>().chat_id,
        Recipient::Id(ChatId(22))
    );
    tokio::time::advance(Duration::from_secs(1)).await;
    let (first, second) = future.await;
    assert_eq!(first.unwrap(), RouteOutcome::Handled);
    assert_eq!(second.unwrap(), RouteOutcome::Handled);
    transport.assert_finished();
}

#[tokio::test(start_paused = true)]
async fn action_api_failure_and_false_response_are_reported_and_cancel_the_handler() {
    let responses = [
        MockResponse::json::<SendChatAction>(
            403,
            &json!({"ok":false,"error_code":403,"description":"blocked"}),
        )
        .unwrap(),
        MockResponse::ok::<SendChatAction>(&false).unwrap(),
    ];
    for response in responses {
        let (bot, transport) = bot(vec![response]);
        let router = Router::new().message(any(), slow_handler.with(ChatAction::Typing));
        let mut context = context(bot, "message", message());
        let retained = Arc::new(());
        let observer = Arc::downgrade(&retained);
        context.extensions_mut().insert(retained);
        let error = router
            .dispatch(context)
            .await
            .unwrap_err()
            .downcast::<ChatActionError>()
            .unwrap();
        match error.as_ref() {
            ChatActionError::Request { source } => assert_eq!(source.as_api().unwrap().code, 403),
            ChatActionError::NotConfirmed => {
                assert!(std::error::Error::source(error.as_ref()).is_none());
            }
            other => panic!("unexpected action error: {other:?}"),
        }
        assert!(observer.upgrade().is_none());
        transport.assert_finished();
    }
}

#[derive(Debug)]
struct WaitingTransport {
    started: Arc<AtomicUsize>,
    dropped: Arc<AtomicUsize>,
}

struct RequestDrop(Arc<AtomicUsize>);

impl Drop for RequestDrop {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

impl Transport for WaitingTransport {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        Box::pin(async move {
            assert_eq!(request.method, "sendChatAction");
            self.started.fetch_add(1, Ordering::SeqCst);
            let _retained = RequestDrop(Arc::clone(&self.dropped));
            pending().await
        })
    }
}

#[tokio::test(start_paused = true)]
async fn handler_completion_and_cancellation_drop_an_in_flight_action_request() {
    for cancel in [false, true] {
        let started = Arc::new(AtomicUsize::new(0));
        let dropped = Arc::new(AtomicUsize::new(0));
        let bot = Bot::with_transport(
            "42:chat-action-secret".parse().unwrap(),
            WaitingTransport {
                started: Arc::clone(&started),
                dropped: Arc::clone(&dropped),
            },
        )
        .retry(Retry::disabled())
        .build();
        let router = Router::new().message(any(), slow_handler.with(ChatAction::Typing));
        let mut context = context(bot, "message", message());
        let retained = Arc::new(());
        let observer = Arc::downgrade(&retained);
        context.extensions_mut().insert(retained);
        let mut future = Box::pin(router.dispatch(context));
        assert_pending(future.as_mut());
        assert_eq!(started.load(Ordering::SeqCst), 1);
        assert_eq!(dropped.load(Ordering::SeqCst), 0);
        if cancel {
            drop(future);
        } else {
            tokio::time::advance(Duration::from_secs(10)).await;
            assert_eq!(future.await.unwrap(), RouteOutcome::Handled);
        }
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
        assert!(observer.upgrade().is_none());
        tokio::time::advance(Duration::from_secs(20)).await;
        assert_eq!(started.load(Ordering::SeqCst), 1);
    }
}
