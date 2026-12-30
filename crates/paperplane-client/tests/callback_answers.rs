use paperplane_client::{AnswerCallbackQuery, Bot, HttpResponse, Method, Retry, TransportError};
use paperplane_test::{MockResponse, MockTransport};
use serde_json::json;

#[derive(Debug)]
struct PendingTransport;

impl paperplane_client::Transport for PendingTransport {
    fn send(&self, _: paperplane_client::HttpRequest) -> paperplane_client::TransportFuture<'_> {
        Box::pin(std::future::pending())
    }
}

#[tokio::test]
async fn cancelling_a_request_waiting_for_a_response_does_not_confirm_an_answer() {
    use std::future::Future;
    use std::task::{Context, Waker};

    let bot = Bot::with_transport(
        "42:callback-pending-secret".parse().unwrap(),
        PendingTransport,
    )
    .retry(Retry::disabled())
    .build();
    let watch = bot.watch_callback_answer("callback");
    {
        let mut request = std::pin::pin!(bot.execute(&AnswerCallbackQuery::new("callback")));
        assert!(
            request
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
        assert!(!watch.is_answered());
    }
    assert!(!watch.is_answered());
}

fn bot(responses: Vec<MockResponse>) -> (Bot, MockTransport) {
    let transport = MockTransport::new(responses);
    let bot = Bot::with_transport(
        "42:callback-watch-secret".parse().unwrap(),
        transport.clone(),
    )
    .retry(Retry::disabled())
    .build();
    (bot, transport)
}

#[tokio::test]
async fn successful_answers_notify_all_active_watches_for_only_the_same_callback() {
    let (bot, transport) = bot(vec![
        MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap(),
    ]);
    let first = bot.watch_callback_answer("first");
    let same = bot.clone().watch_callback_answer("first");
    let other = bot.watch_callback_answer("other");
    assert!(!first.is_answered());
    assert!(!same.is_answered());
    bot.clone()
        .answer_callback_query("first")
        .text("answer")
        .await
        .unwrap();
    assert!(first.is_answered());
    assert!(same.is_answered());
    assert!(!other.is_answered());
    assert!(!format!("{first:?}").contains("first"));
    transport.assert_finished();
}

#[tokio::test]
async fn false_api_transport_and_decode_failures_do_not_confirm_an_answer() {
    let failures = vec![
        MockResponse::ok::<AnswerCallbackQuery>(&false).unwrap(),
        MockResponse::json::<AnswerCallbackQuery>(
            400,
            &json!({"ok":false,"error_code":400,"description":"invalid callback"}),
        )
        .unwrap(),
        MockResponse::failure::<AnswerCallbackQuery>(TransportError::new(std::io::Error::other(
            "offline",
        ))),
        MockResponse::json::<AnswerCallbackQuery>(200, &json!({"ok":true,"result":"invalid"}))
            .unwrap(),
        MockResponse::json::<AnswerCallbackQuery>(200, &json!({"ok":true})).unwrap(),
        MockResponse::new(
            AnswerCallbackQuery::NAME,
            Ok(HttpResponse {
                status: 200,
                body: b"invalid JSON".to_vec(),
            }),
        ),
    ];
    for failure in failures {
        let (bot, transport) = bot(vec![
            failure,
            MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap(),
        ]);
        let watch = bot.watch_callback_answer("first");
        assert!(!matches!(
            bot.answer_callback_query("first").await,
            Ok(true)
        ));
        assert!(!watch.is_answered());
        assert!(
            bot.execute(&AnswerCallbackQuery::new("first"))
                .await
                .unwrap()
        );
        assert!(watch.is_answered());
        transport.assert_finished();
    }
}

#[tokio::test]
async fn watches_are_scoped_to_the_bot_instance_and_do_not_remember_past_requests() {
    let (first, transport) = bot(vec![
        MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap(),
        MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap(),
    ]);
    let (second, second_transport) = bot(vec![]);
    first.answer_callback_query("callback").await.unwrap();
    let watch = first.watch_callback_answer("callback");
    let independent = second.watch_callback_answer("callback");
    assert!(!watch.is_answered());
    first.answer_callback_query("callback").await.unwrap();
    assert!(watch.is_answered());
    assert!(!independent.is_answered());
    drop(watch);
    assert!(!first.watch_callback_answer("callback").is_answered());
    transport.assert_finished();
    second_transport.assert_finished();
}

#[tokio::test]
async fn unpolled_and_dropped_requests_do_not_confirm_answers() {
    let (bot, transport) = bot(vec![]);
    let watch = bot.watch_callback_answer("callback");
    drop(bot.answer_callback_query("callback"));
    drop(bot.execute(&AnswerCallbackQuery::new("callback")));
    assert!(!watch.is_answered());
    assert_eq!(transport.journal().snapshot().unwrap(), []);
    transport.assert_finished();
}
