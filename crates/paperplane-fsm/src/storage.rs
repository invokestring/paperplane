use std::collections::HashMap;
use std::error::Error;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use serde_json::Value;
use tokio::sync::{Mutex as AsyncMutex, OwnedMutexGuard};

use crate::StorageKey;

type OperationError = Box<dyn Error + Send + Sync + 'static>;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum StorageError {
    #[error("FSM storage is closed")]
    Closed,
    #[error("FSM storage operation failed: {source}")]
    Operation {
        #[source]
        source: OperationError,
    },
}

impl StorageError {
    #[must_use]
    pub fn operation(source: impl Into<OperationError>) -> Self {
        Self::Operation {
            source: source.into(),
        }
    }
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` is not an FSM storage backend",
    note = "implement Storage for the backend or use MemoryStorage"
)]
pub trait Storage: Send + Sync {
    fn get_state(
        &self,
        key: &StorageKey,
    ) -> impl Future<Output = Result<Option<String>, StorageError>> + Send;

    fn set_state(
        &self,
        key: &StorageKey,
        state: Option<&str>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn get_data(
        &self,
        key: &StorageKey,
    ) -> impl Future<Output = Result<Option<Value>, StorageError>> + Send;

    fn set_data(
        &self,
        key: &StorageKey,
        data: Option<Value>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn update_data<F>(
        &self,
        key: &StorageKey,
        update: F,
    ) -> impl Future<Output = Result<Option<Value>, StorageError>> + Send
    where
        F: FnOnce(Option<Value>) -> Result<Option<Value>, StorageError> + Send;

    fn lock_checkpoint(
        &self,
        _key: &StorageKey,
    ) -> impl Future<Output = Result<impl Send, StorageError>> + Send {
        ready(Ok(()))
    }

    fn clear(&self, key: &StorageKey) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn close(&self) -> impl Future<Output = Result<(), StorageError>> + Send;
}

impl<S: Storage> Storage for Arc<S> {
    fn get_state(
        &self,
        key: &StorageKey,
    ) -> impl Future<Output = Result<Option<String>, StorageError>> + Send {
        self.as_ref().get_state(key)
    }

    fn set_state(
        &self,
        key: &StorageKey,
        state: Option<&str>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        self.as_ref().set_state(key, state)
    }

    fn get_data(
        &self,
        key: &StorageKey,
    ) -> impl Future<Output = Result<Option<Value>, StorageError>> + Send {
        self.as_ref().get_data(key)
    }

    fn set_data(
        &self,
        key: &StorageKey,
        data: Option<Value>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        self.as_ref().set_data(key, data)
    }

    fn update_data<F>(
        &self,
        key: &StorageKey,
        update: F,
    ) -> impl Future<Output = Result<Option<Value>, StorageError>> + Send
    where
        F: FnOnce(Option<Value>) -> Result<Option<Value>, StorageError> + Send,
    {
        self.as_ref().update_data(key, update)
    }

    fn lock_checkpoint(
        &self,
        key: &StorageKey,
    ) -> impl Future<Output = Result<impl Send, StorageError>> + Send {
        self.as_ref().lock_checkpoint(key)
    }

    fn clear(&self, key: &StorageKey) -> impl Future<Output = Result<(), StorageError>> + Send {
        self.as_ref().clear(key)
    }

    fn close(&self) -> impl Future<Output = Result<(), StorageError>> + Send {
        self.as_ref().close()
    }
}

#[derive(Debug, Default)]
pub(crate) struct CheckpointLocks(Mutex<HashMap<StorageKey, Weak<AsyncMutex<()>>>>);

impl CheckpointLocks {
    pub(crate) async fn lock(&self, key: &StorageKey) -> OwnedMutexGuard<()> {
        let lock = {
            let mut locks = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            locks.retain(|_, lock| lock.strong_count() > 0);
            if let Some(lock) = locks.get(key).and_then(Weak::upgrade) {
                lock
            } else {
                let lock = Arc::new(AsyncMutex::new(()));
                locks.insert(key.clone(), Arc::downgrade(&lock));
                lock
            }
        };
        lock.lock_owned().await
    }
}
