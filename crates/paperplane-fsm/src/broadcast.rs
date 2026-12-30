use std::future::IntoFuture;

use futures_util::stream::{FuturesUnordered, StreamExt};
use paperplane_client::{ApiErrorKind, Bot, Error, Method, Request};
use paperplane_types::{ChatId, Recipient};
use serde::{Deserialize, Serialize};

use crate::{MemoryStorage, Storage, StorageError, StorageKey};

mod record;

use record::{Fingerprint, Record};

const DEFAULT_CONCURRENCY: usize = 30;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum BroadcastError {
    #[error("broadcast concurrency must allow at least one request")]
    ZeroConcurrency,
    #[error("the checkpoint of broadcast {id} was made for a different list of recipients")]
    RecipientsChanged { id: String },
    #[error("failed to access the checkpoint of broadcast {id}: {source}")]
    Storage {
        id: String,
        #[source]
        source: StorageError,
    },
    #[error("the stored checkpoint of broadcast {id} is malformed: {source}")]
    Checkpoint {
        id: String,
        #[source]
        source: serde_json::Error,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BroadcastReport {
    pub delivered: u64,
    pub blocked: Vec<ChatId>,
    pub failed: Vec<BroadcastFailure>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BroadcastFailure {
    pub chat_id: ChatId,
    pub error: String,
}

impl BroadcastReport {
    fn record(&mut self, chat_id: ChatId, outcome: Result<(), Error>) {
        match outcome {
            Ok(()) => self.delivered += 1,
            Err(error) if is_unreachable(&error) => self.blocked.push(chat_id),
            Err(error) => self.failed.push(BroadcastFailure {
                chat_id,
                error: error.to_string(),
            }),
        }
    }
}

fn is_unreachable(error: &Error) -> bool {
    error.as_api().is_some_and(|api| {
        matches!(
            api.kind(),
            ApiErrorKind::BotBlocked | ApiErrorKind::BotKicked | ApiErrorKind::UserDeactivated
        )
    })
}

#[derive(Debug)]
struct Checkpoint<S> {
    storage: S,
    id: String,
}

impl<S: Storage> Checkpoint<S> {
    fn key(&self, bot: &Bot) -> StorageKey {
        StorageKey::new(bot.id()).destiny(format!("broadcast:{}", self.id))
    }

    fn storage_error(&self, source: StorageError) -> BroadcastError {
        BroadcastError::Storage {
            id: self.id.clone(),
            source,
        }
    }

    fn malformed(&self, source: serde_json::Error) -> BroadcastError {
        BroadcastError::Checkpoint {
            id: self.id.clone(),
            source,
        }
    }

    async fn load(&self, bot: &Bot, fingerprint: Fingerprint) -> Result<Record, BroadcastError> {
        let stored = self
            .storage
            .get_data(&self.key(bot))
            .await
            .map_err(|source| self.storage_error(source))?;
        let Some(stored) = stored else {
            return Ok(Record::new(fingerprint));
        };
        let record: Record =
            serde_json::from_value(stored).map_err(|source| self.malformed(source))?;
        if record.fingerprint() != fingerprint {
            return Err(BroadcastError::RecipientsChanged {
                id: self.id.clone(),
            });
        }
        Ok(record)
    }

    async fn save(&self, bot: &Bot, record: &Record) -> Result<(), BroadcastError> {
        let value = serde_json::to_value(record).map_err(|source| self.malformed(source))?;
        self.storage
            .set_data(&self.key(bot), Some(value))
            .await
            .map_err(|source| self.storage_error(source))
    }
}

#[derive(Debug)]
pub struct Broadcast<S = MemoryStorage> {
    bot: Bot,
    recipients: Vec<ChatId>,
    concurrency: usize,
    checkpoint: Option<Checkpoint<S>>,
}

impl Broadcast {
    #[must_use]
    pub fn new(bot: Bot, recipients: impl IntoIterator<Item = impl Into<ChatId>>) -> Self {
        Self {
            bot,
            recipients: recipients.into_iter().map(Into::into).collect(),
            concurrency: DEFAULT_CONCURRENCY,
            checkpoint: None,
        }
    }
}

impl<S: Storage> Broadcast<S> {
    #[must_use]
    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.concurrency = concurrency;
        self
    }

    #[must_use]
    pub fn checkpoint<T: Storage>(self, storage: T, id: impl Into<String>) -> Broadcast<T> {
        Broadcast {
            bot: self.bot,
            recipients: self.recipients,
            concurrency: self.concurrency,
            checkpoint: Some(Checkpoint {
                storage,
                id: id.into(),
            }),
        }
    }

    pub async fn copy(
        self,
        from_chat_id: impl Into<Recipient>,
        message_id: impl Into<i64>,
    ) -> Result<BroadcastReport, BroadcastError> {
        let from_chat_id = from_chat_id.into();
        let message_id = message_id.into();
        self.send(move |bot, chat| bot.copy_message(chat, from_chat_id.clone(), message_id))
            .await
    }

    pub async fn send<M, F>(self, request: F) -> Result<BroadcastReport, BroadcastError>
    where
        M: Method,
        F: Fn(&Bot, ChatId) -> Request<M>,
    {
        if self.concurrency == 0 {
            return Err(BroadcastError::ZeroConcurrency);
        }
        let key = self
            .checkpoint
            .as_ref()
            .map(|checkpoint| checkpoint.key(&self.bot));
        let _guard = match (&self.checkpoint, &key) {
            (Some(checkpoint), Some(key)) => Some(
                checkpoint
                    .storage
                    .lock_checkpoint(key)
                    .await
                    .map_err(|source| checkpoint.storage_error(source))?,
            ),
            _ => None,
        };
        let mut record = self.load().await?;
        if record.is_finished() {
            return Ok(record.into_report());
        }
        let mut cursor = record.cursor();
        let mut in_flight = FuturesUnordered::new();
        loop {
            while in_flight.len() < self.concurrency
                && let Some(index) = record.take_next(&mut cursor, self.recipients.len())
            {
                let chat = self.recipients[index];
                let call = request(&self.bot, chat).into_future();
                in_flight.push(async move { (index, call.await.map(drop)) });
            }
            let Some((index, outcome)) = in_flight.next().await else {
                break;
            };
            record.complete(index, |report| {
                report.record(self.recipients[index], outcome);
            });
            self.save(&record).await?;
        }
        record.finish();
        self.save(&record).await?;
        Ok(record.into_report())
    }

    async fn load(&self) -> Result<Record, BroadcastError> {
        let fingerprint = Fingerprint::of(&self.recipients);
        match &self.checkpoint {
            Some(checkpoint) => checkpoint.load(&self.bot, fingerprint).await,
            None => Ok(Record::new(fingerprint)),
        }
    }

    async fn save(&self, record: &Record) -> Result<(), BroadcastError> {
        match &self.checkpoint {
            Some(checkpoint) => checkpoint.save(&self.bot, record).await,
            None => Ok(()),
        }
    }
}
