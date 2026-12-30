#![cfg(feature = "dispatch")]

use futures_util::FutureExt;
use paperplane_client::SendMessage;
use paperplane_dispatch::{Ctx, HandlerResult, Router, filters::any};
use paperplane_test::{TestBot, fake};
use paperplane_types::{
    CallbackQuery, ChatId, EphemeralMessageParameters, InlineKeyboardButton, InlineKeyboardMarkup,
    Message, UserId,
};
use serde_json::json;

async fn reply_to_callback(callback: Ctx<CallbackQuery>) -> HandlerResult {
    callback
        .bot()
        .execute(&SendMessage::new("ответ").ephemeral_message_parameters(
            EphemeralMessageParameters::new().callback_query_id(&callback.id),
        ))
        .await?;
    callback.answer().await?;
    Ok(())
}

#[tokio::test]
async fn callback_replies_resolve_the_chat_and_receiver_without_a_chat_id() {
    let bot = TestBot::new(Router::new().callback_query(any(), reply_to_callback));
    let user = fake::user().id(UserId(17)).first_name("Иван").build();
    let message = fake::message()
        .chat(fake::chat().id(ChatId(-200)).build())
        .build();
    let update = fake::callback_query()
        .id("callback-1")
        .from(user.clone())
        .message(message)
        .update(1);
    bot.feed(update).await.unwrap();
    let sent = bot.journal().expect::<SendMessage>();
    assert!(sent.chat_id.is_none());
    assert_eq!(sent.text, "ответ");
    let message = bot
        .bot()
        .execute(
            &SendMessage::new("ещё")
                .chat_id(ChatId(999))
                .ephemeral_message_parameters(
                    EphemeralMessageParameters::new().callback_query_id("callback-1"),
                ),
        )
        .await
        .unwrap();
    assert_eq!(message.chat.id, ChatId(-200));
    assert_eq!(message.message_id, 0);
    assert!(message.ephemeral_message_id.is_some());
    assert_eq!(message.receiver_user, Some(user));
    let explicitly_addressed = bot
        .bot()
        .execute(
            &SendMessage::new("личный ответ")
                .chat_id(ChatId(999))
                .ephemeral_message_parameters(
                    EphemeralMessageParameters::new()
                        .receiver_user_id(UserId(17))
                        .callback_query_id("callback-1"),
                ),
        )
        .await
        .unwrap();
    assert_eq!(explicitly_addressed.chat.id, ChatId(999));
    assert_eq!(explicitly_addressed.message_id, 0);
}

#[tokio::test]
async fn ephemeral_replies_refuse_missing_callbacks_and_mismatched_receivers() {
    let bot = TestBot::new(Router::new());
    bot.feed(
        fake::callback_query()
            .id("callback-1")
            .from(fake::user().id(UserId(17)))
            .message(fake::message().chat(fake::chat().id(ChatId(-200))))
            .update(1),
    )
    .await
    .unwrap();
    for payload in [
        json!({"text": "ответ"}),
        json!({"text": "ответ", "ephemeral_message_parameters": {}}),
        json!({"text": "ответ", "ephemeral_message_parameters": {"callback_query_id": "missing"}}),
        json!({"chat_id": -200, "text": "ответ", "ephemeral_message_parameters": {
            "receiver_user_id": 18, "callback_query_id": "callback-1"
        }}),
        json!({"text": "ответ", "ephemeral_message_parameters": {"receiver_user_id": 17}}),
    ] {
        let error = bot
            .bot()
            .execute(&serde_json::from_value::<SendMessage>(payload.clone()).unwrap())
            .await
            .unwrap_err();
        assert_eq!(error.as_api().unwrap().code, 400, "{payload}");
    }
}

#[tokio::test]
async fn inline_callbacks_without_a_known_chat_explain_why_a_reply_cannot_be_emulated() {
    let bot = TestBot::new(Router::new());
    let callback = fake::callback_query()
        .id("inline-callback")
        .inline_message_id("inline-message");
    bot.feed(callback.update(1)).await.unwrap();
    let error = bot
        .bot()
        .execute(&SendMessage::new("ответ").ephemeral_message_parameters(
            EphemeralMessageParameters::new().callback_query_id("inline-callback"),
        ))
        .await
        .unwrap_err();
    let error = error.as_api().unwrap();
    assert_eq!(error.code, 400);
    assert!(error.description.contains("known chat"));
}

#[tokio::test]
async fn dialog_expectations_find_callback_replies_without_a_chat_id() {
    let bot = TestBot::new(Router::new().callback_query(any(), reply_to_callback));
    let mut chat = bot.private_chat(fake::user().id(UserId(17)));
    bot.bot()
        .send_message(chat.chat().id, "меню")
        .reply_markup(InlineKeyboardMarkup::new([[InlineKeyboardButton::new(
            "ответить",
        )
        .callback_data("reply")]]))
        .await
        .unwrap();
    chat.click("ответить").await;
    chat.expect_message().text("ответ");
    chat.expect_callback_answer();
    chat.expect_no_more_requests();
}

#[tokio::test]
async fn inline_callback_replies_reach_the_clicker_without_a_chat_or_receiver_id() {
    let bot = TestBot::new(Router::new().callback_query(
        any(),
        |query: Ctx<CallbackQuery>| async move {
            assert!(query.inline_message_id.is_some());
            assert!(query.message.is_none());
            let reply = query.answer_ephemeral("личный ответ")?.await?;
            assert_eq!(reply.receiver_user.as_ref().unwrap().id, query.from.id);
            assert!(reply.ephemeral_message_id.is_some());
            query.answer().await?;
            Ok(())
        },
    ));
    let mut chat = bot.private_chat(fake::user().id(UserId(17)));
    bot.bot()
        .set_my_settings()
        .callback_query_mode("inline")
        .await
        .unwrap();
    bot.bot()
        .send_message(chat.chat().id, "меню")
        .reply_markup(InlineKeyboardMarkup::new([[InlineKeyboardButton::new(
            "ответить",
        )
        .callback_data("reply")]]))
        .await
        .unwrap();
    chat.click("ответить").await;
    chat.expect_message().text("личный ответ");
    chat.expect_callback_answer();
    chat.expect_no_more_requests();
}

#[tokio::test]
async fn ephemeral_buttons_are_visible_only_to_their_receiver() {
    let bot = TestBot::new(Router::new().callback_query(any(), reply_to_callback));
    let mut receiver = bot.private_chat(fake::user().id(UserId(17)));
    bot.bot()
        .send_message(receiver.chat().id, "личное меню")
        .ephemeral_message_parameters(
            EphemeralMessageParameters::new().receiver_user_id(UserId(17)),
        )
        .reply_markup(InlineKeyboardMarkup::new([[InlineKeyboardButton::new(
            "секрет",
        )
        .callback_data("secret")]]))
        .await
        .unwrap();
    let mut other = receiver.with_user(fake::user().id(UserId(18)));
    let click = std::panic::AssertUnwindSafe(other.click("секрет"))
        .catch_unwind()
        .await;
    assert!(click.is_err());
    receiver.click("секрет").await;
    receiver.expect_message().text("ответ");
}

#[tokio::test]
async fn callback_origins_resolve_to_the_same_chat_by_username() {
    let bot = TestBot::new(Router::new());
    bot.feed(
        fake::callback_query()
            .id("callback-news")
            .from(fake::user().id(UserId(17)))
            .message(fake::message().chat(fake::chat().id(ChatId(-200)).username("news")))
            .update(1),
    )
    .await
    .unwrap();
    let sent = bot
        .bot()
        .execute(&SendMessage::new("ответ").ephemeral_message_parameters(
            EphemeralMessageParameters::new().callback_query_id("callback-news"),
        ))
        .await
        .unwrap();
    assert_eq!(sent.chat.id, ChatId(-200));
    assert!(
        bot.bot()
            .edit_ephemeral_message_text("@news", UserId(17), sent.ephemeral_message_id.unwrap(),)
            .text("готово")
            .await
            .unwrap()
    );
}

async fn reply_to_another_user(message: Ctx<Message>) -> HandlerResult {
    message
        .bot()
        .send_message(message.chat.id, "чужой ответ")
        .ephemeral_message_parameters(
            EphemeralMessageParameters::new().receiver_user_id(UserId(18)),
        )
        .await?;
    Ok(())
}

#[tokio::test]
#[should_panic(expected = "expected a new message")]
async fn dialog_expectations_reject_ephemeral_messages_for_another_receiver() {
    let bot = TestBot::new(Router::new().message(any(), reply_to_another_user));
    let mut chat = bot.private_chat(fake::user().id(UserId(17)));
    chat.send("вопрос").await;
    chat.expect_message();
}
