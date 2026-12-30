use tokio::time::Instant;

use crate::{Context, HandlerError, HandlerResult, RouteOutcome, generated};

fn kind(context: &Context) -> &'static str {
    generated::event_kind(context).unwrap_or("unknown")
}

pub(crate) struct UpdateObservation {
    kind: &'static str,
    started: Instant,
    outcome: &'static str,
}

impl UpdateObservation {
    pub(crate) fn start(context: &Context) -> Self {
        Self {
            kind: kind(context),
            started: Instant::now(),
            outcome: "cancelled",
        }
    }

    pub(crate) fn finish(&mut self, result: &Result<RouteOutcome, HandlerError>) {
        self.outcome = match result {
            Ok(RouteOutcome::Handled) => "handled",
            Ok(RouteOutcome::Unhandled) => "unhandled",
            Err(_) => "error",
        };
    }
}

impl Drop for UpdateObservation {
    fn drop(&mut self) {
        metrics::counter!("paperplane_updates_total", "kind" => self.kind, "outcome" => self.outcome)
            .increment(1);
        metrics::histogram!("paperplane_update_duration_seconds", "kind" => self.kind)
            .record(self.started.elapsed().as_secs_f64());
    }
}

pub(crate) struct HandlerTiming {
    kind: &'static str,
    started: Instant,
}

impl HandlerTiming {
    pub(crate) fn start(context: &Context) -> Self {
        Self {
            kind: kind(context),
            started: Instant::now(),
        }
    }

    pub(crate) fn finish(self, result: HandlerResult) -> HandlerResult {
        metrics::histogram!("paperplane_handler_duration_seconds", "kind" => self.kind)
            .record(self.started.elapsed().as_secs_f64());
        result
    }
}
