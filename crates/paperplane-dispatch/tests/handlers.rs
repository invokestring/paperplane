use std::cell::Cell;
use std::io;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use paperplane_client::{Bot, Error as ClientError, GetMe};
use paperplane_dispatch::{
    Context, Data, ErasedHandler, FromContext, Handler, HandlerError, HandlerResult, Rejection,
    Skip, Text,
};
use paperplane_test::{MockResponse, MockTransport};
use serde_json::json;
use tokio::sync::{Notify, Semaphore};

fn context(transport: MockTransport) -> Context {
    let bot = Bot::with_transport("42:handler-secret".parse().unwrap(), transport).build();
    let update = serde_json::from_value(json!({
        "update_id":17,"message":{
            "message_id":3,"date":1,"chat":{"id":20,"type":"private"},"text":"hello"
        }
    }))
    .unwrap();
    Context::new(bot, update)
}

fn empty_context() -> Context {
    context(MockTransport::new([]))
}

struct Trace {
    entries: Mutex<Vec<u8>>,
    fail_at: Option<u8>,
}

struct Index<const N: u8>(u8);

impl<const N: u8> FromContext for Index<N> {
    async fn from_context(context: &Context) -> Result<Self, Rejection> {
        let trace = Data::<Trace>::from_context(context).await?;
        trace.entries.lock().unwrap().push(N);
        tokio::task::yield_now().await;
        if trace.fail_at == Some(N) {
            Err(Rejection::Invalid {
                extractor: "Index",
                source: Box::new(io::Error::new(io::ErrorKind::InvalidData, "rejected index")),
            })
        } else {
            Ok(Self(N))
        }
    }
}

macro_rules! check_arities {
    (@one [$($index:literal:$argument:ident),*]) => {{
        let mut context = empty_context();
        context.extensions_mut().insert(Trace { entries: Mutex::new(Vec::new()), fail_at: None });
        let trace = context.extensions().get_arc::<Trace>().unwrap();
        let observed = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&observed);
        let handler = move |$($argument: Index<$index>),*| {
            let counter = Arc::clone(&counter);
            async move {
                let total = 0_usize $(+ usize::from($argument.0))*;
                counter.store(total + 1, Ordering::SeqCst);
                Ok(())
            }
        };
        Handler::call(&handler, context).await.unwrap();
        let expected: &[u8] = &[$($index),*];
        assert_eq!(*trace.entries.lock().unwrap(), expected);
        assert_eq!(observed.load(Ordering::SeqCst), expected.iter().map(|value| usize::from(*value)).sum::<usize>() + 1);
    }};
    (@walk [$($done:literal:$done_argument:ident,)*]; $next:literal:$next_argument:ident $(,$rest:literal:$rest_argument:ident)*) => {
        check_arities!(@one [$($done:$done_argument),*]);
        check_arities!(@walk [$($done:$done_argument,)* $next:$next_argument,]; $($rest:$rest_argument),*);
    };
    (@walk [$($done:literal:$done_argument:ident,)*];) => {
        check_arities!(@one [$($done:$done_argument),*]);
    };
    ($($index:literal:$argument:ident),*) => {
        check_arities!(@walk []; $($index:$argument),*);
    };
}

#[tokio::test]
async fn handlers_extract_every_supported_arity_in_left_to_right_order() {
    check_arities!(1:a, 2:b, 3:c, 4:d, 5:e, 6:f, 7:g, 8:h, 9:i, 10:j, 11:k, 12:l, 13:m, 14:n, 15:o, 16:p);
}

struct Messages {
    entries: Mutex<Vec<String>>,
}

async fn record_text(Text(text): Text, Data(messages): Data<Messages>) -> HandlerResult {
    messages.entries.lock().unwrap().push(text);
    tokio::task::yield_now().await;
    Ok(())
}

#[tokio::test]
async fn ordinary_async_functions_receive_real_extractors_through_type_erasure() {
    let mut context = empty_context();
    context.extensions_mut().insert(Messages {
        entries: Mutex::new(Vec::new()),
    });
    let messages = context.extensions().get_arc::<Messages>().unwrap();
    let handler: Arc<dyn ErasedHandler> = record_text.erase();
    assert!(format!("{handler:?}").contains("Handler"));
    handler.call(context).await.unwrap();
    assert_eq!(*messages.entries.lock().unwrap(), ["hello"]);
}

struct Configuration {
    label: Box<str>,
}

impl Configuration {
    fn label_length(&self) -> usize {
        self.label.len()
    }
}

#[tokio::test]
async fn captured_state_needs_neither_clone_nor_debug_and_remains_private() {
    let config = Configuration {
        label: "handler-private-state".into(),
    };
    let observed = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&observed);
    let handler = move || {
        let length = config.label_length();
        let counter = Arc::clone(&counter);
        async move {
            counter.fetch_add(length, Ordering::SeqCst);
            Ok(())
        }
    };
    let handler = handler.erase();
    assert!(!format!("{handler:?}").contains("handler-private-state"));
    Arc::clone(&handler).call(empty_context()).await.unwrap();
    handler.call(empty_context()).await.unwrap();
    assert_eq!(
        observed.load(Ordering::SeqCst),
        "handler-private-state".len() * 2
    );
}

#[tokio::test]
async fn a_rejection_stops_later_extractors_and_never_calls_the_handler() {
    let mut context = empty_context();
    context.extensions_mut().insert(Trace {
        entries: Mutex::new(Vec::new()),
        fail_at: Some(2),
    });
    let trace = context.extensions().get_arc::<Trace>().unwrap();
    let called = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&called);
    let handler = move |_first: Index<1>, _second: Index<2>, _third: Index<3>| {
        let flag = Arc::clone(&flag);
        async move {
            flag.store(true, Ordering::SeqCst);
            Ok(())
        }
    };
    let error = handler.erase().call(context).await.unwrap_err();
    let rejection = error.downcast_ref::<Rejection>().unwrap();
    assert!(matches!(
        rejection,
        Rejection::Invalid {
            extractor: "Index",
            ..
        }
    ));
    assert_eq!(*trace.entries.lock().unwrap(), [1, 2]);
    assert!(!called.load(Ordering::SeqCst));
}

#[derive(Debug, thiserror::Error)]
#[error("application operation failed")]
struct ApplicationError {
    marker: Arc<()>,
    #[source]
    source: io::Error,
}

#[tokio::test]
async fn arbitrary_application_errors_keep_their_type_identity_and_source() {
    let marker = Arc::new(());
    let original = Arc::clone(&marker);
    let handler = move || {
        let marker = Arc::clone(&marker);
        async move {
            let result: Result<(), ApplicationError> = Err(ApplicationError {
                marker,
                source: io::Error::new(io::ErrorKind::BrokenPipe, "application source"),
            });
            result?;
            Ok(())
        }
    };
    let error: HandlerError = handler.erase().call(empty_context()).await.unwrap_err();
    let application = error.downcast_ref::<ApplicationError>().unwrap();
    assert!(Arc::ptr_eq(&application.marker, &original));
    assert_eq!(
        error
            .source()
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::BrokenPipe
    );
}

async fn call_api(bot: Bot) -> HandlerResult {
    bot.get_me().await?;
    Ok(())
}

#[tokio::test]
async fn client_errors_pass_through_question_mark_without_flattening() {
    let transport = MockTransport::new([MockResponse::json::<GetMe>(
        400,
        &json!({
            "ok":false,"error_code":400,"description":"bad request"
        }),
    )
    .unwrap()]);
    let error = call_api
        .erase()
        .call(context(transport.clone()))
        .await
        .unwrap_err();
    assert!(matches!(
        error.downcast_ref::<ClientError>(),
        Some(ClientError::Api { .. })
    ));
    assert!(error.source().is_some());
    transport.assert_finished();
}

async fn skip_result() -> Result<(), Skip> {
    tokio::task::yield_now().await;
    Err(Skip)
}

async fn skip_handler() -> HandlerResult {
    skip_result().await?;
    Ok(())
}

#[tokio::test]
async fn skip_stays_a_distinct_control_value_after_type_erasure() {
    let error = skip_handler
        .erase()
        .call(empty_context())
        .await
        .unwrap_err();
    assert!(error.is::<Skip>());
    assert!(!error.is::<Rejection>());
}

struct LocalValue(Cell<i64>);

impl FromContext for LocalValue {
    fn from_context(
        context: &Context,
    ) -> impl std::future::Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(Ok(Self(Cell::new(context.update().update_id))))
    }
}

#[tokio::test]
async fn owned_send_arguments_do_not_need_sync_for_registration() {
    let handler = |value: LocalValue| async move {
        tokio::task::yield_now().await;
        assert_eq!(value.0.get(), 17);
        Ok(())
    };
    tokio::spawn(handler.erase().call(empty_context()))
        .await
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn context_resources_remain_alive_until_a_zero_argument_handler_finishes() {
    let resource = Arc::new(());
    let weak = Arc::downgrade(&resource);
    let observed = weak.clone();
    let mut context = empty_context();
    context.extensions_mut().insert(resource);
    let handler = (move || {
        let observed = observed.clone();
        async move {
            assert!(observed.upgrade().is_some());
            tokio::task::yield_now().await;
            assert!(observed.upgrade().is_some());
            Ok(())
        }
    })
    .erase();
    Arc::clone(&handler).call(context).await.unwrap();
    assert!(weak.upgrade().is_none());
}

struct Cleanup {
    started: Notify,
    dropped: Arc<AtomicBool>,
}

struct DropFlag(Arc<AtomicBool>);

impl Drop for DropFlag {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

struct WaitingExtractor;

impl FromContext for WaitingExtractor {
    async fn from_context(context: &Context) -> Result<Self, Rejection> {
        let cleanup = Data::<Cleanup>::from_context(context).await?;
        let guard = DropFlag(Arc::clone(&cleanup.dropped));
        cleanup.started.notify_one();
        std::future::pending::<()>().await;
        drop(guard);
        Ok(Self)
    }
}

#[tokio::test]
async fn cancelling_extraction_drops_the_extractor_and_owned_context() {
    let dropped = Arc::new(AtomicBool::new(false));
    let resource = Arc::new(());
    let weak = Arc::downgrade(&resource);
    let mut context = empty_context();
    context.extensions_mut().insert(resource);
    context.extensions_mut().insert(Cleanup {
        started: Notify::new(),
        dropped: Arc::clone(&dropped),
    });
    let cleanup = context.extensions().get_arc::<Cleanup>().unwrap();
    let called = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&called);
    let handler = (move |_wait: WaitingExtractor| {
        let flag = Arc::clone(&flag);
        async move {
            flag.store(true, Ordering::SeqCst);
            Ok(())
        }
    })
    .erase();
    let task = tokio::spawn(handler.call(context));
    cleanup.started.notified().await;
    assert!(weak.upgrade().is_some());
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    assert!(dropped.load(Ordering::SeqCst));
    assert!(weak.upgrade().is_none());
    assert!(!called.load(Ordering::SeqCst));
}

#[tokio::test]
async fn an_erased_future_owns_the_handler_until_cancellation() {
    let state = Arc::new(());
    let weak = Arc::downgrade(&state);
    let handler = (move || {
        let state = Arc::clone(&state);
        async move {
            std::future::pending::<()>().await;
            drop(state);
            Ok(())
        }
    })
    .erase();
    let future = Arc::clone(&handler).call(empty_context());
    drop(handler);
    assert!(weak.upgrade().is_some());
    drop(future);
    assert!(weak.upgrade().is_none());
}

struct LeasedValue(DropFlag);

impl FromContext for LeasedValue {
    async fn from_context(context: &Context) -> Result<Self, Rejection> {
        let cleanup = Data::<Cleanup>::from_context(context).await?;
        Ok(Self(DropFlag(Arc::clone(&cleanup.dropped))))
    }
}

#[tokio::test]
async fn cancelling_a_running_handler_drops_owned_arguments_and_context() {
    let dropped = Arc::new(AtomicBool::new(false));
    let resource = Arc::new(());
    let weak = Arc::downgrade(&resource);
    let mut context = empty_context();
    context.extensions_mut().insert(resource);
    context.extensions_mut().insert(Cleanup {
        started: Notify::new(),
        dropped: Arc::clone(&dropped),
    });
    let cleanup = context.extensions().get_arc::<Cleanup>().unwrap();
    let handler = (|value: LeasedValue, cleanup: Data<Cleanup>| async move {
        cleanup.started.notify_one();
        std::future::pending::<()>().await;
        drop(value.0);
        Ok(())
    })
    .erase();
    let task = tokio::spawn(handler.call(context));
    cleanup.started.notified().await;
    assert!(!dropped.load(Ordering::SeqCst));
    assert!(weak.upgrade().is_some());
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    assert!(dropped.load(Ordering::SeqCst));
    assert!(weak.upgrade().is_none());
}

struct CallData {
    id: u8,
}

struct ConcurrentCalls {
    started: Notify,
    count: AtomicUsize,
    gate: Semaphore,
    results: Mutex<Vec<u8>>,
}

#[tokio::test]
async fn concurrent_calls_share_the_handler_without_sharing_per_call_arguments() {
    let calls = Arc::new(ConcurrentCalls {
        started: Notify::new(),
        count: AtomicUsize::new(0),
        gate: Semaphore::new(0),
        results: Mutex::new(Vec::new()),
    });
    let observed = Arc::clone(&calls);
    let handler = (move |data: Data<CallData>| {
        let calls = Arc::clone(&calls);
        async move {
            if calls.count.fetch_add(1, Ordering::SeqCst) == 1 {
                calls.started.notify_one();
            }
            let _permit = calls.gate.acquire().await?;
            calls.results.lock().unwrap().push(data.id);
            Ok(())
        }
    })
    .erase();
    let mut left = empty_context();
    left.extensions_mut().insert(CallData { id: 1 });
    let mut right = empty_context();
    right.extensions_mut().insert(CallData { id: 2 });
    let first = tokio::spawn(Arc::clone(&handler).call(left));
    let second = tokio::spawn(handler.call(right));
    observed.started.notified().await;
    assert!(!first.is_finished());
    assert!(!second.is_finished());
    observed.gate.add_permits(2);
    first.await.unwrap().unwrap();
    second.await.unwrap().unwrap();
    let mut results = observed.results.lock().unwrap().clone();
    results.sort_unstable();
    assert_eq!(results, [1, 2]);
}
