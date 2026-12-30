use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use paperplane_client::Bot;
use paperplane_dispatch::{
    Context, Data, ErasedHandler, ErasedMiddleware, Handler, HandlerResult, Middleware, Next, Skip,
    from_fn,
};
use paperplane_test::MockTransport;
use serde_json::json;
use tokio::sync::Notify;

struct Trace {
    entries: Mutex<Vec<&'static str>>,
}

struct Number {
    value: i64,
}

fn context(id: i64) -> Context {
    let bot = Bot::with_transport(
        "42:middleware-secret".parse().unwrap(),
        MockTransport::new([]),
    )
    .build();
    let mut context = Context::new(
        bot,
        serde_json::from_value(json!({"update_id":id,"future":{}})).unwrap(),
    );
    context.extensions_mut().insert(Trace {
        entries: Mutex::new(Vec::new()),
    });
    context
}

fn trace(context: &Context) -> Arc<Trace> {
    context.extensions().get_arc::<Trace>().unwrap()
}

async fn terminal(trace: Data<Trace>) -> HandlerResult {
    trace.entries.lock().unwrap().push("handler");
    Ok(())
}

async fn measure(context: Context, next: Next) -> HandlerResult {
    let trace = trace(&context);
    trace.entries.lock().unwrap().push("before");
    let result = next.run(context).await;
    trace.entries.lock().unwrap().push("after");
    result
}

fn surround(before: &'static str, after: &'static str) -> Arc<dyn ErasedMiddleware> {
    from_fn(move |context: Context, next: Next| async move {
        let trace = trace(&context);
        trace.entries.lock().unwrap().push(before);
        let result = next.run(context).await;
        trace.entries.lock().unwrap().push(after);
        result
    })
    .erase()
}

fn pipeline(terminal: Arc<dyn ErasedHandler>, layers: Vec<Arc<dyn ErasedMiddleware>>) -> Next {
    Next::new(terminal, layers.into())
}

#[tokio::test]
async fn an_empty_middleware_chain_calls_the_real_erased_handler() {
    let context = context(1);
    pipeline(terminal.erase(), vec![])
        .run(context.clone())
        .await
        .unwrap();
    assert_eq!(*trace(&context).entries.lock().unwrap(), ["handler"]);
}

#[tokio::test]
async fn from_fn_accepts_a_named_async_function_with_the_contract_signature() {
    let context = context(1);
    pipeline(terminal.erase(), vec![from_fn(measure).erase()])
        .run(context.clone())
        .await
        .unwrap();
    assert_eq!(
        *trace(&context).entries.lock().unwrap(),
        ["before", "handler", "after"]
    );
}

#[tokio::test]
async fn middleware_runs_in_registration_order_and_unwinds_in_reverse_order() {
    let context = context(1);
    pipeline(
        terminal.erase(),
        vec![
            surround("outer-in", "outer-out"),
            surround("inner-in", "inner-out"),
        ],
    )
    .run(context.clone())
    .await
    .unwrap();
    assert_eq!(
        *trace(&context).entries.lock().unwrap(),
        ["outer-in", "inner-in", "handler", "inner-out", "outer-out"]
    );
}

#[tokio::test]
async fn middleware_can_stop_the_chain_without_calling_the_terminal() {
    let context = context(1);
    let stop = from_fn(|context: Context, _next: Next| async move {
        trace(&context).entries.lock().unwrap().push("stopped");
        Ok(()) as HandlerResult
    });
    pipeline(
        terminal.erase(),
        vec![surround("before", "after"), stop.erase()],
    )
    .run(context.clone())
    .await
    .unwrap();
    assert_eq!(
        *trace(&context).entries.lock().unwrap(),
        ["before", "stopped", "after"]
    );
}

#[tokio::test]
async fn middleware_data_is_extracted_by_the_handler_without_mutating_the_input_scope() {
    let context = context(42);
    let enrich = from_fn(|mut context: Context, next: Next| async move {
        context.extensions_mut().insert(Number { value: 7 });
        next.run(context).await
    });
    let handler = (|number: Data<Number>, trace: Data<Trace>| async move {
        assert_eq!(number.value, 7);
        trace.entries.lock().unwrap().push("enriched");
        Ok(()) as HandlerResult
    })
    .erase();
    pipeline(handler, vec![enrich.erase()])
        .run(context.clone())
        .await
        .unwrap();
    assert_eq!(*trace(&context).entries.lock().unwrap(), ["enriched"]);
    assert!(context.extensions().get::<Number>().is_none());
}

#[derive(Debug, thiserror::Error)]
#[error("original middleware failure")]
struct Failure {
    #[source]
    source: std::io::Error,
}

fn failure() -> Failure {
    Failure {
        source: std::io::Error::new(std::io::ErrorKind::BrokenPipe, "root cause"),
    }
}

#[tokio::test]
async fn terminal_errors_keep_their_type_and_source_through_middleware() {
    let context = context(1);
    let terminal = (|| async { Err(failure().into()) as HandlerResult }).erase();
    let error = pipeline(terminal, vec![from_fn(measure).erase()])
        .run(context.clone())
        .await
        .unwrap_err();
    assert!(error.downcast_ref::<Failure>().is_some());
    assert_eq!(
        error
            .source()
            .unwrap()
            .downcast_ref::<std::io::Error>()
            .unwrap()
            .kind(),
        std::io::ErrorKind::BrokenPipe
    );
    assert_eq!(
        *trace(&context).entries.lock().unwrap(),
        ["before", "after"]
    );
}

#[tokio::test]
async fn middleware_failures_before_or_after_next_are_not_swallowed() {
    for after_next in [false, true] {
        let context = context(1);
        let layer = from_fn(move |context: Context, next: Next| async move {
            if after_next {
                next.run(context).await?;
            }
            Err(failure().into()) as HandlerResult
        });
        let error = pipeline(terminal.erase(), vec![layer.erase()])
            .run(context.clone())
            .await
            .unwrap_err();
        assert!(error.downcast_ref::<Failure>().is_some());
        assert_eq!(
            trace(&context).entries.lock().unwrap().len(),
            usize::from(after_next)
        );
    }
}

#[tokio::test]
async fn skip_stays_a_distinct_control_value_through_the_chain() {
    let context = context(1);
    let handler = (|| async { Err(Skip.into()) as HandlerResult }).erase();
    let error = pipeline(handler, vec![from_fn(measure).erase()])
        .run(context.clone())
        .await
        .unwrap_err();
    assert!(error.is::<Skip>());
    assert_eq!(
        *trace(&context).entries.lock().unwrap(),
        ["before", "after"]
    );
}

#[tokio::test]
async fn shared_middleware_and_handlers_keep_concurrent_contexts_independent() {
    let count = Arc::new(AtomicUsize::new(0));
    let called = Arc::clone(&count);
    let middleware = from_fn(move |mut context: Context, next: Next| {
        called.fetch_add(1, Ordering::SeqCst);
        async move {
            let id = context.update().update_id;
            context.extensions_mut().insert(Number { value: id });
            tokio::task::yield_now().await;
            next.run(context).await
        }
    })
    .erase();
    let handler = (|context: Context, number: Data<Number>, trace: Data<Trace>| async move {
        assert_eq!(context.update().update_id, number.value);
        trace.entries.lock().unwrap().push("handled");
        Ok(()) as HandlerResult
    })
    .erase();
    let layers: Arc<[Arc<dyn ErasedMiddleware>]> = vec![middleware].into();
    let left = context(1);
    let right = context(2);
    let first = Next::new(Arc::clone(&handler), Arc::clone(&layers));
    let second = Next::new(handler, layers);
    let (first, second) = tokio::join!(first.run(left.clone()), second.run(right.clone()));
    first.unwrap();
    second.unwrap();
    assert_eq!(count.load(Ordering::SeqCst), 2);
    assert_eq!(*trace(&left).entries.lock().unwrap(), ["handled"]);
    assert_eq!(*trace(&right).entries.lock().unwrap(), ["handled"]);
    assert!(left.extensions().get::<Number>().is_none());
    assert!(right.extensions().get::<Number>().is_none());
}

#[test]
fn dropping_an_unpolled_chain_does_not_run_middleware_or_keep_the_context() {
    let context = context(1);
    let trace = trace(&context);
    let future = Box::pin(pipeline(terminal.erase(), vec![from_fn(measure).erase()]).run(context));
    assert!(trace.entries.lock().unwrap().is_empty());
    drop(future);
    assert_eq!(Arc::strong_count(&trace), 1);
}

#[tokio::test]
async fn cancelling_a_pending_middleware_drops_its_context_and_does_not_call_next() {
    let context = context(1);
    let trace = trace(&context);
    let entered = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let ready = Arc::clone(&entered);
    let layer = from_fn(move |context: Context, next: Next| {
        let entered = Arc::clone(&ready);
        let release = Arc::clone(&release);
        async move {
            entered.notify_one();
            release.notified().await;
            next.run(context).await
        }
    });
    let mut future = Box::pin(pipeline(terminal.erase(), vec![layer.erase()]).run(context));
    tokio::select! {
        () = entered.notified() => {}
        result = &mut future => panic!("chain completed early: {result:?}"),
    }
    drop(future);
    assert_eq!(Arc::strong_count(&trace), 1);
    assert!(trace.entries.lock().unwrap().is_empty());
}

#[tokio::test]
async fn from_fn_does_not_require_clone_or_debug_and_does_not_expose_capture_values() {
    struct PrivateCapture(String);
    impl PrivateCapture {
        fn check(&self) {
            assert_eq!(self.0, "private middleware state");
        }
    }
    let capture = PrivateCapture("private middleware state".into());
    let middleware = from_fn(move |context: Context, next: Next| {
        capture.check();
        async move { next.run(context).await }
    });
    assert!(!format!("{middleware:?}").contains("private middleware state"));
    let next = pipeline(terminal.erase(), vec![middleware.erase()]);
    assert!(!format!("{next:?}").contains("private middleware state"));
    let context = context(1);
    next.run(context.clone()).await.unwrap();
    assert_eq!(*trace(&context).entries.lock().unwrap(), ["handler"]);
}

struct Custom;

impl Middleware for Custom {
    async fn handle(&self, context: Context, next: Next) -> HandlerResult {
        tokio::task::yield_now().await;
        trace(&context).entries.lock().unwrap().push("custom");
        next.run(context).await
    }
}

#[tokio::test]
async fn custom_middleware_uses_the_same_erased_chain() {
    let context = context(1);
    pipeline(terminal.erase(), vec![Custom.erase()])
        .run(context.clone())
        .await
        .unwrap();
    assert_eq!(
        *trace(&context).entries.lock().unwrap(),
        ["custom", "handler"]
    );
}
