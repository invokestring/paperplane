use std::sync::atomic::{AtomicU64, Ordering};

use paperplane::prelude::*;

#[derive(Debug, Default)]
pub(crate) struct Visits {
    total: AtomicU64,
}

impl Visits {
    fn record(&self) -> u64 {
        self.total.fetch_add(1, Ordering::Relaxed) + 1
    }
}

pub(crate) fn router() -> Router {
    Router::new().message(command("visits"), count)
}

async fn count(msg: Ctx<Message>, visits: Data<Visits>) -> HandlerResult {
    msg.answer(format!("Вы {}-й посетитель", visits.record()))
        .await?;
    Ok(())
}
