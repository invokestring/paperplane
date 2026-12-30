use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("location"), ask)
        .message(content(ContentType::Location), confirm)
}

async fn ask(msg: Ctx<Message>) -> HandlerResult {
    let keyboard = ReplyKeyboard::new()
        .button(ReplyButton::request_location("Отправить геопозицию"))
        .one_time_keyboard(true)
        .resize_keyboard(true);
    msg.answer("Откуда доставить заказ?")
        .reply_markup(keyboard)
        .await?;
    Ok(())
}

async fn confirm(msg: Ctx<Message>, location: Location) -> HandlerResult {
    msg.answer(format!(
        "Принято: {:.4}, {:.4}",
        location.latitude, location.longitude
    ))
    .reply_markup(ReplyKeyboardRemove::new())
    .await?;
    Ok(())
}
