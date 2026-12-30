use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use serde_json::Value;
use tokio::sync::{Mutex, MutexGuard};

use crate::storage::CheckpointLocks;
use crate::{Storage, StorageError, StorageKey};

#[derive(Default)]
struct Record {
    state: Option<String>,
    data: Option<Value>,
}

#[derive(Default)]
struct MemoryState {
    records: HashMap<StorageKey, Record>,
    closed: bool,
}

impl MemoryState {
    fn change(&mut self, key: &StorageKey, change: impl FnOnce(&mut Record)) {
        let record = self.records.entry(key.clone()).or_default();
        change(record);
        if record.state.is_none() && record.data.is_none() {
            self.records.remove(key);
        }
    }
}

#[derive(Clone, Default)]
pub struct MemoryStorage {
    inner: Arc<Mutex<MemoryState>>,
    checkpoints: Arc<CheckpointLocks>,
}

impl fmt::Debug for MemoryStorage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MemoryStorage")
            .finish_non_exhaustive()
    }
}

impl MemoryStorage {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    async fn open(&self) -> Result<MutexGuard<'_, MemoryState>, StorageError> {
        let state = self.inner.lock().await;
        if state.closed {
            Err(StorageError::Closed)
        } else {
            Ok(state)
        }
    }
}

impl Storage for MemoryStorage {
    async fn lock_checkpoint(&self, key: &StorageKey) -> Result<impl Send, StorageError> {
        Ok(self.checkpoints.lock(key).await)
    }

    async fn get_state(&self, key: &StorageKey) -> Result<Option<String>, StorageError> {
        Ok(self
            .open()
            .await?
            .records
            .get(key)
            .and_then(|record| record.state.clone()))
    }

    async fn set_state(&self, key: &StorageKey, state: Option<&str>) -> Result<(), StorageError> {
        let state = state.map(str::to_owned);
        self.open()
            .await?
            .change(key, |record| record.state = state);
        Ok(())
    }

    async fn get_data(&self, key: &StorageKey) -> Result<Option<Value>, StorageError> {
        Ok(self
            .open()
            .await?
            .records
            .get(key)
            .and_then(|record| record.data.clone()))
    }

    async fn set_data(&self, key: &StorageKey, data: Option<Value>) -> Result<(), StorageError> {
        self.open().await?.change(key, |record| record.data = data);
        Ok(())
    }

    async fn update_data<F>(
        &self,
        key: &StorageKey,
        update: F,
    ) -> Result<Option<Value>, StorageError>
    where
        F: FnOnce(Option<Value>) -> Result<Option<Value>, StorageError> + Send,
    {
        let mut state = self.open().await?;
        let current = state
            .records
            .get(key)
            .and_then(|record| record.data.clone());
        let updated = update(current)?;
        state.change(key, |record| record.data.clone_from(&updated));
        Ok(updated)
    }

    async fn clear(&self, key: &StorageKey) -> Result<(), StorageError> {
        self.open().await?.records.remove(key);
        Ok(())
    }

    async fn close(&self) -> Result<(), StorageError> {
        let records = {
            let mut state = self.inner.lock().await;
            state.closed = true;
            std::mem::take(&mut state.records)
        };
        drop(records);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::future::{Future, poll_fn};
    use std::pin::pin;
    use std::task::Poll;

    use paperplane_dispatch::{Data, Dispatcher, HandlerResult, Router, filters::any};
    use paperplane_test::{MockTransport, fake};
    use paperplane_types::{ChatId, UserId};

    use super::*;
    use crate::{FsmExtension, Scene, SceneHandlers, SceneRegistry, Scenes};

    struct Counter;

    impl Scene for Counter {
        const NAME: &'static str = "counter";

        fn handlers() -> SceneHandlers {
            SceneHandlers::new(Router::new())
        }
    }

    #[tokio::test]
    async fn concurrent_scene_updates_both_modify_the_latest_value() {
        let router = Router::new().message(
            any(),
            |scenes: Scenes, storage: Data<MemoryStorage>| async move {
                scenes.goto::<Counter>().await?;
                let guard = storage.inner.lock().await;
                let mut first = pin!(scenes.update::<u32>(|value| *value += 1));
                let mut second = pin!(scenes.update::<u32>(|value| *value += 1));
                poll_fn(|task| {
                    assert!(first.as_mut().poll(task).is_pending());
                    assert!(second.as_mut().poll(task).is_pending());
                    Poll::Ready(())
                })
                .await;
                drop(guard);
                let (first, second) = tokio::join!(first, second);
                first?;
                second?;
                assert_eq!(scenes.data::<u32>().await?, 2);
                Ok(()) as HandlerResult
            },
        );
        let storage = MemoryStorage::new();
        let bot = paperplane_client::Bot::with_transport(
            "42:scene-test".parse().unwrap(),
            MockTransport::new([]),
        )
        .build();
        Dispatcher::new(router)
            .data(storage.clone())
            .extension(FsmExtension::new(storage))
            .extension(SceneRegistry::new().scene::<Counter>())
            .feed(bot, fake::message().from(fake::user()).update(1))
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn empty_failed_and_cleared_records_are_not_retained() {
        let storage = MemoryStorage::new();
        for id in 0..1000 {
            let key = StorageKey::new(UserId(42)).chat_id(ChatId(id));
            storage.set_state(&key, None).await.unwrap();
            storage.set_data(&key, None).await.unwrap();
            storage.update_data(&key, |_| Ok(None)).await.unwrap();
            assert!(
                storage
                    .update_data(&key, |_| Err(StorageError::operation("failed update")))
                    .await
                    .is_err()
            );
            storage.set_state(&key, Some("active")).await.unwrap();
            storage.clear(&key).await.unwrap();
        }
        assert!(storage.inner.lock().await.records.is_empty());
    }
}
