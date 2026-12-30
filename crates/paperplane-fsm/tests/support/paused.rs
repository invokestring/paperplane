use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use paperplane_fsm::{MemoryStorage, Storage, StorageError, StorageKey};
use serde_json::Value;
use tokio::sync::Notify;

#[derive(Debug)]
pub(crate) struct DropSignal(pub(crate) Arc<AtomicUsize>);

impl Drop for DropSignal {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[derive(Debug, Clone)]
pub(crate) struct PausedStorage {
    pub(crate) inner: MemoryStorage,
    pub(crate) resume: Arc<Notify>,
    pub(crate) dropped: Arc<AtomicUsize>,
}

impl PausedStorage {
    pub(crate) fn new() -> Self {
        Self {
            inner: MemoryStorage::new(),
            resume: Arc::new(Notify::new()),
            dropped: Arc::new(AtomicUsize::new(0)),
        }
    }
}

impl Storage for PausedStorage {
    fn get_state(
        &self,
        key: &StorageKey,
    ) -> impl Future<Output = Result<Option<String>, StorageError>> + Send {
        self.inner.get_state(key)
    }
    fn set_state(
        &self,
        key: &StorageKey,
        state: Option<&str>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        self.inner.set_state(key, state)
    }
    fn get_data(
        &self,
        key: &StorageKey,
    ) -> impl Future<Output = Result<Option<Value>, StorageError>> + Send {
        self.inner.get_data(key)
    }
    fn set_data(
        &self,
        key: &StorageKey,
        data: Option<Value>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        self.inner.set_data(key, data)
    }
    async fn update_data<F>(
        &self,
        key: &StorageKey,
        update: F,
    ) -> Result<Option<Value>, StorageError>
    where
        F: FnOnce(Option<Value>) -> Result<Option<Value>, StorageError> + Send,
    {
        let _pending = DropSignal(Arc::clone(&self.dropped));
        self.resume.notified().await;
        self.inner.update_data(key, update).await
    }
    fn clear(&self, key: &StorageKey) -> impl Future<Output = Result<(), StorageError>> + Send {
        self.inner.clear(key)
    }
    fn close(&self) -> impl Future<Output = Result<(), StorageError>> + Send {
        self.inner.close()
    }
}
