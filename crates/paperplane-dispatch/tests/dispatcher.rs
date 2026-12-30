use std::collections::HashSet;
use std::future::{Future, pending};
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::Poll;
use std::time::Duration;

use futures_util::future::join_all;
use paperplane_client::{Bot, SendMessage};
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{
    Concurrency, Context, Ctx, Data, Dispatcher, DispatcherError, ExecutionError, Extension,
    Extensions, HandlerResult, Next, RouteOutcome, Router, from_fn,
};
use paperplane_test::{MockResponse, MockTransport};
use paperplane_types::{Chat, Message, Update, UserId};
use serde_json::json;
use tokio::sync::{Notify, Semaphore, mpsc};

fn bot() -> Bot {
    Bot::with_transport(
        "42:dispatcher-secret".parse().unwrap(),
        MockTransport::new([]),
    )
    .build()
}

fn update(id: i64, chat: i64) -> Update {
    serde_json::from_value(json!({"update_id":id,"message":{"message_id":id,"date":1,"chat":{"id":chat,"type":"private"},"text":"hello"}})).unwrap()
}

struct Service {
    text: String,
}

#[tokio::test(start_paused = true)]
async fn feed_injects_non_clone_data_and_uses_the_given_bot_for_real_requests() {
    let response: Message = serde_json::from_value(
        json!({"message_id":8,"date":1,"chat":{"id":7,"type":"private"},"text":"answer"}),
    )
    .unwrap();
    let transport = MockTransport::new([MockResponse::ok::<SendMessage>(&response).unwrap()]);
    let journal = transport.journal();
    let bot = Bot::with_transport("42:dispatcher-secret".parse().unwrap(), transport).build();
    let router = Router::new().message(
        any(),
        |message: Ctx<Message>, service: Data<Service>| async move {
            message.answer(service.text.clone()).await?;
            Ok(()) as HandlerResult
        },
    );
    let dispatcher = Dispatcher::new(router).data(Service {
        text: "answer".to_owned(),
    });
    assert_eq!(
        dispatcher.feed(bot, update(7, 7)).await.unwrap(),
        RouteOutcome::Handled
    );
    let sent = journal.expect::<SendMessage>();
    assert_eq!(serde_json::to_value(sent).unwrap()["text"], "answer");
    assert_eq!(journal.snapshot().unwrap().len(), 1);
}

struct AddLayer(u32);

impl Extension for AddLayer {
    fn register(self, router: Router, data: &mut Extensions) -> Router {
        data.insert(self.0);
        router.layer(from_fn(|mut context: Context, next: Next| async move {
            let value = *context.extensions().get::<u32>().unwrap();
            context.extensions_mut().insert(value + 1);
            next.run(context).await
        }))
    }
}

#[tokio::test(start_paused = true)]
async fn extensions_use_existing_router_layers_and_data_scope_is_per_update() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&seen);
    let router = Router::new().message(any(), move |value: Data<u32>| {
        let recorded = Arc::clone(&recorded);
        async move {
            recorded.lock().unwrap().push(*value);
            Ok(()) as HandlerResult
        }
    });
    let dispatcher = Dispatcher::new(router).data(1_u32).extension(AddLayer(10));
    for id in 0..2 {
        dispatcher.feed(bot(), update(id, 7)).await.unwrap();
    }
    let dispatcher = dispatcher.data(20_u32);
    dispatcher.feed(bot(), update(2, 7)).await.unwrap();
    assert_eq!(*seen.lock().unwrap(), [11, 11, 21]);
}

#[tokio::test(start_paused = true)]
async fn repeated_feed_uses_one_executor_and_preserves_per_chat_order() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let active = Arc::new(Mutex::new(HashSet::new()));
    let recorded = Arc::clone(&seen);
    let running = Arc::clone(&active);
    let router = Router::new().message(any(), move |chat: Chat, update: Update| {
        let recorded = Arc::clone(&recorded);
        let running = Arc::clone(&running);
        async move {
            assert!(running.lock().unwrap().insert(chat.id));
            tokio::task::yield_now().await;
            recorded.lock().unwrap().push(update.update_id);
            assert!(running.lock().unwrap().remove(&chat.id));
            Ok(()) as HandlerResult
        }
    });
    let dispatcher = Dispatcher::new(router);
    let bot = bot();
    for result in
        join_all((0..2_000).map(|id| dispatcher.feed(bot.clone(), update(id, id % 2)))).await
    {
        result.unwrap();
    }
    let seen = seen.lock().unwrap();
    for chat in 0..2 {
        assert_eq!(
            seen.iter()
                .copied()
                .filter(|id| id % 2 == chat)
                .collect::<Vec<_>>(),
            (chat..2_000).step_by(2).collect::<Vec<_>>()
        );
    }
    assert!(active.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn concurrency_configuration_is_applied_to_all_feed_calls() {
    for (policy, same_chat, expected) in [
        (Concurrency::Sequential, false, 1),
        (Concurrency::Unordered { limit: 2 }, true, 2),
    ] {
        let (started, mut starts) = mpsc::unbounded_channel();
        let release = Arc::new(Semaphore::new(0));
        let gate = Arc::clone(&release);
        let active = Arc::new(AtomicUsize::new(0));
        let running = Arc::clone(&active);
        let router = Router::new().message(any(), move |update: Update| {
            let started = started.clone();
            let gate = Arc::clone(&gate);
            let running = Arc::clone(&running);
            async move {
                assert!(running.fetch_add(1, Ordering::SeqCst) < expected);
                started.send(update.update_id).unwrap();
                gate.acquire().await.unwrap().forget();
                running.fetch_sub(1, Ordering::SeqCst);
                Ok(()) as HandlerResult
            }
        });
        let dispatcher = Arc::new(Dispatcher::new(router).concurrency(policy));
        let mut tasks = Vec::new();
        for id in 0..4 {
            let dispatcher = Arc::clone(&dispatcher);
            tasks.push(tokio::spawn(async move {
                dispatcher
                    .feed(bot(), update(id, if same_chat { 7 } else { id }))
                    .await
            }));
        }
        for _ in 0..expected {
            starts.recv().await.unwrap();
        }
        assert_eq!(active.load(Ordering::SeqCst), expected);
        release.add_permits(4);
        for task in tasks {
            task.await.unwrap().unwrap();
        }
        assert_eq!(active.load(Ordering::SeqCst), 0);
    }
}

#[tokio::test(start_paused = true)]
async fn invalid_configuration_is_reported_before_dispatch_and_can_be_reconfigured() {
    let dispatcher = Dispatcher::new(Router::new()).concurrency(Concurrency::per_chat(0));
    assert!(matches!(
        dispatcher.feed(bot(), update(7, 7)).await.unwrap_err(),
        DispatcherError::InvalidConcurrency { .. }
    ));
    let dispatcher = dispatcher.concurrency(Concurrency::Sequential);
    assert_eq!(
        dispatcher.feed(bot(), update(7, 7)).await.unwrap(),
        RouteOutcome::Unhandled
    );
}

#[tokio::test(start_paused = true)]
async fn feed_preserves_the_handler_error_and_update_identity() {
    let router = Router::new().message(any(), || async {
        Err(io::Error::other("handler failed").into())
    });
    let error = Dispatcher::new(router)
        .feed(bot(), update(9, 7))
        .await
        .unwrap_err();
    let DispatcherError::Handler {
        bot_id,
        update_id,
        source,
    } = error
    else {
        panic!("expected handler failure")
    };
    assert_eq!(bot_id, UserId(42));
    assert_eq!(update_id, 9);
    assert_eq!(
        source.downcast_ref::<io::Error>().unwrap().to_string(),
        "handler failed"
    );
}

#[tokio::test(start_paused = true)]
async fn dispatcher_timeout_uses_the_existing_handler_boundary() {
    let router = Router::new().message(any(), pending::<HandlerResult>);
    let error = Dispatcher::new(router)
        .handler_timeout(Duration::from_secs(1))
        .feed(bot(), update(7, 7))
        .await
        .unwrap_err();
    let DispatcherError::Handler { source, .. } = error else {
        panic!("expected timeout")
    };
    assert!(matches!(
        source.downcast_ref::<ExecutionError>(),
        Some(ExecutionError::TimedOut { .. })
    ));
}

struct DropProbe(Arc<Notify>);

impl Drop for DropProbe {
    fn drop(&mut self) {
        self.0.notify_one();
    }
}

#[tokio::test(start_paused = true)]
async fn dropping_a_polled_feed_cancels_its_handler() {
    let started = Arc::new(Notify::new());
    let dropped = Arc::new(Notify::new());
    let start = Arc::clone(&started);
    let drop_signal = Arc::clone(&dropped);
    let router = Router::new().message(any(), move || {
        let start = Arc::clone(&start);
        let drop_signal = Arc::clone(&drop_signal);
        async move {
            let _probe = DropProbe(drop_signal);
            start.notify_one();
            pending::<HandlerResult>().await
        }
    });
    let dispatcher = Dispatcher::new(router);
    let mut feed = Box::pin(dispatcher.feed(bot(), update(7, 7)));
    tokio::select! {
        result = &mut feed => panic!("feed finished early: {result:?}"),
        () = started.notified() => {}
    }
    drop(feed);
    dropped.notified().await;
}

#[test]
fn construction_and_unpolled_feed_do_not_start_a_runtime_or_expose_data() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<Dispatcher>();
    let dispatcher = Dispatcher::new(Router::new()).data(Service {
        text: "private-data".to_owned(),
    });
    assert!(!format!("{dispatcher:?}").contains("private-data"));
    let feed = dispatcher.feed(bot(), update(7, 7));
    drop(feed);
}

#[tokio::test(start_paused = true)]
async fn a_feed_future_can_be_polled_manually_without_starting_unrelated_work() {
    let dispatcher = Dispatcher::new(Router::new());
    let mut feed = Box::pin(dispatcher.feed(bot(), update(7, 7)));
    std::future::poll_fn(|cx| {
        assert!(feed.as_mut().poll(cx).is_pending());
        Poll::Ready(())
    })
    .await;
    assert_eq!(feed.await.unwrap(), RouteOutcome::Unhandled);
}

#[tokio::test(start_paused = true)]
async fn fed_updates_see_the_data_of_the_bot_they_were_fed_for() {
    struct Shop(&'static str);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let router = Router::new().message(any(), move |bot: Bot, shop: Option<Data<Shop>>| {
        let log = Arc::clone(&log);
        async move {
            log.lock()
                .unwrap()
                .push((bot.id().0, shop.map(|shop| shop.0.0)));
            Ok(()) as HandlerResult
        }
    });
    let numbered = |id: i64| {
        Bot::with_transport(
            format!("{id}:dispatcher-secret").parse().unwrap(),
            MockTransport::new([]),
        )
        .build()
    };
    let dispatcher = Dispatcher::new(router)
        .bot_data(UserId(42), Shop("books"))
        .bot_data(UserId(43), Shop("games"))
        .bot_data(UserId(43), 5_u8);
    for (id, update_id) in [(43, 1), (42, 2), (44, 3)] {
        assert_eq!(
            dispatcher
                .feed(numbered(id), update(update_id, 7))
                .await
                .unwrap(),
            RouteOutcome::Handled
        );
    }
    assert_eq!(
        *seen.lock().unwrap(),
        [(43, Some("games")), (42, Some("books")), (44, None)]
    );
}
