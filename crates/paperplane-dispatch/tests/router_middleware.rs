use std::future::Future;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use paperplane_client::Bot;
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{
    Context, Data, ErrorEvent, ErrorHandlingError, Extensions, Filter, FilterOutcome, FilterResult,
    HandlerResult, Middleware, Next, RouteOutcome, Router, Skip, from_fn,
};
use paperplane_test::MockTransport;
use paperplane_types::Message;
use serde_json::json;
use tokio::sync::Notify;

struct Trace {
    entries: Mutex<Vec<&'static str>>,
}

struct Number {
    value: i64,
}

fn context() -> Context {
    let bot = Bot::with_transport(
        "42:router-middleware-secret".parse().unwrap(),
        MockTransport::new([]),
    )
    .build();
    let update = serde_json::from_value(json!({"update_id":17,"message":{"message_id":3,"date":1,"chat":{"id":7,"type":"private"},"text":"message"}})).unwrap();
    let mut context = Context::new(bot, update);
    context.extensions_mut().insert(Trace {
        entries: Mutex::new(Vec::new()),
    });
    context
}

fn trace(context: &Context) -> Arc<Trace> {
    context.extensions().get_arc::<Trace>().unwrap()
}

fn entries(context: &Context) -> Vec<&'static str> {
    trace(context).entries.lock().unwrap().clone()
}

fn layer(before: &'static str, after: &'static str) -> impl Middleware {
    from_fn(move |context: Context, next: Next| async move {
        let trace = trace(&context);
        trace.entries.lock().unwrap().push(before);
        let result = next.run(context).await;
        trace.entries.lock().unwrap().push(after);
        result
    })
}

fn bind(
    before: &'static str,
    after: &'static str,
    expected: Option<i64>,
    value: i64,
) -> impl Middleware {
    from_fn(move |mut context: Context, next: Next| async move {
        assert_eq!(
            context
                .extensions()
                .get::<Number>()
                .map(|number| number.value),
            expected
        );
        let trace = trace(&context);
        trace.entries.lock().unwrap().push(before);
        context.extensions_mut().insert(Number { value });
        let result = next.run(context).await;
        trace.entries.lock().unwrap().push(after);
        result
    })
}

struct Check {
    label: &'static str,
    accepted: bool,
    number: Option<i64>,
}

fn check(label: &'static str, accepted: bool, number: Option<i64>) -> Check {
    Check {
        label,
        accepted,
        number,
    }
}

impl<E: Sync + ?Sized> Filter<E> for Check {
    fn check(&self, _: &E, context: &Context) -> impl Future<Output = FilterResult> + Send {
        std::future::poll_fn(move |_| {
            trace(context).entries.lock().unwrap().push(self.label);
            assert_eq!(
                context
                    .extensions()
                    .get::<Number>()
                    .map(|number| number.value),
                self.number
            );
            std::task::Poll::Ready(Ok(if self.accepted {
                FilterOutcome::Matched(Extensions::default())
            } else {
                FilterOutcome::Rejected
            }))
        })
    }
}

async fn handler(trace: Data<Trace>) -> HandlerResult {
    trace.entries.lock().unwrap().push("handler");
    Ok(())
}

async fn fail(trace: Data<Trace>) -> HandlerResult {
    trace.entries.lock().unwrap().push("failed");
    Err(io::Error::new(io::ErrorKind::BrokenPipe, "original failure").into())
}

#[tokio::test]
async fn all_four_middleware_levels_follow_their_filter_boundaries_and_unwind_order() {
    let context = context();
    let router = Router::new()
        .layer(layer("u1-in", "u1-out"))
        .layer(layer("u2-in", "u2-out"))
        .filter(check("update-filter", true, None))
        .inner_layer(layer("ui-in", "ui-out"))
        .event_layer(layer("event-in", "event-out"))
        .inner_event_layer(layer("ei-in", "ei-out"))
        .message(check("event-filter", true, None), handler);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        entries(&context),
        [
            "u1-in",
            "u2-in",
            "update-filter",
            "ui-in",
            "event-in",
            "event-filter",
            "ei-in",
            "handler",
            "ei-out",
            "event-out",
            "ui-out",
            "u2-out",
            "u1-out"
        ]
    );
}

#[tokio::test]
async fn rejected_update_filters_skip_inner_update_and_all_event_middleware() {
    let context = context();
    let router = Router::new()
        .layer(layer("outer-in", "outer-out"))
        .filter(check("rejected", false, None))
        .inner_layer(layer("unreachable-ui", "unreachable-ui-out"))
        .event_layer(layer("unreachable-event", "unreachable-event-out"))
        .message(any(), handler);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Unhandled
    );
    assert_eq!(entries(&context), ["outer-in", "rejected", "outer-out"]);
}

#[tokio::test]
async fn outer_event_layers_observe_even_indexed_misses_on_descendants() {
    use paperplane_dispatch::filters::text_eq;
    let context = context();
    let child = Router::new()
        .message(text_eq("miss"), handler)
        .message(text_eq("message"), handler);
    let router = Router::new().event_layer(layer("in", "out")).include(child);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(entries(&context), ["in", "out", "in", "handler", "out"]);
}

#[tokio::test]
async fn event_outer_runs_per_candidate_but_event_inner_runs_only_after_a_match() {
    let context = context();
    let router = Router::new()
        .event_layer(layer("event-in", "event-out"))
        .inner_event_layer(layer("inner-in", "inner-out"))
        .message(check("rejected", false, None), handler)
        .message(check("matched", true, None), handler);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        entries(&context),
        [
            "event-in",
            "rejected",
            "event-out",
            "event-in",
            "matched",
            "inner-in",
            "handler",
            "inner-out",
            "event-out"
        ]
    );
}

#[tokio::test]
async fn unhandled_middleware_continuations_do_not_trigger_error_observers() {
    let context = context();
    let router = Router::new()
        .layer(layer("update-in", "update-out"))
        .inner_layer(layer("ui-in", "ui-out"))
        .event_layer(layer("event-in", "event-out"))
        .message(|_: &Message| false, handler)
        .error(any(), handler);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Unhandled
    );
    assert_eq!(
        entries(&context),
        [
            "update-in",
            "ui-in",
            "event-in",
            "event-out",
            "ui-out",
            "update-out"
        ]
    );
}

#[tokio::test]
async fn inherited_event_layers_and_nested_update_layers_follow_tree_order() {
    let context = context();
    let child = Router::new()
        .layer(layer("cu-in", "cu-out"))
        .inner_layer(layer("cui-in", "cui-out"))
        .event_layer(layer("ce-in", "ce-out"))
        .inner_event_layer(layer("cei-in", "cei-out"))
        .message(check("filter", true, None), handler);
    let router = Router::new()
        .layer(layer("pu-in", "pu-out"))
        .inner_layer(layer("pui-in", "pui-out"))
        .event_layer(layer("pe-in", "pe-out"))
        .inner_event_layer(layer("pei-in", "pei-out"))
        .include(child);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        entries(&context),
        [
            "pu-in", "pui-in", "cu-in", "cui-in", "pe-in", "ce-in", "filter", "pei-in", "cei-in",
            "handler", "cei-out", "pei-out", "ce-out", "pe-out", "cui-out", "cu-out", "pui-out",
            "pu-out"
        ]
    );
}

#[tokio::test]
async fn middleware_bindings_reach_the_correct_filters_and_extractors_without_leaking() {
    let context = context();
    let router = Router::new()
        .layer(bind("u-in", "u-out", None, 1))
        .filter(check("update-filter", true, Some(1)))
        .inner_layer(bind("ui-in", "ui-out", Some(1), 2))
        .event_layer(bind("event-in", "event-out", Some(2), 3))
        .inner_event_layer(bind("ei-in", "ei-out", Some(3), 4))
        .message(
            check("event-filter", true, Some(3)),
            |number: Data<Number>, trace: Data<Trace>| async move {
                assert_eq!(number.value, 4);
                trace.entries.lock().unwrap().push("handler");
                Ok(()) as HandlerResult
            },
        );
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        entries(&context),
        [
            "u-in",
            "update-filter",
            "ui-in",
            "event-in",
            "event-filter",
            "ei-in",
            "handler",
            "ei-out",
            "event-out",
            "ui-out",
            "u-out"
        ]
    );
    assert!(context.extensions().get::<Number>().is_none());
}

#[tokio::test]
async fn skipped_child_middleware_bindings_do_not_reach_the_next_sibling() {
    let context = context();
    let skipped = Router::new()
        .inner_layer(bind("child-in", "child-out", Some(1), 2))
        .inner_event_layer(bind("ei-in", "ei-out", Some(2), 3))
        .message(any(), |number: Data<Number>| async move {
            assert_eq!(number.value, 3);
            Err(Skip.into()) as HandlerResult
        });
    let sibling = Router::new()
        .filter(check("sibling-filter", true, Some(1)))
        .message(
            any(),
            |number: Data<Number>, trace: Data<Trace>| async move {
                assert_eq!(number.value, 1);
                trace.entries.lock().unwrap().push("handler");
                Ok(()) as HandlerResult
            },
        );
    let router = Router::new()
        .layer(bind("root-in", "root-out", None, 1))
        .include(skipped)
        .include(sibling);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        entries(&context),
        [
            "root-in",
            "child-in",
            "ei-in",
            "ei-out",
            "child-out",
            "sibling-filter",
            "handler",
            "root-out"
        ]
    );
}

#[tokio::test]
async fn root_outer_update_middleware_wraps_error_handling_before_its_finalization() {
    let context = context();
    let router = Router::new()
        .layer(layer("update-in", "update-out"))
        .message(any(), fail)
        .error(any(), |event: ErrorEvent, trace: Data<Trace>| async move {
            assert_eq!(
                event.error().downcast_ref::<io::Error>().unwrap().kind(),
                io::ErrorKind::BrokenPipe
            );
            trace.entries.lock().unwrap().push("reported");
            Ok(()) as HandlerResult
        });
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        entries(&context),
        ["update-in", "failed", "reported", "update-out"]
    );
}

#[tokio::test]
async fn root_middleware_errors_before_or_after_next_are_routed_once_with_committed_scope() {
    for after_next in [false, true] {
        let context = context();
        let failing = from_fn(move |mut context: Context, next: Next| async move {
            context.extensions_mut().insert(Number { value: 9 });
            if after_next {
                next.run(context).await?;
            }
            Err(io::Error::new(io::ErrorKind::PermissionDenied, "middleware failure").into())
                as HandlerResult
        });
        let router = Router::new().layer(failing).message(any(), handler).error(
            any(),
            move |event: ErrorEvent, trace: Data<Trace>| async move {
                assert_eq!(
                    event.error().downcast_ref::<io::Error>().unwrap().kind(),
                    io::ErrorKind::PermissionDenied
                );
                assert_eq!(
                    event
                        .context()
                        .extensions()
                        .get::<Number>()
                        .map(|number| number.value),
                    after_next.then_some(9)
                );
                trace.entries.lock().unwrap().push("reported");
                Ok(()) as HandlerResult
            },
        );
        assert_eq!(
            router.dispatch(context.clone()).await.unwrap(),
            RouteOutcome::Handled
        );
        let expected = if after_next {
            vec!["handler", "reported"]
        } else {
            vec!["reported"]
        };
        assert_eq!(entries(&context), expected);
    }
}

#[tokio::test]
async fn middleware_preserves_unhandled_errors_and_does_not_dispatch_error_observers_twice() {
    let context = context();
    let count = Arc::new(AtomicUsize::new(0));
    let checked = Arc::clone(&count);
    let router = Router::new()
        .layer(layer("update-in", "update-out"))
        .message(any(), fail)
        .error(
            move |_: &ErrorEvent| {
                checked.fetch_add(1, Ordering::SeqCst);
                false
            },
            handler,
        );
    let error = router.dispatch(context.clone()).await.unwrap_err();
    assert!(
        error
            .downcast_ref::<ErrorEvent>()
            .unwrap()
            .error()
            .downcast_ref::<io::Error>()
            .is_some()
    );
    assert_eq!(count.load(Ordering::SeqCst), 1);
    assert_eq!(entries(&context), ["update-in", "failed", "update-out"]);
    let plain = Router::new()
        .layer(layer("plain-in", "plain-out"))
        .message(any(), fail);
    assert!(
        plain
            .dispatch(context)
            .await
            .unwrap_err()
            .downcast_ref::<io::Error>()
            .is_some()
    );
}

#[tokio::test]
async fn middleware_errors_while_reporting_are_returned_without_recursive_error_dispatch() {
    let context = context();
    let conditional = from_fn(|context: Context, next: Next| async move {
        if context.extensions().get::<ErrorEvent>().is_some() {
            return Err(io::Error::other("error middleware failure").into()) as HandlerResult;
        }
        next.run(context).await
    });
    let router = Router::new()
        .event_layer(conditional)
        .message(any(), fail)
        .error(any(), handler);
    let error = router.dispatch(context.clone()).await.unwrap_err();
    let ErrorHandlingError::Middleware { event, source } =
        error.downcast_ref::<ErrorHandlingError>().unwrap()
    else {
        panic!("expected middleware error")
    };
    assert_eq!(
        source.downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::Other
    );
    assert_eq!(
        event.error().downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::BrokenPipe
    );
    assert_eq!(entries(&context), ["failed"]);
}

#[tokio::test]
async fn cancellation_at_update_or_event_middleware_releases_all_scopes() {
    for at_update in [false, true] {
        let context = context();
        let trace = trace(&context);
        let entered = Arc::new(Notify::new());
        let release = Arc::new(Notify::new());
        let ready = Arc::clone(&entered);
        let waiting = from_fn(move |context: Context, next: Next| {
            let entered = Arc::clone(&ready);
            let release = Arc::clone(&release);
            async move {
                entered.notify_one();
                release.notified().await;
                next.run(context).await
            }
        });
        let router = if at_update {
            Router::new().layer(waiting)
        } else {
            Router::new().inner_event_layer(waiting)
        }
        .message(any(), handler);
        let mut future = Box::pin(router.dispatch(context));
        tokio::select! {
            () = entered.notified() => {}
            result = &mut future => panic!("middleware completed early: {result:?}"),
        }
        drop(future);
        assert_eq!(Arc::strong_count(&trace), 1);
        assert!(trace.entries.lock().unwrap().is_empty());
    }
}

#[tokio::test]
async fn a_root_layer_keeps_plain_deep_descendants_iterative() {
    let context = context();
    let mut child = Router::new().message(any(), handler);
    for _ in 0..256 {
        child = Router::new().include(child);
    }
    let router = Router::new().layer(layer("before", "after")).include(child);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(entries(&context), ["before", "handler", "after"]);
}

#[tokio::test]
async fn changing_a_cloned_router_does_not_mutate_the_existing_middleware_snapshot() {
    let context = context();
    let router = Router::new()
        .layer(layer("base-in", "base-out"))
        .message(any(), handler);
    let changed = router.clone().layer(layer("new-in", "new-out"));
    router.dispatch(context.clone()).await.unwrap();
    assert_eq!(entries(&context), ["base-in", "handler", "base-out"]);
    trace(&context).entries.lock().unwrap().clear();
    changed.dispatch(context.clone()).await.unwrap();
    assert_eq!(
        entries(&context),
        ["base-in", "new-in", "handler", "new-out", "base-out"]
    );
    assert_eq!(changed.allowed_updates(), router.allowed_updates());
}

#[tokio::test]
async fn middleware_can_handle_an_update_or_event_before_its_filters_without_calling_next() {
    for at_update in [false, true] {
        let context = context();
        let stop = from_fn(|context: Context, _next: Next| async move {
            trace(&context).entries.lock().unwrap().push("stopped");
            Ok(()) as HandlerResult
        });
        let router = if at_update {
            Router::new().layer(stop)
        } else {
            Router::new().event_layer(stop)
        }
        .message(check("unreachable", false, None), handler)
        .message(any(), handler);
        assert_eq!(
            router.dispatch(context.clone()).await.unwrap(),
            RouteOutcome::Handled
        );
        assert_eq!(entries(&context), ["stopped"]);
    }
}

struct FilterSkip;

impl<E: Sync + ?Sized> Filter<E> for FilterSkip {
    fn check(&self, _: &E, _: &Context) -> impl Future<Output = FilterResult> + Send {
        std::future::ready(Err(Skip.into()))
    }
}

#[tokio::test]
async fn operational_filter_errors_named_skip_do_not_turn_into_unhandled_control_flow() {
    for at_update in [false, true] {
        let context = context();
        let router = if at_update {
            Router::new()
                .layer(layer("update-in", "update-out"))
                .filter(FilterSkip)
                .message(any(), handler)
        } else {
            Router::new()
                .layer(layer("update-in", "update-out"))
                .event_layer(layer("event-in", "event-out"))
                .message(FilterSkip, handler)
        };
        let error = router.dispatch(context.clone()).await.unwrap_err();
        assert!(error.is::<Skip>());
        assert!(!entries(&context).contains(&"handler"));
    }
}

#[tokio::test]
async fn explicit_middleware_skip_can_reject_a_failed_continuation_without_hiding_other_errors() {
    let context = context();
    let rejecting = from_fn(|context: Context, next: Next| async move {
        let result = next.run(context).await;
        assert!(result.unwrap_err().downcast_ref::<io::Error>().is_some());
        Err(Skip.into()) as HandlerResult
    });
    let router = Router::new().event_layer(rejecting).message(any(), fail);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Unhandled
    );
    assert_eq!(entries(&context), ["failed"]);
}

#[tokio::test]
async fn inherited_inner_update_data_is_available_to_child_router_filters() {
    let context = context();
    let router = Router::new()
        .inner_layer(bind("parent-in", "parent-out", None, 5))
        .include(
            Router::new()
                .filter(check("child-filter", true, Some(5)))
                .message(any(), handler),
        );
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        entries(&context),
        ["parent-in", "child-filter", "handler", "parent-out"]
    );
    assert!(context.extensions().get::<Number>().is_none());
}

#[tokio::test]
async fn a_new_outer_middleware_failure_after_a_handled_error_is_reported_once() {
    let context = context();
    let kinds = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&kinds);
    let after = from_fn(|context: Context, next: Next| async move {
        next.run(context).await?;
        Err(io::Error::new(io::ErrorKind::PermissionDenied, "finalization failed").into())
            as HandlerResult
    });
    let router =
        Router::new()
            .layer(after)
            .message(any(), fail)
            .error(any(), move |event: ErrorEvent| {
                let recorded = Arc::clone(&recorded);
                async move {
                    recorded
                        .lock()
                        .unwrap()
                        .push(event.error().downcast_ref::<io::Error>().unwrap().kind());
                    Ok(()) as HandlerResult
                }
            });
    assert_eq!(
        router.dispatch(context).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        *kinds.lock().unwrap(),
        [io::ErrorKind::BrokenPipe, io::ErrorKind::PermissionDenied]
    );
}

struct RequestId {
    value: i64,
}

#[tokio::test]
async fn concurrent_dispatches_keep_middleware_failures_and_committed_data_separate() {
    let mut left = context();
    let mut right = context();
    left.extensions_mut().insert(RequestId { value: 1 });
    right.extensions_mut().insert(RequestId { value: 2 });
    let enrich = from_fn(|mut context: Context, next: Next| async move {
        let value = context.extensions().get::<RequestId>().unwrap().value;
        context.extensions_mut().insert(Number { value });
        tokio::task::yield_now().await;
        next.run(context).await
    });
    let router = Router::new()
        .layer(enrich)
        .event_layer(layer("event-in", "event-out"))
        .message(any(), |context: Context, number: Data<Number>| async move {
            assert_eq!(
                context.extensions().get::<RequestId>().unwrap().value,
                number.value
            );
            if number.value == 2 {
                return Err(io::Error::other("second dispatch failed").into()) as HandlerResult;
            }
            trace(&context).entries.lock().unwrap().push("handled");
            Ok(()) as HandlerResult
        })
        .error(
            any(),
            |event: ErrorEvent, number: Data<Number>, trace: Data<Trace>| async move {
                assert_eq!(number.value, 2);
                assert_eq!(
                    event
                        .context()
                        .extensions()
                        .get::<RequestId>()
                        .unwrap()
                        .value,
                    2
                );
                trace.entries.lock().unwrap().push("reported");
                Ok(()) as HandlerResult
            },
        );
    let (first, second) = tokio::join!(
        router.dispatch(left.clone()),
        router.dispatch(right.clone())
    );
    assert_eq!(first.unwrap(), RouteOutcome::Handled);
    assert_eq!(second.unwrap(), RouteOutcome::Handled);
    assert_eq!(entries(&left), ["event-in", "handled", "event-out"]);
    assert_eq!(
        entries(&right),
        ["event-in", "event-out", "event-in", "reported", "event-out"]
    );
    assert!(left.extensions().get::<Number>().is_none());
    assert!(right.extensions().get::<Number>().is_none());
}
