use paperplane::prelude::*;

const HIDE: &str = "Скрыть клавиатуру";

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("menu"), show)
        .message(text_eq(HIDE), hide)
}

async fn show(msg: Ctx<Message>) -> HandlerResult {
    let keyboard = ReplyKeyboard::new()
        .buttons([
            ReplyButton::text("Каталог"),
            ReplyButton::text("Корзина"),
            ReplyButton::text(HIDE),
        ])
        .adjust([2, 1])
        .resize_keyboard(true)
        .input_field_placeholder("Выберите раздел");
    msg.answer("Чем помочь?").reply_markup(keyboard).await?;
    Ok(())
}

async fn hide(msg: Ctx<Message>) -> HandlerResult {
    msg.answer("Клавиатура убрана")
        .reply_markup(ReplyKeyboardRemove::new())
        .await?;
    Ok(())
}
