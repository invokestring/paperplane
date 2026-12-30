use std::any::type_name;
use std::fmt;
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;
use std::task::Poll;

use paperplane_dispatch::{Context, FromContext, Rejection};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::extension::{ErasedStorage, StorageContext};
use crate::{States, StorageError, StorageKey};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum FsmError {
    #[error("FSM storage failed: {source}")]
    Storage {
        #[from]
        source: StorageError,
    },
    #[error("cannot decode FSM data: {source}")]
    Data {
        #[from]
        source: serde_json::Error,
    },
    #[error("state `{state}` is not a member of group `{group}`")]
    UnknownState { group: &'static str, state: String },
}

pub struct Fsm<S, D = ()> {
    storage: Arc<dyn ErasedStorage>,
    key: StorageKey,
    marker: PhantomData<fn() -> (S, D)>,
}

impl<S, D> fmt::Debug for Fsm<S, D> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Fsm")
            .field("state_group", &type_name::<S>())
            .field("data_type", &type_name::<D>())
            .field("key", &self.key)
            .finish_non_exhaustive()
    }
}

impl<S, D> Clone for Fsm<S, D> {
    fn clone(&self) -> Self {
        Self {
            storage: Arc::clone(&self.storage),
            key: self.key.clone(),
            marker: PhantomData,
        }
    }
}

impl<S, D> Fsm<S, D> {
    pub fn key(&self) -> &StorageKey {
        &self.key
    }

    pub async fn clear(&self) -> Result<(), FsmError> {
        self.storage.clear(&self.key).await?;
        Ok(())
    }
}

impl<S: States, D> Fsm<S, D> {
    pub async fn state(&self) -> Result<Option<S>, FsmError> {
        self.storage
            .get_state(&self.key)
            .await?
            .map(|state| {
                S::from_state_name(&state).ok_or(FsmError::UnknownState {
                    group: S::group_name(),
                    state,
                })
            })
            .transpose()
    }

    pub async fn set(&self, state: S) -> Result<(), FsmError> {
        self.storage
            .set_state(&self.key, Some(state.state_name()))
            .await?;
        Ok(())
    }
}

impl<S, D: DeserializeOwned + Default> Fsm<S, D> {
    pub async fn data(&self) -> Result<D, FsmError> {
        self.storage.get_data(&self.key).await?.map_or_else(
            || Ok(D::default()),
            |value| serde_json::from_value(value).map_err(Into::into),
        )
    }
}

impl<S, D: Serialize + DeserializeOwned + Default> Fsm<S, D> {
    pub async fn update<F: FnOnce(&mut D) + Send>(&self, update: F) -> Result<(), FsmError> {
        self.storage
            .update_data(
                &self.key,
                Box::new(move |current| {
                    let mut data = current
                        .map_or_else(|| Ok(D::default()), serde_json::from_value)
                        .map_err(StorageError::operation)?;
                    update(&mut data);
                    serde_json::to_value(data)
                        .map(Some)
                        .map_err(StorageError::operation)
                }),
            )
            .await?;
        Ok(())
    }
}

impl<S: States, D> FromContext for Fsm<S, D> {
    fn from_context(context: &Context) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::poll_fn(move |_| {
            Poll::Ready((|| {
                let storage = StorageContext::registered(context)?;
                Ok(Self {
                    storage: Arc::clone(&storage.storage),
                    key: storage.key(context)?,
                    marker: PhantomData,
                })
            })())
        })
    }
}
