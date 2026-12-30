use std::future::{pending, ready};
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use paperplane_client::{
    Bot, DeleteWebhook, GetMe, GetUpdates, HttpBody, HttpRequest, Retry, SendMessage,
    SetMyCommands, Transport, TransportError, TransportFuture,
};
use paperplane_dispatch::filters::{any, command};
use paperplane_dispatch::{
    BotCommands, BotUser, Bots, BotsError, CommandMatch, CommandSet, Concurrency, Data, Dispatcher,
    DispatcherError, HandlerError, HandlerResult, LifecycleError, Router,
};
use paperplane_test::{Journal, MockResponse, MockTransport};
use paperplane_types::{BotCommand, ChatId, Message, Update, User, UserId};
use serde_json::json;
use tokio::sync::{Barrier, Notify, Semaphore, mpsc};

fn user(id: i64) -> User {
    serde_json::from_value(
        json!({"id":id,"is_bot":true,"first_name":"bot","username":format!("bot{id}")}),
    )
    .unwrap()
}

fn update(id: i64) -> Update {
    serde_json::from_value(json!({"update_id":id,"message":{"message_id":id,"date":1,"chat":{"id":7,"type":"private"},"text":format!("/start@bot{id}")}})).unwrap()
}

fn message() -> Message {
    serde_json::from_value(json!({"message_id":1,"date":1,"chat":{"id":7,"type":"private"}}))
        .unwrap()
}

#[derive(Debug, Default)]
struct Control {
    polls: AtomicUsize,
    stalled: Notify,
    dropped: Notify,
}

struct RequestDrop(Arc<Control>);

impl Drop for RequestDrop {
    fn drop(&mut self) {
        self.0.dropped.notify_one();
    }
}

#[derive(Debug)]
struct ControlledTransport {
    inner: MockTransport,
    control: Arc<Control>,
}

impl Transport for ControlledTransport {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        Box::pin(async move {
            if request.method == "getUpdates" {
                let HttpBody::Json(body) = &request.body else {
                    panic!("expected JSON")
                };
                let payload: GetUpdates = serde_json::from_slice(body).unwrap();
                if payload.timeout != Some(0)
                    && self.control.polls.fetch_add(1, Ordering::SeqCst) > 0
                {
                    let _drop = RequestDrop(Arc::clone(&self.control));
                    self.control.stalled.notify_one();
                    return pending().await;
                }
            }
            self.inner.send(request).await
        })
    }
}

fn bot(id: i64, responses: impl IntoIterator<Item = MockResponse>) -> (Bot, Journal, Arc<Control>) {
    let inner = MockTransport::new(responses);
    let journal = inner.journal();
    let control = Arc::new(Control::default());
    let transport = ControlledTransport {
        inner,
        control: Arc::clone(&control),
    };
    let bot = Bot::with_transport(format!("{id}:run-secret").parse().unwrap(), transport)
        .retry(Retry::disabled())
        .build();
    (bot, journal, control)
}

enum Commands {
    Start,
}

impl BotCommands for Commands {
    fn parse(command: &CommandMatch, ignore_case: bool) -> Result<Option<Self>, HandlerError> {
        Ok((if ignore_case {
            command.name.eq_ignore_ascii_case("start")
        } else {
            command.name == "start"
        })
        .then_some(Self::Start))
    }

    fn commands() -> Vec<BotCommand> {
        vec![BotCommand::new("start", "Start")]
    }
}

#[tokio::test(start_paused = true)]
async fn startup_commands_metadata_polling_and_shutdown_follow_the_real_request_order() {
    let stop = Arc::new(Notify::new());
    let shutdown = Arc::clone(&stop);
    let events = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&events);
    let router = Router::new()
        .on_startup(|bot: Bot, me: Data<BotUser>, value: Data<u32>| async move {
            assert_eq!(me.0.0.id, bot.id());
            assert_eq!(*value, 17);
            bot.send_message(ChatId(7), "startup").await?;
            Ok(()) as HandlerResult
        })
        .message(command("start"), move |bot: Bot, me: Data<BotUser>| {
            let stop = Arc::clone(&stop);
            let log = Arc::clone(&log);
            async move {
                assert_eq!(me.0.0.id, bot.id());
                log.lock().unwrap().push(bot.id().0);
                stop.notify_one();
                Ok(()) as HandlerResult
            }
        })
        .on_shutdown(|bot: Bot, value: Data<u32>| async move {
            assert_eq!(*value, 17);
            bot.send_message(ChatId(7), "shutdown").await?;
            Ok(()) as HandlerResult
        });
    let (bot, journal, control) = bot(
        42,
        [
            MockResponse::ok::<GetMe>(&user(42)).unwrap(),
            MockResponse::ok::<SetMyCommands>(&true).unwrap(),
            MockResponse::ok::<SendMessage>(&message()).unwrap(),
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update(42)]).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
            MockResponse::ok::<SendMessage>(&message()).unwrap(),
        ],
    );
    let dispatcher = Dispatcher::new(router)
        .data(17_u32)
        .data(BotUser(user(99)))
        .publish_commands::<Commands>()
        .drop_pending_updates(true);
    dispatcher
        .run_polling_until(bot, shutdown.notified())
        .await
        .unwrap();
    assert_eq!(*events.lock().unwrap(), [42]);
    assert_eq!(control.polls.load(Ordering::SeqCst), 1);
    journal.expect::<GetMe>();
    assert_eq!(
        journal.expect::<SetMyCommands>().commands,
        Commands::commands()
    );
    assert_eq!(journal.expect::<SendMessage>().text, "startup");
    assert_eq!(
        journal.expect::<DeleteWebhook>().drop_pending_updates,
        Some(true)
    );
    journal.expect::<GetUpdates>();
    assert_eq!(journal.expect::<GetUpdates>().offset, Some(43));
    assert_eq!(journal.expect::<SendMessage>().text, "shutdown");
    assert_eq!(journal.remaining_requests().unwrap(), 0);
}

#[tokio::test(start_paused = true)]
async fn bot_arrays_have_independent_metadata_and_chat_keys_with_shared_data() {
    let gate = Arc::new(Barrier::new(2));
    let stop = Arc::new(Notify::new());
    let shutdown = Arc::clone(&stop);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let router = Router::new().message(
        command("start"),
        move |bot: Bot, me: Data<BotUser>, shared: Data<u32>| {
            let gate = Arc::clone(&gate);
            let stop = Arc::clone(&stop);
            let log = Arc::clone(&log);
            async move {
                assert_eq!(me.0.0.id, bot.id());
                assert_eq!(*shared, 17);
                log.lock().unwrap().push(bot.id().0);
                gate.wait().await;
                stop.notify_one();
                Ok(()) as HandlerResult
            }
        },
    );
    let (first, one, _) = bot(
        42,
        [
            MockResponse::ok::<GetMe>(&user(42)).unwrap(),
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update(42)]).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ],
    );
    let (second, two, _) = bot(
        43,
        [
            MockResponse::ok::<GetMe>(&user(43)).unwrap(),
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update(43)]).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ],
    );
    Dispatcher::new(router)
        .data(17_u32)
        .run_polling_until([first, second], shutdown.notified())
        .await
        .unwrap();
    let mut actual = seen.lock().unwrap().clone();
    actual.sort_unstable();
    assert_eq!(actual, [42, 43]);
    for journal in [one, two] {
        journal.expect::<GetMe>();
        journal.expect::<DeleteWebhook>();
        journal.expect::<GetUpdates>();
        assert_eq!(journal.expect::<GetUpdates>().timeout, Some(0));
        assert_eq!(journal.remaining_requests().unwrap(), 0);
    }
}

#[tokio::test(start_paused = true)]
async fn vector_polling_uses_the_same_global_limit_for_all_bots() {
    let (started, mut starts) = mpsc::unbounded_channel();
    let gate = Arc::new(Semaphore::new(0));
    let release = Arc::clone(&gate);
    let running = Arc::new(AtomicUsize::new(0));
    let active = Arc::clone(&running);
    let router = Router::new().message(any(), move |bot: Bot| {
        let started = started.clone();
        let gate = Arc::clone(&gate);
        let active = Arc::clone(&active);
        async move {
            assert_eq!(active.fetch_add(1, Ordering::SeqCst), 0);
            started.send(bot.id()).unwrap();
            gate.acquire().await.unwrap().forget();
            active.fetch_sub(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        }
    });
    let (first, _, _) = bot(
        42,
        [
            MockResponse::ok::<GetMe>(&user(42)).unwrap(),
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update(42)]).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ],
    );
    let (second, _, _) = bot(
        43,
        [
            MockResponse::ok::<GetMe>(&user(43)).unwrap(),
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update(43)]).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ],
    );
    let stop = Arc::new(Notify::new());
    let shutdown = Arc::clone(&stop);
    let dispatcher = Arc::new(Dispatcher::new(router).concurrency(Concurrency::Sequential));
    let execution = Arc::clone(&dispatcher);
    let task = tokio::spawn(async move {
        execution
            .run_polling_until(vec![first, second], shutdown.notified())
            .await
    });
    let first_id = starts.recv().await.unwrap();
    assert_eq!(running.load(Ordering::SeqCst), 1);
    release.add_permits(1);
    assert_ne!(starts.recv().await.unwrap(), first_id);
    stop.notify_one();
    release.add_permits(1);
    task.await.unwrap().unwrap();
    assert_eq!(running.load(Ordering::SeqCst), 0);
}

#[tokio::test(start_paused = true)]
async fn bot_sets_are_validated_before_any_network_request() {
    let dispatcher = Dispatcher::new(Router::new());
    assert!(matches!(
        dispatcher
            .run_polling_until(Vec::<Bot>::new(), ready(()))
            .await
            .unwrap_err(),
        DispatcherError::NoBots
    ));
    let (bot, journal, _) = bot(42, []);
    assert!(matches!(
        dispatcher
            .run_polling_until([bot.clone(), bot], ready(()))
            .await
            .unwrap_err(),
        DispatcherError::DuplicateBot { .. }
    ));
    assert_eq!(journal.snapshot().unwrap(), []);
}

#[tokio::test(start_paused = true)]
async fn an_already_requested_shutdown_does_not_start_bots_or_hooks() {
    let router = Router::new().on_startup(|| async { panic!("startup must not run") });
    let dispatcher = Dispatcher::new(router);
    let stopped = dispatcher.shutdown_requested();
    dispatcher.shutdown();
    stopped.await;
    let (bot, journal, _) = bot(42, []);
    dispatcher
        .run_polling_until(bot.clone(), pending())
        .await
        .unwrap();
    assert_eq!(journal.snapshot().unwrap(), []);
    assert!(matches!(
        dispatcher.feed(bot, update(42)).await.unwrap_err(),
        DispatcherError::ShuttingDown
    ));
}

#[tokio::test(start_paused = true)]
async fn only_one_polling_run_can_own_a_dispatcher_at_a_time() {
    let (first, _, control) = bot(
        42,
        [
            MockResponse::ok::<GetMe>(&user(42)).unwrap(),
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ],
    );
    let dispatcher = Arc::new(Dispatcher::new(Router::new()));
    let execution = Arc::clone(&dispatcher);
    let task = tokio::spawn(async move { execution.run_polling_until(first, pending()).await });
    control.stalled.notified().await;
    let (second, journal, _) = bot(43, []);
    assert!(matches!(
        dispatcher
            .run_polling_until(second, pending())
            .await
            .unwrap_err(),
        DispatcherError::AlreadyRunning
    ));
    assert_eq!(journal.snapshot().unwrap(), []);
    dispatcher.shutdown();
    task.await.unwrap().unwrap();
    control.dropped.notified().await;
}

#[tokio::test(start_paused = true)]
async fn metadata_and_command_failures_close_resources_and_preserve_sources() {
    let closed = Arc::new(AtomicUsize::new(0));
    for case in 0..4 {
        let seen = Arc::clone(&closed);
        let router = Router::new().on_shutdown(move || {
            seen.fetch_add(1, Ordering::SeqCst);
            async { Ok(()) as HandlerResult }
        });
        let responses = match case {
            0 => vec![MockResponse::failure::<GetMe>(TransportError::permanent(
                io::Error::other("getMe failed"),
            ))],
            1 => vec![MockResponse::ok::<GetMe>(&user(99)).unwrap()],
            2 => vec![
                MockResponse::ok::<GetMe>(&user(42)).unwrap(),
                MockResponse::ok::<SetMyCommands>(&false).unwrap(),
            ],
            _ => vec![
                MockResponse::ok::<GetMe>(&user(42)).unwrap(),
                MockResponse::failure::<SetMyCommands>(TransportError::permanent(
                    io::Error::other("setMyCommands failed"),
                )),
            ],
        };
        let (bot, journal, _) = bot(42, responses);
        let error = Dispatcher::new(router)
            .publish_commands::<Commands>()
            .run_polling_until(bot, pending())
            .await
            .unwrap_err();
        assert!(!format!("{error:?} {error}").contains("run-secret"));
        match case {
            0 => assert!(matches!(error, DispatcherError::Metadata { .. })),
            1 => assert!(matches!(error, DispatcherError::UnexpectedBotUser { .. })),
            2 => assert!(matches!(
                error,
                DispatcherError::CommandsNotPublished { .. }
            )),
            _ => assert!(matches!(error, DispatcherError::Commands { .. })),
        }
        assert_eq!(
            journal.snapshot().unwrap().len(),
            if case < 2 { 1 } else { 2 }
        );
        assert_eq!(closed.load(Ordering::SeqCst), case + 1);
    }
}

#[tokio::test(start_paused = true)]
async fn startup_and_shutdown_failures_are_both_returned_and_all_cleanup_hooks_run() {
    let closed = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&closed);
    let router = Router::new()
        .on_startup(|| async { Err(io::Error::other("startup failed").into()) as HandlerResult })
        .on_shutdown(move || {
            count.fetch_add(1, Ordering::SeqCst);
            async { Ok(()) as HandlerResult }
        })
        .on_shutdown(|| async { panic!("shutdown panic") });
    let (bot, journal, _) = bot(42, [MockResponse::ok::<GetMe>(&user(42)).unwrap()]);
    let error = Dispatcher::new(router)
        .run_polling_until(bot, pending())
        .await
        .unwrap_err();
    let DispatcherError::Multiple {
        source,
        other_errors,
    } = error
    else {
        panic!("expected both failures")
    };
    assert!(matches!(
        *source,
        DispatcherError::Startup {
            source: LifecycleError::Startup { .. },
            ..
        }
    ));
    assert!(matches!(
        other_errors.as_slice(),
        [DispatcherError::Shutdown { .. }]
    ));
    assert_eq!(closed.load(Ordering::SeqCst), 1);
    assert_eq!(journal.snapshot().unwrap().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn no_shutdown_hook_runs_until_every_bot_handler_has_finished() {
    let active = Arc::new(AtomicUsize::new(0));
    let running = Arc::clone(&active);
    let checking = Arc::clone(&active);
    let closed = Arc::new(AtomicUsize::new(0));
    let closing = Arc::clone(&closed);
    let gate = Arc::new(Barrier::new(2));
    let stop = Arc::new(Notify::new());
    let shutdown = Arc::clone(&stop);
    let router = Router::new()
        .message(any(), move |bot: Bot| {
            let running = Arc::clone(&running);
            let gate = Arc::clone(&gate);
            let stop = Arc::clone(&stop);
            async move {
                running.fetch_add(1, Ordering::SeqCst);
                gate.wait().await;
                if bot.id().0 == 43 {
                    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                }
                running.fetch_sub(1, Ordering::SeqCst);
                if bot.id().0 == 42 {
                    stop.notify_one();
                }
                Ok(()) as HandlerResult
            }
        })
        .on_shutdown(move || {
            let checking = Arc::clone(&checking);
            let closing = Arc::clone(&closing);
            async move {
                assert_eq!(checking.load(Ordering::SeqCst), 0);
                closing.fetch_add(1, Ordering::SeqCst);
                Ok(()) as HandlerResult
            }
        });
    let (first, _, _) = bot(
        42,
        [
            MockResponse::ok::<GetMe>(&user(42)).unwrap(),
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update(42)]).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ],
    );
    let (second, _, _) = bot(
        43,
        [
            MockResponse::ok::<GetMe>(&user(43)).unwrap(),
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update(43)]).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ],
    );
    Dispatcher::new(router)
        .run_polling_until([first, second], shutdown.notified())
        .await
        .unwrap();
    assert_eq!(closed.load(Ordering::SeqCst), 2);
}

struct FeedDrop(Arc<AtomicUsize>);

impl Drop for FeedDrop {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[tokio::test(start_paused = true)]
async fn shutdown_waits_for_manual_feed_even_if_its_result_is_not_polled() {
    let done = Arc::new(AtomicUsize::new(0));
    let finished = Arc::clone(&done);
    let checking = Arc::clone(&done);
    let started = Arc::new(Notify::new());
    let start = Arc::clone(&started);
    let router = Router::new()
        .message(any(), move || {
            let finished = Arc::clone(&finished);
            let start = Arc::clone(&start);
            async move {
                let _drop = FeedDrop(finished);
                start.notify_one();
                tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                Ok(()) as HandlerResult
            }
        })
        .on_shutdown(move || {
            let checking = Arc::clone(&checking);
            async move {
                assert_eq!(checking.load(Ordering::SeqCst), 1);
                Ok(()) as HandlerResult
            }
        });
    let (polling, _, control) = bot(
        42,
        [
            MockResponse::ok::<GetMe>(&user(42)).unwrap(),
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ],
    );
    let dispatcher = Arc::new(Dispatcher::new(router));
    let execution = Arc::clone(&dispatcher);
    let task = tokio::spawn(async move { execution.run_polling_until(polling, pending()).await });
    control.stalled.notified().await;
    let (manual, _, _) = bot(99, []);
    let mut feed = Box::pin(dispatcher.feed(manual, update(99)));
    tokio::select! {
        result = &mut feed => panic!("feed finished early: {result:?}"),
        () = started.notified() => {}
    }
    dispatcher.shutdown();
    task.await.unwrap().unwrap();
    assert_eq!(done.load(Ordering::SeqCst), 1);
    feed.await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn shutdown_cancels_a_stalled_manual_feed_before_closing_resources() {
    let done = Arc::new(AtomicUsize::new(0));
    let finished = Arc::clone(&done);
    let checking = Arc::clone(&done);
    let started = Arc::new(Notify::new());
    let start = Arc::clone(&started);
    let router = Router::new()
        .message(any(), move || {
            let finished = Arc::clone(&finished);
            let start = Arc::clone(&start);
            async move {
                let _drop = FeedDrop(finished);
                start.notify_one();
                pending::<HandlerResult>().await
            }
        })
        .on_shutdown(move || {
            let checking = Arc::clone(&checking);
            async move {
                assert_eq!(checking.load(Ordering::SeqCst), 1);
                Ok(()) as HandlerResult
            }
        });
    let (polling, _, control) = bot(
        42,
        [
            MockResponse::ok::<GetMe>(&user(42)).unwrap(),
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ],
    );
    let dispatcher =
        Arc::new(Dispatcher::new(router).shutdown_timeout(std::time::Duration::from_secs(1)));
    let execution = Arc::clone(&dispatcher);
    let task = tokio::spawn(async move { execution.run_polling_until(polling, pending()).await });
    control.stalled.notified().await;
    let (manual, _, _) = bot(99, []);
    let mut feed = Box::pin(dispatcher.feed(manual, update(99)));
    tokio::select! {
        result = &mut feed => panic!("feed finished early: {result:?}"),
        () = started.notified() => {}
    }
    dispatcher.shutdown();
    let error = task.await.unwrap().unwrap_err();
    assert!(matches!(&error, DispatcherError::ShutdownTimeout { .. }));
    assert!(
        std::error::Error::source(&error)
            .unwrap()
            .is::<tokio::time::error::Elapsed>()
    );
    assert_eq!(done.load(Ordering::SeqCst), 1);
    let error = feed.await.unwrap_err();
    let DispatcherError::Handler { source, .. } = error else {
        panic!("expected cancelled feed")
    };
    assert!(matches!(
        source.downcast_ref::<paperplane_dispatch::ExecutionError>(),
        Some(paperplane_dispatch::ExecutionError::Cancelled { .. })
    ));
}

#[derive(Debug)]
struct WaitForOtherBot {
    inner: MockTransport,
    control: Arc<Control>,
}

impl Transport for WaitForOtherBot {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        Box::pin(async move {
            self.control.stalled.notified().await;
            self.inner.send(request).await
        })
    }
}

#[tokio::test(start_paused = true)]
async fn a_failing_bot_cancels_an_already_active_source_and_runs_all_shutdown_hooks() {
    let closed = Arc::new(AtomicUsize::new(0));
    let closing = Arc::clone(&closed);
    let router = Router::new().on_shutdown(move || {
        closing.fetch_add(1, Ordering::SeqCst);
        async { Ok(()) as HandlerResult }
    });
    let (second, _, control) = bot(
        43,
        [
            MockResponse::ok::<GetMe>(&user(43)).unwrap(),
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ],
    );
    let first = Bot::with_transport(
        "42:run-secret".parse().unwrap(),
        WaitForOtherBot {
            inner: MockTransport::new([MockResponse::failure::<GetMe>(TransportError::permanent(
                io::Error::other("getMe failed"),
            ))]),
            control: Arc::clone(&control),
        },
    )
    .retry(Retry::disabled())
    .build();
    let error = Dispatcher::new(router)
        .run_polling_until([first, second], pending())
        .await
        .unwrap_err();
    assert!(matches!(error, DispatcherError::Metadata { .. }));
    assert_eq!(closed.load(Ordering::SeqCst), 2);
    control.dropped.notified().await;
}

#[tokio::test(start_paused = true)]
async fn startup_panics_are_isolated_and_still_close_resources() {
    let closed = Arc::new(AtomicUsize::new(0));
    let closing = Arc::clone(&closed);
    let router = Router::new()
        .on_startup(|| async { panic!("startup panic") })
        .on_shutdown(move || {
            closing.fetch_add(1, Ordering::SeqCst);
            async { Ok(()) as HandlerResult }
        });
    let (bot, journal, _) = bot(42, [MockResponse::ok::<GetMe>(&user(42)).unwrap()]);
    let error = Dispatcher::new(router)
        .run_polling_until(bot, pending())
        .await
        .unwrap_err();
    let DispatcherError::Startup {
        source: LifecycleError::Startup { source },
        ..
    } = error
    else {
        panic!("expected startup error")
    };
    assert!(matches!(
        source.downcast_ref::<paperplane_dispatch::ExecutionError>(),
        Some(paperplane_dispatch::ExecutionError::Panicked)
    ));
    assert_eq!(closed.load(Ordering::SeqCst), 1);
    assert_eq!(journal.snapshot().unwrap().len(), 1);
}

struct Shop(&'static str);

type ShopLog = Arc<Mutex<Vec<(&'static str, i64, Option<&'static str>, u32)>>>;

fn note_shop(
    log: &ShopLog,
    event: &'static str,
    bot: &Bot,
    shop: Option<&Data<Shop>>,
    limit: &Data<u32>,
) {
    log.lock()
        .unwrap()
        .push((event, bot.id().0, shop.map(|shop| shop.0.0), **limit));
}

#[tokio::test(start_paused = true)]
async fn bot_data_reaches_only_its_own_bot_and_overrides_shared_data() {
    let gate = Arc::new(Barrier::new(2));
    let stop = Arc::new(Notify::new());
    let shutdown = Arc::clone(&stop);
    let router = Router::new()
        .on_startup(
            |bot: Bot, shop: Option<Data<Shop>>, limit: Data<u32>, log: Data<ShopLog>| async move {
                note_shop(&log, "startup", &bot, shop.as_ref(), &limit);
                Ok(()) as HandlerResult
            },
        )
        .message(
            command("start"),
            move |bot: Bot, shop: Option<Data<Shop>>, limit: Data<u32>, log: Data<ShopLog>| {
                let gate = Arc::clone(&gate);
                let stop = Arc::clone(&stop);
                async move {
                    note_shop(&log, "message", &bot, shop.as_ref(), &limit);
                    gate.wait().await;
                    stop.notify_one();
                    Ok(()) as HandlerResult
                }
            },
        );
    let responses = |id: i64| {
        [
            MockResponse::ok::<GetMe>(&user(id)).unwrap(),
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update(id)]).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ]
    };
    let (first, _, _) = bot(42, responses(42));
    let (second, _, _) = bot(43, responses(43));
    let log = ShopLog::default();
    Dispatcher::new(router)
        .data(17_u32)
        .data(Arc::clone(&log))
        .bot_data(first.id(), Shop("books"))
        .bot_data(second.id(), 99_u32)
        .run_polling_until([first, second], shutdown.notified())
        .await
        .unwrap();
    let mut actual = log.lock().unwrap().clone();
    actual.sort_unstable();
    assert_eq!(
        actual,
        [
            ("message", 42, Some("books"), 17),
            ("message", 43, None, 99),
            ("startup", 42, Some("books"), 17),
            ("startup", 43, None, 99),
        ]
    );
}

type Roll = Arc<Mutex<Vec<String>>>;

type Spare = Mutex<Vec<Bot>>;

fn call(roll: &Roll, event: &str, bot: &Bot) {
    roll.lock().unwrap().push(format!("{event} {}", bot.id().0));
}

fn polled(id: i64) -> [MockResponse; 4] {
    [
        MockResponse::ok::<GetMe>(&user(id)).unwrap(),
        MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
        MockResponse::ok::<GetUpdates>(&vec![update(id)]).unwrap(),
        MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
    ]
}

fn assert_polled_and_confirmed(journal: &Journal) {
    journal.expect::<GetMe>();
    journal.expect::<DeleteWebhook>();
    journal.expect::<GetUpdates>();
    assert_eq!(journal.expect::<GetUpdates>().timeout, Some(0));
    assert_eq!(journal.remaining_requests().unwrap(), 0);
}

#[tokio::test(start_paused = true)]
async fn bots_join_and_leave_running_polling_without_stopping_the_others() {
    let stop = Arc::new(Notify::new());
    let shutdown = Arc::clone(&stop);
    let kept = Arc::new(Mutex::new(None));
    let keeper = Arc::clone(&kept);
    let router = Router::new()
        .on_startup(|bot: Bot, roll: Data<Roll>| {
            call(&roll, "startup", &bot);
            ready(Ok(()) as HandlerResult)
        })
        .on_shutdown(move |bot: Bot, roll: Data<Roll>| {
            call(&roll, "shutdown", &bot);
            if bot.id() == UserId(43) {
                stop.notify_one();
            }
            ready(Ok(()) as HandlerResult)
        })
        .message(
            command("start"),
            move |bot: Bot, bots: Bots, roll: Data<Roll>, spare: Data<Spare>| {
                let keeper = Arc::clone(&keeper);
                async move {
                    call(&roll, "message", &bot);
                    if bot.id() == UserId(43) {
                        assert!(bots.remove(bot.id()).await?);
                        assert!(!bots.remove(bot.id()).await?);
                        return Ok(());
                    }
                    let newcomer = spare.lock().unwrap().pop().unwrap();
                    bots.add(newcomer.clone()).await?;
                    assert!(matches!(
                        bots.add(newcomer).await,
                        Err(BotsError::Dispatcher {
                            source: DispatcherError::DuplicateBot { bot_id }
                        }) if bot_id == UserId(43)
                    ));
                    assert!(!bots.remove(UserId(99)).await?);
                    *keeper.lock().unwrap() = Some(bots);
                    Ok(()) as HandlerResult
                }
            },
        );
    let (first, first_journal, _) = bot(42, polled(42));
    let (second, second_journal, _) = bot(43, polled(43));
    let roll = Roll::default();
    Dispatcher::new(router)
        .data(Arc::clone(&roll))
        .data(Spare::new(vec![second]))
        .run_polling_until(first, shutdown.notified())
        .await
        .unwrap();
    assert_eq!(
        *roll.lock().unwrap(),
        [
            "startup 42",
            "message 42",
            "startup 43",
            "message 43",
            "shutdown 43",
            "shutdown 42",
        ]
    );
    assert_polled_and_confirmed(&first_journal);
    assert_polled_and_confirmed(&second_journal);
    let bots = kept.lock().unwrap().take().unwrap();
    let (late, late_journal, _) = bot(44, []);
    assert!(matches!(bots.add(late).await, Err(BotsError::Stopped)));
    assert!(matches!(
        bots.remove(UserId(42)).await,
        Err(BotsError::Stopped)
    ));
    assert_eq!(late_journal.snapshot().unwrap(), []);
}

#[tokio::test(start_paused = true)]
async fn a_removed_bot_is_replaced_only_after_its_polling_has_stopped() {
    let stop = Arc::new(Notify::new());
    let shutdown = Arc::clone(&stop);
    let router = Router::new()
        .on_startup(|bot: Bot, roll: Data<Roll>| {
            call(&roll, "startup", &bot);
            ready(Ok(()) as HandlerResult)
        })
        .on_shutdown(|bot: Bot, roll: Data<Roll>| {
            call(&roll, "shutdown", &bot);
            ready(Ok(()) as HandlerResult)
        })
        .message(
            command("start"),
            move |bot: Bot, bots: Bots, roll: Data<Roll>, spare: Data<Spare>| {
                let stop = Arc::clone(&stop);
                async move {
                    call(&roll, "message", &bot);
                    if bot.id() == UserId(43) {
                        stop.notify_one();
                        return Ok(());
                    }
                    let original = spare.lock().unwrap().pop().unwrap();
                    let replacement = spare.lock().unwrap().pop().unwrap();
                    bots.add(original).await?;
                    assert!(bots.remove(UserId(43)).await?);
                    bots.add(replacement).await?;
                    Ok(()) as HandlerResult
                }
            },
        );
    let (manager, manager_journal, _) = bot(42, polled(42));
    let (original, _, _) = bot(
        43,
        [
            MockResponse::ok::<GetMe>(&user(43)).unwrap(),
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ],
    );
    let (replacement, replacement_journal, _) = bot(43, polled(43));
    let roll = Roll::default();
    Dispatcher::new(router)
        .data(Arc::clone(&roll))
        .data(Spare::new(vec![replacement, original]))
        .run_polling_until(manager, shutdown.notified())
        .await
        .unwrap();
    let mut calls = roll.lock().unwrap().clone();
    let mut farewells = calls.split_off(6);
    farewells.sort_unstable();
    assert_eq!(
        calls,
        [
            "startup 42",
            "message 42",
            "startup 43",
            "shutdown 43",
            "startup 43",
            "message 43",
        ]
    );
    assert_eq!(farewells, ["shutdown 42", "shutdown 43"]);
    assert_polled_and_confirmed(&manager_journal);
    assert_polled_and_confirmed(&replacement_journal);
}

#[tokio::test(start_paused = true)]
async fn a_startup_handler_adds_bots_to_the_polling_it_belongs_to() {
    let gate = Arc::new(Barrier::new(2));
    let stop = Arc::new(Notify::new());
    let shutdown = Arc::clone(&stop);
    let router = Router::new()
        .on_startup(|bots: Bots, spare: Data<Spare>| async move {
            let newcomer = spare.lock().unwrap().pop();
            if let Some(newcomer) = newcomer {
                bots.add(newcomer).await?;
            }
            Ok(()) as HandlerResult
        })
        .message(command("start"), move |bot: Bot, roll: Data<Roll>| {
            let gate = Arc::clone(&gate);
            let stop = Arc::clone(&stop);
            async move {
                call(&roll, "message", &bot);
                gate.wait().await;
                stop.notify_one();
                Ok(()) as HandlerResult
            }
        });
    let (manager, manager_journal, _) = bot(42, polled(42));
    let (newcomer, newcomer_journal, _) = bot(43, polled(43));
    let roll = Roll::default();
    Dispatcher::new(router)
        .data(Arc::clone(&roll))
        .data(Spare::new(vec![newcomer]))
        .run_polling_until(manager, shutdown.notified())
        .await
        .unwrap();
    let mut calls = roll.lock().unwrap().clone();
    calls.sort_unstable();
    assert_eq!(calls, ["message 42", "message 43"]);
    assert_polled_and_confirmed(&manager_journal);
    assert_polled_and_confirmed(&newcomer_journal);
}

#[tokio::test(start_paused = true)]
async fn explicit_command_sets_are_published_one_by_one_before_polling() {
    let stop = Arc::new(Notify::new());
    let shutdown = Arc::clone(&stop);
    let router = Router::new().message(command("start"), move || {
        let stop = Arc::clone(&stop);
        async move {
            stop.notify_one();
            Ok(()) as HandlerResult
        }
    });
    let (bot, journal, _) = bot(
        42,
        [
            MockResponse::ok::<GetMe>(&user(42)).unwrap(),
            MockResponse::ok::<SetMyCommands>(&true).unwrap(),
            MockResponse::ok::<SetMyCommands>(&true).unwrap(),
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update(42)]).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ],
    );
    let sets = [
        CommandSet::new([BotCommand::new("start", "Начать")]),
        CommandSet::new([BotCommand::new("start", "Start")]).language_code("en"),
    ];
    Dispatcher::new(router)
        .publish_command_sets(sets)
        .run_polling_until(bot, shutdown.notified())
        .await
        .unwrap();
    journal.expect::<GetMe>();
    let default = journal.expect::<SetMyCommands>();
    assert_eq!(default.commands, [BotCommand::new("start", "Начать")]);
    assert_eq!(default.language_code, None);
    let english = journal.expect::<SetMyCommands>();
    assert_eq!(english.commands, [BotCommand::new("start", "Start")]);
    assert_eq!(english.language_code.as_deref(), Some("en"));
    journal.expect::<DeleteWebhook>();
}
