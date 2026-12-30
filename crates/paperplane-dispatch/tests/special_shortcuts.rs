use paperplane_client::{Bot, Method, Request, Retry};
use paperplane_dispatch::{Ctx, Rejection};
use paperplane_test::{MockResponse, MockTransport};
use paperplane_types::{
    CallbackQuery, Html, InlineQueryResultArticle, InputChecklist, InputChecklistTask, InputFile,
    InputMediaPhoto, InputRichMessage, InputTextMessageContent, Message, UserId,
};
use serde_json::{Value, json};

fn bot(responses: Vec<MockResponse>) -> (Bot, MockTransport) {
    let transport = MockTransport::new(responses);
    let bot = Bot::with_transport(
        "42:special-shortcuts-secret".parse().unwrap(),
        transport.clone(),
    )
    .retry(Retry::disabled())
    .build();
    (bot, transport)
}

fn message() -> Message {
    serde_json::from_value(message_json()).unwrap()
}

fn message_json() -> Value {
    json!({
        "message_id":71,"date":1,"chat":{"id":-10042,"type":"supergroup"},
        "from":{"id":5,"is_bot":false,"first_name":"sender"},
        "message_thread_id":19,"business_connection_id":"business",
        "direct_messages_topic":{"topic_id":23},"guest_query_id":"guest",
        "ephemeral_message_id":81,"text":"incoming"
    })
}

fn callback(bot: &Bot, message: Option<&Value>, inline: Option<&str>) -> Ctx<CallbackQuery> {
    Ctx::new(
        bot.clone(),
        serde_json::from_value(json!({
            "id":"callback","from":{"id":9,"is_bot":false,"first_name":"clicker"},
            "chat_instance":"instance","message":message,"inline_message_id":inline
        }))
        .unwrap(),
    )
}

fn checklist() -> InputChecklist {
    InputChecklist::new("tasks", [InputChecklistTask::new(1, "first")])
}

fn guest_result() -> InlineQueryResultArticle {
    InlineQueryResultArticle::new(
        "result",
        "title",
        InputTextMessageContent::new("guest answer"),
    )
}

fn payload<M: Method + serde::Serialize>(request: &Request<M>) -> Value {
    serde_json::to_value(request.payload()).unwrap()
}

fn assert_missing<T: std::fmt::Debug>(result: Result<T, Rejection>, expected: &str) {
    let error = result.unwrap_err();
    assert!(
        matches!(error, Rejection::MissingField { field } if field == expected),
        "expected missing {expected}, got {error:?}"
    );
}

#[test]
fn checklist_operations_bind_business_and_message_without_unsupported_topics() {
    let (bot, transport) = bot(vec![]);
    let context = Ctx::new(bot.clone(), message());
    let mut expected = json!({
        "business_connection_id":"business","chat_id":-10042,
        "checklist":{"title":"tasks","tasks":[{"id":1,"text":"first"}]}
    });
    assert_eq!(
        payload(&context.answer_checklist(checklist()).unwrap()),
        expected
    );
    expected["reply_parameters"] = json!({"message_id":71});
    assert_eq!(
        payload(&context.reply_checklist(checklist()).unwrap()),
        expected
    );
    expected.as_object_mut().unwrap().remove("reply_parameters");
    expected["message_id"] = json!(71);
    assert_eq!(
        payload(&context.edit_checklist(checklist()).unwrap()),
        expected
    );
    let query = callback(&bot, Some(&message_json()), None);
    assert_eq!(
        payload(&query.edit_checklist(checklist()).unwrap()),
        expected
    );
    assert_eq!(transport.journal().snapshot().unwrap(), []);
}

#[test]
fn checklist_operations_reject_missing_business_connection() {
    let (bot, transport) = bot(vec![]);
    let mut value = message();
    value.business_connection_id = None;
    let context = Ctx::new(bot.clone(), value);
    assert_missing(
        context.answer_checklist(checklist()),
        "Message.business_connection_id",
    );
    assert_missing(
        context.reply_checklist(checklist()),
        "Message.business_connection_id",
    );
    assert_missing(
        context.edit_checklist(checklist()),
        "Message.business_connection_id",
    );
    let mut value = message_json();
    value
        .as_object_mut()
        .unwrap()
        .remove("business_connection_id");
    assert_missing(
        callback(&bot, Some(&value), None).edit_checklist(checklist()),
        "CallbackQuery.message.business_connection_id",
    );
    assert_eq!(transport.journal().snapshot().unwrap(), []);
}

#[test]
fn guest_answer_uses_only_the_guest_query_and_retains_client_setters() {
    let (bot, _) = bot(vec![]);
    let context = Ctx::new(bot, message());
    let request = context
        .answer_guest(guest_result())
        .unwrap()
        .guest_query_id("override");
    assert_eq!(
        payload(&request),
        json!({
            "guest_query_id":"override",
            "result":{"type":"article","id":"result","title":"title",
                "input_message_content":{"message_text":"guest answer"}}
        })
    );
}

#[test]
fn guest_answer_rejects_an_ordinary_message() {
    let (bot, transport) = bot(vec![]);
    let mut value = message();
    value.guest_query_id = None;
    assert_missing(
        Ctx::new(bot, value).answer_guest(guest_result()),
        "Message.guest_query_id",
    );
    assert_eq!(transport.journal().snapshot().unwrap(), []);
}

#[test]
fn ephemeral_answer_uses_the_sender_and_preserves_location_and_formatted_text() {
    let (bot, transport) = bot(vec![]);
    let context = Ctx::new(bot, message());
    assert_eq!(
        payload(&context.answer_ephemeral(Html("<b>private</b>")).unwrap()),
        json!({
            "chat_id":-10042,"business_connection_id":"business","message_thread_id":19,
            "direct_messages_topic_id":23,"text":"<b>private</b>","parse_mode":"HTML",
            "ephemeral_message_parameters":{"receiver_user_id":5}
        })
    );
    assert_eq!(transport.journal().snapshot().unwrap(), []);
}

#[test]
fn callback_ephemeral_answer_uses_the_clicker_and_the_query_id() {
    let (bot, _) = bot(vec![]);
    let query = callback(&bot, Some(&message_json()), None);
    assert_eq!(
        payload(&query.answer_ephemeral("private").unwrap()),
        json!({
            "chat_id":-10042,"business_connection_id":"business","message_thread_id":19,
            "direct_messages_topic_id":23,"text":"private",
            "ephemeral_message_parameters":{"receiver_user_id":9,"callback_query_id":"callback"}
        })
    );
}

#[test]
fn ephemeral_answer_rejects_a_message_without_sender() {
    let (bot, transport) = bot(vec![]);
    let mut value = message();
    value.r#from = None;
    assert_missing(
        Ctx::new(bot, value).answer_ephemeral("private"),
        "Message.from.id",
    );
    assert_eq!(transport.journal().snapshot().unwrap(), []);
}

#[test]
fn callback_ephemeral_answer_can_use_an_inaccessible_chat() {
    let (bot, _) = bot(vec![]);
    let query = callback(
        &bot,
        Some(&json!({
            "message_id":71,"date":0,"chat":{"id":-10042,"type":"supergroup"}
        })),
        None,
    );
    assert_eq!(
        payload(&query.answer_ephemeral("private").unwrap()),
        json!({
            "chat_id":-10042,"text":"private",
            "ephemeral_message_parameters":{"receiver_user_id":9,"callback_query_id":"callback"}
        })
    );
}

#[test]
fn ephemeral_media_and_rich_answers_keep_their_typed_payloads() {
    let (bot, _) = bot(vec![]);
    let context = Ctx::new(bot.clone(), message());
    let query = callback(&bot, Some(&message_json()), None);
    for value in [
        payload(&context.answer_ephemeral_photo("photo").unwrap()),
        payload(&query.answer_ephemeral_photo("photo").unwrap()),
    ] {
        assert_eq!(value["photo"], "photo");
        assert!(value.get("reply_parameters").is_none());
    }
    assert_eq!(
        payload(
            &context
                .answer_ephemeral_rich_message(InputRichMessage::new().html("<b>rich</b>"))
                .unwrap()
        )["rich_message"],
        json!({"html":"<b>rich</b>"})
    );
}

macro_rules! ephemeral_send_test {
    ($test:ident, $method:ident, $content:expr, $($argument:expr),* $(,)?) => {
        #[test]
        fn $test() {
            let (bot, _) = bot(vec![]);
            let context = Ctx::new(bot.clone(), message());
            let query = callback(&bot, Some(&message_json()), None);
            for (value, receiver, callback_id) in [
                (payload(&context.$method($($argument),*).unwrap()), 5, None),
                (payload(&query.$method($($argument),*).unwrap()), 9, Some("callback")),
            ] {
                let mut expected = json!({
                    "chat_id":-10042,"business_connection_id":"business",
                    "message_thread_id":19,"direct_messages_topic_id":23,
                    "ephemeral_message_parameters":{"receiver_user_id":receiver}
                });
                if let Some(id) = callback_id {
                    expected["ephemeral_message_parameters"]["callback_query_id"] = json!(id);
                }
                expected.as_object_mut().unwrap().extend($content.as_object().unwrap().clone());
                assert_eq!(value, expected);
            }
            let inline = callback(&bot, None, Some("inline"));
            let mut expected = $content;
            expected["ephemeral_message_parameters"] = json!({"callback_query_id":"callback"});
            assert_eq!(payload(&inline.$method($($argument),*).unwrap()), expected);
        }
    };
}

ephemeral_send_test!(
    ephemeral_text_targets_both_event_kinds,
    answer_ephemeral,
    json!({"text":"private"}),
    "private"
);
ephemeral_send_test!(
    ephemeral_photo_targets_both_event_kinds,
    answer_ephemeral_photo,
    json!({"photo":"photo"}),
    "photo"
);
ephemeral_send_test!(
    ephemeral_live_photo_targets_both_event_kinds,
    answer_ephemeral_live_photo,
    json!({"live_photo":"live","photo":"still"}),
    "live",
    "still"
);
ephemeral_send_test!(
    ephemeral_audio_targets_both_event_kinds,
    answer_ephemeral_audio,
    json!({"audio":"audio"}),
    "audio"
);
ephemeral_send_test!(
    ephemeral_document_targets_both_event_kinds,
    answer_ephemeral_document,
    json!({"document":"document"}),
    "document"
);
ephemeral_send_test!(
    ephemeral_video_targets_both_event_kinds,
    answer_ephemeral_video,
    json!({"video":"video"}),
    "video"
);
ephemeral_send_test!(
    ephemeral_animation_targets_both_event_kinds,
    answer_ephemeral_animation,
    json!({"animation":"animation"}),
    "animation"
);
ephemeral_send_test!(
    ephemeral_voice_targets_both_event_kinds,
    answer_ephemeral_voice,
    json!({"voice":"voice"}),
    "voice"
);
ephemeral_send_test!(
    ephemeral_video_note_targets_both_event_kinds,
    answer_ephemeral_video_note,
    json!({"video_note":"note"}),
    "note"
);
ephemeral_send_test!(
    ephemeral_location_targets_both_event_kinds,
    answer_ephemeral_location,
    json!({"latitude":12.5,"longitude":-45.5}),
    12.5,
    -45.5
);
ephemeral_send_test!(
    ephemeral_venue_targets_both_event_kinds,
    answer_ephemeral_venue,
    json!({"latitude":12.5,"longitude":-45.5,"title":"venue","address":"address"}),
    12.5,
    -45.5,
    "venue",
    "address"
);
ephemeral_send_test!(
    ephemeral_contact_targets_both_event_kinds,
    answer_ephemeral_contact,
    json!({"phone_number":"+12345","first_name":"name"}),
    "+12345",
    "name"
);
ephemeral_send_test!(
    ephemeral_sticker_targets_both_event_kinds,
    answer_ephemeral_sticker,
    json!({"sticker":"sticker"}),
    "sticker"
);
ephemeral_send_test!(
    ephemeral_rich_message_targets_both_event_kinds,
    answer_ephemeral_rich_message,
    json!({"rich_message":{"html":"rich"}}),
    InputRichMessage::new().html("rich")
);

#[test]
fn ephemeral_send_without_optional_location_preserves_explicit_receiver_overrides() {
    use paperplane_types::EphemeralMessageParameters;

    let (bot, _) = bot(vec![]);
    let mut value = message();
    value.business_connection_id = None;
    value.message_thread_id = None;
    value.direct_messages_topic = None;
    let context = Ctx::new(bot, value);
    assert_eq!(
        payload(
            &context
                .answer_ephemeral("private")
                .unwrap()
                .ephemeral_message_parameters(
                    EphemeralMessageParameters::new().receiver_user_id(UserId(10))
                )
        ),
        json!({
            "chat_id":-10042,"text":"private","ephemeral_message_parameters":{"receiver_user_id":10}
        })
    );
}

#[test]
fn callbacks_from_ordinary_or_inaccessible_messages_cannot_edit_or_delete_ephemeral_messages() {
    let (bot, transport) = bot(vec![]);
    for date in [0, 1] {
        let mut value = message_json();
        value
            .as_object_mut()
            .unwrap()
            .remove("ephemeral_message_id");
        value["date"] = json!(date);
        let query = callback(&bot, Some(&value), None);
        assert_missing(
            query.edit_ephemeral_text("edit"),
            "CallbackQuery.message.ephemeral_message_id",
        );
        assert_missing(
            query.delete_ephemeral(),
            "CallbackQuery.message.ephemeral_message_id",
        );
    }
    assert_eq!(transport.journal().snapshot().unwrap(), []);
}

#[tokio::test]
async fn ephemeral_photo_answers_upload_files_and_keep_the_receiver_in_a_form_field() {
    use paperplane_client::{HttpBody, SendPhoto};
    use paperplane_test::RecordedRequest;

    let (bot, transport) = bot(vec![MockResponse::ok::<SendPhoto>(&message()).unwrap()]);
    let query = callback(&bot, Some(&message_json()), None);
    let sent = query
        .answer_ephemeral_photo(InputFile::bytes("private.png", vec![1, 2, 3]))
        .unwrap()
        .await
        .unwrap();
    assert_eq!(sent.ephemeral_message_id, Some(81));
    let requests = transport.journal().snapshot().unwrap();
    let RecordedRequest::Api {
        method,
        body: HttpBody::Multipart(form),
    } = &requests[0]
    else {
        panic!("expected ephemeral multipart upload")
    };
    assert_eq!(*method, "sendPhoto");
    assert_eq!(form.files.len(), 1);
    let fields: std::collections::BTreeMap<_, _> = form.fields.iter().cloned().collect();
    assert_eq!(fields["photo"], format!("attach://{}", form.files[0].name));
    assert_eq!(
        serde_json::from_str::<Value>(&fields["ephemeral_message_parameters"]).unwrap(),
        json!({
            "receiver_user_id":9,"callback_query_id":"callback"
        })
    );
    assert_eq!(fields["message_thread_id"], "19");
    assert_eq!(fields["direct_messages_topic_id"], "23");
    assert_eq!(fields["business_connection_id"], "business");
    transport.assert_finished();
}

#[test]
fn ephemeral_message_edits_take_the_receiver_explicitly() {
    let (bot, _) = bot(vec![]);
    let context = Ctx::new(bot, message());
    for (value, content) in [
        (
            payload(
                &context
                    .edit_ephemeral_text(UserId(9), Html("<b>edit</b>"))
                    .unwrap(),
            ),
            json!({"text":"<b>edit</b>","parse_mode":"HTML"}),
        ),
        (
            payload(&context.edit_ephemeral_caption(UserId(9), "").unwrap()),
            json!({"caption":""}),
        ),
        (
            payload(
                &context
                    .edit_ephemeral_media(UserId(9), InputMediaPhoto::new("photo"))
                    .unwrap(),
            ),
            json!({"media":{"type":"photo","media":"photo"}}),
        ),
        (
            payload(&context.edit_ephemeral_reply_markup(UserId(9)).unwrap()),
            json!({}),
        ),
    ] {
        let mut expected = json!({"chat_id":-10042,"receiver_user_id":9,"ephemeral_message_id":81});
        expected
            .as_object_mut()
            .unwrap()
            .extend(content.as_object().unwrap().clone());
        assert_eq!(value, expected);
    }
}

#[test]
fn ephemeral_callback_edits_take_the_receiver_from_the_callback() {
    let (bot, _) = bot(vec![]);
    let query = callback(&bot, Some(&message_json()), None);
    for (value, content) in [
        (
            payload(&query.edit_ephemeral_text("edited").unwrap()),
            json!({"text":"edited"}),
        ),
        (
            payload(
                &query
                    .edit_ephemeral_caption(Html("<i>caption</i>"))
                    .unwrap(),
            ),
            json!({"caption":"<i>caption</i>","parse_mode":"HTML"}),
        ),
        (
            payload(
                &query
                    .edit_ephemeral_media(InputMediaPhoto::new("photo"))
                    .unwrap(),
            ),
            json!({"media":{"type":"photo","media":"photo"}}),
        ),
        (
            payload(&query.edit_ephemeral_reply_markup().unwrap()),
            json!({}),
        ),
    ] {
        let mut expected = json!({"chat_id":-10042,"receiver_user_id":9,"ephemeral_message_id":81});
        expected
            .as_object_mut()
            .unwrap()
            .extend(content.as_object().unwrap().clone());
        assert_eq!(value, expected);
    }
    assert_eq!(
        payload(
            &query
                .edit_ephemeral_rich_message(InputRichMessage::new().html("rich"))
                .unwrap()
        )["rich_message"],
        json!({"html":"rich"})
    );
    assert_eq!(
        payload(
            &Ctx::new(bot, message())
                .edit_ephemeral_rich_message(UserId(9), InputRichMessage::new().html("rich"))
                .unwrap()
        )["rich_message"],
        json!({"html":"rich"})
    );
}

#[test]
fn ephemeral_message_operations_reject_a_missing_ephemeral_id() {
    let (bot, _) = bot(vec![]);
    let mut value = message();
    value.ephemeral_message_id = None;
    let context = Ctx::new(bot, value);
    assert_missing(
        context.edit_ephemeral_text(UserId(9), "edit"),
        "Message.ephemeral_message_id",
    );
    assert_missing(
        context.edit_ephemeral_caption(UserId(9), "edit"),
        "Message.ephemeral_message_id",
    );
    assert_missing(
        context.edit_ephemeral_media(UserId(9), InputMediaPhoto::new("photo")),
        "Message.ephemeral_message_id",
    );
    assert_missing(
        context.edit_ephemeral_reply_markup(UserId(9)),
        "Message.ephemeral_message_id",
    );
    assert_missing(
        context.delete_ephemeral(UserId(9)),
        "Message.ephemeral_message_id",
    );
}

#[test]
fn special_callback_operations_reject_inline_missing_and_unknown_targets() {
    let (bot, transport) = bot(vec![]);
    for (value, inline) in [
        (None, None),
        (Some(json!({"future_message":true,"date":"future"})), None),
        (Some(message_json()), Some("inline")),
    ] {
        let query = callback(&bot, value.as_ref(), inline);
        assert!(query.edit_checklist(checklist()).is_err());
        assert_missing(
            query.answer_ephemeral("private"),
            "CallbackQuery.message.chat.id",
        );
        assert_missing(
            query.edit_ephemeral_text("edit"),
            "CallbackQuery.message.chat.id",
        );
        assert_missing(
            query.edit_ephemeral_caption("edit"),
            "CallbackQuery.message.chat.id",
        );
        assert_missing(
            query.edit_ephemeral_media(InputMediaPhoto::new("photo")),
            "CallbackQuery.message.chat.id",
        );
        assert_missing(
            query.edit_ephemeral_reply_markup(),
            "CallbackQuery.message.chat.id",
        );
        assert_missing(query.delete_ephemeral(), "CallbackQuery.message.chat.id");
    }
    assert_eq!(transport.journal().snapshot().unwrap(), []);
}

#[test]
fn ephemeral_deletion_uses_the_ephemeral_id_and_allows_explicit_overrides() {
    let (bot, _) = bot(vec![]);
    let query = callback(&bot, Some(&message_json()), None);
    assert_eq!(
        payload(&query.delete_ephemeral().unwrap()),
        json!({
            "chat_id":-10042,"receiver_user_id":9,"ephemeral_message_id":81
        })
    );
    let context = Ctx::new(bot, message());
    assert_eq!(
        payload(
            &context
                .delete_ephemeral(UserId(9))
                .unwrap()
                .chat_id("@elsewhere")
                .receiver_user_id(UserId(10))
                .ephemeral_message_id(82)
        ),
        json!({
            "chat_id":"@elsewhere","receiver_user_id":10,"ephemeral_message_id":82
        })
    );
}

#[tokio::test]
async fn special_shortcuts_execute_real_client_requests_and_preserve_api_errors() {
    use paperplane_client::{
        AnswerGuestQuery, DeleteEphemeralMessage, EditEphemeralMessageText, Error, SendChecklist,
    };
    use paperplane_types::SentGuestMessage;

    let guest: SentGuestMessage =
        serde_json::from_value(json!({"inline_message_id":"sent"})).unwrap();
    let (bot, transport) = bot(vec![
        MockResponse::ok::<SendChecklist>(&message()).unwrap(),
        MockResponse::ok::<AnswerGuestQuery>(&guest).unwrap(),
        MockResponse::ok::<EditEphemeralMessageText>(&true).unwrap(),
        MockResponse::json::<DeleteEphemeralMessage>(
            400,
            &json!({"ok":false,"error_code":400,"description":"Bad Request: cannot delete"}),
        )
        .unwrap(),
    ]);
    let context = Ctx::new(bot.clone(), message());
    assert_eq!(
        context
            .answer_checklist(checklist())
            .unwrap()
            .await
            .unwrap()
            .message_id,
        71
    );
    assert_eq!(
        context
            .answer_guest(guest_result())
            .unwrap()
            .await
            .unwrap()
            .inline_message_id,
        "sent"
    );
    let query = callback(&bot, Some(&message_json()), None);
    assert!(query.edit_ephemeral_text("edit").unwrap().await.unwrap());
    assert!(matches!(
        query.delete_ephemeral().unwrap().await,
        Err(Error::Api { .. })
    ));
    transport.assert_finished();
}

#[tokio::test]
async fn ephemeral_media_edits_upload_nested_files_through_the_client() {
    use paperplane_client::{EditEphemeralMessageMedia, HttpBody};
    use paperplane_test::RecordedRequest;
    use paperplane_types::UploadSource;

    let (bot, transport) = bot(vec![
        MockResponse::ok::<EditEphemeralMessageMedia>(&true).unwrap(),
    ]);
    let query = callback(&bot, Some(&message_json()), None);
    assert!(
        query
            .edit_ephemeral_media(InputMediaPhoto::new(InputFile::bytes(
                "private.png",
                vec![1, 2, 3]
            )))
            .unwrap()
            .await
            .unwrap()
    );
    let requests = transport.journal().snapshot().unwrap();
    let RecordedRequest::Api {
        method,
        body: HttpBody::Multipart(form),
    } = &requests[0]
    else {
        panic!("expected multipart upload")
    };
    assert_eq!(*method, "editEphemeralMessageMedia");
    assert_eq!(form.files.len(), 1);
    let UploadSource::Bytes(bytes) = &form.files[0].source else {
        panic!("expected bytes")
    };
    assert_eq!(bytes.as_ref(), [1, 2, 3]);
    let fields: std::collections::BTreeMap<_, _> = form.fields.iter().cloned().collect();
    assert_eq!(fields["chat_id"], "-10042");
    assert_eq!(fields["receiver_user_id"], "9");
    assert_eq!(fields["ephemeral_message_id"], "81");
    assert_eq!(
        serde_json::from_str::<Value>(&fields["media"]).unwrap(),
        json!({
            "type":"photo","media":format!("attach://{}",form.files[0].name)
        })
    );
    transport.assert_finished();
}
