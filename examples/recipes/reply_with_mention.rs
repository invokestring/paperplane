use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new().message(command("hello"), greet)
}

async fn greet(msg: Ctx<Message>, user: User) -> HandlerResult {
    let mut greeting = text!["Привет, ", user.mention(), "!"];
    if let Some(other) = msg.reply_to_message.as_ref().and_then(|m| m.from.as_ref()) {
        greeting = text![greeting, " Передам привет ", other.mention(), "."];
    }
    msg.reply(greeting).await?;
    Ok(())
}
