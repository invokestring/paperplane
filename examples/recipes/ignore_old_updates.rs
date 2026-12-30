use std::time::{Duration, SystemTime, UNIX_EPOCH};

use paperplane::prelude::*;

const MAX_AGE: Duration = Duration::from_secs(600);

pub(crate) fn router() -> Router {
    Router::new()
        .layer(from_fn(drop_stale))
        .message(command("ping"), pong)
}

fn age(context: &Context) -> Option<Duration> {
    let UpdateKind::Message(message) = &context.update().kind else {
        return None;
    };
    let seconds = u64::try_from(message.date.0).ok()?;
    let sent = UNIX_EPOCH.checked_add(Duration::from_secs(seconds))?;
    SystemTime::now().duration_since(sent).ok()
}

async fn drop_stale(context: Context, next: Next) -> HandlerResult {
    if age(&context).is_some_and(|age| age > MAX_AGE) {
        tracing::warn!(
            update = context.update().update_id,
            "the update is older than the restart, skipping it"
        );
        return Err(Skip.into());
    }
    next.run(context).await
}

async fn pong(msg: Ctx<Message>) -> HandlerResult {
    msg.reply("pong").await?;
    Ok(())
}
