use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new().message(command("link"), permalink)
}

async fn permalink(msg: Ctx<Message>) -> HandlerResult {
    let target = msg.reply_to_message.as_deref().unwrap_or(&msg);
    match target.link() {
        Some(url) => {
            msg.reply(text!["Постоянная ссылка: ", link("открыть", url)])
                .await?;
        }
        None => {
            msg.reply("Ссылки на сообщения есть только в супергруппах и каналах")
                .await?;
        }
    }
    Ok(())
}
