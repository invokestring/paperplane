use std::time::Duration;

use tokio::time::Instant;
use tracing::Span;

use crate::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RetryReason {
    FloodWait,
    Timeout,
    Network,
}

impl RetryReason {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::FloodWait => "flood_wait",
            Self::Timeout => "timeout",
            Self::Network => "network",
        }
    }
}

fn outcome<T>(result: &Result<T, Error>) -> &'static str {
    match result {
        Ok(_) => "ok",
        Err(Error::Api { .. }) => "api_error",
        Err(Error::Timeout { .. }) => "timeout",
        Err(Error::Transport { .. }) => "transport_error",
        Err(Error::Encode { .. }) => "encode_error",
        Err(Error::Decode { .. }) => "decode_error",
        Err(Error::MissingResult { .. }) => "missing_result",
    }
}

pub(crate) fn finished<T>(
    method: &'static str,
    started: Instant,
    attempts: i64,
    result: &Result<T, Error>,
) {
    let outcome = outcome(result);
    let elapsed = started.elapsed();
    let elapsed_ms = elapsed.as_secs_f64() * 1_000.0;
    Span::current()
        .record("attempts", attempts)
        .record("outcome", outcome)
        .record("elapsed_ms", elapsed_ms);
    tracing::trace!(
        target: "paperplane::request",
        method,
        attempts,
        outcome,
        elapsed_ms,
        "Telegram request finished"
    );
    #[cfg(feature = "metrics")]
    record_request(method, outcome, elapsed, result);
}

#[cfg(feature = "metrics")]
fn record_request<T>(
    method: &'static str,
    outcome: &'static str,
    elapsed: Duration,
    result: &Result<T, Error>,
) {
    metrics::counter!("paperplane_requests_total", "method" => method, "outcome" => outcome)
        .increment(1);
    metrics::histogram!("paperplane_request_duration_seconds", "method" => method)
        .record(elapsed.as_secs_f64());
    if let Err(Error::Api { source, .. }) = result {
        metrics::counter!(
            "paperplane_api_errors_total",
            "method" => method,
            "code" => source.code.to_string()
        )
        .increment(1);
    }
}

pub(crate) fn retrying(method: &'static str, attempt: i64, reason: RetryReason, delay: Duration) {
    #[cfg(feature = "metrics")]
    if reason == RetryReason::FloodWait {
        metrics::counter!("paperplane_flood_wait_total", "method" => method).increment(1);
        metrics::histogram!("paperplane_flood_wait_seconds", "method" => method)
            .record(delay.as_secs_f64());
    }
    tracing::debug!(
        target: "paperplane::retry",
        method,
        attempt,
        delay_ms = delay.as_millis(),
        reason = reason.as_str(),
        "retrying Telegram request"
    );
}
