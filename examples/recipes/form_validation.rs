use paperplane::prelude::*;

#[derive(States, Clone, Copy, PartialEq, Eq)]
enum Subscribe {
    Email,
}

#[derive(Default, Serialize, Deserialize)]
struct Subscription {
    email: String,
}

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("email"), ask)
        .message(state(Subscribe::Email) & text(), save)
}

fn looks_like_email(value: &str) -> bool {
    value.split_once('@').is_some_and(|(name, domain)| {
        !name.is_empty()
            && domain.contains('.')
            && !domain.starts_with('.')
            && !domain.ends_with('.')
    })
}

async fn ask(msg: Ctx<Message>, fsm: Fsm<Subscribe, Subscription>) -> HandlerResult {
    fsm.set(Subscribe::Email).await?;
    msg.answer("Пришлите адрес почты для подписки").await?;
    Ok(())
}

async fn save(
    msg: Ctx<Message>,
    Text(value): Text,
    fsm: Fsm<Subscribe, Subscription>,
) -> HandlerResult {
    if !looks_like_email(&value) {
        msg.reply("Нужен адрес вида name@example.com").await?;
        return Ok(());
    }
    fsm.update(move |subscription| subscription.email = value)
        .await?;
    let subscription = fsm.data().await?;
    fsm.clear().await?;
    msg.answer(text!["Подписка оформлена: ", code(subscription.email)])
        .await?;
    Ok(())
}
