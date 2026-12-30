use std::future::{Future, pending};
use std::pin::pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::Poll;
use std::time::Duration;

use paperplane_client::Bot;
use paperplane_dispatch::filters::{any, regex};
use paperplane_dispatch::{
    Captures, Concurrency, Context, ErrorEvent, ErrorHandlingError, ExecutionError, HandlerResult,
    Next, RouteOutcome, Router, Skip, UpdateExecutor, from_fn,
};
use paperplane_test::MockTransport;
use paperplane_types::{Message, Update};
use serde_json::json;
use tokio::sync::Notify;

fn context(id: i64, chat: i64) -> Context {
    let bot = Bot::with_transport(
        "42:execution-secret".parse().unwrap(),
        MockTransport::new([]),
    )
    .build();
    Context::new(
        bot,
        serde_json::from_value(json!({
            "update_id": id,
                "message": {"message_id":id,"date":1,"chat":{"id":chat,"type":"private"},"text":"order:42"}
        }))
        .unwrap(),
    )
}

async fn ready_count(count: &Mutex<Vec<i64>>, expected: usize) {
    while count.lock().unwrap().len() < expected {
        tokio::task::yield_now().await;
    }
}

#[tokio::test(start_paused = true)]
async fn per_chat_preserves_submission_order_for_thousands_of_updates() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&seen);
    let router = Router::new().message(any(), move |update: Update| {
        let recorded = Arc::clone(&recorded);
        async move {
            tokio::task::yield_now().await;
            recorded.lock().unwrap().push(update.update_id);
            Ok(()) as HandlerResult
        }
    });
    let executor = UpdateExecutor::new(router, Concurrency::per_chat(8)).unwrap();
    let tasks: Vec<_> = (0..4_000)
        .map(|id| executor.submit(context(id, id % 4)))
        .collect();
    for task in tasks.into_iter().rev() {
        assert_eq!(task.await.unwrap(), RouteOutcome::Handled);
    }
    let seen = seen.lock().unwrap();
    for chat in 0..4 {
        let actual: Vec<_> = seen.iter().copied().filter(|id| id % 4 == chat).collect();
        assert_eq!(actual, (chat..4_000).step_by(4).collect::<Vec<_>>());
    }
    assert_eq!(executor.pending(), 0);
    assert_eq!(executor.active(), 0);
    assert_eq!(executor.active_keys(), 0);
}

#[tokio::test(start_paused = true)]
async fn blocked_chat_does_not_take_capacity_from_other_chats() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&seen);
    let release = Arc::new(Notify::new());
    let wait = Arc::clone(&release);
    let router = Router::new().message(any(), move |update: Update| {
        let recorded = Arc::clone(&recorded);
        let wait = Arc::clone(&wait);
        async move {
            recorded.lock().unwrap().push(update.update_id);
            if update.update_id == 0 {
                wait.notified().await;
            }
            Ok(()) as HandlerResult
        }
    });
    let executor = UpdateExecutor::new(router, Concurrency::per_chat(2)).unwrap();
    let first = executor.submit(context(0, 10));
    let second = executor.submit(context(1, 10));
    let other = executor.submit(context(2, 20));
    other.await.unwrap();
    assert_eq!(*seen.lock().unwrap(), [0, 2]);
    release.notify_one();
    first.await.unwrap();
    second.await.unwrap();
    assert_eq!(*seen.lock().unwrap(), [0, 2, 1]);
}

#[tokio::test(start_paused = true)]
async fn unordered_and_sequential_enforce_the_global_limit() {
    for (policy, expected) in [
        (Concurrency::Unordered { limit: 3 }, 3),
        (Concurrency::Sequential, 1),
    ] {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&seen);
        let router = Router::new().message(any(), move |update: Update| {
            let recorded = Arc::clone(&recorded);
            async move {
                recorded.lock().unwrap().push(update.update_id);
                pending::<HandlerResult>().await
            }
        });
        let executor = UpdateExecutor::new(router, policy).unwrap();
        let tasks: Vec<_> = (0..12).map(|id| executor.submit(context(id, 10))).collect();
        ready_count(&seen, expected).await;
        assert_eq!(executor.active(), expected);
        assert_eq!(executor.pending(), 12 - expected);
        assert_eq!(seen.lock().unwrap().len(), expected);
        drop(tasks);
        while executor.active() > 0 {
            tokio::task::yield_now().await;
        }
        assert_eq!(executor.pending(), 0);
        assert_eq!(executor.active_keys(), 0);
    }
}

#[tokio::test(start_paused = true)]
async fn cancelling_queued_or_active_work_preserves_the_remaining_order() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&seen);
    let router = Router::new().message(any(), move |update: Update| {
        let recorded = Arc::clone(&recorded);
        async move {
            recorded.lock().unwrap().push(update.update_id);
            if update.update_id == 0 {
                pending::<()>().await;
            }
            Ok(()) as HandlerResult
        }
    });
    let executor = UpdateExecutor::new(router, Concurrency::default()).unwrap();
    let first = executor.submit(context(0, 10));
    let cancelled = executor.submit(context(1, 10));
    let last = executor.submit(context(2, 10));
    ready_count(&seen, 1).await;
    drop(cancelled);
    drop(first);
    last.await.unwrap();
    assert_eq!(*seen.lock().unwrap(), [0, 2]);
    assert_eq!(executor.active_keys(), 0);
}

#[tokio::test(start_paused = true)]
async fn custom_key_serializes_different_chats() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&seen);
    let router = Router::new().message(any(), move |update: Update| {
        let recorded = Arc::clone(&recorded);
        async move {
            tokio::task::yield_now().await;
            recorded.lock().unwrap().push(update.update_id);
            Ok(()) as HandlerResult
        }
    });
    let executor = UpdateExecutor::new(router, Concurrency::keyed(8, |_| Some(7))).unwrap();
    let tasks: Vec<_> = (0..100)
        .map(|id| executor.submit(context(id, id)))
        .collect();
    for task in tasks {
        task.await.unwrap();
    }
    assert_eq!(*seen.lock().unwrap(), (0..100).collect::<Vec<_>>());
}

#[tokio::test(start_paused = true)]
async fn handler_panics_reach_the_child_error_observer_with_route_data() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&seen);
    let child = Router::new()
        .message(regex(r"order:(\d+)").unwrap(), || async {
            panic!("execution-secret");
        })
        .error(any(), move |event: ErrorEvent| {
            let recorded = Arc::clone(&recorded);
            async move {
                assert!(matches!(
                    event.error().downcast_ref::<ExecutionError>(),
                    Some(ExecutionError::Panicked)
                ));
                assert_eq!(
                    event
                        .context()
                        .extensions()
                        .get::<Captures>()
                        .unwrap()
                        .get(1),
                    Some("42")
                );
                assert!(!format!("{event:?} {event}").contains("execution-secret"));
                recorded.lock().unwrap().push(event.update_id());
                Ok(()) as HandlerResult
            }
        });
    let executor =
        UpdateExecutor::new(Router::new().include(child), Concurrency::default()).unwrap();
    for id in 0..2 {
        executor.submit(context(id, 10)).await.unwrap();
    }
    assert_eq!(*seen.lock().unwrap(), [0, 1]);
}

#[tokio::test(start_paused = true)]
async fn handler_timeout_cancels_work_and_does_not_charge_queue_wait_time() {
    let router = Router::new().message(any(), |update: Update| async move {
        if update.update_id == 0 {
            pending::<()>().await;
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
        Ok(()) as HandlerResult
    });
    let executor = UpdateExecutor::new(router, Concurrency::Sequential)
        .unwrap()
        .handler_timeout(Duration::from_secs(3));
    let first = executor.submit(context(0, 10));
    let second = executor.submit(context(1, 10));
    let error = first.await.unwrap_err();
    assert!(error.source().unwrap().is::<tokio::time::error::Elapsed>());
    assert!(
        matches!(error.downcast_ref::<ExecutionError>(), Some(ExecutionError::TimedOut { timeout, .. }) if *timeout == Duration::from_secs(3))
    );
    assert_eq!(second.await.unwrap(), RouteOutcome::Handled);
}

#[tokio::test(start_paused = true)]
async fn default_has_no_timeout_and_invalid_limits_are_rejected() {
    assert!(UpdateExecutor::new(Router::new(), Concurrency::per_chat(0)).is_err());
    assert!(UpdateExecutor::new(Router::new(), Concurrency::Unordered { limit: 0 }).is_err());
    let router = Router::new().message(any(), || async {
        tokio::time::sleep(Duration::from_secs(3_600)).await;
        Ok(()) as HandlerResult
    });
    let executor = UpdateExecutor::new(router, Concurrency::default()).unwrap();
    let mut task = pin!(executor.submit(context(0, 10)));
    std::future::poll_fn(|cx| {
        assert!(task.as_mut().poll(cx).is_pending());
        Poll::Ready(())
    })
    .await;
    assert_eq!(task.await.unwrap(), RouteOutcome::Handled);
}

#[test]
fn runtime_shutdown_cancels_running_and_queued_work_without_a_live_runtime() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let router = Router::new().message(any(), pending::<HandlerResult>);
    let executor = UpdateExecutor::new(router, Concurrency::Sequential).unwrap();
    let tasks: Vec<_> = runtime.block_on(async {
        let tasks = (0..100)
            .map(|id| executor.submit(context(id, 10)))
            .collect();
        tokio::task::yield_now().await;
        tasks
    });
    drop(runtime);
    assert_eq!(executor.active(), 0);
    assert_eq!(executor.pending(), 0);
    assert_eq!(executor.active_keys(), 0);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    for task in tasks {
        let error = runtime.block_on(task).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<ExecutionError>(),
            Some(ExecutionError::Cancelled { .. })
        ));
        assert!(
            error
                .source()
                .unwrap()
                .is::<tokio::sync::oneshot::error::RecvError>()
        );
    }
}

fn inline_context(id: i64, user: i64, kind: &str) -> Context {
    let mut update = json!({"update_id": id});
    update[kind] = json!({
        "id":"query", "result_id":"result", "query":"search", "offset":"",
        "from":{"id":user,"is_bot":false,"first_name":"sender"}
    });
    Context::new(
        context(id, 7).bot().clone(),
        serde_json::from_value(update).unwrap(),
    )
}

#[tokio::test(start_paused = true)]
async fn default_keys_separate_bots_and_chat_user_namespaces_but_join_inline_events() {
    let first_bot = context(1, 7);
    let second_bot = Context::new(
        Bot::with_transport("43:other-bot".parse().unwrap(), MockTransport::new([])).build(),
        first_bot.update().clone(),
    );
    let unknown = Context::new(
        first_bot.bot().clone(),
        serde_json::from_value(json!({"update_id":1,"future":{}})).unwrap(),
    );
    let pairs = [
        (
            inline_context(0, 7, "inline_query"),
            inline_context(1, 7, "inline_query"),
            true,
        ),
        (
            inline_context(0, 7, "inline_query"),
            inline_context(1, 7, "chosen_inline_result"),
            true,
        ),
        (
            inline_context(0, 7, "inline_query"),
            inline_context(1, 8, "inline_query"),
            false,
        ),
        (context(0, 7), inline_context(1, 7, "inline_query"), false),
        (context(0, 7), second_bot, false),
        (context(0, 7), unknown, false),
    ];
    for (first, second, same_key) in pairs {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&seen);
        let release = Arc::new(Notify::new());
        let wait = Arc::clone(&release);
        let handler = move |update: Update| {
            let recorded = Arc::clone(&recorded);
            let wait = Arc::clone(&wait);
            async move {
                recorded.lock().unwrap().push(update.update_id);
                if update.update_id == 0 {
                    wait.notified().await;
                }
                Ok(()) as HandlerResult
            }
        };
        let router = Router::new()
            .message(any(), handler.clone())
            .inline_query(any(), handler.clone())
            .chosen_inline_result(any(), handler.clone())
            .unknown(any(), handler);
        let executor = UpdateExecutor::new(router, Concurrency::per_chat(2)).unwrap();
        let first = executor.submit(first);
        let second = executor.submit(second);
        ready_count(&seen, 1).await;
        if same_key {
            assert_eq!(executor.pending(), 1);
            assert_eq!(*seen.lock().unwrap(), [0]);
        } else {
            second.await.unwrap();
            assert_eq!(seen.lock().unwrap().len(), 2);
            release.notify_one();
            first.await.unwrap();
            continue;
        }
        release.notify_one();
        first.await.unwrap();
        second.await.unwrap();
        assert_eq!(*seen.lock().unwrap(), [0, 1]);
    }
}

#[tokio::test(start_paused = true)]
async fn filters_and_middleware_panics_are_reported_without_rerunning_the_observer() {
    let routers = [
        Router::new().message(|_: &Message| panic!("filter panic"), || async { Ok(()) }),
        Router::new().filter(|_: &Update| panic!("router filter panic")),
        Router::new().layer(from_fn(|_: Context, _: Next| async {
            panic!("middleware panic")
        })),
        Router::new()
            .message(any(), || async { Ok(()) })
            .inner_event_layer(from_fn(|_: Context, _: Next| async {
                panic!("event middleware panic")
            })),
    ];
    for router in routers {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&seen);
        let router = Router::new()
            .include(router)
            .error(any(), move |event: ErrorEvent| {
                let recorded = Arc::clone(&recorded);
                async move {
                    assert!(event.error().is::<ExecutionError>());
                    recorded.lock().unwrap().push(event.update_id());
                    Ok(()) as HandlerResult
                }
            });
        let executor = UpdateExecutor::new(router, Concurrency::default()).unwrap();
        assert_eq!(
            executor.submit(context(7, 10)).await.unwrap(),
            RouteOutcome::Handled
        );
        assert_eq!(*seen.lock().unwrap(), [7]);
    }
}

struct DropProbe(Arc<AtomicUsize>);

impl Drop for DropProbe {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[tokio::test(start_paused = true)]
async fn timeout_and_cancellation_drop_the_handler_before_the_next_update_starts() {
    for cancel in [false, true] {
        let dropped = Arc::new(AtomicUsize::new(0));
        let observed = Arc::clone(&dropped);
        let started = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&started);
        let router = Router::new().message(any(), move |update: Update| {
            let observed = Arc::clone(&observed);
            let recorded = Arc::clone(&recorded);
            async move {
                if update.update_id == 0 {
                    let _probe = DropProbe(observed);
                    recorded.lock().unwrap().push(0);
                    pending::<()>().await;
                } else {
                    assert_eq!(observed.load(Ordering::SeqCst), 1);
                }
                Ok(()) as HandlerResult
            }
        });
        let executor = UpdateExecutor::new(router, Concurrency::default())
            .unwrap()
            .handler_timeout(Duration::from_secs(1));
        let first = executor.submit(context(0, 7));
        let second = executor.submit(context(1, 7));
        ready_count(&started, 1).await;
        if cancel {
            drop(first);
        } else {
            first.await.unwrap_err();
        }
        second.await.unwrap();
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
    }
}

#[tokio::test(start_paused = true)]
async fn handler_failures_skips_and_unhandled_updates_release_the_queue() {
    let router = Router::new()
        .message(
            |message: &Message| message.message_id == 0,
            || async { Err(Skip.into()) },
        )
        .message(
            |message: &Message| message.message_id == 1,
            || async { Err(std::io::Error::other("original failure").into()) },
        )
        .message(
            |message: &Message| message.message_id == 2,
            || async { Ok(()) },
        );
    let executor = UpdateExecutor::new(router, Concurrency::Sequential).unwrap();
    let first = executor.submit(context(0, 7));
    let second = executor.submit(context(1, 7));
    let third = executor.submit(context(2, 7));
    assert_eq!(first.await.unwrap(), RouteOutcome::Unhandled);
    assert_eq!(
        second
            .await
            .unwrap_err()
            .downcast_ref::<std::io::Error>()
            .unwrap()
            .to_string(),
        "original failure"
    );
    assert_eq!(third.await.unwrap(), RouteOutcome::Handled);
    assert_eq!(executor.pending(), 0);
    assert_eq!(executor.active(), 0);
}

#[tokio::test(start_paused = true)]
async fn panic_while_reporting_is_returned_once_with_the_original_error() {
    let attempts = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&attempts);
    let router = Router::new()
        .message(any(), || async {
            Err(std::io::Error::other("original failure").into())
        })
        .error(any(), move |_: ErrorEvent| {
            counted.fetch_add(1, Ordering::SeqCst);
            async { panic!("error observer panic") }
        });
    let executor = UpdateExecutor::new(router, Concurrency::default()).unwrap();
    let error = executor.submit(context(0, 7)).await.unwrap_err();
    let ErrorHandlingError::Handler { event, source } =
        error.downcast_ref::<ErrorHandlingError>().unwrap()
    else {
        panic!("expected error observer failure")
    };
    assert!(matches!(
        source.downcast_ref::<ExecutionError>(),
        Some(ExecutionError::Panicked)
    ));
    assert_eq!(
        event
            .error()
            .downcast_ref::<std::io::Error>()
            .unwrap()
            .to_string(),
        "original failure"
    );
    assert_eq!(attempts.load(Ordering::SeqCst), 1);
}

#[tokio::test(start_paused = true)]
async fn completed_unique_keys_release_their_contexts_and_can_be_reused() {
    let router = Router::new().message(any(), || async { Ok(()) });
    let executor = UpdateExecutor::new(router, Concurrency::per_chat(8)).unwrap();
    let marker = Arc::new(());
    let weak = Arc::downgrade(&marker);
    let tasks: Vec<_> = (0..128)
        .map(|id| {
            let mut context = context(id, id);
            context.extensions_mut().insert(Arc::clone(&marker));
            executor.submit(context)
        })
        .collect();
    drop(marker);
    for task in tasks {
        task.await.unwrap();
    }
    assert!(weak.upgrade().is_none());
    assert_eq!(executor.active_keys(), 0);
    assert_eq!(executor.active(), 0);
    assert_eq!(executor.pending(), 0);
    executor.submit(context(129, 0)).await.unwrap();
}
