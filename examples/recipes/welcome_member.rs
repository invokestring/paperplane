use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new().message(content(ContentType::NewChatMembers), welcome)
}

async fn welcome(msg: Ctx<Message>, members: Vec<User>) -> HandlerResult {
    let names: Vec<String> = members
        .iter()
        .filter(|member| !member.is_bot)
        .map(UserExt::full_name)
        .collect();
    if names.is_empty() {
        return Ok(());
    }
    msg.answer(text![
        "Добро пожаловать, ",
        bold(names.join(", ")),
        "! Правила — в закреплённом сообщении."
    ])
    .await?;
    Ok(())
}
