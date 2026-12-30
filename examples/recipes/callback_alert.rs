use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("secret"), offer)
        .callback_query(callback_data_eq("secret:reveal"), reveal)
}

async fn offer(msg: Ctx<Message>) -> HandlerResult {
    let keyboard = InlineKeyboard::new()
        .button(Button::callback_data("Показать код", "secret:reveal"))
        .build()?;
    msg.answer("Промокод спрятан под кнопкой")
        .reply_markup(keyboard)
        .await?;
    Ok(())
}

async fn reveal(callback: Ctx<CallbackQuery>) -> HandlerResult {
    callback
        .answer()
        .text("Промокод: PAPERPLANE-2026")
        .show_alert(true)
        .cache_time(60)
        .await?;
    Ok(())
}
