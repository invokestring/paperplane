use std::time::Duration;

use futures_util::stream::{self, StreamExt};
use paperplane_client::{
    Bot, HttpBody, SendMessage, SendMessageDraft, SendRichMessage, SendRichMessageDraft,
};
use paperplane_dispatch::Ctx;
use paperplane_test::{Journal, MockResponse, MockTransport, RecordedRequest};
use paperplane_types::Message;
use serde_json::{Value, json};

const CONNECTION: &str = "conn-7";
const THREAD: i64 = 55;
const TOPIC: i64 = 404;

fn message(extra: Value) -> Message {
    let Value::Object(extra) = extra else {
        panic!("every caller describes the extra fields with a JSON object");
    };
    let mut value = json!({
        "message_id": 1,
        "date": 1,
        "chat": {"id": 7, "type": "private"},
        "from": {"id": 7, "is_bot": false, "first_name": "Анна"},
        "text": "расскажи"
    });
    let fields = value
        .as_object_mut()
        .expect("the message literal above is a JSON object");
    fields.extend(extra);
    serde_json::from_value(value).unwrap()
}

fn business() -> Message {
    message(json!({"business_connection_id": CONNECTION, "message_thread_id": THREAD}))
}

fn direct_messages() -> Message {
    message(json!({"direct_messages_topic": {"topic_id": TOPIC}}))
}

fn ordinary() -> Message {
    message(json!({}))
}

fn bot(responses: Vec<MockResponse>) -> (Bot, Journal) {
    let transport = MockTransport::new(responses);
    let journal = transport.journal();
    let bot = Bot::with_transport("42:stream-secret".parse().unwrap(), transport).build();
    (bot, journal)
}

fn requests(journal: &Journal) -> Vec<(&'static str, Value)> {
    journal
        .snapshot()
        .unwrap()
        .into_iter()
        .map(|request| match request {
            RecordedRequest::Api {
                method,
                body: HttpBody::Json(body),
            } => (method, serde_json::from_slice(&body).unwrap()),
            other => panic!("unexpected request {other:?}"),
        })
        .collect()
}

fn body<'a>(requests: &'a [(&'static str, Value)], method: &str) -> &'a Value {
    let found = requests.iter().find(|(name, _)| *name == method);
    let (_, body) = found.unwrap_or_else(|| panic!("{method} was never requested: {requests:?}"));
    body
}

fn text_chunks() -> impl stream::Stream<Item = String> + Send + 'static {
    stream::iter(["раз", "два"].map(str::to_owned)).then(|part| async move {
        tokio::time::sleep(Duration::from_millis(200)).await;
        part
    })
}

fn plain_responses() -> Vec<MockResponse> {
    vec![
        MockResponse::ok::<SendMessageDraft>(&true).unwrap(),
        MockResponse::ok::<SendMessage>(&ordinary()).unwrap(),
    ]
}

fn rich_responses() -> Vec<MockResponse> {
    vec![
        MockResponse::ok::<SendRichMessageDraft>(&true).unwrap(),
        MockResponse::ok::<SendRichMessage>(&ordinary()).unwrap(),
    ]
}

#[tokio::test(start_paused = true)]
async fn a_streamed_business_answer_keeps_its_connection_and_thread() {
    let (bot, journal) = bot(plain_responses());
    let answer = Ctx::new(bot, business())
        .answer_streaming(text_chunks())
        .await
        .unwrap();
    assert_eq!(answer.text, "раздва");
    let requests = requests(&journal);
    let draft = body(&requests, "sendMessageDraft");
    assert_eq!(draft["message_thread_id"], THREAD);
    assert_eq!(draft.get("business_connection_id"), None, "{draft}");
    assert_eq!(draft.get("direct_messages_topic_id"), None, "{draft}");
    let sent = body(&requests, "sendMessage");
    assert_eq!(sent["business_connection_id"], CONNECTION);
    assert_eq!(sent["message_thread_id"], THREAD);
    assert_eq!(sent["text"], "раздва");
}

#[tokio::test(start_paused = true)]
async fn a_streamed_answer_in_a_direct_messages_chat_keeps_its_topic() {
    let (bot, journal) = bot(plain_responses());
    Ctx::new(bot, direct_messages())
        .answer_streaming(text_chunks())
        .await
        .unwrap();
    let requests = requests(&journal);
    let draft = body(&requests, "sendMessageDraft");
    assert_eq!(draft.get("direct_messages_topic_id"), None, "{draft}");
    assert_eq!(draft.get("message_thread_id"), None, "{draft}");
    let sent = body(&requests, "sendMessage");
    assert_eq!(sent["direct_messages_topic_id"], TOPIC);
    assert_eq!(sent.get("business_connection_id"), None, "{sent}");
}

#[tokio::test(start_paused = true)]
async fn an_ordinary_chat_is_streamed_without_a_connection_or_a_topic() {
    let (bot, journal) = bot(plain_responses());
    Ctx::new(bot, ordinary())
        .answer_streaming(text_chunks())
        .await
        .unwrap();
    for (method, body) in requests(&journal) {
        assert_eq!(body["chat_id"], 7, "{method}");
        assert_eq!(body.get("business_connection_id"), None, "{method}");
        assert_eq!(body.get("direct_messages_topic_id"), None, "{method}");
        assert_eq!(body.get("message_thread_id"), None, "{method}");
    }
}

#[tokio::test(start_paused = true)]
async fn a_streamed_rich_business_answer_keeps_its_connection_and_thread() {
    let (bot, journal) = bot(rich_responses());
    Ctx::new(bot, business())
        .answer_streaming(text_chunks())
        .rich_markdown()
        .await
        .unwrap();
    let requests = requests(&journal);
    let draft = body(&requests, "sendRichMessageDraft");
    assert_eq!(draft["message_thread_id"], THREAD);
    assert_eq!(draft.get("business_connection_id"), None, "{draft}");
    let sent = body(&requests, "sendRichMessage");
    assert_eq!(sent["business_connection_id"], CONNECTION);
    assert_eq!(sent["message_thread_id"], THREAD);
    assert_eq!(sent["rich_message"], json!({"markdown": "раздва"}));
}

#[tokio::test(start_paused = true)]
async fn a_streamed_rich_answer_in_a_direct_messages_chat_keeps_its_topic() {
    let (bot, journal) = bot(rich_responses());
    Ctx::new(bot, direct_messages())
        .answer_streaming(text_chunks())
        .rich_html()
        .await
        .unwrap();
    let requests = requests(&journal);
    let draft = body(&requests, "sendRichMessageDraft");
    assert_eq!(draft.get("direct_messages_topic_id"), None, "{draft}");
    let sent = body(&requests, "sendRichMessage");
    assert_eq!(sent["direct_messages_topic_id"], TOPIC);
}
