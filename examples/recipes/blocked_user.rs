use std::collections::BTreeSet;
use std::sync::Arc;

use paperplane::prelude::*;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Default)]
pub(crate) struct Audience {
    blocked: Arc<RwLock<BTreeSet<UserId>>>,
}

impl Audience {
    async fn blocked_count(&self) -> usize {
        self.blocked.read().await.len()
    }

    async fn mark_blocked(&self, user: UserId) {
        self.blocked.write().await.insert(user);
    }
}

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("notify"), notify)
        .message(command("audience"), report)
        .error(api_error(ApiErrorKind::BotBlocked), forget)
}

async fn notify(msg: Ctx<Message>) -> HandlerResult {
    msg.answer("Напоминание: сдайте отчёт до пятницы").await?;
    Ok(())
}

async fn report(msg: Ctx<Message>, audience: Data<Audience>) -> HandlerResult {
    msg.answer(format!(
        "Заблокировали бота: {}",
        audience.blocked_count().await
    ))
    .await?;
    Ok(())
}

async fn forget(error: ErrorEvent, audience: Data<Audience>) -> HandlerResult {
    if let Some(user) = error.user() {
        audience.mark_blocked(user.id).await;
        tracing::info!(user = user.id.0, "the user has blocked the bot");
    }
    Ok(())
}
