use std::error::Error as _;
use std::future::Future;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use paperplane_client::{ApiErrorKind, Bot, Error as ClientError};
use paperplane_dispatch::filters::{any, api_error, regex};
use paperplane_dispatch::{
    Captures, Context, Data, ErrorEvent, ErrorHandlingError, Extensions, Filter, FilterOutcome,
    FilterResult, FromContext, HandlerResult, Rejection, RouteOutcome, Router, Skip,
};
use paperplane_test::{MockResponse, MockTransport};
use paperplane_types::{ChatId, Update, UpdateKind};
use serde_json::json;
use tokio::sync::Notify;

struct Calls {
    entries: Mutex<Vec<&'static str>>,
}

fn context(kind: &str) -> Context {
    let bot = Bot::with_transport(
        "42:router-error-secret".parse().unwrap(),
        MockTransport::new([]),
    )
    .build();
    with_bot(kind, bot)
}

fn with_bot(kind: &str, bot: Bot) -> Context {
    let mut update = json!({"update_id":17});
    update[kind] = json!({"message_id":3,"date":1,"chat":{"id":7,"type":"private"},"from":{"id":7,"is_bot":false,"first_name":"sender"},"text":"order:42"});
    let mut context = Context::new(bot, serde_json::from_value(update).unwrap());
    context.extensions_mut().insert(Calls {
        entries: Mutex::new(Vec::new()),
    });
    context
}

fn calls(context: &Context) -> Vec<&'static str> {
    context
        .extensions()
        .get::<Calls>()
        .unwrap()
        .entries
        .lock()
        .unwrap()
        .clone()
}

async fn fail() -> HandlerResult {
    Err(io::Error::new(io::ErrorKind::PermissionDenied, "original failure").into())
}

async fn report(error: ErrorEvent, calls: Data<Calls>) -> HandlerResult {
    assert_eq!(error.update_id(), 17);
    assert_eq!(error.user().unwrap().id.0, 7);
    assert_eq!(error.chat().unwrap().id, ChatId(7));
    assert_eq!(error.update().update_id, error.context().update().update_id);
    assert_eq!(
        error.error().downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::PermissionDenied
    );
    assert_eq!(error.to_string(), "original failure");
    assert!(error.context().extensions().get::<ErrorEvent>().is_none());
    calls.entries.lock().unwrap().push("reported");
    Ok(())
}

#[tokio::test]
async fn unknown_observers_accept_only_unknown_update_kinds_and_keep_the_raw_payload() {
    let router = Router::new().unknown(
        |update: &Update| update.update_id == 17,
        |update: Update, calls: Data<Calls>| async move {
            let UpdateKind::Unknown(raw) = update.kind else {
                panic!("expected unknown")
            };
            assert_eq!(raw["future"]["text"], "order:42");
            calls.entries.lock().unwrap().push("unknown");
            Ok(()) as HandlerResult
        },
    );
    let unknown = context("future");
    assert_eq!(
        router.dispatch(unknown.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&unknown), ["unknown"]);
    let known = context("message");
    assert_eq!(
        router.dispatch(known.clone()).await.unwrap(),
        RouteOutcome::Unhandled
    );
    assert_eq!(calls(&known), Vec::<&str>::new());
    assert_eq!(router.allowed_updates(), Vec::<&str>::new());
}

#[tokio::test]
async fn handler_failures_reach_error_observers_with_the_original_event_and_error() {
    let context = context("message");
    let router = Router::new().message(any(), fail).error(any(), report);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["reported"]);
    assert!(context.extensions().get::<ErrorEvent>().is_none());
}

#[tokio::test]
async fn an_error_observer_on_the_failing_child_precedes_parent_error_observers() {
    let context = context("message");
    let child = Router::new().message(any(), fail).error(
        any(),
        |_: ErrorEvent, calls: Data<Calls>| async move {
            calls.entries.lock().unwrap().push("child");
            Ok(()) as HandlerResult
        },
    );
    let router = Router::new().include(child).error(any(), report);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["child"]);
}

#[tokio::test]
async fn unhandled_child_errors_bubble_to_parents_but_do_not_visit_sibling_observers() {
    let context = context("message");
    let first = Router::new().message(any(), fail);
    let sibling = Router::new().error(any(), report);
    let router = Router::new().include(first).include(sibling);
    let error = router.dispatch(context.clone()).await.unwrap_err();
    assert_eq!(
        error.downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::PermissionDenied
    );
    assert_eq!(calls(&context), Vec::<&str>::new());
    let router = router.error(any(), report);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["reported"]);
}

#[tokio::test]
async fn error_observers_keep_the_failed_route_data_and_do_not_rerun_router_filters() {
    let context = context("message");
    let checked = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&checked);
    let router = Router::new()
        .filter(move |_: &Update| {
            count.fetch_add(1, Ordering::SeqCst);
            true
        })
        .message(
            regex(r"order:(\d+)").unwrap(),
            |captures: Captures| async move {
                assert_eq!(captures.get(1), Some("42"));
                fail().await
            },
        )
        .error(
            any(),
            |event: ErrorEvent, captures: Captures, calls: Data<Calls>| async move {
                assert_eq!(captures.get(1), Some("42"));
                assert_eq!(
                    event
                        .context()
                        .extensions()
                        .get::<Captures>()
                        .unwrap()
                        .get(1),
                    Some("42")
                );
                calls.entries.lock().unwrap().push("captured");
                Ok(()) as HandlerResult
            },
        );
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(checked.load(Ordering::SeqCst), 1);
    assert_eq!(calls(&context), ["captured"]);
}

struct Marker;
struct ErrorData;

impl Filter<ErrorEvent> for ErrorData {
    fn check(&self, _: &ErrorEvent, _: &Context) -> impl Future<Output = FilterResult> + Send {
        let mut data = Extensions::default();
        data.insert(Marker);
        std::future::ready(Ok(FilterOutcome::Matched(data)))
    }
}

#[tokio::test]
async fn skip_from_an_error_handler_tries_the_next_error_route_without_leaking_data() {
    let context = context("message");
    let router = Router::new()
        .message(any(), fail)
        .error(
            ErrorData,
            |_: Data<Marker>, _: ErrorEvent, calls: Data<Calls>| async move {
                calls.entries.lock().unwrap().push("skipped");
                Err(Skip.into()) as HandlerResult
            },
        )
        .error(
            any(),
            |_: ErrorEvent, marker: Option<Data<Marker>>, calls: Data<Calls>| async move {
                assert!(marker.is_none());
                calls.entries.lock().unwrap().push("fallback");
                Ok(()) as HandlerResult
            },
        );
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["skipped", "fallback"]);
}

#[tokio::test]
async fn rejected_error_observers_return_a_shared_event_with_the_original_error_source() {
    let context = context("message");
    let saved = Arc::new(Mutex::new(None::<ErrorEvent>));
    let captured = Arc::clone(&saved);
    let router = Router::new().message(any(), fail).error(
        move |event: &ErrorEvent| {
            *captured.lock().unwrap() = Some(event.clone());
            false
        },
        report,
    );
    let error = router.dispatch(context.clone()).await.unwrap_err();
    let event = error.downcast_ref::<ErrorEvent>().unwrap();
    assert_eq!(
        event
            .source()
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::PermissionDenied
    );
    assert_eq!(
        saved.lock().unwrap().as_ref().unwrap().error().to_string(),
        "original failure"
    );
    assert_eq!(calls(&context), Vec::<&str>::new());
}

#[tokio::test]
async fn error_handler_failures_keep_both_errors_and_do_not_reenter_error_observers() {
    let context = context("message");
    let router = Router::new()
        .message(any(), fail)
        .error(any(), || async {
            Err(io::Error::new(io::ErrorKind::BrokenPipe, "report failed").into()) as HandlerResult
        })
        .error(any(), report);
    let error = router.dispatch(context.clone()).await.unwrap_err();
    assert_eq!(
        error
            .source()
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::BrokenPipe
    );
    let ErrorHandlingError::Handler { event, source } =
        error.downcast_ref::<ErrorHandlingError>().unwrap()
    else {
        panic!("expected handler error")
    };
    assert_eq!(
        source.downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::BrokenPipe
    );
    assert_eq!(
        event.error().downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::PermissionDenied
    );
    assert_eq!(calls(&context), Vec::<&str>::new());
}

struct BrokenErrorFilter;

impl Filter<ErrorEvent> for BrokenErrorFilter {
    fn check(&self, _: &ErrorEvent, _: &Context) -> impl Future<Output = FilterResult> + Send {
        std::future::ready(Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "error filter failed",
        )
        .into()))
    }
}

#[tokio::test]
async fn error_filter_failures_keep_the_original_event_and_stop_error_search() {
    let context = context("message");
    let router = Router::new()
        .message(any(), fail)
        .error(BrokenErrorFilter, report)
        .error(any(), report);
    let error = router.dispatch(context.clone()).await.unwrap_err();
    assert_eq!(
        error
            .source()
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::BrokenPipe
    );
    let ErrorHandlingError::Filter { event, source } =
        error.downcast_ref::<ErrorHandlingError>().unwrap()
    else {
        panic!("expected filter error")
    };
    assert_eq!(
        source.downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::BrokenPipe
    );
    assert_eq!(event.update_id(), 17);
    assert_eq!(calls(&context), Vec::<&str>::new());
}

#[tokio::test]
async fn api_error_filters_find_real_api_errors_through_the_client_source_chain() {
    let response = MockResponse::json::<paperplane_client::SendMessage>(403, &json!({"ok":false,"error_code":403,"description":"Forbidden: bot was blocked by the user"})).unwrap();
    let transport = MockTransport::new([response]);
    let bot =
        Bot::with_transport("42:router-error-secret".parse().unwrap(), transport.clone()).build();
    let context = with_bot("message", bot);
    let router = Router::new()
        .message(any(), |bot: Bot| async move {
            bot.send_message(ChatId(7), "message").await?;
            Ok(()) as HandlerResult
        })
        .error(api_error(ApiErrorKind::ChatNotFound), report)
        .error(
            api_error(ApiErrorKind::BotBlocked),
            |event: ErrorEvent, calls: Data<Calls>| async move {
                assert_eq!(
                    event
                        .error()
                        .downcast_ref::<ClientError>()
                        .unwrap()
                        .as_api()
                        .unwrap()
                        .kind(),
                    ApiErrorKind::BotBlocked
                );
                assert!(!format!("{event:?}").contains("router-error-secret"));
                calls.entries.lock().unwrap().push("blocked");
                Ok(()) as HandlerResult
            },
        );
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["blocked"]);
    transport.assert_finished();
}

#[tokio::test]
async fn api_error_filters_do_not_classify_unrelated_errors_by_their_text() {
    let context = context("message");
    let router = Router::new()
        .message(any(), || async {
            Err(io::Error::other("Forbidden: bot was blocked by the user").into()) as HandlerResult
        })
        .error(api_error(ApiErrorKind::BotBlocked), report)
        .error(any(), |calls: Data<Calls>| async move {
            calls.entries.lock().unwrap().push("fallback");
            Ok(()) as HandlerResult
        });
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["fallback"]);
}

#[tokio::test]
async fn error_events_are_absent_from_normal_contexts() {
    let context = context("message");
    assert!(matches!(
        ErrorEvent::from_context(&context).await,
        Err(Rejection::MissingField {
            field: "error event"
        })
    ));
    assert!(
        Option::<ErrorEvent>::from_context(&context)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn errors_from_unknown_observers_keep_unknown_payloads_and_do_not_guess_roles() {
    let context = context("future");
    let router = Router::new().unknown(any(), fail).error(
        any(),
        |event: ErrorEvent, calls: Data<Calls>| async move {
            assert!(matches!(event.update().kind, UpdateKind::Unknown(_)));
            assert!(event.user().is_none());
            assert!(event.chat().is_none());
            calls.entries.lock().unwrap().push("unknown error");
            Ok(()) as HandlerResult
        },
    );
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["unknown error"]);
}

#[tokio::test]
async fn cancelling_an_error_handler_releases_all_error_contexts_without_a_cycle() {
    let context = context("message");
    let calls = context.extensions().get_arc::<Calls>().unwrap();
    let entered = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let ready = Arc::clone(&entered);
    let router = Router::new()
        .message(any(), fail)
        .error(any(), move |event: ErrorEvent| {
            let entered = Arc::clone(&ready);
            let release = Arc::clone(&release);
            async move {
                entered.notify_one();
                release.notified().await;
                drop(event);
                Ok(()) as HandlerResult
            }
        });
    let mut future = Box::pin(router.dispatch(context));
    tokio::select! {
        () = entered.notified() => {}
        result = &mut future => panic!("error handling completed early: {result:?}"),
    }
    drop(future);
    assert_eq!(Arc::strong_count(&calls), 1);
}

struct BrokenGuard;

impl Filter<Update> for BrokenGuard {
    fn check(&self, _: &Update, _: &Context) -> impl Future<Output = FilterResult> + Send {
        std::future::ready(Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "original failure",
        )
        .into()))
    }
}

#[tokio::test]
async fn router_filter_failures_can_be_handled_by_the_same_router_error_observer() {
    let context = context("message");
    let child = Router::new()
        .filter(BrokenGuard)
        .message(any(), || async { Ok(()) as HandlerResult })
        .error(any(), report);
    let router = Router::new()
        .include(child)
        .error(any(), |calls: Data<Calls>| async move {
            calls.entries.lock().unwrap().push("ancestor");
            Ok(()) as HandlerResult
        });
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["reported"]);
}

#[tokio::test]
async fn error_ancestry_discards_previously_visited_siblings() {
    let context = context("message");
    let skipped = Router::new()
        .message(any(), || async { Err(Skip.into()) as HandlerResult })
        .error(any(), |calls: Data<Calls>| async move {
            calls.entries.lock().unwrap().push("wrong sibling");
            Ok(()) as HandlerResult
        });
    let router = Router::new()
        .include(skipped)
        .include(Router::new().message(any(), fail))
        .error(any(), report);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["reported"]);
}
