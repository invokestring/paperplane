use paperplane_dispatch::filters::{any, callback_data_eq, command};
use paperplane_dispatch::{Ctx, Data, HandlerResult, MediaGroup, Router};
use paperplane_test::prelude::*;
use paperplane_types::{
    CallbackQuery, ChatId, InlineKeyboardMarkup, InputFile, Message, ParseMode,
    ReplyKeyboardMarkup, ReplyKeyboardRemove, ReplyParameters, UserId,
};
use serde_json::json;

struct AdminChat(ChatId);

fn inline_keyboard(buttons: &[(&str, &str)]) -> InlineKeyboardMarkup {
    let row: Vec<_> = buttons
        .iter()
        .map(|(text, data)| json!({"text": text, "callback_data": data}))
        .collect();
    serde_json::from_value(
        json!({"inline_keyboard": [row, [{"text": "Сайт", "url": "https://example.com"}]]}),
    )
    .unwrap()
}

fn contact_keyboard() -> ReplyKeyboardMarkup {
    serde_json::from_value(json!({
        "keyboard": [[{"text": "Телефон"}, {"text": "Почта"}], [{"text": "Не надо"}]],
        "resize_keyboard": true
    }))
    .unwrap()
}

fn reply_to(message: &Message) -> ReplyParameters {
    serde_json::from_value(json!({"message_id": message.message_id})).unwrap()
}

async fn catalog(msg: Ctx<Message>) -> HandlerResult {
    msg.answer("Каталог:")
        .reply_markup(inline_keyboard(&[("Кофе", "coffee"), ("Чай", "tea")]))
        .await?;
    Ok(())
}

async fn buy_coffee(callback: Ctx<CallbackQuery>) -> HandlerResult {
    callback.answer().text("Добавлено в корзину").await?;
    callback
        .edit_text("Кофе в корзине")
        .reply_markup(inline_keyboard(&[("Оформить", "checkout")]))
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

async fn ask_contact(msg: Ctx<Message>) -> HandlerResult {
    msg.answer("Как с вами связаться?")
        .reply_markup(contact_keyboard())
        .await?;
    Ok(())
}

async fn thank(msg: Ctx<Message>) -> HandlerResult {
    msg.answer("<b>Спасибо!</b>\nМы свяжемся с вами.\nХорошего дня")
        .parse_mode(ParseMode::Html)
        .reply_parameters(reply_to(&msg))
        .reply_markup(ReplyKeyboardRemove::new())
        .await?;
    msg.delete().await?;
    Ok(())
}

async fn send_cat(msg: Ctx<Message>) -> HandlerResult {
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
    msg.bot()
        .send_message("@news", "Заявок стало больше")
        .await?;
    msg.answer("Заявка принята").await?;
    Ok(())
}

async fn count_album(group: Ctx<MediaGroup>) -> HandlerResult {
    group
        .answer(format!("Получено фото: {}", group.messages.len()))
        .await?;
    Ok(())
}

async fn echo(msg: Ctx<Message>) -> HandlerResult {
    msg.answer(msg.text.clone().unwrap_or_default()).await?;
    Ok(())
}

fn shop() -> Router {
    Router::new()
        .message(command("catalog"), catalog)
        .message(command("contact"), ask_contact)
        .message(command("cat"), send_cat)
        .callback_query(callback_data_eq("coffee"), buy_coffee)
        .callback_query(callback_data_eq("tea"), buy_tea)
        .message(any(), thank)
}

#[tokio::test]
async fn a_shop_conversation_reads_as_a_transcript() {
    let bot = TestBot::new(shop());
    let mut chat = bot.private_chat(fake::user().first_name("Иван"));
    chat.send("/catalog").await;
    chat.click("Чай").await;
    chat.click("Кофе").await;
    chat.send("/contact").await;
    chat.send("Телефон").await;
    chat.send("/cat").await;
    chat.send_photo().await;
    insta::assert_snapshot!(bot.transcript());
}

#[tokio::test]
async fn several_chats_share_one_transcript() {
    let router = Router::new()
        .message(any(), notify_admin)
        .channel_post(any(), echo);
    let bot = TestBot::new(router).data(AdminChat(ChatId(100)));
    let mut ivan = bot.group(fake::user().id(UserId(7)).first_name("Иван"));
    let mut anna = ivan.with_user(fake::user().id(UserId(8)).first_name("Анна"));
    let mut channel = bot.channel();
    ivan.send("хочу заявку").await;
    anna.send("и я").await;
    channel.send("новость\nв две строки").await;
    insta::assert_snapshot!(bot.transcript());
}

#[tokio::test(start_paused = true)]
async fn albums_are_marked_in_the_transcript() {
    let bot = TestBot::new(Router::new().media_group(any(), count_album));
    let mut chat = bot.private_chat(fake::user().first_name("Иван"));
    chat.send_photos(2).await;
    chat.send_album([fake::message().caption("документ")]).await;
    insta::assert_snapshot!(bot.transcript());
}

#[tokio::test]
async fn the_transcript_lists_updates_and_requests_in_order() {
    let bot = TestBot::new(Router::new().message(any(), echo));
    assert_eq!(bot.transcript(), "");
    let mut chat = bot.private_chat(fake::user().first_name("Иван"));
    chat.send("привет").await;
    bot.feed(fake::my_chat_member().update(900)).await.unwrap();
    chat.send("пока").await;
    assert_eq!(
        bot.transcript(),
        "→ Иван: привет\n← sendMessage: привет\n→ [my_chat_member]\n→ Иван: пока\n← sendMessage: пока"
    );
}
