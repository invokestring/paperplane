use paperplane_client::{
    AnswerCallbackQuery, AnswerInlineQuery, AnswerPreCheckoutQuery, AnswerShippingQuery,
    ApproveChatJoinRequest, Bot, DeclineChatJoinRequest, Method, Request, Retry, SendMessage,
};
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{CallbackAnswerMiddleware, Context, Ctx, FromContext, Router};
use paperplane_test::{MockResponse, MockTransport};
use paperplane_types::{
    CallbackQuery, ChatJoinRequest, FormattedText, Html, InlineQuery, InlineQueryResultArticle,
    InputFile, InputMediaPhoto, InputTextMessageContent, LabeledPrice, Message, MessageEntity,
    PreCheckoutQuery, ReactionTypeEmoji, ShippingOption, ShippingQuery,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

fn message() -> Message {
    serde_json::from_value(json!({
        "message_id":71,"date":1,"chat":{"id":-10042,"type":"supergroup"},
        "message_thread_id":19,"business_connection_id":"business",
        "direct_messages_topic":{"topic_id":23},"text":"incoming"
    }))
    .unwrap()
}

fn bot(responses: Vec<MockResponse>) -> (Bot, MockTransport) {
    let transport = MockTransport::new(responses);
    let bot = Bot::with_transport(
        "42:context-shortcuts-secret".parse().unwrap(),
        transport.clone(),
    )
    .retry(Retry::disabled())
    .build();
    (bot, transport)
}

fn event<T: DeserializeOwned>(bot: &Bot, value: Value) -> Ctx<T> {
    Ctx::new(bot.clone(), serde_json::from_value(value).unwrap())
}

fn payload<M: Method + serde::Serialize>(request: &Request<M>) -> Value {
    serde_json::to_value(request.payload()).unwrap()
}

fn assert_answer_and_reply(answer: &Value, reply: &Value, mut content: Value) {
    let fields = content.as_object_mut().unwrap();
    fields.insert("chat_id".into(), json!(-10042));
    fields.insert("message_thread_id".into(), json!(19));
    fields.insert("business_connection_id".into(), json!("business"));
    fields.insert("direct_messages_topic_id".into(), json!(23));
    assert_eq!(answer, &content);
    content["reply_parameters"] = json!({"message_id":71});
    assert_eq!(reply, &content);
}

macro_rules! file_shortcut_test {
    ($test:ident, $answer:ident, $reply:ident, $field:literal) => {
        #[test]
        fn $test() {
            let (bot, transport) = bot(vec![]);
            let context = Ctx::new(bot, message());
            assert_answer_and_reply(
                &payload(&context.$answer(InputFile::file_id("file"))),
                &payload(&context.$reply(InputFile::file_id("file"))),
                json!({$field:"file"}),
            );
            assert_eq!(transport.journal().snapshot().unwrap(), []);
        }
    };
}

file_shortcut_test!(
    photo_shortcuts_keep_location,
    answer_photo,
    reply_photo,
    "photo"
);
file_shortcut_test!(
    audio_shortcuts_keep_location,
    answer_audio,
    reply_audio,
    "audio"
);
file_shortcut_test!(
    document_shortcuts_keep_location,
    answer_document,
    reply_document,
    "document"
);
file_shortcut_test!(
    video_shortcuts_keep_location,
    answer_video,
    reply_video,
    "video"
);
file_shortcut_test!(
    animation_shortcuts_keep_location,
    answer_animation,
    reply_animation,
    "animation"
);
file_shortcut_test!(
    voice_shortcuts_keep_location,
    answer_voice,
    reply_voice,
    "voice"
);
file_shortcut_test!(
    video_note_shortcuts_keep_location,
    answer_video_note,
    reply_video_note,
    "video_note"
);
file_shortcut_test!(
    sticker_shortcuts_keep_location,
    answer_sticker,
    reply_sticker,
    "sticker"
);

#[test]
fn live_photo_paid_media_and_rich_messages_keep_their_typed_content() {
    use paperplane_types::{InputPaidMediaPhoto, InputRichMessage};

    let (bot, _) = bot(vec![]);
    let context = Ctx::new(bot, message());
    assert_answer_and_reply(
        &payload(&context.answer_live_photo("live", "still")),
        &payload(&context.reply_live_photo("live", "still")),
        json!({"live_photo":"live","photo":"still"}),
    );
    assert_answer_and_reply(
        &payload(&context.answer_paid_media(5, [InputPaidMediaPhoto::new("paid")])),
        &payload(&context.reply_paid_media(5, [InputPaidMediaPhoto::new("paid")])),
        json!({"star_count":5,"media":[{"type":"photo","media":"paid"}]}),
    );
    assert_answer_and_reply(
        &payload(&context.answer_rich_message(InputRichMessage::new().html("<b>rich</b>"))),
        &payload(&context.reply_rich_message(InputRichMessage::new().html("<b>rich</b>"))),
        json!({"rich_message":{"html":"<b>rich</b>"}}),
    );
}

#[test]
fn location_venue_contact_and_dice_shortcuts_keep_location_and_required_arguments() {
    let (bot, _) = bot(vec![]);
    let context = Ctx::new(bot, message());
    for (answer, reply, content) in [
        (
            payload(&context.answer_location(12.5, -45.5)),
            payload(&context.reply_location(12.5, -45.5)),
            json!({"latitude":12.5,"longitude":-45.5}),
        ),
        (
            payload(&context.answer_venue(12.5, -45.5, "venue", "address")),
            payload(&context.reply_venue(12.5, -45.5, "venue", "address")),
            json!({"latitude":12.5,"longitude":-45.5,"title":"venue","address":"address"}),
        ),
        (
            payload(&context.answer_contact("+12345", "name")),
            payload(&context.reply_contact("+12345", "name")),
            json!({"phone_number":"+12345","first_name":"name"}),
        ),
        (
            payload(&context.answer_dice()),
            payload(&context.reply_dice()),
            json!({}),
        ),
    ] {
        assert_answer_and_reply(&answer, &reply, content);
    }
}

#[test]
fn polls_games_and_invoices_only_bind_locations_the_api_supports() {
    use paperplane_types::InputPollOption;

    let (bot, _) = bot(vec![]);
    let context = Ctx::new(bot, message());
    for (answer, mut reply, expected) in [
        (
            payload(&context.answer_poll(
                Html("<b>question</b>"),
                [InputPollOption::new("yes"), InputPollOption::new("no")],
            )),
            payload(&context.reply_poll(
                Html("<b>question</b>"),
                [InputPollOption::new("yes"), InputPollOption::new("no")],
            )),
            json!({"chat_id":-10042,"message_thread_id":19,"business_connection_id":"business","question":"<b>question</b>","question_parse_mode":"HTML","options":[{"text":"yes"},{"text":"no"}]}),
        ),
        (
            payload(&context.answer_game("game")),
            payload(&context.reply_game("game")),
            json!({"chat_id":-10042,"message_thread_id":19,"business_connection_id":"business","game_short_name":"game"}),
        ),
        (
            payload(&context.answer_invoice(
                "title",
                "description",
                "order",
                "XTR",
                [LabeledPrice::new("item", 100)],
            )),
            payload(&context.reply_invoice(
                "title",
                "description",
                "order",
                "XTR",
                [LabeledPrice::new("item", 100)],
            )),
            json!({"chat_id":-10042,"message_thread_id":19,"direct_messages_topic_id":23,"title":"title","description":"description","payload":"order","currency":"XTR","prices":[{"label":"item","amount":100}]}),
        ),
    ] {
        assert_eq!(answer, expected);
        assert_eq!(
            reply.as_object_mut().unwrap().remove("reply_parameters"),
            Some(json!({"message_id":71}))
        );
        assert_eq!(reply, expected);
    }
}

#[test]
fn reply_media_group_keeps_album_and_reply_target() {
    let (bot, _) = bot(vec![]);
    let context = Ctx::new(bot, message());
    assert_answer_and_reply(
        &payload(&context.answer_media_group(["a", "b"].map(InputMediaPhoto::new))),
        &payload(&context.reply_media_group(["a", "b"].map(InputMediaPhoto::new))),
        json!({"media":[{"type":"photo","media":"a"},{"type":"photo","media":"b"}]}),
    );
}

fn message_edits(context: &Ctx<Message>) -> Vec<Value> {
    vec![
        payload(&context.edit_caption(Html("<b>caption</b>"))),
        payload(&context.edit_media(InputMediaPhoto::new("photo"))),
        payload(&context.edit_live_location(12.5, -45.5)),
        payload(&context.stop_live_location()),
        payload(&context.edit_reply_markup()),
    ]
}

fn callback_edits(context: &Ctx<CallbackQuery>) -> Vec<Value> {
    vec![
        payload(&context.edit_caption(Html("<b>caption</b>"))),
        payload(&context.edit_media(InputMediaPhoto::new("photo"))),
        payload(&context.edit_live_location(12.5, -45.5)),
        payload(&context.stop_live_location()),
        payload(&context.edit_reply_markup()),
    ]
}

fn edit_content() -> Vec<Value> {
    vec![
        json!({"caption":"<b>caption</b>","parse_mode":"HTML"}),
        json!({"media":{"type":"photo","media":"photo"}}),
        json!({"latitude":12.5,"longitude":-45.5}),
        json!({}),
        json!({}),
    ]
}

fn assert_edit_targets(edits: Vec<Value>, target: &Value) {
    let expected_edits = edit_content();
    assert_eq!(edits.len(), expected_edits.len());
    for (actual, mut expected) in edits.into_iter().zip(expected_edits) {
        expected
            .as_object_mut()
            .unwrap()
            .extend(target.as_object().unwrap().clone());
        assert_eq!(actual, expected);
    }
}

#[test]
fn all_edits_use_message_or_callback_addresses_without_send_metadata() {
    let (bot, _) = bot(vec![]);
    assert_edit_targets(
        message_edits(&Ctx::new(bot.clone(), message())),
        &json!({"chat_id":-10042,"message_id":71,"business_connection_id":"business"}),
    );
    let chat = event::<CallbackQuery>(&bot, callback(Some(&json!(message())), None));
    assert_edit_targets(
        callback_edits(&chat),
        &json!({"chat_id":-10042,"message_id":71,"business_connection_id":"business"}),
    );
    let inline = event::<CallbackQuery>(&bot, callback(Some(&json!(message())), Some("inline")));
    assert_edit_targets(
        callback_edits(&inline),
        &json!({"inline_message_id":"inline"}),
    );
    let inaccessible = event::<CallbackQuery>(
        &bot,
        callback(
            Some(&json!({"message_id":72,"date":0,"chat":{"id":42,"type":"private"}})),
            None,
        ),
    );
    assert_edit_targets(
        callback_edits(&inaccessible),
        &json!({"chat_id":42,"message_id":72}),
    );
}

#[test]
fn callback_edits_without_known_addresses_preserve_content_for_explicit_setters() {
    let (bot, _) = bot(vec![]);
    for message in [None, Some(json!({"date":"future","future_message":true}))] {
        let context = event::<CallbackQuery>(&bot, callback(message.as_ref(), None));
        assert_eq!(callback_edits(&context), edit_content());
    }
}

#[test]
fn media_shortcuts_allow_overrides_and_omit_missing_locations() {
    let (bot, _) = bot(vec![]);
    let context = Ctx::new(bot.clone(), message());
    assert_eq!(
        payload(
            &context
                .reply_photo("file")
                .chat_id(99)
                .message_thread_id(29)
                .business_connection_id("other")
                .direct_messages_topic_id(31)
                .caption(Html("<b>caption</b>"))
                .reply_parameters(paperplane_types::ReplyParameters::new().message_id(123))
        ),
        json!({"chat_id":99,"message_thread_id":29,"business_connection_id":"other","direct_messages_topic_id":31,"photo":"file","caption":"<b>caption</b>","parse_mode":"HTML","reply_parameters":{"message_id":123}})
    );
    let context = event::<Message>(
        &bot,
        json!({"message_id":2,"date":1,"chat":{"id":42,"type":"private"}}),
    );
    assert_eq!(
        payload(&context.answer_photo("file")),
        json!({"chat_id":42,"photo":"file"})
    );
    assert_eq!(
        payload(&context.reply_photo("file")),
        json!({"chat_id":42,"photo":"file","reply_parameters":{"message_id":2}})
    );
    assert_eq!(
        payload(&context.edit_caption("")),
        json!({"chat_id":42,"message_id":2,"caption":""})
    );
}

#[tokio::test]
async fn media_reply_uploads_keep_multipart_files_caption_and_reply_metadata() {
    use paperplane_client::{HttpBody, SendPhoto};
    use paperplane_test::RecordedRequest;

    let (bot, transport) = bot(vec![MockResponse::ok::<SendPhoto>(&message()).unwrap()]);
    let context = Ctx::new(bot, message());
    let sent = context
        .reply_photo(InputFile::bytes("photo.png", vec![1, 2, 3]))
        .caption(Html("<b>caption</b>"))
        .await
        .unwrap();
    assert_eq!(sent.message_id, 71);
    let requests = transport.journal().snapshot().unwrap();
    let RecordedRequest::Api {
        method,
        body: HttpBody::Multipart(form),
    } = &requests[0]
    else {
        panic!("expected multipart upload")
    };
    assert_eq!(*method, "sendPhoto");
    assert_eq!(form.files.len(), 1);
    assert_eq!(form.files[0].filename, "photo.png");
    let fields: std::collections::BTreeMap<_, _> = form.fields.iter().cloned().collect();
    assert_eq!(fields["photo"], format!("attach://{}", form.files[0].name));
    assert_eq!(fields["caption"], "<b>caption</b>");
    assert_eq!(fields["parse_mode"], "HTML");
    assert_eq!(fields["chat_id"], "-10042");
    assert_eq!(fields["message_thread_id"], "19");
    assert_eq!(fields["business_connection_id"], "business");
    assert_eq!(fields["direct_messages_topic_id"], "23");
    assert_eq!(
        serde_json::from_str::<Value>(&fields["reply_parameters"]).unwrap(),
        json!({"message_id":71})
    );
    transport.assert_finished();
}

#[tokio::test]
async fn media_edits_upload_nested_files_and_return_the_telegram_result() {
    use paperplane_client::{EditMessageMedia, HttpBody};
    use paperplane_test::RecordedRequest;
    use paperplane_types::UploadSource;

    let (bot, transport) = bot(vec![
        MockResponse::json::<EditMessageMedia>(200, &json!({"ok":true,"result":message()}))
            .unwrap(),
    ]);
    let context = Ctx::new(bot, message());
    let edited = context
        .edit_media(
            InputMediaPhoto::new(InputFile::bytes("replacement.png", vec![4, 5, 6]))
                .caption(Html("<b>replacement</b>")),
        )
        .await
        .unwrap();
    assert_eq!(serde_json::to_value(edited).unwrap(), json!(message()));
    let requests = transport.journal().snapshot().unwrap();
    let RecordedRequest::Api {
        method,
        body: HttpBody::Multipart(form),
    } = &requests[0]
    else {
        panic!("expected nested multipart upload")
    };
    assert_eq!(*method, "editMessageMedia");
    assert_eq!(form.files.len(), 1);
    assert_eq!(form.files[0].filename, "replacement.png");
    let UploadSource::Bytes(bytes) = &form.files[0].source else {
        panic!("expected original upload bytes")
    };
    assert_eq!(bytes.as_ref(), [4, 5, 6]);
    let fields: std::collections::BTreeMap<_, _> = form.fields.iter().cloned().collect();
    assert_eq!(fields["chat_id"], "-10042");
    assert_eq!(fields["message_id"], "71");
    assert_eq!(fields["business_connection_id"], "business");
    assert_eq!(
        serde_json::from_str::<Value>(&fields["media"]).unwrap(),
        json!({"type":"photo","media":format!("attach://{}", form.files[0].name),"caption":"<b>replacement</b>","parse_mode":"HTML"})
    );
    assert!(!fields.contains_key("message_thread_id"));
    assert!(!fields.contains_key("direct_messages_topic_id"));
    transport.assert_finished();
}

fn callback(message: Option<&Value>, inline_id: Option<&str>) -> Value {
    json!({
        "id":"callback","from":{"id":5,"is_bot":false,"first_name":"actor"},
        "chat_instance":"instance","message":message,"inline_message_id":inline_id
    })
}

#[tokio::test]
async fn extracted_context_answers_with_its_bot_and_location_and_preserves_request_setters() {
    let (bot, transport) = bot(vec![MockResponse::ok::<SendMessage>(&message()).unwrap()]);
    let update = serde_json::from_value(json!({"update_id":1,"message":message()})).unwrap();
    let context = Context::new(bot, update);
    let message = Ctx::<Message>::from_context(&context).await.unwrap();
    let request = message.answer(Html("<b>answer</b>"));
    assert_eq!(transport.journal().snapshot().unwrap(), []);
    let sent = request
        .message_thread_id(29)
        .disable_notification(true)
        .await
        .unwrap();
    assert_eq!(sent.message_id, 71);
    let payload = transport.journal().expect::<SendMessage>();
    assert_eq!(
        serde_json::to_value(payload).unwrap(),
        json!({
            "chat_id":-10042,"message_thread_id":29,"business_connection_id":"business",
            "direct_messages_topic_id":23,"text":"<b>answer</b>","parse_mode":"HTML",
            "disable_notification":true
        })
    );
    transport.assert_finished();
}

#[test]
fn reply_targets_the_incoming_message_and_answer_does_not() {
    let (bot, _) = bot(vec![]);
    let context = Ctx::new(bot, message());
    assert!(
        context
            .answer("answer")
            .payload()
            .reply_parameters
            .is_none()
    );
    let payload = context.reply("reply").into_payload();
    assert_eq!(payload.reply_parameters.unwrap().message_id, Some(71));
    assert_eq!(payload.message_thread_id, Some(19));
    assert_eq!(payload.business_connection_id.as_deref(), Some("business"));
    assert_eq!(payload.direct_messages_topic_id, Some(23));
}

#[test]
fn absent_optional_locations_stay_absent_and_reply_can_be_overridden() {
    let (bot, _) = bot(vec![]);
    let message = serde_json::from_value::<Message>(
        json!({"message_id":-7,"date":1,"chat":{"id":42,"type":"private"}}),
    )
    .unwrap();
    let context = Ctx::new(bot, message);
    assert_eq!(
        payload(&context.answer("answer")),
        json!({"chat_id":42,"text":"answer"})
    );
    assert_eq!(
        payload(
            &context
                .reply("reply")
                .reply_parameters(paperplane_types::ReplyParameters::new().message_id(99))
        ),
        json!({"chat_id":42,"text":"reply","reply_parameters":{"message_id":99}})
    );
}

#[test]
fn message_operations_preserve_targets_formatted_text_and_client_setters() {
    let (bot, _) = bot(vec![]);
    let context = Ctx::new(bot, message());
    let text = FormattedText::with_entities("🙂 hi", [MessageEntity::new("bold", 3, 2)]);
    assert_eq!(
        payload(&context.edit_text(text)),
        json!({
            "chat_id":-10042,"message_id":71,"business_connection_id":"business",
            "text":"🙂 hi","entities":[{"type":"bold","offset":3,"length":2}]
        })
    );
    assert_eq!(
        payload(&context.delete()),
        json!({"chat_id":-10042,"message_id":71})
    );
    assert_eq!(
        payload(&context.pin().disable_notification(true)),
        json!({
            "chat_id":-10042,"message_id":71,"business_connection_id":"business","disable_notification":true
        })
    );
    assert_eq!(
        payload(&context.unpin()),
        json!({
            "chat_id":-10042,"message_id":71,"business_connection_id":"business"
        })
    );
    assert_eq!(
        payload(&context.copy_to(123).message_thread_id(55)),
        json!({
            "chat_id":123,"from_chat_id":-10042,"message_id":71,"message_thread_id":55
        })
    );
    assert_eq!(
        payload(&context.forward(456)),
        json!({
            "chat_id":456,"from_chat_id":-10042,"message_id":71
        })
    );
    assert_eq!(
        payload(&context.react().reaction([ReactionTypeEmoji::new("🔥")])),
        json!({
            "chat_id":-10042,"message_id":71,"reaction":[{"type":"emoji","emoji":"🔥"}]
        })
    );
}

#[test]
fn media_group_and_invoice_keep_location_and_accept_iterators() {
    let (bot, _) = bot(vec![]);
    let context = Ctx::new(bot, message());
    assert_eq!(
        payload(
            &context.answer_media_group(
                ["first", "second"]
                    .into_iter()
                    .map(|id| InputMediaPhoto::new(InputFile::file_id(id)))
            )
        ),
        json!({
            "chat_id":-10042,"message_thread_id":19,"business_connection_id":"business",
            "direct_messages_topic_id":23,"media":[{"type":"photo","media":"first"},{"type":"photo","media":"second"}]
        })
    );
    assert_eq!(
        payload(&context.answer_invoice(
            "title",
            "description",
            "order",
            "XTR",
            [LabeledPrice::new("donation", 100)]
        )),
        json!({
            "chat_id":-10042,"message_thread_id":19,"direct_messages_topic_id":23,
            "title":"title","description":"description","payload":"order","currency":"XTR",
            "prices":[{"label":"donation","amount":100}]
        })
    );
}

#[test]
fn callback_edits_select_inline_or_chat_and_retain_business_connection() {
    let (bot, _) = bot(vec![]);
    let chat = event::<CallbackQuery>(&bot, callback(Some(&json!(message())), None));
    assert_eq!(
        payload(&chat.edit_text("edited")),
        json!({
            "text":"edited","chat_id":-10042,"message_id":71,"business_connection_id":"business"
        })
    );
    let inline = event::<CallbackQuery>(&bot, callback(Some(&json!(message())), Some("inline")));
    assert_eq!(
        payload(&inline.edit_text(Html("<b>edited</b>"))),
        json!({
            "text":"<b>edited</b>","parse_mode":"HTML","inline_message_id":"inline"
        })
    );
    let inaccessible = event::<CallbackQuery>(
        &bot,
        callback(
            Some(&json!({
                "message_id":72,"date":0,"chat":{"id":42,"type":"private"}
            })),
            None,
        ),
    );
    assert_eq!(
        payload(&inaccessible.edit_text("edited")),
        json!({
            "text":"edited","chat_id":42,"message_id":72
        })
    );
}

#[test]
fn callback_without_a_known_message_does_not_invent_a_target() {
    let (bot, _) = bot(vec![]);
    for message in [None, Some(json!({"date":"future","future_message":true}))] {
        let context = event::<CallbackQuery>(&bot, callback(message.as_ref(), None));
        assert_eq!(
            payload(&context.edit_text("edited")),
            json!({"text":"edited"})
        );
        assert_eq!(
            payload(&context.answer().text("answer")),
            json!({"callback_query_id":"callback","text":"answer"})
        );
    }
}

#[tokio::test]
async fn a_context_callback_answer_prevents_the_middleware_fallback() {
    let (bot, transport) = bot(vec![
        MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap(),
    ]);
    let router = Router::new()
        .layer(CallbackAnswerMiddleware)
        .callback_query(any(), |query: Ctx<CallbackQuery>| async move {
            query.answer().text("answered").show_alert(true).await?;
            Ok(())
        });
    let update =
        serde_json::from_value(json!({"update_id":1,"callback_query":callback(None, None)}))
            .unwrap();
    router.dispatch(Context::new(bot, update)).await.unwrap();
    let answer = transport.journal().expect::<AnswerCallbackQuery>();
    assert_eq!(answer.callback_query_id, "callback");
    assert_eq!(answer.text.as_deref(), Some("answered"));
    assert_eq!(answer.show_alert, Some(true));
    assert_eq!(transport.journal().snapshot().unwrap().len(), 1);
    transport.assert_finished();
}

#[tokio::test]
async fn inline_answer_accepts_typed_results_and_request_options() {
    let (bot, transport) = bot(vec![MockResponse::ok::<AnswerInlineQuery>(&true).unwrap()]);
    let context = event::<InlineQuery>(
        &bot,
        json!({
            "id":"inline-query","from":{"id":5,"is_bot":false,"first_name":"actor"},"query":"search","offset":""
        }),
    );
    let results = [InlineQueryResultArticle::new(
        "result",
        "title",
        InputTextMessageContent::new("answer"),
    )];
    assert!(
        context
            .answer(results)
            .cache_time(30)
            .is_personal(true)
            .await
            .unwrap()
    );
    let answer = transport.journal().expect::<AnswerInlineQuery>();
    assert_eq!(answer.inline_query_id, "inline-query");
    assert_eq!(answer.cache_time, Some(30));
    assert_eq!(answer.is_personal, Some(true));
    assert_eq!(answer.results.len(), 1);
    transport.assert_finished();
}

#[tokio::test]
async fn payment_and_shipping_shortcuts_send_query_ids_decisions_and_reasons() {
    let (bot, transport) = bot(vec![
        MockResponse::ok::<AnswerPreCheckoutQuery>(&true).unwrap(),
        MockResponse::ok::<AnswerPreCheckoutQuery>(&true).unwrap(),
        MockResponse::ok::<AnswerShippingQuery>(&true).unwrap(),
        MockResponse::ok::<AnswerShippingQuery>(&true).unwrap(),
    ]);
    let checkout = event::<PreCheckoutQuery>(
        &bot,
        json!({
            "id":"checkout","from":{"id":5,"is_bot":false,"first_name":"actor"},
            "currency":"XTR","total_amount":100,"invoice_payload":"order"
        }),
    );
    assert!(checkout.approve().await.unwrap());
    assert!(checkout.reject("out of stock").await.unwrap());
    let shipping = event::<ShippingQuery>(
        &bot,
        json!({
            "id":"shipping","from":{"id":5,"is_bot":false,"first_name":"actor"},"invoice_payload":"order",
            "shipping_address":{"country_code":"RU","state":"","city":"city","street_line1":"street","street_line2":"","post_code":"123456"}
        }),
    );
    assert!(
        shipping
            .answer(true)
            .shipping_options([ShippingOption::new(
                "delivery",
                "Delivery",
                [LabeledPrice::new("shipping", 10)]
            )])
            .await
            .unwrap()
    );
    assert!(
        shipping
            .answer(false)
            .error_message("unavailable")
            .await
            .unwrap()
    );
    let journal = transport.journal();
    let approve = journal.expect::<AnswerPreCheckoutQuery>();
    assert_eq!(approve.pre_checkout_query_id, "checkout");
    assert!(approve.ok);
    assert!(approve.error_message.is_none());
    let reject = journal.expect::<AnswerPreCheckoutQuery>();
    assert_eq!(reject.pre_checkout_query_id, "checkout");
    assert!(!reject.ok);
    assert_eq!(reject.error_message.as_deref(), Some("out of stock"));
    let approve = journal.expect::<AnswerShippingQuery>();
    assert_eq!(approve.shipping_query_id, "shipping");
    assert!(approve.ok);
    assert_eq!(approve.shipping_options.unwrap()[0].id, "delivery");
    let reject = journal.expect::<AnswerShippingQuery>();
    assert_eq!(reject.shipping_query_id, "shipping");
    assert!(!reject.ok);
    assert_eq!(reject.error_message.as_deref(), Some("unavailable"));
    transport.assert_finished();
}

#[tokio::test]
async fn join_request_shortcuts_target_the_applicant_in_the_request_chat() {
    let (bot, transport) = bot(vec![
        MockResponse::ok::<ApproveChatJoinRequest>(&true).unwrap(),
        MockResponse::ok::<DeclineChatJoinRequest>(&true).unwrap(),
    ]);
    let request = event::<ChatJoinRequest>(
        &bot,
        json!({
            "chat":{"id":-10042,"type":"supergroup"},"from":{"id":5,"is_bot":false,"first_name":"actor"},
            "user_chat_id":999,"date":1
        }),
    );
    assert!(request.approve().await.unwrap());
    assert!(request.decline().await.unwrap());
    let journal = transport.journal();
    assert_eq!(
        serde_json::to_value(journal.expect::<ApproveChatJoinRequest>()).unwrap(),
        json!({"chat_id":-10042,"user_id":5})
    );
    assert_eq!(
        serde_json::to_value(journal.expect::<DeclineChatJoinRequest>()).unwrap(),
        json!({"chat_id":-10042,"user_id":5})
    );
    transport.assert_finished();
}

#[tokio::test]
async fn shortcut_requests_preserve_client_api_errors() {
    let (bot, transport) = bot(vec![
        MockResponse::json::<SendMessage>(
            400,
            &json!({
                "ok":false,"error_code":400,"description":"Bad Request: chat not found"
            }),
        )
        .unwrap(),
    ]);
    let context = Ctx::new(bot, message());
    let paperplane_client::Error::Api { source: error, .. } =
        context.answer("answer").await.unwrap_err()
    else {
        panic!("expected API error")
    };
    assert_eq!(error.kind(), paperplane_client::ApiErrorKind::ChatNotFound);
    transport.assert_finished();
}
