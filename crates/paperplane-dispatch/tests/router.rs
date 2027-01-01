use std::future::Future;
use std::io;
use std::sync::{Arc, Mutex};

use paperplane_client::Bot;
use paperplane_dispatch::filters::{any, callback_data_eq, command, regex, text_eq};
use paperplane_dispatch::{
    Captures, Context, Data, Extensions, Filter, FilterOutcome, FilterResult, HandlerResult,
    Rejection, RouteOutcome, Router, Skip,
};
use paperplane_test::MockTransport;
use paperplane_types::{Message, Update, UpdateKind};
use serde_json::json;
use tokio::sync::Notify;

struct Calls {
    entries: Mutex<Vec<&'static str>>,
}
struct Missing;

fn context(kind: &str) -> Context {
    let bot =
        Bot::with_transport("42:router-secret".parse().unwrap(), MockTransport::new([])).build();
    let mut update = json!({"update_id":1});
    update[kind] =
        json!({"message_id":3,"date":1,"chat":{"id":7,"type":"private"},"text":"order:42"});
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

async fn first(calls: Data<Calls>) -> HandlerResult {
    calls.entries.lock().unwrap().push("first");
    Ok(())
}

async fn second(calls: Data<Calls>) -> HandlerResult {
    calls.entries.lock().unwrap().push("second");
    Ok(())
}

#[tokio::test]
async fn an_empty_router_reports_unhandled_without_running_a_handler() {
    let context = context("message");
    assert_eq!(
        Router::new().dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Unhandled
    );
    assert_eq!(calls(&context), Vec::<&str>::new());
    assert_eq!(Router::new().allowed_updates(), Vec::<&str>::new());
}

#[tokio::test]
async fn routes_try_filters_in_registration_order_and_stop_after_the_first_handler() {
    let context = context("message");
    let router = Router::new()
        .message(|message: &Message| message.message_id == 999, second)
        .message(any(), first)
        .message(any(), second);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["first"]);
}

#[tokio::test]
async fn indexed_routes_merge_duplicates_and_custom_filters_in_registration_order() {
    async fn skip(calls: Data<Calls>) -> HandlerResult {
        calls.entries.lock().unwrap().push("skip");
        Err(Skip.into())
    }

    let context = context("edited_message");
    let router = Router::new()
        .edited_message(|_: &Message| false, second)
        .edited_message(text_eq("secret-key"), second)
        .edited_message(text_eq("order:42"), skip)
        .edited_message(any(), skip)
        .edited_message(text_eq("order:42"), first)
        .edited_message(any(), second);
    assert!(!format!("{router:?}").contains("secret-key"));
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["skip", "skip", "first"]);
}

#[tokio::test]
async fn command_index_preserves_custom_prefix_case_mention_and_unicode_whitespace() {
    let source = context("message");
    let mut update = source.update().clone();
    let UpdateKind::Message(message) = &mut update.kind else {
        unreachable!()
    };
    message.text = Some("!foo@BOT\u{2003}arg".into());
    let mut input = Context::new(source.bot().clone(), update);
    input.extensions_mut().extend(source.extensions().clone());
    let router = Router::new()
        .message(command("start"), second)
        .message(command("foo"), second)
        .message(command("foo").prefixes(['!']).bot_username("bot"), first)
        .message(text_eq("!foo@BOT\u{2003}arg"), second);
    assert_eq!(
        router.dispatch(input.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&input), ["first"]);
    let router = Router::new()
        .message(
            command("FOO")
                .prefixes(['!'])
                .ignore_case(true)
                .ignore_mention(true),
            second,
        )
        .message(command("foo").prefixes(['!']).ignore_mention(true), first);
    router.dispatch(input.clone()).await.unwrap();
    assert_eq!(calls(&input), ["first", "second"]);
}

#[tokio::test]
async fn indexed_callback_data_distinguishes_an_empty_value_from_no_value() {
    let router = Router::new()
        .callback_query(callback_data_eq(""), first)
        .callback_query(callback_data_eq("order"), second);
    for (data, expected) in [
        (None, vec![]),
        (Some(""), vec!["first"]),
        (Some("order"), vec!["second"]),
    ] {
        let source = context("message");
        let update = serde_json::from_value(json!({
            "update_id": 1,
            "callback_query": {"id":"1","from":{"id":1,"first_name":"test","is_bot":false},"chat_instance":"chat","data":data}
        })).unwrap();
        let mut input = Context::new(source.bot().clone(), update);
        input.extensions_mut().extend(source.extensions().clone());
        router.dispatch(input.clone()).await.unwrap();
        assert_eq!(calls(&input), expected);
    }
}

#[tokio::test]
async fn observer_kinds_do_not_mix_messages_edits_and_business_messages() {
    let router = Router::new()
        .message(any(), first)
        .edited_message(any(), second);
    for (kind, expected) in [
        ("message", vec!["first"]),
        ("edited_message", vec!["second"]),
        ("business_message", vec![]),
    ] {
        let context = context(kind);
        let outcome = router.dispatch(context.clone()).await.unwrap();
        assert_eq!(
            outcome,
            if expected.is_empty() {
                RouteOutcome::Unhandled
            } else {
                RouteOutcome::Handled
            }
        );
        assert_eq!(calls(&context), expected);
    }
    assert_eq!(router.allowed_updates(), ["edited_message", "message"]);
}

#[tokio::test]
async fn matched_filter_data_is_visible_to_the_handler_without_changing_the_input_scope() {
    let context = context("message");
    let router = Router::new().message(
        regex(r"order:(\d+)").unwrap(),
        |captures: Captures, calls: Data<Calls>| async move {
            assert_eq!(captures.get(1), Some("42"));
            calls.entries.lock().unwrap().push("captured");
            Ok(()) as HandlerResult
        },
    );
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["captured"]);
    assert!(context.extensions().get::<Captures>().is_none());
}

#[tokio::test]
async fn skip_continues_with_the_next_route_without_leaking_filter_data() {
    let context = context("message");
    let router = Router::new()
        .message(
            regex(r"order:(\d+)").unwrap(),
            |captures: Captures, calls: Data<Calls>| async move {
                assert_eq!(captures.get(1), Some("42"));
                calls.entries.lock().unwrap().push("skipped");
                Err(Skip.into()) as HandlerResult
            },
        )
        .message(
            any(),
            |captures: Option<Captures>, calls: Data<Calls>| async move {
                assert!(captures.is_none());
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

struct BrokenFilter;

impl<E: Sync + ?Sized> Filter<E> for BrokenFilter {
    fn check(&self, _: &E, _: &Context) -> impl Future<Output = FilterResult> + Send {
        std::future::ready(Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "filter source",
        )
        .into()))
    }
}

#[tokio::test]
async fn filter_errors_preserve_their_type_and_stop_route_search() {
    let context = context("message");
    let router = Router::new()
        .message(BrokenFilter, first)
        .message(any(), second);
    let error = router.dispatch(context.clone()).await.unwrap_err();
    assert_eq!(
        error.downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::BrokenPipe
    );
    assert_eq!(calls(&context), Vec::<&str>::new());
}

#[tokio::test]
async fn extractor_rejections_stop_route_search_and_keep_the_original_rejection() {
    let context = context("message");
    let router = Router::new()
        .message(any(), |_: Data<Missing>, calls: Data<Calls>| async move {
            calls.entries.lock().unwrap().push("unreachable");
            Ok(()) as HandlerResult
        })
        .message(any(), second);
    let error = router.dispatch(context.clone()).await.unwrap_err();
    assert!(matches!(
        error.downcast_ref::<Rejection>(),
        Some(Rejection::MissingData { .. })
    ));
    assert_eq!(calls(&context), Vec::<&str>::new());
}

#[tokio::test]
async fn handler_errors_preserve_their_source_and_do_not_become_skip() {
    let context = context("message");
    let router = Router::new()
        .message(any(), || async {
            Err(io::Error::new(io::ErrorKind::PermissionDenied, "handler source").into())
                as HandlerResult
        })
        .message(any(), second);
    let error = router.dispatch(context.clone()).await.unwrap_err();
    assert_eq!(
        error.downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::PermissionDenied
    );
    assert_eq!(calls(&context), Vec::<&str>::new());
}

#[tokio::test]
async fn skip_on_every_route_reports_unhandled() {
    let context = context("message");
    let router = Router::new().message(any(), || async { Err(Skip.into()) as HandlerResult });
    assert_eq!(
        router.dispatch(context).await.unwrap(),
        RouteOutcome::Unhandled
    );
}

struct BorrowedMessage;

impl Filter<Message> for BorrowedMessage {
    fn check(
        &self,
        event: &Message,
        context: &Context,
    ) -> impl Future<Output = FilterResult> + Send {
        let UpdateKind::Message(original) = &context.update().kind else {
            panic!("expected message")
        };
        assert!(std::ptr::eq(event, original.as_ref()));
        std::future::ready(Ok(true.into()))
    }
}

#[tokio::test]
async fn filters_borrow_the_original_event_without_cloning_the_dto() {
    assert_eq!(
        Router::new()
            .message(BorrowedMessage, first)
            .dispatch(context("message"))
            .await
            .unwrap(),
        RouteOutcome::Handled
    );
}

#[tokio::test]
async fn large_filter_futures_keep_their_state_across_suspension() {
    struct Buffered;

    impl Filter<Message> for Buffered {
        async fn check(&self, event: &Message, _: &Context) -> FilterResult {
            let mut buffer = [0; 512];
            let text = event.text.as_deref().unwrap().as_bytes();
            buffer[..text.len()].copy_from_slice(text);
            tokio::task::yield_now().await;
            Ok((&buffer[..text.len()] == b"order:42").into())
        }
    }

    let context = context("message");
    let router = Router::new()
        .message(Buffered, first)
        .message(any(), second);
    router.dispatch(context.clone()).await.unwrap();
    assert_eq!(calls(&context), ["first"]);
}

struct Gate {
    entered: Arc<Notify>,
    release: Arc<Notify>,
}

impl Filter<Message> for Gate {
    async fn check(&self, _: &Message, _: &Context) -> FilterResult {
        self.entered.notify_one();
        self.release.notified().await;
        Ok(true.into())
    }
}

#[tokio::test]
async fn cancelling_dispatch_drops_the_context_and_does_not_start_the_handler() {
    let context = context("message");
    let calls = context.extensions().get_arc::<Calls>().unwrap();
    let entered = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let router = Router::new().message(
        Gate {
            entered: Arc::clone(&entered),
            release: Arc::clone(&release),
        },
        first,
    );
    let mut future = Box::pin(router.dispatch(context));
    tokio::select! {
        () = entered.notified() => {}
        result = &mut future => panic!("dispatch completed early: {result:?}"),
    }
    drop(future);
    assert_eq!(Arc::strong_count(&calls), 1);
    assert!(calls.entries.lock().unwrap().is_empty());
    assert_eq!(Arc::strong_count(&release), 2);
}

#[tokio::test]
async fn router_clones_share_nonclone_handler_registration_without_exposing_capture_values() {
    struct PrivateCapture(String);
    impl PrivateCapture {
        fn assert_private(&self) {
            assert_eq!(self.0, "private registration state");
        }
    }
    let capture = PrivateCapture("private registration state".into());
    let router = Router::new().message(any(), move |calls: Data<Calls>| {
        capture.assert_private();
        async move {
            calls.entries.lock().unwrap().push("captured");
            Ok(()) as HandlerResult
        }
    });
    assert!(!format!("{router:?}").contains("private registration state"));
    let context = context("message");
    let copy = router.clone();
    assert_eq!(
        copy.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["captured", "captured"]);
}

struct Number {
    value: i64,
}

struct Assign {
    label: &'static str,
    expected: Option<i64>,
    value: Option<i64>,
    accepted: bool,
}

fn assign(label: &'static str, expected: Option<i64>, value: Option<i64>) -> Assign {
    Assign {
        label,
        expected,
        value,
        accepted: true,
    }
}

impl Filter<Update> for Assign {
    fn check(&self, _: &Update, context: &Context) -> impl Future<Output = FilterResult> + Send {
        std::future::poll_fn(move |_| {
            assert_eq!(
                context
                    .extensions()
                    .get::<Number>()
                    .map(|number| number.value),
                self.expected
            );
            context
                .extensions()
                .get::<Calls>()
                .unwrap()
                .entries
                .lock()
                .unwrap()
                .push(self.label);
            if !self.accepted {
                return std::task::Poll::Ready(Ok(FilterOutcome::Rejected));
            }
            let mut data = Extensions::default();
            if let Some(value) = self.value {
                data.insert(Number { value });
            }
            std::task::Poll::Ready(Ok(FilterOutcome::Matched(data)))
        })
    }
}

#[tokio::test]
async fn parent_routes_run_before_children_even_when_include_is_registered_first() {
    let context = context("message");
    let child = Router::new().message(any(), second);
    let router = Router::new().include(child).message(any(), first);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["first"]);
}

#[tokio::test]
async fn child_routes_follow_include_order_and_search_descendants_before_siblings() {
    let context = context("message");
    let first_branch = Router::new().include(Router::new().message(any(), first));
    let router = Router::new()
        .include(first_branch)
        .include(Router::new().message(any(), second));
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["first"]);
}

#[tokio::test]
async fn parent_filter_rejection_prunes_its_descendants_and_keeps_siblings_available() {
    let context = context("message");
    let rejected = Router::new()
        .filter(Assign {
            accepted: false,
            ..assign("rejected", None, Some(2))
        })
        .include(Router::new().message(any(), first));
    let sibling = Router::new()
        .filter(assign("sibling", None, None))
        .message(any(), second);
    let router = Router::new().include(rejected).include(sibling);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["rejected", "sibling", "second"]);
    assert!(context.extensions().get::<Number>().is_none());
}

#[tokio::test]
async fn router_filter_data_flows_from_parent_to_child_and_then_to_the_handler() {
    let context = context("message");
    let child = Router::new()
        .filter(assign("child", Some(1), Some(2)))
        .message(
            any(),
            |number: Data<Number>, calls: Data<Calls>| async move {
                assert_eq!(number.value, 2);
                calls.entries.lock().unwrap().push("handler");
                Ok(()) as HandlerResult
            },
        );
    let router = Router::new()
        .filter(assign("parent", None, Some(1)))
        .include(child);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["parent", "child", "handler"]);
    assert!(context.extensions().get::<Number>().is_none());
}

#[tokio::test]
async fn skipped_child_routes_do_not_leak_child_or_route_bindings_into_the_next_sibling() {
    let context = context("message");
    let skipped = Router::new()
        .filter(assign("child", Some(1), Some(2)))
        .message(
            regex(r"order:(\d+)").unwrap(),
            |number: Data<Number>, captures: Captures, calls: Data<Calls>| async move {
                assert_eq!(number.value, 2);
                assert_eq!(captures.get(1), Some("42"));
                calls.entries.lock().unwrap().push("skipped");
                Err(Skip.into()) as HandlerResult
            },
        );
    let sibling = Router::new()
        .filter(assign("sibling", Some(1), None))
        .message(
            any(),
            |number: Data<Number>, captures: Option<Captures>, calls: Data<Calls>| async move {
                assert_eq!(number.value, 1);
                assert!(captures.is_none());
                calls.entries.lock().unwrap().push("handled");
                Ok(()) as HandlerResult
            },
        );
    let router = Router::new()
        .filter(assign("root", None, Some(1)))
        .include(skipped)
        .include(sibling);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        calls(&context),
        ["root", "child", "skipped", "sibling", "handled"]
    );
    assert!(context.extensions().get::<Number>().is_none());
}

#[tokio::test]
async fn router_filters_run_in_order_and_stop_on_the_first_rejection() {
    let context = context("message");
    let router = Router::new()
        .filter(assign("first", None, Some(1)))
        .filter(assign("second", Some(1), Some(2)))
        .filter(Assign {
            accepted: false,
            ..assign("rejected", Some(2), None)
        })
        .filter(assign("unreachable", Some(2), None))
        .message(any(), first);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Unhandled
    );
    assert_eq!(calls(&context), ["first", "second", "rejected"]);
    assert!(context.extensions().get::<Number>().is_none());
}

#[tokio::test]
async fn router_filter_errors_preserve_the_source_and_stop_the_whole_tree() {
    let context = context("message");
    let router = Router::new()
        .include(Router::new().filter(BrokenFilter).message(any(), first))
        .include(Router::new().message(any(), second));
    let error = router.dispatch(context.clone()).await.unwrap_err();
    assert_eq!(
        error.downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::BrokenPipe
    );
    assert_eq!(calls(&context), Vec::<&str>::new());
}

#[test]
fn allowed_updates_include_all_descendants_without_duplicates() {
    let nested = Router::new()
        .edited_message(any(), first)
        .message(any(), second);
    let child = Router::new().callback_query(any(), first).include(nested);
    let router = Router::new().message(any(), first).include(child);
    assert_eq!(
        router.allowed_updates(),
        ["callback_query", "edited_message", "message"]
    );
}

#[tokio::test]
async fn nested_dispatch_cancellation_releases_all_pending_branch_contexts() {
    let context = context("message");
    let calls = context.extensions().get_arc::<Calls>().unwrap();
    let entered = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let child = Router::new().message(
        Gate {
            entered: Arc::clone(&entered),
            release,
        },
        first,
    );
    let router = Router::new()
        .include(child)
        .include(Router::new().message(any(), second));
    let mut future = Box::pin(router.dispatch(context));
    tokio::select! {
        () = entered.notified() => {}
        result = &mut future => panic!("dispatch completed early: {result:?}"),
    }
    drop(future);
    assert_eq!(Arc::strong_count(&calls), 1);
    assert!(calls.entries.lock().unwrap().is_empty());
}

#[tokio::test]
async fn deeply_nested_routers_dispatch_and_collect_updates_without_recursive_futures() {
    let context = context("message");
    let mut router = Router::new().message(any(), first);
    for _ in 0..256 {
        router = Router::new().include(router);
    }
    assert_eq!(router.allowed_updates(), ["message"]);
    assert_eq!(
        router.dispatch(context.clone()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls(&context), ["first"]);
}

#[test]
fn explicitly_allowed_update_kinds_join_the_routed_ones() {
    let child = Router::new().allow_updates(["chat_member"]);
    let router = Router::new()
        .allow_updates(["poll", "message"])
        .include(child);
    assert_eq!(router.allowed_updates(), ["chat_member", "message", "poll"]);
}
