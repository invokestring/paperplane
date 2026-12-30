use paperplane::prelude::*;

pub(crate) const ADMINS: [UserId; 2] = [UserId(42), UserId(43)];

pub(crate) fn router() -> Router {
    Router::new().include(restricted().filter(from_users(ADMINS)))
}

fn restricted() -> Router {
    Router::new()
        .message(command("stats"), stats)
        .message(command("logs"), logs)
}

async fn stats(msg: Ctx<Message>) -> HandlerResult {
    msg.answer("Пользователей за сутки: 128").await?;
    Ok(())
}

async fn logs(msg: Ctx<Message>) -> HandlerResult {
    msg.answer(text![pre_with_language(
        "WARN flood wait 3s\nINFO update handled",
        "log"
    )])
    .await?;
    Ok(())
}
