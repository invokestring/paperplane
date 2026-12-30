use std::any::type_name;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use paperplane_dispatch::{Context, Extension, Extensions, Rejection, Router};
use paperplane_types::UpdateKind;
use serde_json::Value;

use crate::key::DEFAULT_DESTINY;
use crate::{MemoryStorage, Storage, StorageError, StorageKey, StorageKeyError, Strategy};

type StorageFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, StorageError>> + Send + 'a>>;
type DataUpdate<'a> =
    Box<dyn FnOnce(Option<Value>) -> Result<Option<Value>, StorageError> + Send + 'a>;

pub(crate) trait ErasedStorage: Send + Sync {
    fn get_state<'a>(&'a self, key: &'a StorageKey) -> StorageFuture<'a, Option<String>>;
    fn set_state<'a>(
        &'a self,
        key: &'a StorageKey,
        state: Option<&'a str>,
    ) -> StorageFuture<'a, ()>;
    fn get_data<'a>(&'a self, key: &'a StorageKey) -> StorageFuture<'a, Option<Value>>;
    fn update_data<'a>(
        &'a self,
        key: &'a StorageKey,
        update: DataUpdate<'a>,
    ) -> StorageFuture<'a, Option<Value>>;
    fn clear<'a>(&'a self, key: &'a StorageKey) -> StorageFuture<'a, ()>;
}

impl<S: Storage> ErasedStorage for S {
    fn get_state<'a>(&'a self, key: &'a StorageKey) -> StorageFuture<'a, Option<String>> {
        Box::pin(Storage::get_state(self, key))
    }
    fn set_state<'a>(
        &'a self,
        key: &'a StorageKey,
        state: Option<&'a str>,
    ) -> StorageFuture<'a, ()> {
        Box::pin(Storage::set_state(self, key, state))
    }
    fn get_data<'a>(&'a self, key: &'a StorageKey) -> StorageFuture<'a, Option<Value>> {
        Box::pin(Storage::get_data(self, key))
    }
    fn update_data<'a>(
        &'a self,
        key: &'a StorageKey,
        update: DataUpdate<'a>,
    ) -> StorageFuture<'a, Option<Value>> {
        Box::pin(Storage::update_data(self, key, update))
    }
    fn clear<'a>(&'a self, key: &'a StorageKey) -> StorageFuture<'a, ()> {
        Box::pin(Storage::clear(self, key))
    }
}

pub(crate) struct StorageContext {
    pub(crate) storage: Arc<dyn ErasedStorage>,
    strategy: Strategy,
    destiny: String,
}

impl StorageContext {
    pub(crate) fn registered(context: &Context) -> Result<&Self, Rejection> {
        context
            .extensions()
            .get::<Self>()
            .ok_or(Rejection::MissingExtension {
                extension: "FsmExtension",
            })
    }

    pub(crate) fn key(&self, context: &Context) -> Result<StorageKey, Rejection> {
        let mut key = StorageKey::new(context.bot().id()).destiny(self.destiny.clone());
        key.chat_id = context.chat().map(|chat| chat.id);
        key.user_id = context.sender().map(|user| user.id);
        if let Some(message) = context.origin_message() {
            key.message_thread_id = message.message_thread_id;
            key.business_connection_id
                .clone_from(&message.business_connection_id);
        }
        match &context.update().kind {
            UpdateKind::BusinessConnection(connection) => {
                key.chat_id = Some(connection.user_chat_id);
                key.business_connection_id = Some(connection.id.clone());
            }
            UpdateKind::DeletedBusinessMessages(deleted) => {
                key.business_connection_id = Some(deleted.business_connection_id.clone());
            }
            _ => {}
        }
        self.strategy
            .apply(key)
            .map_err(|error| Rejection::MissingField {
                field: match error {
                    StorageKeyError::MissingChat => "FSM chat",
                    StorageKeyError::MissingUser => "FSM user",
                },
            })
    }
}

pub struct FsmExtension<S = MemoryStorage> {
    storage: S,
    strategy: Strategy,
    destiny: String,
}

impl<S> fmt::Debug for FsmExtension<S> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FsmExtension")
            .field("storage", &type_name::<S>())
            .field("strategy", &self.strategy)
            .field("destiny", &self.destiny)
            .finish()
    }
}

impl Default for FsmExtension<MemoryStorage> {
    fn default() -> Self {
        Self::new(MemoryStorage::new())
    }
}

impl<S> FsmExtension<S> {
    #[must_use]
    pub fn new(storage: S) -> Self {
        Self {
            storage,
            strategy: Strategy::default(),
            destiny: DEFAULT_DESTINY.into(),
        }
    }

    #[must_use]
    pub fn strategy(mut self, strategy: Strategy) -> Self {
        self.strategy = strategy;
        self
    }

    #[must_use]
    pub fn destiny(mut self, destiny: impl Into<String>) -> Self {
        self.destiny = destiny.into();
        self
    }
}

impl<S: Storage + 'static> Extension for FsmExtension<S> {
    fn register(self, router: Router, data: &mut Extensions) -> Router {
        data.insert(StorageContext {
            storage: Arc::new(self.storage),
            strategy: self.strategy,
            destiny: self.destiny,
        });
        router
    }
}
