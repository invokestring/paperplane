use std::time::Instant;

use tracing::{Instrument, Span, field};

use crate::{Context, HandlerResult, Middleware, Next, Skip, generated};

#[derive(Debug, Clone, Copy, Default)]
pub struct TracingMiddleware;

impl Middleware for TracingMiddleware {
    async fn handle(&self, context: Context, next: Next) -> HandlerResult {
        let span = tracing::info_span!(
            "update",
            update_id = context.update().update_id,
            kind = generated::event_kind(&context).unwrap_or("unknown"),
            chat_id = generated::chat_event(&context).map(|chat| chat.id.0),
            user_id = generated::user_event(&context).map(|user| user.id.0),
            outcome = field::Empty,
            elapsed_ms = field::Empty,
        );
        async move {
            let mut trace = UpdateTrace {
                span: Span::current(),
                started: Instant::now(),
                outcome: "cancelled",
            };
            let result = next.run(context).await;
            trace.outcome = match &result {
                Ok(()) => "handled",
                Err(error) if error.is::<Skip>() => "skipped",
                Err(_) => "error",
            };
            result
        }
        .instrument(span)
        .await
    }
}

struct UpdateTrace {
    span: Span,
    started: Instant,
    outcome: &'static str,
}

impl Drop for UpdateTrace {
    fn drop(&mut self) {
        self.span
            .record("outcome", self.outcome)
            .record("elapsed_ms", self.started.elapsed().as_secs_f64() * 1_000.0);
    }
}
