use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new()
        .my_chat_member(chat_member_transition(ChatMemberTransitions::JOIN), added)
        .my_chat_member(
            chat_member_transition(ChatMemberTransitions::LEAVE),
            removed,
        )
}

async fn added(event: Ctx<ChatMemberUpdated>, bot: Bot) -> HandlerResult {
    bot.send_message(
        event.chat.id,
        "Спасибо, что добавили меня! /menu — что я умею",
    )
    .await?;
    Ok(())
}

async fn removed(event: Ctx<ChatMemberUpdated>) -> HandlerResult {
    tracing::info!(chat = event.chat.id.0, "the bot was removed from the chat");
    Ok(())
}
