use std::error::Error as StdError;
use std::fmt;
use std::sync::{Arc, Mutex};

use paperplane_client::{
    Bot, Defaults, GetManagedBotToken, HttpRequest, HttpResponse, ManagedBotError, Method,
    SendMessage, Transport, TransportFuture,
};
use paperplane_test::{MockResponse, MockTransport};
use paperplane_types::{ChatId, Message, ParseMode, UserId};
use serde_json::json;

struct RecordingTransport {
    inner: MockTransport,
    urls: Arc<Mutex<Vec<String>>>,
}

impl fmt::Debug for RecordingTransport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("RecordingTransport")
    }
}

impl Transport for RecordingTransport {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        self.urls.lock().unwrap().push(request.url.clone());
        self.inner.send(request)
    }
}

fn manager(responses: impl IntoIterator<Item = MockResponse>) -> (Bot, MockTransport) {
    let transport = MockTransport::new(responses);
    let bot = Bot::with_transport("42:manager-secret".parse().unwrap(), transport.clone()).build();
    (bot, transport)
}

fn token(value: &str) -> MockResponse {
    MockResponse::ok::<GetManagedBotToken>(&value.to_owned()).unwrap()
}

fn rendered(error: &(dyn StdError + 'static)) -> String {
    let mut rendered = format!("{error} {error:?}");
    let mut source = error.source();
    while let Some(next) = source {
        rendered = format!("{rendered} {next} {next:?}");
        source = next.source();
    }
    rendered
}

#[tokio::test]
async fn a_managed_bot_sends_requests_with_its_own_token_and_the_managers_settings() {
    let sent: Message = serde_json::from_value(
        json!({"message_id": 1, "date": 1, "chat": {"id": 7, "type": "private"}}),
    )
    .unwrap();
    let inner = MockTransport::new([
        token("77:managed-secret"),
        MockResponse::ok::<SendMessage>(&sent).unwrap(),
    ]);
    let urls = Arc::new(Mutex::new(Vec::new()));
    let transport = RecordingTransport {
        inner: inner.clone(),
        urls: Arc::clone(&urls),
    };
    let manager = Bot::with_transport("42:manager-secret".parse().unwrap(), transport)
        .api_url("https://api.example.org")
        .defaults(Defaults::new().parse_mode(ParseMode::Html))
        .build();
    let child = manager.managed_bot(UserId(77)).await.unwrap();
    assert_eq!(child.id(), UserId(77));
    assert_eq!(manager.id(), UserId(42));
    child.send_message(ChatId(7), "<b>hi</b>").await.unwrap();
    let journal = inner.journal();
    assert_eq!(journal.expect::<GetManagedBotToken>().user_id, UserId(77));
    assert_eq!(
        journal.expect::<SendMessage>().parse_mode,
        Some(ParseMode::Html)
    );
    assert_eq!(
        *urls.lock().unwrap(),
        [
            "https://api.example.org/bot42:manager-secret/getManagedBotToken",
            "https://api.example.org/bot77:managed-secret/sendMessage",
        ]
    );
    assert!(!format!("{child:?}").contains("managed-secret"));
    inner.assert_finished();
}

#[tokio::test]
async fn a_bot_with_another_token_keeps_the_transport_but_not_the_identity() {
    let (first, transport) = manager([token("77:managed-secret")]);
    let second = first.with_token("43:replaced-secret".parse().unwrap());
    assert_eq!(second.id(), UserId(43));
    assert_eq!(first.id(), UserId(42));
    second.get_managed_bot_token(UserId(77)).await.unwrap();
    transport.assert_finished();
}

#[tokio::test]
async fn a_wrong_or_malformed_managed_token_is_an_error_that_never_shows_the_token() {
    let rejected = MockResponse::json::<GetManagedBotToken>(
        400,
        &json!({"ok": false, "error_code": 400, "description": "Bad Request: bot not found"}),
    )
    .unwrap();
    let (manager, transport) = manager([
        token("78:foreign-secret"),
        token("not a token with secret-part"),
        rejected,
    ]);
    let foreign = manager.managed_bot(UserId(77)).await.unwrap_err();
    assert!(matches!(
        foreign,
        ManagedBotError::UnexpectedBot { expected, actual }
            if expected == UserId(77) && actual == UserId(78)
    ));
    let malformed = manager.managed_bot(UserId(77)).await.unwrap_err();
    assert!(matches!(
        malformed,
        ManagedBotError::InvalidToken { bot_id, .. } if bot_id == UserId(77)
    ));
    let failed = manager.managed_bot(UserId(77)).await.unwrap_err();
    assert!(matches!(
        failed,
        ManagedBotError::Token { bot_id, .. } if bot_id == UserId(77)
    ));
    for error in [foreign, malformed, failed] {
        let printed = rendered(&error);
        assert!(!printed.contains("foreign-secret"), "{printed}");
        assert!(!printed.contains("secret-part"), "{printed}");
    }
    transport.assert_finished();
}

#[tokio::test]
async fn an_unparsable_token_response_keeps_the_token_out_of_the_error() {
    let secret = "77:truncated-secret";
    let (manager, transport) = manager([MockResponse::new(
        GetManagedBotToken::NAME,
        Ok(HttpResponse {
            status: 200,
            body: format!(r#"{{"ok":true,"result":"{secret}"#).into_bytes(),
        }),
    )]);
    let error = manager.managed_bot(UserId(77)).await.unwrap_err();
    assert!(matches!(
        error,
        ManagedBotError::Token { bot_id, .. } if bot_id == UserId(77)
    ));
    let printed = rendered(&error);
    assert!(!printed.contains(secret), "{printed}");
    assert!(printed.contains("getManagedBotToken"), "{printed}");
    transport.assert_finished();
}
