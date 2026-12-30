use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use paperplane_fsm::{Storage, StorageError, StorageKey};
use paperplane_types::UserId;
use serde_json::Value;

use crate::I18nError;

const DESTINY: &str = "locale";

type StoreFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, StorageError>> + Send + 'a>>;

trait LocaleStore: Send + Sync {
    fn load<'a>(&'a self, key: &'a StorageKey) -> StoreFuture<'a, Option<Value>>;
    fn save<'a>(&'a self, key: &'a StorageKey, value: Value) -> StoreFuture<'a, ()>;
}

impl<S: Storage> LocaleStore for S {
    fn load<'a>(&'a self, key: &'a StorageKey) -> StoreFuture<'a, Option<Value>> {
        Box::pin(self.get_data(key))
    }

    fn save<'a>(&'a self, key: &'a StorageKey, value: Value) -> StoreFuture<'a, ()> {
        Box::pin(self.set_data(key, Some(value)))
    }
}

#[derive(Clone)]
pub(crate) struct StoredLocale {
    store: Arc<dyn LocaleStore>,
    key: Option<StorageKey>,
}

impl fmt::Debug for StoredLocale {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StoredLocale")
            .field("key", &self.key)
            .finish_non_exhaustive()
    }
}

fn storage_error(source: StorageError) -> I18nError {
    I18nError::Storage { source }
}

impl StoredLocale {
    pub(crate) fn new(storage: impl Storage + 'static) -> Self {
        Self {
            store: Arc::new(storage),
            key: None,
        }
    }

    pub(crate) fn owned_by(&self, bot: UserId, user: UserId) -> Self {
        Self {
            store: Arc::clone(&self.store),
            key: Some(StorageKey::new(bot).user_id(user).destiny(DESTINY)),
        }
    }

    pub(crate) async fn load(&self) -> Result<Option<String>, I18nError> {
        let Some(key) = &self.key else {
            return Ok(None);
        };
        let stored = self.store.load(key).await.map_err(storage_error)?;
        Ok(stored.and_then(|value| value.as_str().map(str::to_owned)))
    }

    pub(crate) async fn save(&self, locale: &str) -> Result<(), I18nError> {
        let key = self.key.as_ref().ok_or(I18nError::NoUser)?;
        self.store
            .save(key, Value::String(locale.to_owned()))
            .await
            .map_err(storage_error)
    }
}
