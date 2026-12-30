use std::future::{Future, IntoFuture};
use std::io;
use std::sync::{Arc, Mutex};

use paperplane_client::{
    Bot, Error, GetUpdates, HttpRequest, HttpResponse, Method, Request, SendMessage, Transport,
    TransportError, TransportFuture,
};
use paperplane_types::{ChatId, InlineKeyboardButton, InlineKeyboardMarkup, Message, ParseMode};
use serde_json::{Value, json};

type Journal = Arc<Mutex<Vec<HttpRequest>>>;

#[derive(Debug)]
struct RecordingTransport(Journal);

impl Transport for RecordingTransport {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        self.0.lock().unwrap().push(request);
        Box::pin(async {
            Ok(HttpResponse {
                status: 200,
                body: br#"{"ok":true,"result":{"message_id":7,"date":1,"chat":{"id":42,"type":"private"},"text":"changed"}}"#.to_vec(),
            })
        })
    }
}

fn bot() -> (Bot, Journal) {
    let journal = Journal::default();
    let bot = Bot::with_transport(
        "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw".parse().unwrap(),
        RecordingTransport(Arc::clone(&journal)),
    )
    .build();
    (bot, journal)
}

#[tokio::test]
async fn shortcuts_and_into_future_remain_idle_until_polled_and_send_the_final_payload() {
    let (bot, journal) = bot();
    let request: Request<SendMessage> = bot
        .send_message(ChatId(42), "initial")
        .text("changed")
        .parse_mode(ParseMode::Html)
        .disable_notification(false);
    assert!(journal.lock().unwrap().is_empty());
    assert_eq!(request.payload().text, "changed");
    let future = request.into_future();
    assert!(journal.lock().unwrap().is_empty());
    drop(bot);
    let response: Message = future.await.unwrap();
    assert_eq!(response.message_id, 7);
    let journal = journal.lock().unwrap();
    assert_eq!(journal.len(), 1);
    assert_eq!(journal[0].method, SendMessage::NAME);
    assert_eq!(
        serde_json::from_slice::<Value>(journal[0].body.as_json().unwrap()).unwrap(),
        json!({"chat_id":42,"text":"changed","parse_mode":"HTML","disable_notification":false})
    );
}

#[test]
fn discarded_requests_and_futures_do_not_contact_the_transport() {
    let (bot, journal) = bot();
    drop(bot.get_me());
    drop(bot.send_message(ChatId(42), "hello").into_future());
    assert!(journal.lock().unwrap().is_empty());
}

#[test]
fn request_setters_preserve_arrays_unions_false_and_replaced_required_arguments() {
    let (bot, _) = bot();
    let updates = bot
        .get_updates()
        .offset(12)
        .timeout(30)
        .allowed_updates(Vec::<String>::new());
    let _: &GetUpdates = updates.payload();
    assert_eq!(
        serde_json::to_value(updates.into_payload()).unwrap(),
        json!({"offset":12,"timeout":30,"allowed_updates":[]})
    );
    let forwarded = bot
        .forward_messages(ChatId(1), ChatId(2), 1_i32..=2)
        .message_ids([3_i32, 4]);
    assert_eq!(forwarded.payload().message_ids, [3, 4]);
    let markup =
        InlineKeyboardMarkup::new([[InlineKeyboardButton::new("ok").callback_data("yes")]]);
    let message = bot
        .send_message(ChatId(1), "hello")
        .chat_id(ChatId(42))
        .reply_markup(markup)
        .protect_content(false);
    assert_eq!(
        serde_json::to_value(message.into_payload()).unwrap(),
        json!({"chat_id":42,"text":"hello","protect_content":false,
            "reply_markup":{"inline_keyboard":[[{"text":"ok","callback_data":"yes"}]]}})
    );
}

#[tokio::test]
async fn cloned_requests_send_independent_payloads_and_the_debug_output_hides_the_token() {
    let (bot, journal) = bot();
    let request = Request::new(bot, SendMessage::new("hello").chat_id(ChatId(42)));
    let debug = format!("{request:?}");
    assert!(debug.contains("SendMessage"));
    assert!(!debug.contains("AAHdq"));
    request.clone().text("first").await.unwrap();
    request.text("second").await.unwrap();
    let journal = journal.lock().unwrap();
    assert_eq!(journal.len(), 2);
    assert_eq!(
        serde_json::from_slice::<Value>(journal[0].body.as_json().unwrap()).unwrap()["text"],
        "first"
    );
    assert_eq!(
        serde_json::from_slice::<Value>(journal[1].body.as_json().unwrap()).unwrap()["text"],
        "second"
    );
}

#[derive(Serialize)]
struct BorrowedMethod<'a> {
    text: &'a str,
}

impl Method for BorrowedMethod<'_> {
    const NAME: &'static str = "custom";
    type Response = Value;
}

#[tokio::test]
async fn custom_borrowed_methods_produce_owned_sendable_futures() {
    fn sendable<T: Future + Send + 'static>(future: T) -> T {
        future
    }

    let (bot, journal) = bot();
    let future = {
        let text = String::from("borrowed");
        Request::new(bot, BorrowedMethod { text: &text }).into_future()
    };
    sendable(future).await.unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(journal.lock().unwrap()[0].body.as_json().unwrap())
            .unwrap(),
        json!({"text":"borrowed"})
    );
}

#[derive(Debug)]
struct FailedTransport;

impl Transport for FailedTransport {
    fn send(&self, _: HttpRequest) -> TransportFuture<'_> {
        Box::pin(async { Err(TransportError::new(io::Error::other("connection reset"))) })
    }
}

#[tokio::test]
async fn await_preserves_transport_errors_and_method_identity() {
    let bot = Bot::with_transport(
        "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw".parse().unwrap(),
        FailedTransport,
    )
    .build();
    assert!(matches!(
        bot.get_me().await,
        Err(Error::Transport {
            method: "getMe",
            ..
        })
    ));
}

#[test]
fn telegram_payload_parameters_keep_a_distinct_setter_without_hiding_the_payload_getter() {
    use paperplane_client::{CreateInvoiceLink, SendInvoice, SendPaidMedia};

    let (bot, _) = bot();
    let paid: SendPaidMedia = serde_json::from_str(include_str!(
        "../../../fixtures/generated/methods/SendPaidMedia.json"
    ))
    .unwrap();
    let invoice: SendInvoice = serde_json::from_str(include_str!(
        "../../../fixtures/generated/methods/SendInvoice.json"
    ))
    .unwrap();
    let link: CreateInvoiceLink = serde_json::from_str(include_str!(
        "../../../fixtures/generated/methods/CreateInvoiceLink.json"
    ))
    .unwrap();
    assert_eq!(
        Request::new(bot.clone(), paid)
            .set_payload("paid")
            .payload()
            .payload
            .as_deref(),
        Some("paid")
    );
    assert_eq!(
        Request::new(bot.clone(), invoice)
            .set_payload("invoice")
            .payload()
            .payload,
        "invoice"
    );
    assert_eq!(
        Request::new(bot, link)
            .set_payload("link")
            .payload()
            .payload,
        "link"
    );
}

#[derive(Debug)]
struct PendingTransport(Arc<std::sync::atomic::AtomicBool>);

struct CompletionFlag(Arc<std::sync::atomic::AtomicBool>);

impl Drop for CompletionFlag {
    fn drop(&mut self) {
        self.0.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

impl Transport for PendingTransport {
    fn send(&self, _: HttpRequest) -> TransportFuture<'_> {
        let guard = CompletionFlag(Arc::clone(&self.0));
        Box::pin(async move {
            let _guard = guard;
            std::future::pending().await
        })
    }
}

#[test]
fn dropping_an_in_flight_request_releases_the_transport_future() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::task::{Context, Waker};

    let released = Arc::new(AtomicBool::new(false));
    let bot = Bot::with_transport(
        "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw".parse().unwrap(),
        PendingTransport(Arc::clone(&released)),
    )
    .build();
    let mut future = bot.get_me().into_future();
    assert!(
        future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_pending()
    );
    assert!(!released.load(Ordering::SeqCst));
    drop(future);
    assert!(released.load(Ordering::SeqCst));
}

#[derive(Debug)]
struct UnencodableMethod;

impl Serialize for UnencodableMethod {
    fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom("invalid payload"))
    }
}

impl Method for UnencodableMethod {
    const NAME: &'static str = "unencodable";
    type Response = Value;
}

#[tokio::test]
async fn encoding_errors_do_not_contact_the_transport() {
    let (bot, journal) = bot();
    assert!(matches!(
        Request::new(bot, UnencodableMethod).await,
        Err(Error::Encode {
            method: "unencodable",
            ..
        })
    ));
    assert!(journal.lock().unwrap().is_empty());
}

include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/assertions.rs"
));
include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/generated/check_requests.rs"
));
