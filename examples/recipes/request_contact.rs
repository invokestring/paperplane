use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("phone"), ask)
        .message(content(ContentType::Contact), save)
}

async fn ask(msg: Ctx<Message>) -> HandlerResult {
    let keyboard = ReplyKeyboard::new()
        .button(ReplyButton::request_contact("Поделиться телефоном"))
        .one_time_keyboard(true)
        .resize_keyboard(true);
    msg.answer("Нужен телефон для курьера")
        .reply_markup(keyboard)
        .await?;
    Ok(())
}

async fn save(msg: Ctx<Message>, contact: Contact, user: User) -> HandlerResult {
    if contact.user_id != Some(user.id) {
        msg.reply("Это чужой контакт, пришлите свой номер").await?;
        return Ok(());
    }
    msg.answer(text!["Записал номер ", code(contact.phone_number)])
        .reply_markup(ReplyKeyboardRemove::new())
        .await?;
    Ok(())
}
