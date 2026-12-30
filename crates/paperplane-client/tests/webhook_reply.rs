use paperplane_client::{Bot, Defaults};
use paperplane_test::MockTransport;
use paperplane_types::{ChatId, InputFile, ParseMode};
use serde_json::{Value, json};

fn bot() -> (Bot, MockTransport) {
    let transport = MockTransport::new([]);
    let bot = Bot::with_transport("42:reply-secret".parse().unwrap(), transport.clone())
        .defaults(Defaults::new().parse_mode(ParseMode::Html))
        .build();
    (bot, transport)
}

#[test]
fn a_json_request_becomes_a_reply_body_with_its_method_and_bot_defaults() {
    let (bot, transport) = bot();
    let request = bot
        .send_message(ChatId(7), "<b>pong</b>")
        .disable_notification(true);
    let body = request.webhook_reply().unwrap().unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap(),
        json!({
            "method": "sendMessage",
            "chat_id": 7,
            "text": "<b>pong</b>",
            "parse_mode": "HTML",
            "disable_notification": true
        })
    );
    let no_parameters = bot.get_me().webhook_reply().unwrap().unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&no_parameters).unwrap(),
        json!({"method": "getMe"})
    );
    assert_eq!(transport.journal().snapshot().unwrap(), []);
    assert!(!String::from_utf8(body).unwrap().contains("reply-secret"));
}

#[test]
fn a_request_with_an_upload_cannot_travel_in_a_webhook_reply() {
    let (bot, transport) = bot();
    let upload = bot.send_photo(ChatId(7), InputFile::bytes("cat.png", [1_u8, 2, 3]));
    assert_eq!(upload.webhook_reply().unwrap(), None);
    let by_id = bot.send_photo(ChatId(7), InputFile::file_id("photo-1"));
    assert_eq!(
        serde_json::from_slice::<Value>(&by_id.webhook_reply().unwrap().unwrap()).unwrap(),
        json!({"method": "sendPhoto", "chat_id": 7, "photo": "photo-1"})
    );
    assert_eq!(transport.journal().snapshot().unwrap(), []);
}
