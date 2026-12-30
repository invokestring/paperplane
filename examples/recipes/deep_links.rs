use paperplane::prelude::*;

const BOT_USERNAME: &str = "paperplane_demo_bot";

pub(crate) fn router() -> Router {
    Router::new()
        .message(deep_link(), welcome_referral)
        .message(command("invite"), share_link)
}

async fn welcome_referral(msg: Ctx<Message>, link: DeepLink) -> HandlerResult {
    let source = link.payload.strip_prefix("ref-").unwrap_or(&link.payload);
    msg.answer(text!["Вы пришли по приглашению ", code(source)])
        .await?;
    Ok(())
}

async fn share_link(msg: Ctx<Message>, user: User) -> HandlerResult {
    let invite = deep_link::start(BOT_USERNAME, format!("ref-{}", user.id.0))?;
    msg.answer(text!["Ваша ссылка: ", code(invite)]).await?;
    Ok(())
}
