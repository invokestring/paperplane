use paperplane::prelude::*;

const ARCHIVE: ChatId = ChatId(-1_001_000_000_001);

pub(crate) fn router() -> Router {
    Router::new().message(command("save"), save)
}

async fn save(msg: Ctx<Message>) -> HandlerResult {
    let Some(target) = msg.reply_to_message.as_deref() else {
        msg.reply("Ответьте командой /save на сообщение").await?;
        return Ok(());
    };
    let bot = msg.bot();
    bot.forward_message(ARCHIVE, msg.chat.id, target.message_id)
        .await?;
    bot.copy_message(ARCHIVE, msg.chat.id, target.message_id)
        .disable_notification(true)
        .await?;
    msg.reply("Переслал с указанием автора и положил копию без него")
        .await?;
    Ok(())
}
