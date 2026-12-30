use paperplane_client::{Bot, GetMe, Retry, SendMessage};
use paperplane_test::{FakeTelegram, MockResponse, MockTransport};
use paperplane_types::{ChatId, Message, User};
use serde_json::json;

const TOKEN: &str = "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw";

fn user() -> User {
    serde_json::from_value(json!({"id":42,"is_bot":true,"first_name":"bot"})).unwrap()
}

fn message(text: &str) -> Message {
    serde_json::from_value(json!({"message_id":7,"date":1_700_000_000,"chat":{"id":42,"type":"private","first_name":"user"},"text":text})).unwrap()
}

fn bot(responses: Vec<MockResponse>) -> Bot {
    Bot::with_transport(TOKEN.parse().unwrap(), MockTransport::new(responses))
        .retry(Retry::disabled())
        .build()
}

#[tokio::test]
async fn expect_ok_scripts_the_response_without_unwrapping_at_the_call_site() {
    let bot = bot(vec![MockResponse::expect_ok::<GetMe>(&user())]);
    assert_eq!(bot.get_me().await.unwrap(), user());
}

#[tokio::test]
async fn expect_error_scripts_the_same_failure_as_error() {
    let bot = bot(vec![MockResponse::expect_error::<SendMessage>(
        403,
        "Forbidden: bot was blocked by the user",
    )]);
    let error = bot.send_message(ChatId(42), "hi").await.unwrap_err();
    let api = error.as_api().unwrap();
    assert_eq!(api.code, 403);
    assert_eq!(api.description, "Forbidden: bot was blocked by the user");
}

#[tokio::test]
async fn expect_json_scripts_a_whole_envelope() {
    let bot = bot(vec![MockResponse::expect_json::<SendMessage>(
        200,
        &json!({"ok": true, "result": message("готово")}),
    )]);
    assert_eq!(
        bot.send_message(ChatId(42), "готово")
            .await
            .unwrap()
            .text
            .as_deref(),
        Some("готово")
    );
}

#[tokio::test]
async fn expect_script_overrides_the_built_in_answer_of_the_fake_telegram() {
    let telegram = FakeTelegram::new();
    let bot = Bot::with_transport(telegram.token(), telegram.clone())
        .retry(Retry::disabled())
        .build();
    telegram.expect_script(MockResponse::expect_error::<SendMessage>(
        400,
        "Bad Request: message text is empty",
    ));
    let error = bot.send_message(ChatId(100), "привет").await.unwrap_err();
    assert_eq!(error.as_api().unwrap().code, 400);
    assert_eq!(
        bot.send_message(ChatId(100), "привет")
            .await
            .unwrap()
            .text
            .as_deref(),
        Some("привет")
    );
}
