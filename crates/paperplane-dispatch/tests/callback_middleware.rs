use std::future::Future;
use std::io;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context as TaskContext, Waker};

use paperplane_client::{AnswerCallbackQuery, Bot, Retry};
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{
    CallbackAnswerError, CallbackAnswerMiddleware, Context, HandlerResult, RouteOutcome, Router,
    Skip,
};
use paperplane_test::{MockResponse, MockTransport};
use paperplane_types::CallbackQuery;
use serde_json::json;

fn bot(responses: Vec<MockResponse>) -> (Bot, MockTransport) {
    let transport = MockTransport::new(responses);
    let bot = Bot::with_transport(
        "42:callback-middleware-secret".parse().unwrap(),
        transport.clone(),
    )
    .retry(Retry::disabled())
    .build();
    (bot, transport)
}

fn context(bot: Bot, id: &str) -> Context {
    Context::new(
        bot,
        serde_json::from_value(json!({
            "update_id":17,"callback_query":{
                "id":id,"from":{"id":5,"is_bot":false,"first_name":"actor"},
                "chat_instance":"instance","data":"private data"
            }
        }))
        .unwrap(),
    )
}

fn success() -> MockResponse {
    MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap()
}

fn failure() -> MockResponse {
    MockResponse::json::<AnswerCallbackQuery>(
        400,
        &json!({"ok":false,"error_code":400,"description":"invalid callback"}),
    )
    .unwrap()
}

async fn handled() -> HandlerResult {
    Ok(())
}

#[tokio::test]
async fn auto_answer_runs_after_handler_and_sends_only_an_empty_answer_for_that_callback() {
    let (bot, transport) = bot(vec![success()]);
    let journal = transport.journal();
    let inside = journal.clone();
    let router = Router::new()
        .layer(CallbackAnswerMiddleware)
        .callback_query(any(), move || {
            let inside = inside.clone();
            async move {
                assert_eq!(inside.snapshot().unwrap(), []);
                Ok(())
            }
        });
    assert_eq!(
        router.dispatch(context(bot, "first")).await.unwrap(),
        RouteOutcome::Handled
    );
    let answer = journal.expect::<AnswerCallbackQuery>();
    assert_eq!(answer.callback_query_id, "first");
    assert_eq!(answer.text, None);
    assert_eq!(answer.show_alert, None);
    assert_eq!(answer.url, None);
    assert_eq!(answer.cache_time, None);
    transport.assert_finished();
}

#[tokio::test]
async fn successful_manual_answer_from_an_existing_bot_clone_prevents_auto_answer() {
    let (bot, transport) = bot(vec![success()]);
    let manual = bot.clone();
    let router = Router::new()
        .layer(CallbackAnswerMiddleware)
        .callback_query(any(), move |query: CallbackQuery| {
            let bot = manual.clone();
            async move {
                tokio::task::yield_now().await;
                bot.answer_callback_query(query.id)
                    .text("manual")
                    .show_alert(true)
                    .await?;
                Ok(())
            }
        });
    router.dispatch(context(bot, "first")).await.unwrap();
    let answer = transport.journal().expect::<AnswerCallbackQuery>();
    assert_eq!(answer.text.as_deref(), Some("manual"));
    assert_eq!(answer.show_alert, Some(true));
    assert_eq!(transport.journal().snapshot().unwrap().len(), 1);
    transport.assert_finished();
}

#[tokio::test]
async fn failed_or_false_manual_answer_still_receives_a_fallback() {
    for response in [
        failure(),
        MockResponse::ok::<AnswerCallbackQuery>(&false).unwrap(),
    ] {
        let (bot, transport) = bot(vec![response, success()]);
        let router = Router::new()
            .layer(CallbackAnswerMiddleware)
            .callback_query(any(), |bot: Bot, query: CallbackQuery| async move {
                assert!(!matches!(
                    bot.answer_callback_query(query.id).text("manual").await,
                    Ok(true)
                ));
                Ok(())
            });
        router.dispatch(context(bot, "first")).await.unwrap();
        let journal = transport.journal();
        assert_eq!(
            journal.expect::<AnswerCallbackQuery>().text.as_deref(),
            Some("manual")
        );
        assert_eq!(journal.expect::<AnswerCallbackQuery>().text, None);
        transport.assert_finished();
    }
}

#[tokio::test]
async fn answering_a_different_callback_does_not_suppress_the_current_one() {
    let (bot, transport) = bot(vec![success(), success()]);
    let router = Router::new()
        .layer(CallbackAnswerMiddleware)
        .callback_query(any(), |bot: Bot| async move {
            bot.answer_callback_query("other").await?;
            Ok(())
        });
    router.dispatch(context(bot, "first")).await.unwrap();
    let journal = transport.journal();
    assert_eq!(
        journal.expect::<AnswerCallbackQuery>().callback_query_id,
        "other"
    );
    assert_eq!(
        journal.expect::<AnswerCallbackQuery>().callback_query_id,
        "first"
    );
    transport.assert_finished();
}

#[tokio::test]
async fn callback_answered_by_an_error_observer_does_not_receive_a_second_answer() {
    let (bot, transport) = bot(vec![success()]);
    let router = Router::new()
        .layer(CallbackAnswerMiddleware)
        .callback_query(any(), || async {
            Err(io::Error::other("handler failure").into())
        })
        .error(any(), |bot: Bot, query: CallbackQuery| async move {
            bot.answer_callback_query(query.id).text("reported").await?;
            Ok(())
        });
    router.dispatch(context(bot, "first")).await.unwrap();
    let journal = transport.journal();
    assert_eq!(
        journal.expect::<AnswerCallbackQuery>().text.as_deref(),
        Some("reported")
    );
    assert_eq!(journal.snapshot().unwrap().len(), 1);
    transport.assert_finished();
}

#[tokio::test]
async fn successful_fallback_preserves_the_original_handler_error() {
    let (bot, transport) = bot(vec![success()]);
    let router = Router::new()
        .layer(CallbackAnswerMiddleware)
        .callback_query(any(), || async {
            Err(io::Error::other("original handler error").into())
        });
    let error = router.dispatch(context(bot, "first")).await.unwrap_err();
    assert_eq!(
        error.downcast::<io::Error>().unwrap().to_string(),
        "original handler error"
    );
    transport.assert_finished();
}

#[tokio::test]
async fn unhandled_and_skipped_callbacks_still_receive_an_answer() {
    for router in [
        Router::new(),
        Router::new().callback_query(any(), || async { Err(Skip.into()) }),
    ] {
        let (bot, transport) = bot(vec![success()]);
        let outcome = router
            .layer(CallbackAnswerMiddleware)
            .dispatch(context(bot, "first"))
            .await
            .unwrap();
        assert_eq!(outcome, RouteOutcome::Unhandled);
        transport.assert_finished();
    }
}

#[tokio::test]
async fn auto_answer_failure_keeps_both_the_handler_and_client_errors() {
    let (bot, transport) = bot(vec![failure()]);
    let router = Router::new()
        .layer(CallbackAnswerMiddleware)
        .callback_query(any(), || async {
            Err(io::Error::other("original handler error").into())
        });
    let error = router
        .dispatch(context(bot, "first"))
        .await
        .unwrap_err()
        .downcast::<CallbackAnswerError>()
        .unwrap();
    assert_eq!(
        std::error::Error::source(&*error)
            .unwrap()
            .downcast_ref::<paperplane_client::Error>()
            .unwrap()
            .as_api()
            .unwrap()
            .code,
        400
    );
    match *error {
        CallbackAnswerError::Request {
            handler: Some(handler),
            source,
        } => {
            assert_eq!(
                handler.downcast::<io::Error>().unwrap().to_string(),
                "original handler error"
            );
            assert_eq!(source.as_api().unwrap().code, 400);
        }
        other => panic!("expected both failures, got {other:?}"),
    }
    transport.assert_finished();
}

#[tokio::test]
async fn false_auto_answer_is_a_failure_even_when_the_handler_succeeded() {
    let (bot, transport) = bot(vec![
        MockResponse::ok::<AnswerCallbackQuery>(&false).unwrap(),
    ]);
    let router = Router::new()
        .layer(CallbackAnswerMiddleware)
        .callback_query(any(), handled);
    let error = router.dispatch(context(bot, "first")).await.unwrap_err();
    assert!(matches!(
        error.downcast::<CallbackAnswerError>().as_deref(),
        Ok(CallbackAnswerError::NotConfirmed { handler: None })
    ));
    transport.assert_finished();
}

#[tokio::test]
async fn nested_auto_answer_layers_send_only_once() {
    let (bot, transport) = bot(vec![success()]);
    let router = Router::new().layer(CallbackAnswerMiddleware).include(
        Router::new()
            .layer(CallbackAnswerMiddleware)
            .callback_query(any(), handled),
    );
    router.dispatch(context(bot, "first")).await.unwrap();
    assert_eq!(transport.journal().snapshot().unwrap().len(), 1);
    transport.assert_finished();
}

#[tokio::test]
async fn concurrent_callbacks_keep_independent_answer_state() {
    let (bot, transport) = bot(vec![success(), success()]);
    let router = Router::new()
        .layer(CallbackAnswerMiddleware)
        .callback_query(any(), |bot: Bot, query: CallbackQuery| async move {
            if query.id == "first" {
                bot.answer_callback_query(query.id).text("manual").await?;
            }
            tokio::task::yield_now().await;
            Ok(())
        });
    let (first, second) = tokio::join!(
        router.dispatch(context(bot.clone(), "first")),
        router.dispatch(context(bot, "second"))
    );
    first.unwrap();
    second.unwrap();
    let journal = transport.journal();
    assert_eq!(
        journal.expect::<AnswerCallbackQuery>().callback_query_id,
        "first"
    );
    assert_eq!(
        journal.expect::<AnswerCallbackQuery>().callback_query_id,
        "second"
    );
    transport.assert_finished();
}

#[test]
fn cancellation_drops_the_context_without_sending_background_answers() {
    let (bot, transport) = bot(vec![]);
    let mut context = context(bot, "first");
    let retained = Arc::new(());
    let observer = Arc::downgrade(&retained);
    context.extensions_mut().insert(retained);
    let router = Router::new()
        .layer(CallbackAnswerMiddleware)
        .callback_query(any(), std::future::pending::<HandlerResult>);
    {
        let mut future = pin!(router.dispatch(context));
        assert!(
            future
                .as_mut()
                .poll(&mut TaskContext::from_waker(Waker::noop()))
                .is_pending()
        );
    }
    assert!(observer.upgrade().is_none());
    assert_eq!(transport.journal().snapshot().unwrap(), []);
    transport.assert_finished();
}

#[tokio::test]
async fn non_callback_updates_pass_without_api_requests() {
    let (bot, transport) = bot(vec![]);
    let router = Router::new()
        .layer(CallbackAnswerMiddleware)
        .unknown(any(), handled);
    let context = Context::new(
        bot,
        serde_json::from_value(json!({"update_id":1,"future":{}})).unwrap(),
    );
    assert_eq!(
        router.dispatch(context).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(transport.journal().snapshot().unwrap(), []);
    transport.assert_finished();
}
