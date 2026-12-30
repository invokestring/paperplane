use std::time::Duration;

use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new().message(command("slow"), build_report.with(ChatAction::Typing))
}

async fn build_report(msg: Ctx<Message>) -> HandlerResult {
    tokio::time::sleep(Duration::from_secs(6)).await;
    msg.answer("Отчёт собран: 128 заказов за неделю").await?;
    Ok(())
}
