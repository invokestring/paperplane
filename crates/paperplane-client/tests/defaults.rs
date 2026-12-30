use std::future::Future;
use std::sync::{Arc, Mutex};

use paperplane_client::{
    AnswerCallbackQuery, Bot, Defaults, GetMe, HttpBody, HttpRequest, HttpResponse, Method,
    SendMessage, SendPhoto, SendPoll, Transport, TransportFuture,
};
use paperplane_types::{
    ChatId, FormattedText, Html, InputFile, InputPollOption, LinkPreview, LinkPreviewOptions,
    MarkdownV2, MessageEntity, ParseMode,
};
use serde::Serialize;
use serde_json::{Value, json};

fn defaults() -> Defaults {
    Defaults::new()
        .parse_mode(ParseMode::Html)
        .link_preview(LinkPreview::disabled())
        .protect_content(true)
        .allow_paid_broadcast(true)
        .disable_notification(true)
}

fn json_body(method: &impl Method, defaults: &Defaults) -> Value {
    let body = method.prepare_with_defaults(defaults).unwrap();
    serde_json::from_slice(body.as_json().unwrap()).unwrap()
}

#[test]
fn empty_defaults_preserve_payloads_and_both_link_preview_spellings_mean_the_same_option() {
    assert_eq!(Defaults::new(), Defaults::default());
    assert_eq!(
        Defaults::new().link_preview(LinkPreview::disabled()),
        Defaults::new().link_preview_options(LinkPreviewOptions::new().is_disabled(true))
    );
    assert_eq!(
        json_body(
            &SendMessage::new("hello").chat_id(ChatId(42)),
            &Defaults::new()
        ),
        json!({"chat_id":42,"text":"hello"})
    );
    assert_eq!(
        Defaults::new().parse_mode("HTML").parse_mode,
        Some(ParseMode::Html)
    );
}

#[test]
fn all_supported_defaults_fill_only_missing_parameters() {
    let payload = SendMessage::new("hello").chat_id(ChatId(42));
    assert_eq!(
        json_body(&payload, &defaults()),
        json!({
            "chat_id":42,"text":"hello","parse_mode":"HTML",
            "link_preview_options":{"is_disabled":true},
            "protect_content":true,"allow_paid_broadcast":true,"disable_notification":true
        })
    );
    assert!(payload.parse_mode.is_none());
    assert!(payload.protect_content.is_none());
    assert!(payload.link_preview_options.is_none());
    let configured = Defaults::new()
        .protect_content(false)
        .allow_paid_broadcast(false)
        .disable_notification(false);
    assert_eq!(
        json_body(&payload, &configured),
        json!({
            "chat_id":42,"text":"hello","protect_content":false,
            "allow_paid_broadcast":false,"disable_notification":false
        })
    );
}

#[test]
fn explicit_false_markup_and_partial_preview_options_override_whole_defaults() {
    let payload = SendMessage::new(MarkdownV2("*hello*"))
        .chat_id(ChatId(42))
        .protect_content(false)
        .allow_paid_broadcast(false)
        .disable_notification(false)
        .link_preview_options(LinkPreviewOptions::new().is_disabled(false));
    let configured = defaults().link_preview_options(
        LinkPreviewOptions::new()
            .is_disabled(true)
            .url("https://example.com/default"),
    );
    assert_eq!(
        json_body(&payload, &configured),
        json!({
            "chat_id":42,"text":"*hello*","parse_mode":"MarkdownV2",
            "link_preview_options":{"is_disabled":false},
            "protect_content":false,"allow_paid_broadcast":false,"disable_notification":false
        })
    );
}

#[test]
fn entities_including_an_explicit_empty_list_exclude_default_parse_mode() {
    for entities in [vec![], vec![MessageEntity::new("bold", 0, 5)]] {
        let payload = SendMessage::new(FormattedText::with_entities("hello", entities.clone()))
            .chat_id(ChatId(42));
        let body = json_body(&payload, &defaults());
        assert!(body.get("parse_mode").is_none());
        assert_eq!(body["entities"], serde_json::to_value(entities).unwrap());
    }
}

#[test]
fn prefixed_poll_modes_apply_only_to_present_text_without_its_own_format() {
    let payload = SendPoll::new(ChatId(42), "question", [InputPollOption::new("yes")])
        .explanation(Html("<b>explanation</b>"));
    let body = json_body(&payload, &Defaults::new().parse_mode(ParseMode::MarkdownV2));
    assert_eq!(body["question_parse_mode"], "MarkdownV2");
    assert_eq!(body["explanation_parse_mode"], "HTML");
    assert!(body.get("description_parse_mode").is_none());
    let body = json_body(
        &payload.description(FormattedText::with_entities("description", [])),
        &defaults(),
    );
    assert!(body.get("description_parse_mode").is_none());
    assert_eq!(body["description_entities"], json!([]));
}

#[test]
fn unsupported_methods_receive_no_extra_fields() {
    assert_eq!(json_body(&GetMe::new(), &defaults()), json!({}));
    assert_eq!(
        json_body(&AnswerCallbackQuery::new("query"), &defaults()),
        json!({"callback_query_id":"query"})
    );
}

#[test]
fn multipart_uses_defaults_without_consuming_the_original_upload_or_inventing_caption_markup() {
    let payload = SendPhoto::new(InputFile::bytes("photo.bin", vec![1, 2, 3])).chat_id(ChatId(42));
    let HttpBody::Multipart(form) = payload.prepare_with_defaults(&defaults()).unwrap() else {
        panic!("expected multipart")
    };
    assert!(
        form.fields
            .iter()
            .any(|(name, value)| name == "protect_content" && value == "true")
    );
    assert!(
        !form
            .fields
            .iter()
            .any(|(name, _)| name == "parse_mode" || name == "link_preview_options")
    );
    let captioned = payload.clone().caption("plain");
    let HttpBody::Multipart(form) = captioned.prepare_with_defaults(&defaults()).unwrap() else {
        panic!("expected multipart")
    };
    assert!(
        form.fields
            .iter()
            .any(|(name, value)| name == "parse_mode" && value == "HTML")
    );
    assert_eq!(form.files.len(), 1);
    assert!(matches!(payload.photo, InputFile::Upload { .. }));
    assert!(payload.protect_content.is_none());
}

type Journal = Arc<Mutex<Vec<HttpRequest>>>;

#[derive(Debug)]
struct RecordingTransport(Journal);

impl Transport for RecordingTransport {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        self.0.lock().unwrap().push(request);
        Box::pin(async {
            Ok(HttpResponse { status:200, body:br#"{"ok":true,"result":{"message_id":1,"date":1,"chat":{"id":42,"type":"private"}}}"#.to_vec() })
        })
    }
}

fn bot() -> (Bot, Journal) {
    let journal = Journal::default();
    let bot = Bot::with_transport(
        "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw".parse().unwrap(),
        RecordingTransport(Arc::clone(&journal)),
    )
    .defaults(defaults())
    .build();
    (bot, journal)
}

#[tokio::test]
async fn bot_builder_applies_defaults_at_preparation_and_request_payload_remains_raw() {
    let (bot, journal) = bot();
    let request = bot.send_message(ChatId(42), "hello");
    assert!(request.payload().protect_content.is_none());
    request.clone().await.unwrap();
    assert!(request.into_payload().protect_content.is_none());
    let journal = journal.lock().unwrap();
    assert_eq!(journal.len(), 1);
    let body: Value = serde_json::from_slice(journal[0].body.as_json().unwrap()).unwrap();
    assert_eq!(body["protect_content"], true);
    assert_eq!(body["parse_mode"], "HTML");
}

#[derive(Serialize)]
struct BorrowedMethod<'a> {
    text: &'a str,
}

impl Method for BorrowedMethod<'_> {
    const NAME: &'static str = "sendMessage";
    type Response = Value;
}

#[tokio::test]
async fn custom_borrowed_methods_keep_their_json_contract_and_owned_sendable_future() {
    fn sendable<T: Future + Send + 'static>(future: T) -> T {
        future
    }

    let (bot, journal) = bot();
    let future = {
        let text = String::from("borrowed");
        bot.execute(&BorrowedMethod { text: &text })
    };
    sendable(future).await.unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(journal.lock().unwrap()[0].body.as_json().unwrap())
            .unwrap(),
        json!({"text":"borrowed"})
    );
}

#[test]
fn album_captions_inherit_the_mode_without_overwriting_nested_formatting() {
    use paperplane_client::SendMediaGroup;
    use paperplane_types::InputMediaPhoto;

    let payload = SendMediaGroup::new(
        ChatId(42),
        [
            InputMediaPhoto::new("plain").caption("plain"),
            InputMediaPhoto::new("markdown").caption(MarkdownV2("*markdown*")),
            InputMediaPhoto::new("entities").caption(FormattedText::with_entities("entities", [])),
            InputMediaPhoto::new("absent"),
        ],
    );
    let body = json_body(&payload, &Defaults::new().parse_mode(ParseMode::Html));
    assert_eq!(body["media"][0]["parse_mode"], "HTML");
    assert_eq!(body["media"][1]["parse_mode"], "MarkdownV2");
    assert!(body["media"][2].get("parse_mode").is_none());
    assert_eq!(body["media"][2]["caption_entities"], json!([]));
    assert!(body["media"][3].get("parse_mode").is_none());
    assert!(
        !serde_json::to_value(&payload).unwrap()["media"][0]
            .as_object()
            .unwrap()
            .contains_key("parse_mode")
    );
}

#[test]
fn inline_text_inherits_mode_and_preview_while_unknown_content_remains_opaque() {
    use paperplane_client::AnswerInlineQuery;
    use paperplane_types::{
        InlineQueryResultArticle, InputMessageContent, InputTextMessageContent,
    };

    let unknown = json!({"message_text":"opaque","future":true});
    let payload = AnswerInlineQuery::new(
        "query",
        [
            InlineQueryResultArticle::new("known", "known", InputTextMessageContent::new("hello")),
            InlineQueryResultArticle::new(
                "unknown",
                "unknown",
                InputMessageContent::Unknown(unknown.clone()),
            ),
        ],
    );
    let body = json_body(&payload, &defaults());
    assert_eq!(
        body["results"][0]["input_message_content"],
        json!({
            "message_text":"hello","parse_mode":"HTML","link_preview_options":{"is_disabled":true}
        })
    );
    assert_eq!(body["results"][1]["input_message_content"], unknown);
    assert!(body.get("protect_content").is_none());
}

#[test]
fn nested_quotes_checklist_titles_tasks_and_poll_options_inherit_their_own_modes() {
    use paperplane_client::SendChecklist;
    use paperplane_types::{InputChecklist, InputChecklistTask, ReplyParameters};

    let configured = Defaults::new().parse_mode(ParseMode::MarkdownV2);
    let message = SendMessage::new(Html("<b>hello</b>"))
        .chat_id(ChatId(42))
        .reply_parameters(ReplyParameters::new().message_id(1).quote("quoted"));
    let body = json_body(&message, &configured);
    assert_eq!(body["parse_mode"], "HTML");
    assert_eq!(body["reply_parameters"]["quote_parse_mode"], "MarkdownV2");
    let checklist = SendChecklist::new(
        "business",
        ChatId(42),
        InputChecklist::new("title", [InputChecklistTask::new(1, "task")]),
    );
    let body = json_body(&checklist, &configured);
    assert_eq!(body["checklist"]["parse_mode"], "MarkdownV2");
    assert_eq!(body["checklist"]["tasks"][0]["parse_mode"], "MarkdownV2");
    let poll = SendPoll::new(
        ChatId(42),
        "question",
        [
            InputPollOption::new("plain"),
            InputPollOption::new(Html("<i>html</i>")),
        ],
    );
    let body = json_body(&poll, &configured);
    assert_eq!(body["options"][0]["text_parse_mode"], "MarkdownV2");
    assert_eq!(body["options"][1]["text_parse_mode"], "HTML");
}

#[test]
fn nested_modes_are_applied_before_multipart_without_touching_original_media() {
    use paperplane_client::SendMediaGroup;
    use paperplane_types::InputMediaPhoto;

    let payload = SendMediaGroup::new(
        ChatId(42),
        [InputMediaPhoto::new(InputFile::bytes("photo.bin", vec![1, 2, 3])).caption("plain")],
    );
    let HttpBody::Multipart(form) = payload
        .prepare_with_defaults(&Defaults::new().parse_mode(ParseMode::Html))
        .unwrap()
    else {
        panic!("expected multipart")
    };
    assert_eq!(form.files.len(), 1);
    let media: Value = serde_json::from_str(
        &form
            .fields
            .iter()
            .find(|(name, _)| name == "media")
            .unwrap()
            .1,
    )
    .unwrap();
    assert_eq!(media[0]["parse_mode"], "HTML");
    assert!(media[0]["media"].as_str().unwrap().starts_with("attach://"));
    let paperplane_client::SendMediaGroupMedia::InputMediaPhoto(photo) = &payload.media[0] else {
        panic!("expected photo")
    };
    assert!(photo.parse_mode.is_none());
    assert!(matches!(photo.media, InputFile::Upload { .. }));
}

#[test]
fn rich_media_and_recursive_document_blocks_receive_defaults_through_both_union_kinds() {
    use paperplane_client::SendRichMessage;
    use paperplane_types::{
        InputMediaDocument, InputMediaPhoto, InputRichBlock, InputRichBlockBlockQuotation,
        InputRichBlockDocument, InputRichMessage, InputRichMessageMedia,
    };

    let mut block: InputRichBlock =
        InputRichBlockDocument::new(InputMediaDocument::new("document-id").caption("deep")).into();
    for _ in 0..40 {
        block = InputRichBlockBlockQuotation::new([block]).into();
    }
    let payload = SendRichMessage::new(InputRichMessage::new().blocks([block]).media([
        InputRichMessageMedia::new("asset", InputMediaPhoto::new("photo-id").caption("asset")),
    ]))
    .chat_id(ChatId(42));
    let body = json_body(&payload, &Defaults::new().parse_mode(ParseMode::Html));
    let mut block = &body["rich_message"]["blocks"][0];
    for _ in 0..40 {
        block = &block["blocks"][0];
    }
    assert_eq!(block["document"]["parse_mode"], "HTML");
    assert_eq!(
        body["rich_message"]["media"][0]["media"]["parse_mode"],
        "HTML"
    );
}
