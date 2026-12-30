use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new().message(command("pong"), pong)
}

async fn pong(msg: Ctx<Message>, reply: WebhookReply) -> HandlerResult {
    reply.send(msg.answer("pong")).await?;
    Ok(())
}
