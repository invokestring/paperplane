use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    let groups = chat_type(ChatType::Group) | chat_type(ChatType::Supergroup);
    Router::new()
        .message(command("where") & chat_type(ChatType::Private), in_private)
        .message(command("where") & groups, in_group)
}

async fn in_private(msg: Ctx<Message>) -> HandlerResult {
    msg.answer("Это личный чат: пишу только вам").await?;
    Ok(())
}

async fn in_group(msg: Ctx<Message>) -> HandlerResult {
    msg.reply(text!["Это группа ", bold(msg.chat.title_or_name())])
        .await?;
    Ok(())
}
