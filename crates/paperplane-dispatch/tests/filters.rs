use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use paperplane_client::Bot;
use paperplane_dispatch::filters::{FilterExpr, any, filter_fn};
use paperplane_dispatch::{
    Context, Data, Extensions, Filter, FilterOutcome, FilterResult, FromContext, Handler,
};
use paperplane_test::MockTransport;
use serde_json::json;
use tokio::sync::Notify;

fn context() -> Context {
    let bot =
        Bot::with_transport("42:filter-secret".parse().unwrap(), MockTransport::new([])).build();
    let update = serde_json::from_value(json!({"update_id":17,"future":{}})).unwrap();
    let mut context = Context::new(bot, update);
    context.extensions_mut().insert(Trace {
        entries: Mutex::new(Vec::new()),
    });
    context
}

struct Trace {
    entries: Mutex<Vec<&'static str>>,
}

struct Number(i64);
struct Other(&'static str);

struct Step {
    label: &'static str,
    accepted: bool,
    produced: Option<i64>,
    error: bool,
}

impl Filter<i64> for Step {
    async fn check(&self, _: &i64, context: &Context) -> FilterResult {
        let trace = Data::<Trace>::from_context(context).await?;
        trace.entries.lock().unwrap().push(self.label);
        tokio::task::yield_now().await;
        if self.error {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "filter source").into());
        }
        if self.accepted {
            let mut data = Extensions::default();
            if let Some(number) = self.produced {
                data.insert(Number(number));
            }
            Ok(FilterOutcome::Matched(data))
        } else {
            Ok(FilterOutcome::Rejected)
        }
    }
}

fn step(label: &'static str, accepted: bool, produced: Option<i64>) -> FilterExpr<Step> {
    FilterExpr::new(Step {
        label,
        accepted,
        produced,
        error: false,
    })
}

fn trace(context: &Context) -> Vec<&'static str> {
    context
        .extensions()
        .get::<Trace>()
        .unwrap()
        .entries
        .lock()
        .unwrap()
        .clone()
}

fn matched(outcome: FilterOutcome) -> Extensions {
    let FilterOutcome::Matched(data) = outcome else {
        panic!("expected a match")
    };
    data
}

#[tokio::test]
async fn closures_check_the_event_and_any_matches_without_producing_data() {
    let context = context();
    let predicate = |value: &i64| *value == 17;
    assert!(matched(predicate.check(&17, &context).await.unwrap()).is_empty());
    assert!(matches!(
        predicate.check(&18, &context).await.unwrap(),
        FilterOutcome::Rejected
    ));
    assert!(matched(any().check(&17, &context).await.unwrap()).is_empty());
}

struct RequireNumber {
    expected: i64,
    accepted: bool,
}

impl Filter<i64> for RequireNumber {
    async fn check(&self, _: &i64, context: &Context) -> FilterResult {
        let Data(number) = Data::<Number>::from_context(context).await?;
        let trace = Data::<Trace>::from_context(context).await?;
        trace.entries.lock().unwrap().push("right");
        tokio::task::yield_now().await;
        if number.0 == self.expected && self.accepted {
            let mut data = Extensions::default();
            data.insert(Number(9));
            data.insert(Other("right data"));
            Ok(FilterOutcome::Matched(data))
        } else {
            Ok(FilterOutcome::Rejected)
        }
    }
}

#[tokio::test]
async fn and_stages_left_data_for_the_right_and_merges_right_overrides() {
    let mut context = context();
    context.extensions_mut().insert(Number(1));
    let filter = step("left", true, Some(7))
        & FilterExpr::new(RequireNumber {
            expected: 7,
            accepted: true,
        });
    let data = matched(filter.check(&17, &context).await.unwrap());
    assert_eq!(data.get::<Number>().unwrap().0, 9);
    assert_eq!(data.get::<Other>().unwrap().0, "right data");
    assert_eq!(context.extensions().get::<Number>().unwrap().0, 1);
    assert!(context.extensions().get::<Other>().is_none());
    assert_eq!(trace(&context), ["left", "right"]);
}

#[tokio::test]
async fn committed_filter_data_is_available_to_real_handler_extractors() {
    let mut context = context();
    let filter = step("left", true, Some(7))
        & FilterExpr::new(RequireNumber {
            expected: 7,
            accepted: true,
        });
    let data = matched(filter.check(&17, &context).await.unwrap());
    context.extensions_mut().extend(data);
    let handler = (|Data(number): Data<Number>| async move {
        tokio::task::yield_now().await;
        assert_eq!(number.0, 9);
        Ok(())
    })
    .erase();
    handler.call(context).await.unwrap();
}

#[tokio::test]
async fn and_short_circuits_a_rejected_left_filter() {
    let context = context();
    let filter = step("left", false, Some(7)) & step("right", true, Some(9));
    assert!(matches!(
        filter.check(&17, &context).await.unwrap(),
        FilterOutcome::Rejected
    ));
    assert_eq!(trace(&context), ["left"]);
}

#[tokio::test]
async fn a_rejected_right_filter_does_not_commit_left_data() {
    let mut context = context();
    context.extensions_mut().insert(Number(1));
    let filter = step("left", true, Some(7))
        & FilterExpr::new(RequireNumber {
            expected: 7,
            accepted: false,
        });
    assert!(matches!(
        filter.check(&17, &context).await.unwrap(),
        FilterOutcome::Rejected
    ));
    assert_eq!(context.extensions().get::<Number>().unwrap().0, 1);
    assert_eq!(trace(&context), ["left", "right"]);
}

#[tokio::test]
async fn or_keeps_the_first_match_and_does_not_evaluate_the_right() {
    let context = context();
    let filter = step("left", true, Some(7)) | step("right", true, Some(9));
    let data = matched(filter.check(&17, &context).await.unwrap());
    assert_eq!(data.get::<Number>().unwrap().0, 7);
    assert_eq!(trace(&context), ["left"]);
}

#[tokio::test]
async fn or_evaluates_the_right_after_a_rejection_and_keeps_its_data() {
    let context = context();
    let filter = step("left", false, Some(7)) | step("right", true, Some(9));
    let data = matched(filter.check(&17, &context).await.unwrap());
    assert_eq!(data.get::<Number>().unwrap().0, 9);
    assert_eq!(trace(&context), ["left", "right"]);
    assert!(context.extensions().get::<Number>().is_none());
}

#[tokio::test]
async fn not_negates_matching_and_discards_inner_data() {
    let context = context();
    let rejected = !step("matched", true, Some(7));
    assert!(matches!(
        rejected.check(&17, &context).await.unwrap(),
        FilterOutcome::Rejected
    ));
    let accepted = !step("rejected", false, None);
    assert!(matched(accepted.check(&17, &context).await.unwrap()).is_empty());
    assert!(context.extensions().get::<Number>().is_none());
    assert_eq!(trace(&context), ["matched", "rejected"]);
}

fn failing() -> FilterExpr<Step> {
    FilterExpr::new(Step {
        label: "error",
        accepted: false,
        produced: None,
        error: true,
    })
}

#[tokio::test]
async fn operational_errors_are_not_treated_as_rejections_by_any_operator() {
    let contexts = [context(), context(), context()];
    let results = [
        (failing() & step("right", true, None))
            .check(&17, &contexts[0])
            .await,
        (failing() | step("right", true, None))
            .check(&17, &contexts[1])
            .await,
        (!failing()).check(&17, &contexts[2]).await,
    ];
    for (filter, context) in results.into_iter().zip(&contexts) {
        let error = filter.unwrap_err();
        assert_eq!(
            error.downcast_ref::<io::Error>().unwrap().kind(),
            io::ErrorKind::BrokenPipe
        );
        assert_eq!(trace(context), ["error"]);
    }
}

#[tokio::test]
async fn operator_precedence_and_parentheses_preserve_short_circuiting() {
    let context = context();
    let filter = step("a", false, None) & step("b", true, None) | step("c", true, Some(3));
    let data = matched(filter.check(&17, &context).await.unwrap());
    assert_eq!(data.get::<Number>().unwrap().0, 3);
    assert_eq!(trace(&context), ["a", "c"]);
}

struct Configuration(i64);

impl Configuration {
    fn accepts(&self, value: i64) -> bool {
        self.0 == value
    }
}

#[tokio::test]
async fn closure_wrappers_need_neither_clone_nor_debug_and_hide_capture_values() {
    let config = Configuration(17);
    let filter = filter_fn(move |value: &i64| config.accepts(*value)) & any();
    assert!(matched(filter.check(&17, &context()).await.unwrap()).is_empty());
    assert!(format!("{filter:?}").contains("Filter"));
}

#[tokio::test]
async fn closure_filters_can_borrow_local_configuration_and_check_unsized_events() {
    let prefix = "private filter prefix".to_owned();
    let filter = filter_fn(|value: &str| value.starts_with(&prefix));
    assert!(
        matched(
            filter
                .check("private filter prefix and text", &context())
                .await
                .unwrap()
        )
        .is_empty()
    );
    assert!(matches!(
        filter.check("other", &context()).await.unwrap(),
        FilterOutcome::Rejected
    ));
    assert!(!format!("{filter:?}").contains(&prefix));
}

#[test]
fn extending_type_maps_preserves_unrelated_values_and_releases_replaced_values() {
    let resource = Arc::new(());
    let weak = Arc::downgrade(&resource);
    let mut base = Extensions::default();
    base.insert(resource);
    base.insert(Number(1));
    let mut overlay = Extensions::default();
    overlay.insert(Arc::new(()));
    overlay.insert(Other("kept"));
    base.extend(overlay);
    assert!(weak.upgrade().is_none());
    assert_eq!(base.get::<Number>().unwrap().0, 1);
    assert_eq!(base.get::<Other>().unwrap().0, "kept");
}

struct Waiting {
    started: Arc<Notify>,
    dropped: Arc<AtomicBool>,
}

struct DropFlag(Arc<AtomicBool>);

impl Drop for DropFlag {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

impl Filter<i64> for Waiting {
    async fn check(&self, _: &i64, _: &Context) -> FilterResult {
        let guard = DropFlag(Arc::clone(&self.dropped));
        self.started.notify_one();
        std::future::pending::<()>().await;
        drop(guard);
        Ok(FilterOutcome::Matched(Extensions::default()))
    }
}

#[tokio::test]
async fn cancelling_composition_drops_the_active_filter_without_running_the_next() {
    let context = context();
    let observed = context.extensions().get_arc::<Trace>().unwrap();
    let dropped = Arc::new(AtomicBool::new(false));
    let started = Arc::new(Notify::new());
    let waiting = Waiting {
        started: Arc::clone(&started),
        dropped: Arc::clone(&dropped),
    };
    let filter = Arc::new(FilterExpr::new(waiting) & step("right", true, None));
    let task = tokio::spawn(async move { filter.check(&17, &context).await });
    started.notified().await;
    assert!(!dropped.load(Ordering::SeqCst));
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    assert!(dropped.load(Ordering::SeqCst));
    assert!(observed.entries.lock().unwrap().is_empty());
}

struct ResourceProducer(Arc<()>);

impl Filter<i64> for ResourceProducer {
    fn check(
        &self,
        _: &i64,
        _: &Context,
    ) -> impl std::future::Future<Output = FilterResult> + Send {
        let mut data = Extensions::default();
        data.insert(Arc::clone(&self.0));
        std::future::ready(Ok(FilterOutcome::Matched(data)))
    }
}

#[tokio::test]
async fn cancelling_the_right_filter_releases_staged_data_and_context_copies() {
    let resource = Arc::new(());
    let dropped = Arc::new(AtomicBool::new(false));
    let started = Arc::new(Notify::new());
    let filter = Arc::new(
        FilterExpr::new(ResourceProducer(Arc::clone(&resource)))
            & FilterExpr::new(Waiting {
                started: Arc::clone(&started),
                dropped: Arc::clone(&dropped),
            }),
    );
    assert_eq!(Arc::strong_count(&resource), 2);
    let runner = Arc::clone(&filter);
    let task = tokio::spawn(async move { runner.check(&17, &context()).await });
    started.notified().await;
    assert_eq!(Arc::strong_count(&resource), 3);
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    assert!(dropped.load(Ordering::SeqCst));
    assert_eq!(Arc::strong_count(&resource), 2);
    drop(filter);
    assert_eq!(Arc::strong_count(&resource), 1);
}
