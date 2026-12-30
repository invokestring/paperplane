use paperplane_client::{
    ApiErrorKind, Bot, Error, GetFile, GetMe, MessageOrTrue, Retry, SendMediaGroupMedia,
    SendMessage,
};
use paperplane_test::{FakeTelegram, MockResponse};
use paperplane_types::{
    BotFullInfo, CallbackQueryMode, ChatId, File, InlineKeyboardMarkup, InputFile, InputMediaPhoto,
    ReplyParameters, User,
};
use serde::Serialize;
use serde_json::{Value, json};

fn bot(telegram: &FakeTelegram) -> Bot {
    Bot::with_transport(telegram.token(), telegram.clone())
        .retry(Retry::disabled())
        .build()
}

fn value(response: &impl Serialize) -> Value {
    serde_json::to_value(response).unwrap()
}

fn kind(error: &Error) -> ApiErrorKind {
    error.as_api().unwrap().kind()
}

fn keyboard(text: &str) -> InlineKeyboardMarkup {
    serde_json::from_value(json!({"inline_keyboard":[[{"text":text,"callback_data":text}]]}))
        .unwrap()
}

fn edited(result: MessageOrTrue) -> Value {
    match result {
        MessageOrTrue::Message(message) => value(&message),
        other => panic!("expected an edited message, received {other:?}"),
    }
}

#[tokio::test]
async fn sent_messages_carry_the_request_content_and_sequential_ids_per_chat() {
    let telegram = FakeTelegram::new();
    let bot = bot(&telegram);
    let first = value(&bot.send_message(ChatId(100), "первое").await.unwrap());
    let second = value(&bot.send_message(ChatId(100), "второе").await.unwrap());
    let elsewhere = value(&bot.send_message(ChatId(-200), "другое").await.unwrap());
    assert_eq!(first["message_id"], 1);
    assert_eq!(first["text"], "первое");
    assert_eq!(first["chat"], json!({"id":100,"type":"private"}));
    assert_eq!(first["from"], value(&telegram.me()));
    assert_eq!(second["message_id"], 2);
    assert_eq!(second["text"], "второе");
    assert_eq!(elsewhere["message_id"], 1);
    assert_eq!(elsewhere["chat"]["type"], "supergroup");
    let journal = telegram.journal();
    assert_eq!(value(&journal.expect::<SendMessage>())["text"], "первое");
    assert_eq!(journal.remaining_requests().unwrap(), 2);
}

#[tokio::test]
async fn usernames_resolve_to_one_channel_chat() {
    let telegram = FakeTelegram::new();
    let bot = bot(&telegram);
    let first = value(&bot.send_message("@news", "раз").await.unwrap());
    let second = value(&bot.send_message("@news", "два").await.unwrap());
    assert_eq!(first["chat"]["type"], "channel");
    assert_eq!(first["chat"]["username"], "news");
    assert_eq!(first["chat"]["id"], second["chat"]["id"]);
    assert_eq!(second["message_id"], 2);
}

#[tokio::test]
async fn replies_embed_the_original_message_and_inline_keyboards_come_back() {
    let telegram = FakeTelegram::new();
    let bot = bot(&telegram);
    bot.send_message(ChatId(100), "вопрос").await.unwrap();
    let reply_parameters: ReplyParameters =
        serde_json::from_value(json!({"message_id":1})).unwrap();
    let reply = value(
        &bot.send_message(ChatId(100), "ответ")
            .reply_parameters(reply_parameters)
            .reply_markup(keyboard("Кофе"))
            .await
            .unwrap(),
    );
    assert_eq!(reply["reply_to_message"]["message_id"], 1);
    assert_eq!(reply["reply_to_message"]["text"], "вопрос");
    assert_eq!(
        reply["reply_markup"]["inline_keyboard"][0][0]["text"],
        "Кофе"
    );
}

#[tokio::test]
async fn edits_change_the_stored_message_and_refuse_unchanged_or_unknown_ones() {
    let telegram = FakeTelegram::new();
    let bot = bot(&telegram);
    bot.send_message(ChatId(100), "черновик")
        .reply_markup(keyboard("Кофе"))
        .await
        .unwrap();
    let edit = |text: &'static str, message_id: i64| {
        bot.edit_message_text()
            .chat_id(ChatId(100))
            .message_id(message_id)
            .text(text)
    };
    let changed = edited(edit("чистовик", 1).await.unwrap());
    assert_eq!(changed["message_id"], 1);
    assert_eq!(changed["text"], "чистовик");
    assert_eq!(changed["reply_markup"], Value::Null);
    assert_ne!(changed["edit_date"], Value::Null);
    assert_eq!(
        kind(&edit("чистовик", 1).await.unwrap_err()),
        ApiErrorKind::MessageNotModified
    );
    assert_eq!(
        kind(&edit("чистовик", 9).await.unwrap_err()),
        ApiErrorKind::MessageToEditNotFound
    );
    let markup = edited(
        bot.edit_message_reply_markup()
            .chat_id(ChatId(100))
            .message_id(1)
            .reply_markup(keyboard("Чай"))
            .await
            .unwrap(),
    );
    assert_eq!(markup["text"], "чистовик");
    assert_eq!(
        markup["reply_markup"]["inline_keyboard"][0][0]["text"],
        "Чай"
    );
}

#[tokio::test]
async fn inline_message_edits_are_acknowledged_without_a_message() {
    let telegram = FakeTelegram::new();
    let result = bot(&telegram)
        .edit_message_text()
        .inline_message_id("inline-1")
        .text("готово")
        .await
        .unwrap();
    assert!(matches!(result, MessageOrTrue::True));
}

#[tokio::test]
async fn deleted_messages_can_no_longer_be_edited() {
    let telegram = FakeTelegram::new();
    let bot = bot(&telegram);
    for text in ["раз", "два", "три"] {
        bot.send_message(ChatId(100), text).await.unwrap();
    }
    assert!(bot.delete_message(ChatId(100), 1).await.unwrap());
    assert!(bot.delete_messages(ChatId(100), [2_i64, 3]).await.unwrap());
    for message_id in 1..=3_i64 {
        let error = bot
            .edit_message_text()
            .chat_id(ChatId(100))
            .message_id(message_id)
            .text("поздно")
            .await
            .unwrap_err();
        assert_eq!(kind(&error), ApiErrorKind::MessageToEditNotFound);
    }
    let next = value(&bot.send_message(ChatId(100), "четыре").await.unwrap());
    assert_eq!(next["message_id"], 4);
}

#[tokio::test]
async fn media_requests_return_messages_with_matching_attachments() {
    let telegram = FakeTelegram::new();
    let bot = bot(&telegram);
    let photo = value(
        &bot.send_photo(ChatId(100), InputFile::file_id("photo-id"))
            .caption("кот")
            .await
            .unwrap(),
    );
    assert_eq!(photo["photo"][0]["file_id"], "photo-id");
    assert_eq!(photo["caption"], "кот");
    let document = value(
        &bot.send_document(ChatId(100), InputFile::bytes("report.txt", b"42".to_vec()))
            .caption("42")
            .await
            .unwrap(),
    );
    assert_eq!(document["message_id"], 2);
    assert_eq!(document["caption"], "42");
    assert_eq!(document["document"]["file_id"], "fake-file-1");
    let video = value(
        &bot.send_video(ChatId(100), InputFile::file_id("video-id"))
            .await
            .unwrap(),
    );
    assert_eq!(video["video"]["file_id"], "video-id");
    let voice = value(
        &bot.send_voice(ChatId(100), InputFile::file_id("voice-id"))
            .await
            .unwrap(),
    );
    assert_eq!(voice["voice"]["file_id"], "voice-id");
    let sticker = value(
        &bot.send_sticker(ChatId(100), InputFile::file_id("sticker-id"))
            .await
            .unwrap(),
    );
    assert_eq!(sticker["sticker"]["file_id"], "sticker-id");
    let dice = value(&bot.send_dice(ChatId(100)).await.unwrap());
    assert_eq!(dice["dice"]["value"], 1);
    let location = value(&bot.send_location(ChatId(100), 55.75, 37.61).await.unwrap());
    assert_eq!(location["location"]["latitude"], 55.75);
}

#[tokio::test]
async fn albums_share_a_media_group_and_take_consecutive_ids() {
    let telegram = FakeTelegram::new();
    let bot = bot(&telegram);
    let media = ["first", "second"].map(|id| {
        SendMediaGroupMedia::from(InputMediaPhoto::new(InputFile::file_id(id)).caption(id))
    });
    let album = value(&bot.send_media_group(ChatId(100), media).await.unwrap());
    assert_eq!(album[0]["message_id"], 1);
    assert_eq!(album[1]["message_id"], 2);
    assert_eq!(album[0]["photo"][0]["file_id"], "first");
    assert_eq!(album[1]["caption"], "second");
    assert_ne!(album[0]["media_group_id"], Value::Null);
    assert_eq!(album[0]["media_group_id"], album[1]["media_group_id"]);
}

#[tokio::test]
async fn forwards_and_copies_carry_the_original_content_under_new_ids() {
    let telegram = FakeTelegram::new();
    let bot = bot(&telegram);
    bot.send_message(ChatId(100), "оригинал").await.unwrap();
    let forwarded = value(
        &bot.forward_message(ChatId(200), ChatId(100), 1)
            .await
            .unwrap(),
    );
    assert_eq!(forwarded["message_id"], 1);
    assert_eq!(forwarded["chat"]["id"], 200);
    assert_eq!(forwarded["text"], "оригинал");
    let copy = value(&bot.copy_message(ChatId(200), ChatId(100), 1).await.unwrap());
    assert_eq!(copy, json!({"message_id":2}));
    let renamed = edited(
        bot.edit_message_text()
            .chat_id(ChatId(200))
            .message_id(2)
            .text("копия")
            .await
            .unwrap(),
    );
    assert_eq!(renamed["text"], "копия");
    let copies = value(
        &bot.copy_messages(ChatId(300), ChatId(100), [1_i64, 1])
            .await
            .unwrap(),
    );
    assert_eq!(copies, json!([{"message_id":1},{"message_id":2}]));
}

#[tokio::test]
async fn both_get_me_views_reflect_partial_settings_updates_and_resets() {
    let telegram = FakeTelegram::with_bot("45:settings".parse().unwrap(), "shop_bot");
    let bot = bot(&telegram);
    let before: BotFullInfo = bot.get_me_full().await.unwrap();
    assert_eq!(before.id, telegram.token().bot_id());
    assert_eq!(before.active_usernames, ["shop_bot"]);
    assert!(
        bot.set_my_settings()
            .supports_inline_queries(true)
            .inline_query_placeholder("search")
            .needs_inline_query_location(true)
            .inline_feedback_share_denominator(10)
            .can_join_groups(false)
            .has_topics_enabled(true)
            .has_topic_sidebar(true)
            .callback_query_mode(CallbackQueryMode::Auto)
            .await
            .unwrap()
    );
    let legacy: User = bot.get_me().await.unwrap();
    assert_eq!(legacy.username.as_deref(), Some("shop_bot"));
    assert_eq!(legacy.can_join_groups, Some(false));
    assert_eq!(legacy.supports_inline_queries, Some(true));
    assert_eq!(legacy.inline_query_placeholder.as_deref(), Some("search"));
    bot.set_my_settings()
        .inline_query_placeholder("")
        .inline_feedback_share_denominator(0)
        .needs_inline_query_location(false)
        .await
        .unwrap();
    let me = bot.get_me_full().await.unwrap();
    assert!(me.supports_inline_queries);
    assert!(me.has_topics_enabled);
    assert!(me.has_topic_sidebar);
    assert!(!me.needs_inline_query_location);
    assert!(!me.can_join_groups);
    assert_eq!(me.inline_query_placeholder, None);
    let from = bot
        .send_message(ChatId(100), "test")
        .await
        .unwrap()
        .from
        .unwrap();
    assert_eq!(from, telegram.me());
    assert_eq!(from.has_topic_sidebar, None);
}

#[tokio::test]
async fn invalid_settings_do_not_apply_partial_changes() {
    let telegram = FakeTelegram::new();
    let bot = bot(&telegram);
    for request in [
        bot.set_my_settings().inline_feedback_share_denominator(2),
        bot.set_my_settings().callback_query_mode("typo"),
    ] {
        let error = request.has_topics_enabled(true).await.unwrap_err();
        assert_eq!(error.as_api().unwrap().code, 400);
        assert!(!bot.get_me_full().await.unwrap().has_topics_enabled);
    }
}

#[tokio::test]
async fn acknowledging_methods_succeed_and_get_me_returns_the_built_in_bot() {
    let telegram = FakeTelegram::new();
    let bot = bot(&telegram);
    assert!(bot.answer_callback_query("query-1").await.unwrap());
    assert!(bot.send_chat_action(ChatId(100), "typing").await.unwrap());
    let me = bot.get_me().await.unwrap();
    assert_eq!(me.first_name, telegram.me().first_name);
    assert_eq!(me.username, telegram.me().username);
    assert_eq!(me.id, telegram.token().bot_id());
    assert!(me.is_bot);
    telegram
        .journal()
        .expect::<paperplane_client::AnswerCallbackQuery>();
    telegram
        .journal()
        .expect::<paperplane_client::SendChatAction>();
    telegram.journal().expect::<GetMe>();
}

#[tokio::test]
async fn methods_without_a_built_in_answer_explain_how_to_script_one() {
    let telegram = FakeTelegram::new();
    let bot = bot(&telegram);
    let error = bot.get_file("file-1").await.unwrap_err();
    let api = error.as_api().unwrap();
    assert_eq!(api.code, 501);
    assert!(api.description.contains("getFile"));
    assert!(api.description.contains("FakeTelegram::script"));
    let file: File =
        serde_json::from_value(json!({"file_id":"file-1","file_unique_id":"unique-1"})).unwrap();
    telegram
        .script(MockResponse::ok::<GetFile>(&file).unwrap())
        .unwrap();
    assert_eq!(bot.get_file("file-1").await.unwrap(), file);
    assert!(bot.get_file("file-1").await.is_err());
}

#[tokio::test]
async fn new_stateful_methods_require_scripted_answers() {
    let telegram = FakeTelegram::new();
    let bot = bot(&telegram);
    let outcomes = [
        (
            "sendWidget",
            bot.send_widget(ChatId(100), "<p>hello</p>")
                .await
                .map(|_| ()),
        ),
        (
            "sendSharedWidget",
            bot.send_shared_widget(ChatId(100), "widget-1")
                .await
                .map(|_| ()),
        ),
        (
            "editMessageWidgetData",
            bot.edit_message_widget_data()
                .chat_id(ChatId(100))
                .message_id(1)
                .chat_data("{}")
                .await
                .map(|_| ()),
        ),
        (
            "editSharedWidgetData",
            bot.edit_shared_widget_data("widget-1", "{}")
                .await
                .map(|_| ()),
        ),
        (
            "deleteBusinessAccountGift",
            bot.delete_business_account_gift("business-1", "gift-1")
                .await
                .map(|_| ()),
        ),
    ];
    for (method, outcome) in outcomes {
        let error = outcome.unwrap_err();
        let error = error.as_api().unwrap();
        assert_eq!(error.code, 501);
        assert!(error.description.contains(method));
        assert!(error.description.contains("FakeTelegram::script"));
    }
}

#[tokio::test]
async fn scripted_responses_replace_one_built_in_answer_for_their_method() {
    let telegram = FakeTelegram::new();
    let bot = bot(&telegram);
    telegram
        .script(
            MockResponse::error::<SendMessage>(403, "Forbidden: bot was blocked by the user")
                .unwrap(),
        )
        .unwrap();
    assert!(bot.send_dice(ChatId(100)).await.is_ok());
    let error = bot.send_message(ChatId(100), "привет").await.unwrap_err();
    assert_eq!(kind(&error), ApiErrorKind::BotBlocked);
    let delivered = value(&bot.send_message(ChatId(100), "привет").await.unwrap());
    assert_eq!(delivered["message_id"], 2);
    assert_eq!(telegram.journal().snapshot().unwrap().len(), 3);
}

#[tokio::test]
async fn downloads_need_a_scripted_file_body() {
    let telegram = FakeTelegram::new();
    let bot = bot(&telegram);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("downloaded.bin");
    let file: File = serde_json::from_value(
        json!({"file_id":"file-1","file_unique_id":"unique-1","file_path":"documents/file.bin"}),
    )
    .unwrap();
    let error = bot.download_to_path(&file, &path).await.unwrap_err();
    assert!(matches!(error, Error::Transport { .. }));
    telegram
        .script(MockResponse::download(b"payload".to_vec()))
        .unwrap();
    bot.download_to_path(&file, &path).await.unwrap();
    assert_eq!(tokio::fs::read(&path).await.unwrap(), b"payload");
    telegram.journal().expect_download();
    telegram.journal().expect_download();
}

#[tokio::test]
async fn polls_come_back_with_an_id_and_the_requested_options() {
    let telegram = FakeTelegram::new();
    let bot = bot(&telegram);
    let options = ["4", "8"].map(paperplane_types::InputPollOption::new);
    let sent = bot
        .send_poll(ChatId(100), "Сколько бит в байте?", options)
        .kind("quiz")
        .correct_option_ids([1_i64])
        .is_anonymous(false)
        .await
        .unwrap();
    let poll = value(&sent)["poll"].clone();
    assert_eq!(poll["id"], "fake-poll-1");
    assert_eq!(poll["question"], "Сколько бит в байте?");
    assert_eq!(poll["type"], "quiz");
    assert_eq!(poll["is_anonymous"], false);
    assert_eq!(poll["correct_option_ids"], json!([1]));
    assert_eq!(poll["options"][1]["text"], "8");
    assert_eq!(poll["options"][1]["voter_count"], 0);
    let next = bot
        .send_poll(
            ChatId(100),
            "Ещё?",
            ["Да", "Нет"].map(paperplane_types::InputPollOption::new),
        )
        .await
        .unwrap();
    assert_eq!(value(&next)["poll"]["id"], "fake-poll-2");
    assert_eq!(value(&next)["poll"]["type"], "regular");
}
