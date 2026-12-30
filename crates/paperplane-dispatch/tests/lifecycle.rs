use std::cell::Cell;
use std::error::Error as _;
use std::future::Future;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use paperplane_client::Bot;
use paperplane_dispatch::{
    Data, FromContext, HandlerResult, LifecycleContext, LifecycleError, LifecycleHandler,
    Rejection, Router,
};
use paperplane_test::MockTransport;
use paperplane_types::Update;
use tokio::sync::Notify;

struct State {
    order: Mutex<Vec<&'static str>>,
    extracted: Mutex<Vec<usize>>,
    calls: AtomicUsize,
}

struct Number {
    value: u32,
}

struct Missing;

fn context() -> LifecycleContext {
    let bot = Bot::with_transport(
        "42:lifecycle-secret".parse().unwrap(),
        MockTransport::new([]),
    )
    .build();
    let mut context = LifecycleContext::new(bot);
    context.extensions_mut().insert(State {
        order: Mutex::new(Vec::new()),
        extracted: Mutex::new(Vec::new()),
        calls: AtomicUsize::new(0),
    });
    context.extensions_mut().insert(Number { value: 7 });
    context
}

fn state(context: &LifecycleContext) -> Arc<State> {
    context.extensions().get_arc::<State>().unwrap()
}

fn record(label: &'static str) -> impl LifecycleHandler<(Data<State>,)> {
    move |state: Data<State>| async move {
        state.order.lock().unwrap().push(label);
        Ok(()) as HandlerResult
    }
}

fn failing(label: &'static str, kind: io::ErrorKind) -> impl LifecycleHandler<(Data<State>,)> {
    move |state: Data<State>| async move {
        state.order.lock().unwrap().push(label);
        Err(io::Error::new(kind, label).into()) as HandlerResult
    }
}

async fn named_startup(bot: Bot, number: Data<Number>, state: Data<State>) -> HandlerResult {
    assert_eq!(bot.id().0, 42);
    assert_eq!(number.value, 7);
    state.order.lock().unwrap().push("startup");
    Ok(())
}

async fn named_shutdown(state: Data<State>) -> HandlerResult {
    state.order.lock().unwrap().push("shutdown");
    Ok(())
}

#[tokio::test]
async fn lifecycle_extractors_use_real_bot_and_extensions_without_an_update() {
    let context = context();
    assert_eq!(Bot::from_context(&context).await.unwrap().id().0, 42);
    assert_eq!(
        Data::<Number>::from_context(&context).await.unwrap().value,
        7
    );
    assert!(
        Option::<Data<Missing>>::from_context(&context)
            .await
            .unwrap()
            .is_none()
    );
    let wrapped = Result::<Data<Missing>, Rejection>::from_context(&context)
        .await
        .unwrap();
    assert!(matches!(wrapped, Err(Rejection::MissingData { .. })));
    let extracted = LifecycleContext::from_context(&context).await.unwrap();
    assert_eq!(extracted.bot().id(), context.bot().id());
    assert!(!format!("{context:?}").contains("lifecycle-secret"));
    let router = Router::new()
        .on_startup(named_startup)
        .on_shutdown(named_shutdown);
    router.run_startup(context.clone()).await.unwrap();
    router.run_shutdown(context.clone()).await.unwrap();
    assert_eq!(
        *state(&context).order.lock().unwrap(),
        ["startup", "shutdown"]
    );
}

#[tokio::test]
async fn startup_follows_dependency_order_and_shutdown_reverses_nodes_and_registrations() {
    let context = context();
    let leaf = Router::new()
        .on_startup(record("leaf-start"))
        .on_shutdown(record("leaf-stop"));
    let child = Router::new()
        .on_startup(record("child-start"))
        .on_shutdown(record("child-stop"))
        .include(leaf);
    let sibling = Router::new()
        .on_startup(record("sibling-start"))
        .on_shutdown(record("sibling-stop"));
    let router = Router::new()
        .on_startup(record("root-start-1"))
        .on_startup(record("root-start-2"))
        .on_shutdown(record("root-stop-1"))
        .on_shutdown(record("root-stop-2"))
        .include(child)
        .include(sibling);
    router.run_startup(context.clone()).await.unwrap();
    assert_eq!(
        *state(&context).order.lock().unwrap(),
        [
            "root-start-1",
            "root-start-2",
            "child-start",
            "leaf-start",
            "sibling-start"
        ]
    );
    state(&context).order.lock().unwrap().clear();
    router.run_shutdown(context.clone()).await.unwrap();
    assert_eq!(
        *state(&context).order.lock().unwrap(),
        [
            "sibling-stop",
            "leaf-stop",
            "child-stop",
            "root-stop-2",
            "root-stop-1"
        ]
    );
}

struct Step<const INDEX: usize>;

impl<const INDEX: usize> FromContext<LifecycleContext> for Step<INDEX> {
    fn from_context(
        context: &LifecycleContext,
    ) -> impl Future<Output = Result<Self, Rejection>> + Send {
        let state = context.extensions().get::<State>().unwrap();
        let mut extracted = state.extracted.lock().unwrap();
        assert_eq!(extracted.len(), INDEX);
        extracted.push(INDEX);
        std::future::ready(Ok(Self))
    }
}

#[tokio::test]
async fn lifecycle_handlers_support_all_arities_from_zero_to_sixteen_in_both_phases() {
    macro_rules! arities {
        (@one [$($argument:ident:$index:literal),*]) => {{
            let context = context();
            let state = state(&context);
            let captured = Arc::clone(&state);
            let handler = move |$($argument: Step<$index>),*| {
                let state = Arc::clone(&captured);
                async move {
                    state.calls.fetch_add(1, Ordering::SeqCst);
                    Ok(()) as HandlerResult
                }
            };
            let router = Router::new().on_startup(handler.clone()).on_shutdown(handler);
            let expected: Vec<usize> = vec![$($index),*];
            router.run_startup(context.clone()).await.unwrap();
            assert_eq!(*state.extracted.lock().unwrap(), expected);
            state.extracted.lock().unwrap().clear();
            router.run_shutdown(context).await.unwrap();
            assert_eq!(*state.extracted.lock().unwrap(), expected);
            assert_eq!(state.calls.load(Ordering::SeqCst), 2);
        }};
        (@walk [$($done:ident:$done_index:literal,)*]; $next:ident:$next_index:literal $(,$rest:ident:$rest_index:literal)*) => {
            arities!(@one [$($done:$done_index),*]);
            arities!(@walk [$($done:$done_index,)* $next:$next_index,]; $($rest:$rest_index),*);
        };
        (@walk [$($done:ident:$done_index:literal,)*];) => { arities!(@one [$($done:$done_index),*]); };
        ($($argument:ident:$index:literal),*) => { arities!(@walk []; $($argument:$index),*); };
    }
    arities!(_a:0, _b:1, _c:2, _d:3, _e:4, _f:5, _g:6, _h:7, _i:8, _j:9, _k:10, _l:11, _m:12, _n:13, _o:14, _p:15);
}

#[tokio::test]
async fn startup_stops_at_the_first_failure_and_preserves_its_source() {
    let context = context();
    let router = Router::new()
        .on_startup(record("first"))
        .on_startup(failing("broken", io::ErrorKind::PermissionDenied))
        .on_startup(record("unreachable"))
        .include(Router::new().on_startup(record("child")));
    let error = router.run_startup(context.clone()).await.unwrap_err();
    assert!(matches!(error, LifecycleError::Startup { .. }));
    assert_eq!(
        error
            .source()
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::PermissionDenied
    );
    assert_eq!(*state(&context).order.lock().unwrap(), ["first", "broken"]);
}

#[tokio::test]
async fn lifecycle_extractor_rejections_stop_extraction_and_do_not_call_the_handler() {
    let context = context();
    let captured = state(&context);
    let router = Router::new().on_startup(move |_: Step<0>, _: Data<Missing>, _: Step<1>| {
        let state = Arc::clone(&captured);
        async move {
            state.calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        }
    });
    let error = router.run_startup(context.clone()).await.unwrap_err();
    assert!(matches!(
        error.source().unwrap().downcast_ref::<Rejection>(),
        Some(Rejection::MissingData { .. })
    ));
    assert_eq!(*state(&context).extracted.lock().unwrap(), [0]);
    assert_eq!(state(&context).calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn shutdown_attempts_every_cleanup_hook_and_preserves_all_failures() {
    let context = context();
    let router = Router::new()
        .on_shutdown(record("cleanup-1"))
        .on_shutdown(failing("fail-a", io::ErrorKind::PermissionDenied))
        .on_shutdown(record("cleanup-2"))
        .on_shutdown(failing("fail-b", io::ErrorKind::BrokenPipe));
    let error = router.run_shutdown(context.clone()).await.unwrap_err();
    assert_eq!(
        error
            .source()
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::BrokenPipe
    );
    let LifecycleError::Shutdown {
        source,
        other_errors,
    } = error
    else {
        panic!("expected shutdown failure")
    };
    assert_eq!(source.to_string(), "fail-b");
    assert_eq!(other_errors.len(), 1);
    assert_eq!(
        other_errors[0].downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::PermissionDenied
    );
    assert_eq!(
        *state(&context).order.lock().unwrap(),
        ["fail-b", "cleanup-2", "fail-a", "cleanup-1"]
    );
}

#[tokio::test]
async fn event_filters_do_not_gate_lifecycle_hooks() {
    let context = context();
    let router = Router::new()
        .filter(|_: &Update| false)
        .on_startup(record("started"));
    router.run_startup(context.clone()).await.unwrap();
    assert_eq!(*state(&context).order.lock().unwrap(), ["started"]);
}

#[tokio::test]
async fn lifecycle_registration_does_not_require_clone_or_debug_for_capture_values() {
    struct PrivateCapture(String);
    impl PrivateCapture {
        fn check(&self) {
            assert_eq!(self.0, "private lifecycle state");
        }
    }
    let capture = PrivateCapture("private lifecycle state".into());
    let router = Router::new().on_startup(move |state: Data<State>| {
        capture.check();
        async move {
            state.calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        }
    });
    assert!(!format!("{router:?}").contains("private lifecycle state"));
    let context = context();
    router.clone().run_startup(context.clone()).await.unwrap();
    router.run_startup(context.clone()).await.unwrap();
    assert_eq!(state(&context).calls.load(Ordering::SeqCst), 2);
}

struct Local(Cell<u32>);

impl FromContext<LifecycleContext> for Local {
    fn from_context(_: &LifecycleContext) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(Ok(Self(Cell::new(7))))
    }
}

#[tokio::test]
async fn lifecycle_arguments_and_futures_can_be_send_without_sync() {
    let context = context();
    let router = Router::new().on_startup(|local: Local| async move {
        tokio::task::yield_now().await;
        assert_eq!(local.0.get(), 7);
        Ok(()) as HandlerResult
    });
    tokio::spawn(async move { router.run_startup(context).await })
        .await
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn zero_argument_lifecycle_handlers_hold_their_context_until_completion_or_cancellation() {
    let context = context();
    let state = state(&context);
    let entered = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let ready = Arc::clone(&entered);
    let handler = (move || {
        let entered = Arc::clone(&ready);
        let release = Arc::clone(&release);
        async move {
            entered.notify_one();
            release.notified().await;
            Ok(()) as HandlerResult
        }
    })
    .erase_lifecycle();
    let mut future = handler.call_lifecycle(context);
    tokio::select! {
        () = entered.notified() => {}
        result = &mut future => panic!("hook completed early: {result:?}"),
    }
    assert_eq!(Arc::strong_count(&state), 2);
    drop(future);
    assert_eq!(Arc::strong_count(&state), 1);
}
