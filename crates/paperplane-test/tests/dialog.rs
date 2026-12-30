use paperplane_client::{SendChatAction, SendMessage, SendPhoto};
use paperplane_dispatch::filters::{any, callback_data_eq, command};
use paperplane_dispatch::{Ctx, Data, HandlerResult, RouteOutcome, Router};
use paperplane_fsm::{Fsm, States, state};
use paperplane_test::prelude::*;
use paperplane_types::{
    CallbackQuery, ChatId, ChatType, InlineKeyboardMarkup, InputFile, Message, ReplyParameters,
    UserId,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Signup {
    Name,
    Age,
}

impl States for Signup {
    fn group_name() -> &'static str {
        "Signup"
    }

    fn state_name(&self) -> &'static str {
        match self {
            Self::Name => "Signup:Name",
            Self::Age => "Signup:Age",
        }
    }

    fn from_state_name(name: &str) -> Option<Self> {
        match name {
            "Signup:Name" => Some(Self::Name),
            "Signup:Age" => Some(Self::Age),
            _ => None,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Profile {
    name: String,
}

struct AdminChat(ChatId);

fn keyboard(buttons: &[(&str, &str)]) -> InlineKeyboardMarkup {
    let row: Vec<_> = buttons
        .iter()
        .map(|(text, data)| json!({"text": text, "callback_data": data}))
        .collect();
    serde_json::from_value(
        json!({"inline_keyboard": [row, [{"text": "Сайт", "url": "https://example.com"}]]}),
    )
    .unwrap()
}

fn reply_to(message: &Message) -> ReplyParameters {
    serde_json::from_value(json!({"message_id": message.message_id})).unwrap()
}

async fn ask_name(msg: Ctx<Message>, fsm: Fsm<Signup, Profile>) -> HandlerResult {
    fsm.set(Signup::Name).await?;
    msg.answer("Как тебя зовут?").await?;
    Ok(())
}

async fn save_name(msg: Ctx<Message>, fsm: Fsm<Signup, Profile>) -> HandlerResult {
    let name = msg.text.clone().unwrap_or_default();
    fsm.update(|profile| profile.name = name).await?;
    fsm.set(Signup::Age).await?;
    msg.answer("Сколько тебе лет?").await?;
    Ok(())
}

async fn save_age(msg: Ctx<Message>, fsm: Fsm<Signup, Profile>) -> HandlerResult {
    let Ok(age) = msg.text.clone().unwrap_or_default().parse::<u8>() else {
        msg.answer("Нужно число от 0 до 255")
            .reply_parameters(reply_to(&msg))
            .await?;
        return Ok(());
    };
    let profile = fsm.data().await?;
    fsm.clear().await?;
    msg.answer(format!("Готово, {}! Возраст: {age}", profile.name))
        .await?;
    Ok(())
}

fn signup() -> Router {
    Router::new()
        .message(command("signup"), ask_name)
        .message(state(Signup::Name), save_name)
        .message(state(Signup::Age), save_age)
}

async fn catalog(msg: Ctx<Message>) -> HandlerResult {
    msg.answer("Каталог:")
        .reply_markup(keyboard(&[("Кофе", "coffee"), ("Чай", "tea")]))
        .await?;
    Ok(())
}

async fn buy_coffee(callback: Ctx<CallbackQuery>) -> HandlerResult {
    callback.answer().text("Добавлено в корзину").await?;
    callback
        .edit_text("Кофе в корзине")
        .reply_markup(keyboard(&[("Оформить", "checkout")]))
        .await?;
    Ok(())
}

async fn buy_tea(callback: Ctx<CallbackQuery>) -> HandlerResult {
    callback
        .answer()
        .text("Чай закончился")
        .show_alert(true)
        .await?;
    Ok(())
}

async fn checkout(callback: Ctx<CallbackQuery>) -> HandlerResult {
    callback.answer().await?;
    Ok(())
}

fn shop() -> Router {
    Router::new()
        .message(command("catalog"), catalog)
        .callback_query(callback_data_eq("coffee"), buy_coffee)
        .callback_query(callback_data_eq("tea"), buy_tea)
        .callback_query(callback_data_eq("checkout"), checkout)
}

async fn describe(msg: Ctx<Message>) -> HandlerResult {
    let sender = msg
        .from
        .as_ref()
        .map_or("никто", |user| user.first_name.as_str());
    let photo = msg.photo.last().map_or("-", |size| size.file_id.as_str());
    let description = format!(
        "id={} entities={} photo={photo} от {sender}",
        msg.message_id,
        msg.entities.len()
    );
    msg.answer(description).await?;
    Ok(())
}

async fn typing_then_photo(msg: Ctx<Message>) -> HandlerResult {
    msg.bot()
        .send_chat_action(msg.chat.id, "upload_photo")
        .await?;
    msg.answer_photo(InputFile::file_id("cat"))
        .caption("Котик")
        .await?;
    Ok(())
}

async fn notify_admin(msg: Ctx<Message>, admin: Data<AdminChat>) -> HandlerResult {
    msg.bot().send_message(admin.0.0, "Новая заявка").await?;
    msg.answer("Заявка принята").await?;
    Ok(())
}

#[tokio::test]
async fn signup_collects_name_and_age() {
    let bot = TestBot::new(signup());
    let mut chat = bot.private_chat(fake::user().first_name("Иван"));

    chat.send("/signup").await;
    chat.expect_message().text("Как тебя зовут?");

    chat.send("Иван").await;
    chat.expect_message().text("Сколько тебе лет?");

    chat.send("много").await;
    chat.expect_message()
        .text("Нужно число от 0 до 255")
        .replies_to_last();

    chat.send("30").await;
    chat.expect_message().text_contains("Готово, Иван");
    chat.expect_no_more_requests();
}

#[tokio::test]
async fn buying_answers_callback() {
    let bot = TestBot::new(shop());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/catalog").await;
    let click = chat.click("Кофе");
    assert!(std::mem::size_of_val(&click) < std::mem::size_of::<Message>());
    click.await;
    chat.expect_callback_answer().text("Добавлено в корзину");
    chat.expect_edit().text_contains("в корзине");
    chat.expect_no_more_requests();
}

#[tokio::test]
async fn inline_callback_mode_edits_the_original_keyboard_without_exposing_the_message() {
    let router = Router::new()
        .message(command("catalog"), catalog)
        .callback_query(callback_data_eq("coffee"), |callback: Ctx<CallbackQuery>| async move {
            assert!(callback.message.is_none());
            assert!(callback.inline_message_id.is_some());
            buy_coffee(callback).await
        })
        .callback_query(callback_data_eq("checkout"), |callback: Ctx<CallbackQuery>| async move {
            assert!(callback.inline_message_id.is_none());
            assert!(matches!(&callback.message, Some(paperplane_types::MaybeInaccessibleMessage::Message(message)) if message.message_id == 2));
            checkout(callback).await
        });
    let bot = TestBot::new(router);
    let mut chat = bot.private_chat(fake::user());
    chat.send("/catalog").await;
    bot.bot()
        .set_my_settings()
        .callback_query_mode("inline")
        .await
        .unwrap();
    assert_eq!(chat.click("Кофе").await, RouteOutcome::Handled);
    chat.expect_callback_answer();
    chat.expect_edit().text("Кофе в корзине").button("Оформить");
    bot.bot()
        .set_my_settings()
        .callback_query_mode("auto")
        .await
        .unwrap();
    assert_eq!(chat.click("Оформить").await, RouteOutcome::Handled);
    chat.expect_callback_answer().without_text();
}

#[tokio::test]
async fn clicks_use_the_keyboard_the_message_has_now() {
    let bot = TestBot::new(shop());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/catalog").await;
    chat.expect_message()
        .text("Каталог:")
        .button("Кофе")
        .button("Чай")
        .button("Сайт");
    chat.click("Чай").await;
    chat.expect_callback_answer().text("Чай закончился").alert();
    chat.click("Кофе").await;
    chat.expect_edit().text("Кофе в корзине").button("Оформить");
    assert_eq!(chat.click("Оформить").await, RouteOutcome::Handled);
    chat.expect_callback_answer().without_text();
    chat.expect_no_more_requests();
}

#[tokio::test]
#[should_panic(
    expected = "no inline button \"Кофе\" in chat 1; visible buttons: [\"Оформить\", \"Сайт\"]"
)]
async fn clicking_a_replaced_button_lists_the_visible_ones() {
    let bot = TestBot::new(shop());
    let mut chat = bot.private_chat(fake::user());
    chat.send("/catalog").await;
    chat.click("Кофе").await;
    chat.click("Кофе").await;
}

#[tokio::test]
#[should_panic(expected = "the button \"Сайт\" has no callback data")]
async fn clicking_a_link_button_is_refused() {
    let bot = TestBot::new(shop());
    let mut chat = bot.private_chat(fake::user());
    chat.send("/catalog").await;
    chat.click("Сайт").await;
}

#[tokio::test]
async fn messages_get_chat_wide_ids_command_entities_and_the_dialog_user() {
    let bot = TestBot::new(Router::new().message(any(), describe));
    let user = fake::user()
        .id(UserId(7))
        .first_name("Иван")
        .username("ivan");
    let mut chat = bot.private_chat(user);
    assert_eq!(chat.chat().id, ChatId(7));
    assert_eq!(chat.chat().kind, ChatType::Private);
    assert_eq!(chat.chat().first_name.as_deref(), Some("Иван"));
    assert_eq!(chat.chat().username.as_deref(), Some("ivan"));

    chat.send("/start сейчас").await;
    chat.expect_message()
        .text("id=1 entities=1 photo=- от Иван");
    chat.send("просто текст").await;
    chat.expect_message()
        .text("id=3 entities=0 photo=- от Иван");
    chat.send_photo().await;
    chat.expect_message()
        .text("id=5 entities=0 photo=photo-1 от Иван");
    chat.send_message(fake::message().text("с подписью").message_thread_id(9))
        .await;
    assert_eq!(chat.expect::<SendMessage>().message_thread_id, Some(9));
}

#[tokio::test]
async fn group_members_share_the_chat_and_channels_deliver_posts() {
    let router = Router::new()
        .message(any(), describe)
        .channel_post(any(), describe);
    let bot = TestBot::new(router);
    let mut ivan = bot.group(fake::user().id(UserId(7)).first_name("Иван"));
    let mut anna = ivan.with_user(fake::user().id(UserId(8)).first_name("Анна"));
    assert_eq!(ivan.chat().kind, ChatType::Supergroup);
    assert_eq!(ivan.chat().id, anna.chat().id);
    assert_eq!(anna.user().map(|user| user.id), Some(UserId(8)));

    ivan.send("привет").await;
    ivan.expect_message()
        .text("id=1 entities=0 photo=- от Иван");
    anna.send("и тебе").await;
    anna.expect_message()
        .text("id=3 entities=0 photo=- от Анна");

    let mut channel = bot.channel();
    assert_eq!(channel.chat().kind, ChatType::Channel);
    assert_ne!(channel.chat().id, ivan.chat().id);
    assert!(channel.user().is_none());
    channel.send("новость").await;
    channel
        .expect_message()
        .text("id=1 entities=0 photo=- от никто");
    channel.expect_no_more_requests();
}

#[tokio::test]
#[should_panic(expected = "this channel dialog has no user to click buttons")]
async fn channel_dialogs_need_a_user_to_click() {
    let bot = TestBot::new(Router::new().channel_post(any(), catalog));
    let mut channel = bot.channel();
    channel.send("/catalog").await;
    channel.click("Кофе").await;
}

#[tokio::test]
async fn typed_expectations_return_the_request_payload_in_any_order() {
    let bot = TestBot::new(Router::new().message(any(), typing_then_photo));
    let mut chat = bot.private_chat(fake::user());
    chat.send("котика!").await;
    let photo = chat.expect::<SendPhoto>();
    assert_eq!(photo.caption.as_deref(), Some("Котик"));
    let action = chat.expect::<SendChatAction>();
    assert_eq!(
        serde_json::to_value(action).unwrap()["action"],
        "upload_photo"
    );
    chat.expect_no_more_requests();
}

#[tokio::test]
async fn photo_answers_count_as_messages_with_their_caption() {
    let bot = TestBot::new(Router::new().message(any(), typing_then_photo));
    let mut chat = bot.private_chat(fake::user());
    chat.send("котика!").await;
    let message = chat.expect_message();
    assert_eq!(message.method(), "sendPhoto");
    message.text("Котик");
}

#[tokio::test]
async fn expectations_only_see_requests_made_after_the_last_action() {
    let bot = TestBot::new(signup());
    let mut chat = bot.private_chat(fake::user());
    chat.send("/signup").await;
    chat.send("Иван").await;
    chat.expect_message().text("Сколько тебе лет?");
    chat.expect_no_more_requests();
    assert_eq!(bot.journal().remaining_requests().unwrap(), 2);
}

#[tokio::test]
async fn dialogs_check_requests_for_their_own_chat() {
    let admin_user = fake::user().id(UserId(100)).first_name("Админ");
    let bot = TestBot::new(Router::new().message(any(), notify_admin)).data(AdminChat(ChatId(100)));
    let admin = bot.private_chat(admin_user);
    let mut chat = bot.private_chat(fake::user().id(UserId(7)));

    chat.send("хочу заявку").await;
    chat.expect_message().text("Заявка принята");
    admin.expect_message().text("Новая заявка");
    chat.expect_no_more_requests();
    admin.expect_no_more_requests();
}

#[tokio::test]
#[should_panic(expected = "but the bot also made: [\"sendMessage\"]")]
async fn unchecked_requests_fail_the_final_check() {
    let bot = TestBot::new(Router::new().message(any(), notify_admin)).data(AdminChat(ChatId(100)));
    let mut chat = bot.private_chat(fake::user().id(UserId(7)));
    chat.send("хочу заявку").await;
    chat.expect_message().text("Заявка принята");
    chat.expect_no_more_requests();
}

#[tokio::test]
#[should_panic(
    expected = "expected a message edit after the last action in chat 1; unchecked requests: [\"sendMessage\"]"
)]
async fn a_missing_request_lists_what_the_bot_did_instead() {
    let bot = TestBot::new(shop());
    let mut chat = bot.private_chat(fake::user());
    chat.send("/catalog").await;
    chat.expect_edit();
}

#[tokio::test]
#[should_panic(expected = "carries a different text")]
async fn a_different_text_fails_the_expectation() {
    let bot = TestBot::new(shop());
    let mut chat = bot.private_chat(fake::user());
    chat.send("/catalog").await;
    chat.expect_message().text("Меню:");
}

#[tokio::test]
#[should_panic(expected = "does not reply to the last message sent in the dialog")]
async fn a_plain_answer_is_not_a_reply() {
    let bot = TestBot::new(shop());
    let mut chat = bot.private_chat(fake::user());
    chat.send("/catalog").await;
    chat.expect_message().replies_to_last();
}

#[tokio::test]
#[should_panic(expected = "no button was clicked in this dialog")]
async fn callback_answers_need_a_click() {
    let bot = TestBot::new(shop());
    let mut chat = bot.private_chat(fake::user());
    chat.send("/catalog").await;
    chat.expect_callback_answer();
}

#[tokio::test]
#[should_panic(expected = "the bot failed to handle the update")]
async fn handler_errors_fail_the_action() {
    let bot = TestBot::new(shop());
    bot.telegram()
        .script(
            MockResponse::error::<SendMessage>(403, "Forbidden: bot was blocked by the user")
                .unwrap(),
        )
        .unwrap();
    let mut chat = bot.private_chat(fake::user());
    chat.send("/catalog").await;
}

#[tokio::test]
async fn unhandled_actions_report_their_outcome() {
    let bot = TestBot::new(shop());
    let mut chat = bot.private_chat(fake::user());
    assert_eq!(chat.send("мимо").await, RouteOutcome::Unhandled);
    chat.expect_no_more_requests();
}
