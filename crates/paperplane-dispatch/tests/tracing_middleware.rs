use std::future::Future;
use std::io::{self, Write};
use std::pin::pin;
use std::sync::{Arc, Mutex};
use std::task::{Context as TaskContext, Waker};

use paperplane_client::Bot;
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{
    Context, Handler, HandlerResult, Middleware, Next, RouteOutcome, Router, Skip,
    TracingMiddleware,
};
use paperplane_test::MockTransport;
use serde_json::{Value, json};
use tracing::instrument::WithSubscriber;
use tracing_subscriber::fmt::format::FmtSpan;

const SECRET: &str = "42:trace-middleware-secret";
const PRIVATE_TEXT: &str = "private message contents";

#[derive(Clone)]
struct TraceOutput(Arc<Mutex<Vec<u8>>>);

impl Write for TraceOutput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.lock().unwrap().flush()
    }
}

impl TraceOutput {
    fn contents(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

fn capture() -> (impl tracing::Subscriber + Send + Sync, TraceOutput) {
    let output = TraceOutput(Arc::new(Mutex::new(Vec::new())));
    let writer = output.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .without_time()
        .with_ansi(false)
        .with_span_events(FmtSpan::CLOSE)
        .with_writer(move || writer.clone())
        .finish();
    (subscriber, output)
}

fn context(update: Value) -> Context {
    Context::new(
        Bot::with_transport(SECRET.parse().unwrap(), MockTransport::new([])).build(),
        serde_json::from_value(update).unwrap(),
    )
}

fn message(id: i64) -> Context {
    context(json!({
        "update_id":id,
        "message":{
            "message_id":3,"date":1,
            "from":{"id":5,"is_bot":false,"first_name":"private actor name"},
            "chat":{"id":7,"type":"private"},"text":PRIVATE_TEXT
        }
    }))
}

fn pipeline<H: Handler<Args>, Args: 'static>(handler: H) -> Next {
    Next::new(handler.erase(), vec![TracingMiddleware.erase()].into())
}

async fn handled() -> HandlerResult {
    tracing::info!("handler reached");
    Ok(())
}

#[tokio::test]
async fn update_span_has_metadata_and_never_logs_message_or_token_at_trace() {
    let (subscriber, output) = capture();
    let router = Router::new()
        .layer(TracingMiddleware)
        .message(any(), handled);
    let outcome = router
        .dispatch(message(17))
        .with_subscriber(subscriber)
        .await
        .unwrap();
    assert_eq!(outcome, RouteOutcome::Handled);
    let output = output.contents();
    for expected in [
        "update{",
        "update_id=17",
        "kind=\"message\"",
        "chat_id=7",
        "user_id=5",
        "handler reached",
        "outcome=\"handled\"",
        "elapsed_ms=",
        "close",
    ] {
        assert!(output.contains(expected), "missing {expected}: {output}");
    }
    for private in [SECRET, PRIVATE_TEXT, "private actor name"] {
        assert!(!output.contains(private), "{output}");
    }
}

#[tokio::test]
async fn inline_unknown_and_inaccessible_callbacks_keep_exact_origin_metadata() {
    let cases = [
        (
            json!({"update_id":1,"inline_query":{"id":"inline-secret","from":{"id":6,"is_bot":false,"first_name":"actor"},"query":PRIVATE_TEXT,"offset":""}}),
            "inline_query",
            Some(6),
            None,
        ),
        (
            json!({"update_id":2,"future_update":{"text":PRIVATE_TEXT}}),
            "unknown",
            None,
            None,
        ),
        (
            json!({"update_id":3,"callback_query":{"id":"callback-secret","from":{"id":8,"is_bot":false,"first_name":"actor"},"chat_instance":"private-instance","message":{"message_id":9,"date":0,"chat":{"id":10,"type":"private"}},"data":PRIVATE_TEXT}}),
            "callback_query",
            Some(8),
            Some(10),
        ),
    ];
    for (update, kind, user, chat) in cases {
        let (subscriber, output) = capture();
        pipeline(handled)
            .run(context(update))
            .with_subscriber(subscriber)
            .await
            .unwrap();
        let output = output.contents();
        assert!(output.contains(&format!("kind=\"{kind}\"")), "{output}");
        if let Some(user) = user {
            assert!(output.contains(&format!("user_id={user}")), "{output}");
        } else {
            assert!(!output.contains("user_id="), "{output}");
        }
        if let Some(chat) = chat {
            assert!(output.contains(&format!("chat_id={chat}")), "{output}");
        } else {
            assert!(!output.contains("chat_id="), "{output}");
        }
        for private in [
            SECRET,
            PRIVATE_TEXT,
            "callback-secret",
            "private-instance",
            "inline-secret",
        ] {
            assert!(!output.contains(private), "{output}");
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("private handler error details")]
struct Failed {
    #[source]
    source: io::Error,
}

#[tokio::test]
async fn tracing_preserves_typed_errors_source_and_skip_without_logging_their_text() {
    let (subscriber, output) = capture();
    let error = pipeline(|| async {
        Err(Failed {
            source: io::Error::other("private source details"),
        }
        .into())
    })
    .run(message(18))
    .with_subscriber(subscriber)
    .await
    .unwrap_err();
    let error = error.downcast::<Failed>().unwrap();
    assert_eq!(error.source.to_string(), "private source details");
    let output = output.contents();
    assert!(output.contains("outcome=\"error\""), "{output}");
    assert!(!output.contains("private"), "{output}");

    let (subscriber, output) = capture();
    let error = pipeline(|| async { Err(Skip.into()) })
        .run(message(19))
        .with_subscriber(subscriber)
        .await
        .unwrap_err();
    assert!(error.is::<Skip>());
    let output = output.contents();
    assert!(output.contains("outcome=\"skipped\""), "{output}");
}

#[test]
fn pending_future_leaves_span_between_polls_and_records_cancellation_on_drop() {
    let (subscriber, output) = capture();
    let context = message(20);
    let retained = Arc::new(());
    let observer = Arc::downgrade(&retained);
    let mut context = context;
    context.extensions_mut().insert(retained);
    let future = pipeline(|| async {
        tracing::info!("pending handler");
        std::future::pending::<HandlerResult>().await
    })
    .run(context);
    tracing::subscriber::with_default(subscriber, || {
        let mut future = pin!(future);
        let mut task = TaskContext::from_waker(Waker::noop());
        assert!(future.as_mut().poll(&mut task).is_pending());
        tracing::info!("outside poll");
    });
    assert!(observer.upgrade().is_none());
    let output = output.contents();
    let inside = output
        .lines()
        .find(|line| line.contains("pending handler"))
        .unwrap();
    let outside = output
        .lines()
        .find(|line| line.contains("outside poll"))
        .unwrap();
    assert!(inside.contains("update_id=20"), "{output}");
    assert!(!outside.contains("update{"), "{output}");
    assert!(output.contains("outcome=\"cancelled\""), "{output}");
}

#[tokio::test]
async fn interleaved_handlers_keep_independent_spans() {
    let (subscriber, output) = capture();
    let run = async {
        let handler = |context: Context| async move {
            tokio::task::yield_now().await;
            tracing::info!(
                handled_id = context.update().update_id,
                "interleaved handler"
            );
            Ok(())
        };
        let (first, second) = tokio::join!(
            pipeline(handler).run(message(21)),
            pipeline(handler).run(message(22))
        );
        first.unwrap();
        second.unwrap();
    };
    run.with_subscriber(subscriber).await;
    let output = output.contents();
    for id in [21, 22] {
        let line = output
            .lines()
            .find(|line| line.contains(&format!("handled_id={id}")))
            .unwrap();
        assert!(line.contains(&format!("update_id={id}")), "{output}");
        let other = if id == 21 { 22 } else { 21 };
        assert!(!line.contains(&format!("update_id={other}")), "{output}");
    }
}

#[test]
fn creating_trace_pipeline_is_lazy() {
    let (subscriber, output) = capture();
    tracing::subscriber::with_default(subscriber, || {
        let future = pipeline(handled).run(message(23));
        drop(future);
    });
    assert_eq!(output.contents(), "");
}
