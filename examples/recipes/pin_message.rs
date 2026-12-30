use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("pin"), pin)
        .message(command("unpin"), unpin)
}

async fn pin(msg: Ctx<Message>, bot: Bot) -> HandlerResult {
    let Some(target) = msg.reply_to_message.as_deref() else {
        msg.reply("Ответьте командой /pin на сообщение").await?;
        return Ok(());
    };
    bot.pin_chat_message(msg.chat.id, target.message_id)
        .disable_notification(true)
        .await?;
    msg.answer("Закрепил без уведомления").await?;
    Ok(())
}

async fn unpin(msg: Ctx<Message>, bot: Bot) -> HandlerResult {
    bot.unpin_all_chat_messages(msg.chat.id).await?;
    msg.answer("Открепил все сообщения").await?;
    Ok(())
}
