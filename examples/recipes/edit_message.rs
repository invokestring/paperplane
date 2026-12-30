use paperplane::prelude::*;

#[derive(CallbackData, Clone)]
#[callback(prefix = "counter")]
struct Increment {
    value: u32,
}

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("counter"), start)
        .callback_query(callback::<Increment>(), increment)
}

fn keyboard(value: u32) -> Result<InlineKeyboardMarkup, KeyboardError> {
    InlineKeyboard::new()
        .button(Button::callback("+1", Increment { value: value + 1 }))
        .build()
}

async fn start(msg: Ctx<Message>) -> HandlerResult {
    msg.answer("Счётчик: 0").reply_markup(keyboard(0)?).await?;
    Ok(())
}

async fn increment(callback: Ctx<CallbackQuery>, pressed: Increment) -> HandlerResult {
    callback.answer().await?;
    callback
        .edit_text(format!("Счётчик: {}", pressed.value))
        .reply_markup(keyboard(pressed.value)?)
        .await?;
    Ok(())
}
