use paperplane::prelude::*;

const POPULAR: i64 = 10;

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("like"), like)
        .message_reaction_count(any(), celebrate)
}

async fn like(msg: Ctx<Message>, bot: Bot) -> HandlerResult {
    let Some(target) = msg.reply_to_message.as_deref() else {
        msg.reply("Ответьте командой /like на сообщение").await?;
        return Ok(());
    };
    bot.set_message_reaction(msg.chat.id, target.message_id)
        .reaction([ReactionType::emoji("👍")])
        .is_big(true)
        .await?;
    Ok(())
}

async fn celebrate(counts: Ctx<MessageReactionCountUpdated>, bot: Bot) -> HandlerResult {
    let total: i64 = counts
        .reactions
        .iter()
        .map(|reaction| reaction.total_count)
        .sum();
    if total < POPULAR {
        return Ok(());
    }
    bot.send_message(
        counts.chat.id,
        format!("Пост #{} собрал {total} реакций!", counts.message_id),
    )
    .await?;
    Ok(())
}
