use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new().chat_join_request(any(), screen)
}

fn looks_like_spam(bio: Option<&str>) -> bool {
    bio.is_some_and(|bio| bio.contains("http://") || bio.contains("https://"))
}

async fn screen(request: Ctx<ChatJoinRequest>, bot: Bot) -> HandlerResult {
    if looks_like_spam(request.bio.as_deref()) {
        request.decline().await?;
        return Ok(());
    }
    request.approve().await?;
    bot.send_message(
        request.user_chat_id,
        "Заявка одобрена, добро пожаловать в сообщество!",
    )
    .await?;
    Ok(())
}
