use paperplane_client::{
    Bot, CopyMessage, EditMessageText, SendGift, SendMessage, SendMessageDraft, SendPhoto,
    SendPoll, Transport, TransportFuture,
};
use paperplane_types::{
    ChatId, FormattedText, Html, InputChecklist, InputChecklistTask, InputMediaPhoto,
    InputPollOption, InputTextMessageContent, MarkdownV2, MessageEntity, ReplyParameters, UserId,
};
use serde_json::json;

fn bold(text: &str) -> FormattedText {
    FormattedText::with_entities(text, [MessageEntity::new("bold", 0, 5)])
}

#[test]
fn method_constructors_accept_formatted_text_and_keep_the_original_wire_fields() {
    assert_eq!(
        serde_json::to_value(SendMessage::new(Html("<b>hello</b>")).chat_id(ChatId(1))).unwrap(),
        json!({"chat_id":1,"text":"<b>hello</b>","parse_mode":"HTML"})
    );
    assert_eq!(
        serde_json::to_value(SendMessage::new(bold("hello")).chat_id(ChatId(1))).unwrap(),
        json!({"chat_id":1,"text":"hello","entities":[{"type":"bold","offset":0,"length":5}]})
    );
}

#[test]
fn replacing_text_clears_the_previous_mode_and_entities_in_every_direction() {
    let message = SendMessage::new(Html("<b>hello</b>"))
        .chat_id(ChatId(1))
        .text(bold("hello"));
    assert!(message.parse_mode.is_none());
    assert_eq!(message.entities.as_ref().unwrap().len(), 1);
    let message = message.text(MarkdownV2("*hello*"));
    assert!(message.entities.is_none());
    assert_eq!(message.parse_mode.as_ref().unwrap().as_ref(), "MarkdownV2");
    let message = message.text("plain");
    assert!(message.parse_mode.is_none());
    assert!(message.entities.is_none());
    let explicit = message.text(FormattedText::with_entities("plain", []));
    assert_eq!(explicit.entities, Some(vec![]));
}

#[test]
fn optional_captions_edit_text_and_drafts_apply_formatting_together() {
    let photo = SendPhoto::new("photo")
        .chat_id(ChatId(1))
        .caption(MarkdownV2("*caption*"));
    assert_eq!(
        serde_json::to_value(photo).unwrap(),
        json!({"chat_id":1,"photo":"photo","caption":"*caption*","parse_mode":"MarkdownV2"})
    );
    let copy = CopyMessage::new(ChatId(1), ChatId(2), 3).caption(bold("hello"));
    assert!(copy.parse_mode.is_none());
    assert_eq!(copy.caption_entities.unwrap().len(), 1);
    let edit = EditMessageText::new().text(Html("<i>edit</i>"));
    assert_eq!(edit.parse_mode.unwrap().as_ref(), "HTML");
    let draft = SendMessageDraft::new(ChatId(1), 2).text(bold("hello"));
    assert_eq!(draft.entities.unwrap().len(), 1);
}

#[test]
fn poll_question_explanation_and_description_keep_independent_formats() {
    let poll = SendPoll::new(
        ChatId(1),
        Html("<b>question</b>"),
        [InputPollOption::new("yes")],
    )
    .explanation(bold("hello"))
    .description(MarkdownV2("*description*"));
    assert_eq!(poll.question_parse_mode.unwrap().as_ref(), "HTML");
    assert!(poll.question_entities.is_none());
    assert!(poll.explanation_parse_mode.is_none());
    assert_eq!(poll.explanation_entities.unwrap().len(), 1);
    assert_eq!(poll.description_parse_mode.unwrap().as_ref(), "MarkdownV2");
    assert!(poll.description_entities.is_none());
}

#[test]
fn prefixed_gift_and_quote_fields_use_the_same_formatted_text_conversion() {
    let gift = SendGift::new("gift")
        .user_id(UserId(1))
        .text(Html("<b>gift</b>"));
    assert_eq!(gift.text_parse_mode.unwrap().as_ref(), "HTML");
    let quote = ReplyParameters::new().message_id(1).quote(bold("hello"));
    assert!(quote.quote_parse_mode.is_none());
    assert_eq!(quote.quote_entities.unwrap().len(), 1);
}

#[test]
fn outgoing_media_checklists_poll_options_and_inline_text_accept_formatting() {
    let media = InputMediaPhoto::new("photo").caption(Html("<b>caption</b>"));
    assert_eq!(media.parse_mode.unwrap().as_ref(), "HTML");
    let option = InputPollOption::new(MarkdownV2("*yes*"));
    assert_eq!(option.text_parse_mode.unwrap().as_ref(), "MarkdownV2");
    let list = InputChecklist::new(
        Html("<b>title</b>"),
        [InputChecklistTask::new(1, bold("hello"))],
    );
    assert_eq!(list.parse_mode.unwrap().as_ref(), "HTML");
    assert_eq!(list.tasks[0].text_entities.as_ref().unwrap().len(), 1);
    let inline = InputTextMessageContent::new(bold("hello"));
    assert_eq!(inline.entities.as_ref().unwrap().len(), 1);
    assert!(inline.parse_mode.is_none());
    let plain = inline.message_text("plain");
    assert!(plain.entities.is_none());
}

#[derive(Debug)]
struct IdleTransport;

impl Transport for IdleTransport {
    fn send(&self, _: paperplane_client::HttpRequest) -> TransportFuture<'_> {
        panic!("a request that was not awaited must not contact the transport")
    }
}

#[test]
fn bot_shortcuts_and_request_setters_accept_the_same_formatted_arguments() {
    let bot = Bot::with_transport(
        "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw".parse().unwrap(),
        IdleTransport,
    )
    .build();
    let request = bot.send_message(ChatId(1), Html("<b>hello</b>"));
    assert_eq!(
        request.payload().parse_mode.as_ref().unwrap().as_ref(),
        "HTML"
    );
    let request = request.text(bold("hello"));
    assert!(request.payload().parse_mode.is_none());
    assert_eq!(request.payload().entities.as_ref().unwrap().len(), 1);
    let request = bot
        .send_photo(ChatId(1), "photo")
        .caption(MarkdownV2("*caption*"));
    assert_eq!(
        request.payload().parse_mode.as_ref().unwrap().as_ref(),
        "MarkdownV2"
    );
}
