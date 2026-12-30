use std::collections::VecDeque;
use std::time::Duration;

use paperplane_client::{Bot, Error as ClientError};
use paperplane_types::Update;
use tokio::time::{Instant, sleep, sleep_until};

use crate::Router;

mod run;

pub use run::PollingRunError;

const BATCH_LIMIT: u8 = 100;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PollingError {
    #[error("failed to delete the webhook before polling: {source}")]
    Startup {
        #[source]
        source: ClientError,
    },
    #[error("Telegram did not confirm deletion of the webhook")]
    WebhookNotDeleted,
    #[error("failed to poll updates: {source}")]
    Request {
        #[source]
        source: ClientError,
    },
    #[error("failed to confirm the last polling offset: {source}")]
    Confirm {
        #[source]
        source: ClientError,
    },
    #[error("update ID {update_id} has no representable next offset")]
    InvalidUpdateId { update_id: i64 },
}

#[derive(Debug)]
pub struct Polling {
    bot: Bot,
    allowed_updates: Vec<&'static str>,
    drop_pending: bool,
    timeout: u32,
    shutdown_timeout: Duration,
    initialized: bool,
    offset: Option<i64>,
    buffered: VecDeque<Update>,
    backoff: Backoff,
    retry_at: Option<Instant>,
    random: fastrand::Rng,
}

impl Polling {
    #[must_use]
    pub fn new(bot: Bot, router: &Router) -> Self {
        Self {
            bot,
            allowed_updates: router.allowed_updates(),
            drop_pending: false,
            timeout: 30,
            shutdown_timeout: Duration::from_secs(30),
            initialized: false,
            offset: None,
            buffered: VecDeque::new(),
            backoff: Backoff::default(),
            retry_at: None,
            random: fastrand::Rng::new(),
        }
    }

    #[must_use]
    pub fn drop_pending_updates(mut self, value: impl Into<bool>) -> Self {
        self.drop_pending = value.into();
        self
    }

    #[must_use]
    pub fn timeout(mut self, seconds: impl Into<u32>) -> Self {
        self.timeout = seconds.into();
        self
    }

    pub async fn next_update(&mut self) -> Result<Update, PollingError> {
        self.initialize().await?;
        loop {
            if let Some(update) = self.take_buffered() {
                return update;
            }
            let updates = self.fetch_batch(self.offset, self.timeout).await?;
            self.buffered.extend(updates);
        }
    }

    async fn initialize(&mut self) -> Result<(), PollingError> {
        if !self.initialized {
            let deleted = self
                .bot
                .delete_webhook()
                .drop_pending_updates(self.drop_pending)
                .await
                .map_err(|source| PollingError::Startup { source })?;
            if !deleted {
                return Err(PollingError::WebhookNotDeleted);
            }
            self.initialized = true;
        }
        Ok(())
    }

    fn take_buffered(&mut self) -> Option<Result<Update, PollingError>> {
        self.buffered.pop_front().map(|update| {
            let offset = update
                .update_id
                .checked_add(1)
                .ok_or(PollingError::InvalidUpdateId {
                    update_id: update.update_id,
                })?;
            self.offset = Some(self.offset.map_or(offset, |current| current.max(offset)));
            Ok(update)
        })
    }

    async fn fetch_batch(
        &mut self,
        offset: Option<i64>,
        timeout: u32,
    ) -> Result<Vec<Update>, PollingError> {
        loop {
            if let Some(retry_at) = self.retry_at {
                sleep_until(retry_at).await;
                self.retry_at = None;
            }
            let mut request = self
                .bot
                .get_updates()
                .limit(i64::from(BATCH_LIMIT))
                .timeout(i64::from(timeout))
                .allowed_updates(self.allowed_updates.iter().copied());
            if let Some(offset) = offset {
                request = request.offset(offset);
            }
            match request.await {
                Ok(updates) => {
                    self.backoff = Backoff::default();
                    return Ok(updates);
                }
                Err(source) => {
                    let Some(delay) = self.retry_delay(&source) else {
                        return Err(PollingError::Request { source });
                    };
                    self.retry_at = Some(sleep(delay).deadline());
                }
            }
        }
    }

    pub async fn confirm(&self) -> Result<(), PollingError> {
        self.confirm_offset(self.offset).await
    }

    async fn confirm_offset(&self, offset: Option<i64>) -> Result<(), PollingError> {
        if let Some(offset) = offset {
            self.bot
                .get_updates()
                .offset(offset)
                .limit(1)
                .timeout(0)
                .allowed_updates(self.allowed_updates.iter().copied())
                .await
                .map_err(|source| PollingError::Confirm { source })?;
        }
        Ok(())
    }

    fn retry_delay(&mut self, error: &ClientError) -> Option<Duration> {
        match error {
            ClientError::Api { source, .. } if source.code == 429 => Some(
                source
                    .retry_after()
                    .unwrap_or_else(|| self.backoff.next(&mut self.random)),
            ),
            ClientError::Api { source, .. } if (500..600).contains(&source.code) => {
                Some(self.backoff.next(&mut self.random))
            }
            ClientError::Decode {
                status: 500..=599, ..
            }
            | ClientError::Timeout { .. } => Some(self.backoff.next(&mut self.random)),
            ClientError::Transport { source, .. } if source.is_retryable() => {
                Some(self.backoff.next(&mut self.random))
            }
            _ => None,
        }
    }
}

#[derive(Debug)]
struct Backoff {
    cap_millis: u64,
}

impl Default for Backoff {
    fn default() -> Self {
        Self { cap_millis: 500 }
    }
}

impl Backoff {
    fn next(&mut self, random: &mut fastrand::Rng) -> Duration {
        let delay = random.u64(self.cap_millis / 2..=self.cap_millis);
        self.cap_millis = (self.cap_millis * 2).min(30_000);
        Duration::from_millis(delay)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_grows_to_a_cap_and_has_nonzero_varied_jitter() {
        let mut backoff = Backoff::default();
        let mut random = fastrand::Rng::with_seed(42);
        for cap in [500, 1_000, 2_000, 4_000, 8_000, 16_000, 30_000, 30_000] {
            let delay = backoff.next(&mut random);
            assert!((Duration::from_millis(cap / 2)..=Duration::from_millis(cap)).contains(&delay));
        }
        let samples: Vec<_> = (0..20).map(|_| backoff.next(&mut random)).collect();
        assert!(samples.windows(2).any(|pair| pair[0] != pair[1]));
        assert!(
            samples
                .iter()
                .all(|delay| *delay <= Duration::from_secs(30))
        );
    }
}
