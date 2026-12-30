use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new().message(command("clean"), clean)
}

async fn clean(msg: Ctx<Message>, bot: Bot) -> HandlerResult {
    if let Some(target) = msg.reply_to_message.as_deref() {
        bot.delete_message(msg.chat.id, target.message_id).await?;
    }
    msg.delete().await?;
    Ok(())
}
