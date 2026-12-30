use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[cfg(feature = "webhook")]
use paperplane_client::SetWebhook;
use paperplane_client::{AnswerCallbackQuery, Bot, DeleteWebhook, GetMe, GetUpdates};
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{
    CallbackAnswerMiddleware, Context, Ctx, Data, Dispatcher, DispatcherError, ErrorEvent,
    HandlerResult, Middleware, Next, RouteOutcome, Router, Skip, from_fn,
};
use paperplane_test::{MockResponse, MockTransport, fake};
use paperplane_types::{CallbackQuery, Update, User};
use serde_json::{Value, json};

fn update() -> Update {
    serde_json::from_value(json!({
        "update_id":1,"callback_query":{
            "id":"callback","from":{"id":7,"is_bot":false,"first_name":"Tester"},
            "chat_instance":"instance","data":"payload"
        }
    }))
    .unwrap()
}

fn bot(answer: bool) -> (Bot, MockTransport) {
    let transport = MockTransport::new([MockResponse::ok::<AnswerCallbackQuery>(&answer).unwrap()]);
    let bot = Bot::with_transport(
        "42:dispatcher-callback-secret".parse().unwrap(),
        transport.clone(),
    )
    .build();
    (bot, transport)
}

type MessageTrace = Arc<Mutex<Vec<&'static str>>>;

fn message_layer(before: &'static str, after: &'static str) -> impl Middleware {
    from_fn(move |context: Context, next: Next| async move {
        let trace = context.extensions().get::<MessageTrace>().unwrap().clone();
        trace.lock().unwrap().push(before);
        let result = next.run(context).await;
        trace.lock().unwrap().push(after);
        result
    })
}

#[tokio::test]
async fn default_callback_answers_preserve_root_and_child_layers_for_messages() {
    let trace = MessageTrace::default();
    let child = Router::new()
        .layer(message_layer("child before", "child after"))
        .message(any(), |trace: Data<MessageTrace>| async move {
            trace.lock().unwrap().push("handler");
            Ok(()) as HandlerResult
        });
    let router = Router::new()
        .layer(message_layer("root before", "root after"))
        .include(child);
    let transport = MockTransport::new([]);
    let bot = Bot::with_transport(
        "42:dispatcher-callback-secret".parse().unwrap(),
        transport.clone(),
    )
    .build();
    assert_eq!(
        Dispatcher::new(router)
            .data(trace.clone())
            .feed(bot, fake::message().update(1))
            .await
            .unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        *trace.lock().unwrap(),
        [
            "root before",
            "child before",
            "handler",
            "child after",
            "root after"
        ]
    );
    assert_eq!(transport.journal().snapshot().unwrap(), []);
    transport.assert_finished();
}

#[tokio::test]
async fn default_callback_answers_preserve_skipped_message_routes_and_layer_order() {
    let trace = MessageTrace::default();
    let child = Router::new()
        .layer(message_layer("child before", "child after"))
        .message(any(), |trace: Data<MessageTrace>| async move {
            trace.lock().unwrap().push("skipped");
            Err(Skip.into()) as HandlerResult
        })
        .message(any(), |trace: Data<MessageTrace>| async move {
            trace.lock().unwrap().push("fallback");
            Ok(()) as HandlerResult
        });
    let router = Router::new()
        .layer(message_layer("root before", "root after"))
        .include(child)
        .error(any(), || async {
            panic!("a skipped handler must continue message routing")
        });
    let transport = MockTransport::new([]);
    let bot = Bot::with_transport(
        "42:dispatcher-callback-secret".parse().unwrap(),
        transport.clone(),
    )
    .build();
    assert_eq!(
        Dispatcher::new(router)
            .data(trace.clone())
            .feed(bot, fake::message().update(1))
            .await
            .unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        *trace.lock().unwrap(),
        [
            "root before",
            "child before",
            "skipped",
            "fallback",
            "child after",
            "root after"
        ]
    );
    assert_eq!(transport.journal().snapshot().unwrap(), []);
    transport.assert_finished();
}

#[tokio::test]
async fn default_callback_answers_preserve_message_error_routing_inside_root_layers() {
    let trace = MessageTrace::default();
    let child = Router::new()
        .layer(message_layer("child before", "child after"))
        .message(any(), |trace: Data<MessageTrace>| async move {
            trace.lock().unwrap().push("failed");
            Err(std::io::Error::new(std::io::ErrorKind::BrokenPipe, "message failure").into())
                as HandlerResult
        })
        .error(
            any(),
            |event: ErrorEvent, trace: Data<MessageTrace>| async move {
                assert_eq!(
                    event
                        .error()
                        .downcast_ref::<std::io::Error>()
                        .unwrap()
                        .kind(),
                    std::io::ErrorKind::BrokenPipe
                );
                trace.lock().unwrap().push("child error");
                Err(Skip.into()) as HandlerResult
            },
        );
    let router = Router::new()
        .layer(message_layer("root before", "root after"))
        .include(child)
        .error(
            any(),
            |event: ErrorEvent, trace: Data<MessageTrace>| async move {
                assert_eq!(event.update_id(), 1);
                assert_eq!(
                    event
                        .error()
                        .downcast_ref::<std::io::Error>()
                        .unwrap()
                        .kind(),
                    std::io::ErrorKind::BrokenPipe
                );
                trace.lock().unwrap().push("root error");
                Ok(()) as HandlerResult
            },
        );
    let transport = MockTransport::new([]);
    let bot = Bot::with_transport(
        "42:dispatcher-callback-secret".parse().unwrap(),
        transport.clone(),
    )
    .build();
    assert_eq!(
        Dispatcher::new(router)
            .data(trace.clone())
            .feed(bot, fake::message().update(1))
            .await
            .unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        *trace.lock().unwrap(),
        [
            "root before",
            "child before",
            "failed",
            "child after",
            "child error",
            "root error",
            "root after"
        ]
    );
    assert_eq!(transport.journal().snapshot().unwrap(), []);
    transport.assert_finished();
}

#[tokio::test]
async fn the_default_dispatcher_answers_an_unhandled_callback() {
    let (bot, transport) = bot(true);
    let dispatcher = Dispatcher::new(Router::new());
    assert_eq!(
        dispatcher.feed(bot, update()).await.unwrap(),
        RouteOutcome::Unhandled
    );
    let answer = transport.journal().expect::<AnswerCallbackQuery>();
    assert_eq!(answer.callback_query_id, "callback");
    assert_eq!(answer.text, None);
    transport.assert_finished();
}

#[tokio::test]
async fn default_callback_answers_can_be_disabled_after_the_first_update() {
    let (bot, transport) = bot(true);
    let dispatcher = Dispatcher::new(Router::new());
    dispatcher.feed(bot.clone(), update()).await.unwrap();
    transport.journal().expect::<AnswerCallbackQuery>();
    let dispatcher = dispatcher.callback_autoanswer(false);
    assert_eq!(
        dispatcher.feed(bot, update()).await.unwrap(),
        RouteOutcome::Unhandled
    );
    assert_eq!(transport.journal().remaining_requests().unwrap(), 0);
    transport.assert_finished();
}

#[tokio::test]
async fn default_callback_answers_can_be_enabled_after_the_first_update() {
    let (bot, transport) = bot(true);
    let dispatcher = Dispatcher::new(Router::new()).callback_autoanswer(false);
    dispatcher.feed(bot.clone(), update()).await.unwrap();
    assert_eq!(transport.journal().remaining_requests().unwrap(), 0);
    let dispatcher = dispatcher.callback_autoanswer(true);
    assert_eq!(
        dispatcher.feed(bot, update()).await.unwrap(),
        RouteOutcome::Unhandled
    );
    assert_eq!(
        transport
            .journal()
            .expect::<AnswerCallbackQuery>()
            .callback_query_id,
        "callback"
    );
    transport.assert_finished();
}

#[tokio::test]
async fn the_default_dispatcher_answers_when_a_handler_forgets_to_answer() {
    let (bot, transport) = bot(true);
    let router = Router::new().callback_query(any(), || async { Ok(()) });
    let dispatcher = Dispatcher::new(router);
    assert_eq!(
        dispatcher.feed(bot, update()).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        transport
            .journal()
            .expect::<AnswerCallbackQuery>()
            .callback_query_id,
        "callback"
    );
    transport.assert_finished();
}

#[tokio::test]
async fn a_failed_default_answer_reaches_the_root_error_observer() {
    let (bot, transport) = bot(false);
    let errors = Arc::new(AtomicUsize::new(0));
    let record = Arc::clone(&errors);
    let router = Router::new().error(any(), move || {
        let calls = Arc::clone(&record);
        async move {
            calls.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }
    });
    Dispatcher::new(router).feed(bot, update()).await.unwrap();
    assert_eq!(errors.load(Ordering::Relaxed), 1);
    transport.assert_finished();
}

#[tokio::test]
async fn a_successful_manual_answer_prevents_the_default_answer() {
    let (bot, transport) = bot(true);
    let router = Router::new().callback_query(any(), |query: Ctx<CallbackQuery>| async move {
        query.answer().text("manual").await?;
        Ok(())
    });
    Dispatcher::new(router).feed(bot, update()).await.unwrap();
    let answer = transport.journal().expect::<AnswerCallbackQuery>();
    assert_eq!(answer.text.as_deref(), Some("manual"));
    transport.assert_finished();
}

#[tokio::test]
async fn an_explicit_callback_layer_and_the_default_layer_answer_only_once() {
    let (bot, transport) = bot(true);
    let router = Router::new().layer(CallbackAnswerMiddleware);
    Dispatcher::new(router).feed(bot, update()).await.unwrap();
    assert_eq!(
        transport
            .journal()
            .expect::<AnswerCallbackQuery>()
            .callback_query_id,
        "callback"
    );
    transport.assert_finished();
}

#[tokio::test]
async fn a_user_layer_cannot_skip_the_default_answer() {
    let (bot, transport) = bot(true);
    let router = Router::new().layer(from_fn(|_, _| async { Ok(()) }));
    Dispatcher::new(router).feed(bot, update()).await.unwrap();
    assert_eq!(
        transport
            .journal()
            .expect::<AnswerCallbackQuery>()
            .callback_query_id,
        "callback"
    );
    transport.assert_finished();
}

#[tokio::test]
async fn default_callback_answers_can_be_disabled_explicitly() {
    let transport = MockTransport::new([]);
    let bot = Bot::with_transport(
        "42:dispatcher-callback-secret".parse().unwrap(),
        transport.clone(),
    )
    .build();
    let dispatcher = Dispatcher::new(Router::new()).callback_autoanswer(false);
    assert_eq!(
        dispatcher.feed(bot, update()).await.unwrap(),
        RouteOutcome::Unhandled
    );
    assert_eq!(transport.journal().snapshot().unwrap(), []);
    transport.assert_finished();
}

fn subscription_cases() -> [(Router, bool, Value); 3] {
    [
        (
            Router::new().message(any(), || async { Ok(()) }),
            true,
            json!(["callback_query", "message"]),
        ),
        (
            Router::new().message(any(), || async { Ok(()) }),
            false,
            json!(["message"]),
        ),
        (
            Router::new().unknown(any(), || async { Ok(()) }),
            true,
            json!([]),
        ),
    ]
}

#[tokio::test]
async fn polling_subscribes_to_default_answers_and_preserves_an_unrestricted_router() {
    for (router, enabled, expected) in subscription_cases() {
        let user: User =
            serde_json::from_value(json!({"id":42,"is_bot":true,"first_name":"bot"})).unwrap();
        let transport = MockTransport::new([
            MockResponse::ok::<GetMe>(&user).unwrap(),
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::json::<GetUpdates>(
                401,
                &json!({"ok":false,"error_code":401,"description":"Unauthorized"}),
            )
            .unwrap(),
        ]);
        let journal = transport.journal();
        let bot = Bot::with_transport(
            "42:dispatcher-callback-secret".parse().unwrap(),
            transport.clone(),
        )
        .build();
        let error = Dispatcher::new(router)
            .callback_autoanswer(enabled)
            .run_polling_until(bot, std::future::pending())
            .await
            .unwrap_err();
        assert!(matches!(error, DispatcherError::Polling { .. }));
        journal.expect::<GetMe>();
        journal.expect::<DeleteWebhook>();
        let request = serde_json::to_value(journal.expect::<GetUpdates>()).unwrap();
        assert_eq!(request["allowed_updates"], expected);
        transport.assert_finished();
    }
}

#[cfg(feature = "webhook")]
#[tokio::test]
async fn webhook_subscribes_to_default_answers_and_preserves_an_unrestricted_router() {
    for (router, enabled, expected) in subscription_cases() {
        let transport = MockTransport::new([MockResponse::ok::<SetWebhook>(&true).unwrap()]);
        let bot = Bot::with_transport(
            "42:dispatcher-callback-secret".parse().unwrap(),
            transport.clone(),
        )
        .build();
        Dispatcher::new(router)
            .callback_autoanswer(enabled)
            .webhook(bot, "https://bot.example/updates")
            .register()
            .await
            .unwrap();
        let request = serde_json::to_value(transport.journal().expect::<SetWebhook>()).unwrap();
        assert_eq!(request["allowed_updates"], expected);
        transport.assert_finished();
    }
}
