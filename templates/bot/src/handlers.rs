use paperplane::prelude::*;

const ABOUT: &str = "about";

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("start"), start)
        .message(text(), echo)
        .callback_query(callback_data_eq(ABOUT), about)
}

async fn start(msg: Ctx<Message>, user: User) -> HandlerResult {
    let keyboard = InlineKeyboard::new()
        .button(Button::callback("О боте", ABOUT.to_owned()))
        .build()?;
    msg.answer(format!("Привет, {}!", user.first_name))
        .reply_markup(keyboard)
        .await?;
    Ok(())
}

async fn echo(msg: Ctx<Message>, Text(text): Text) -> HandlerResult {
    msg.answer(text).await?;
    Ok(())
}

async fn about(callback: Ctx<CallbackQuery>) -> HandlerResult {
    callback.answer().await?;
    callback
        .edit_text("Бот на paperplane. Пришлите любой текст, и он вернётся обратно.")
        .await?;
    Ok(())
}

pub(crate) async fn report(error: ErrorEvent) -> HandlerResult {
    tracing::error!(error = %error, update = ?error.update_id(), "handler failed");
    Ok(())
}
