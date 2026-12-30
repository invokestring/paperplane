use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new().message(command("html"), show_markup)
}

async fn show_markup(msg: Ctx<Message>) -> HandlerResult {
    let Some(original) = msg.reply_to_message.as_deref() else {
        msg.reply("Ответьте командой /html на отформатированное сообщение")
            .await?;
        return Ok(());
    };
    msg.reply(text![
        "HTML: ",
        code(original.html_text()),
        "\n",
        "MarkdownV2: ",
        code(original.markdown_text())
    ])
    .await?;
    Ok(())
}
