use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::future::Future;
use std::sync::Arc;

use paperplane_dispatch::{
    Context, ErasedHandler, Extension, Extensions, FromContext, Handler, HandlerError,
    HandlerResult, Middleware, Next, Rejection, RouteOutcome, Router,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::extension::{ErasedStorage, StorageContext};
use crate::{StorageError, StorageKey};

const SCENE_DESTINY_SUFFIX: &str = ".scenes";

pub trait Scene: Send + Sync + 'static {
    const NAME: &'static str;

    fn handlers() -> SceneHandlers;
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SceneError {
    #[error("scene {scene} is not registered in SceneRegistry")]
    Unregistered { scene: String },
    #[error("this update is not inside a scene")]
    NotInScene,
    #[error("scene storage failed: {source}")]
    Storage {
        #[from]
        source: StorageError,
    },
    #[error("cannot decode scene data: {source}")]
    Data {
        #[from]
        source: serde_json::Error,
    },
    #[error("the {stage} handler of scene {scene} failed: {source}")]
    Handler {
        scene: String,
        stage: &'static str,
        #[source]
        source: HandlerError,
    },
}

#[derive(Debug, Clone)]
pub struct SceneHandlers {
    router: Router,
    enter: Option<Arc<dyn ErasedHandler>>,
    exit: Option<Arc<dyn ErasedHandler>>,
}

impl SceneHandlers {
    #[must_use]
    pub fn new(router: Router) -> Self {
        Self {
            router,
            enter: None,
            exit: None,
        }
    }

    #[must_use]
    pub fn on_enter<H: Handler<Args>, Args: 'static>(mut self, handler: H) -> Self {
        self.enter = Some(handler.erase());
        self
    }

    #[must_use]
    pub fn on_exit<H: Handler<Args>, Args: 'static>(mut self, handler: H) -> Self {
        self.exit = Some(handler.erase());
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct SceneRegistry {
    scenes: Arc<HashMap<&'static str, SceneHandlers>>,
}

impl SceneRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn scene<S: Scene>(mut self) -> Self {
        Arc::make_mut(&mut self.scenes).insert(S::NAME, S::handlers());
        self
    }

    fn get(&self, name: &str) -> Option<&SceneHandlers> {
        self.scenes.get(name)
    }
}

struct SceneRouting(SceneRegistry);

impl Middleware for SceneRouting {
    async fn handle(&self, context: Context, next: Next) -> HandlerResult {
        if let Some(store) = SceneStore::of(&context)
            && let Some(current) = store.current().await?
            && let Some(scene) = self.0.get(&current)
            && scene.router.dispatch(context.clone()).await? == RouteOutcome::Handled
        {
            return Ok(());
        }
        next.run(context).await
    }
}

impl Extension for SceneRegistry {
    fn register(self, router: Router, data: &mut Extensions) -> Router {
        let kinds: Vec<&'static str> = self
            .scenes
            .values()
            .flat_map(|scene| scene.router.allowed_updates())
            .collect();
        data.insert(self.clone());
        router.layer(SceneRouting(self)).allow_updates(kinds)
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct SceneRecord {
    history: Vec<String>,
    data: Map<String, Value>,
    steps: BTreeMap<String, usize>,
}

impl SceneRecord {
    fn decode(value: Option<Value>) -> Result<Self, serde_json::Error> {
        value.map_or_else(|| Ok(Self::default()), serde_json::from_value)
    }
}

#[derive(Clone)]
struct SceneStore {
    storage: Arc<dyn ErasedStorage>,
    key: StorageKey,
}

impl SceneStore {
    fn registered(context: &Context) -> Result<Self, Rejection> {
        let storage = StorageContext::registered(context)?;
        let mut key = storage.key(context)?;
        key.destiny.push_str(SCENE_DESTINY_SUFFIX);
        Ok(Self {
            storage: Arc::clone(&storage.storage),
            key,
        })
    }

    fn of(context: &Context) -> Option<Self> {
        Self::registered(context).ok()
    }

    async fn current(&self) -> Result<Option<String>, StorageError> {
        self.storage.get_state(&self.key).await
    }

    async fn set_current(&self, scene: &str) -> Result<(), StorageError> {
        self.storage.set_state(&self.key, Some(scene)).await
    }

    async fn record(&self) -> Result<SceneRecord, SceneError> {
        Ok(SceneRecord::decode(
            self.storage.get_data(&self.key).await?,
        )?)
    }

    async fn update(
        &self,
        change: impl FnOnce(&mut SceneRecord) -> Result<(), serde_json::Error> + Send,
    ) -> Result<(), SceneError> {
        self.storage
            .update_data(
                &self.key,
                Box::new(move |current| {
                    let mut record =
                        SceneRecord::decode(current).map_err(StorageError::operation)?;
                    change(&mut record).map_err(StorageError::operation)?;
                    serde_json::to_value(record)
                        .map(Some)
                        .map_err(StorageError::operation)
                }),
            )
            .await
            .map_err(|error| match error {
                StorageError::Operation { source } => match source.downcast() {
                    Ok(source) => SceneError::Data { source: *source },
                    Err(source) => StorageError::Operation { source }.into(),
                },
                error => error.into(),
            })?;
        Ok(())
    }

    async fn clear(&self) -> Result<(), StorageError> {
        self.storage.clear(&self.key).await
    }
}

#[derive(Clone)]
pub struct Scenes {
    registry: SceneRegistry,
    store: SceneStore,
    context: Context,
}

impl fmt::Debug for Scenes {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Scenes")
            .field("key", &self.store.key)
            .finish_non_exhaustive()
    }
}

impl Scenes {
    pub async fn current(&self) -> Result<Option<String>, SceneError> {
        Ok(self.store.current().await?)
    }

    pub async fn goto<S: Scene>(&self) -> Result<(), SceneError> {
        if self.registry.get(S::NAME).is_none() {
            return Err(SceneError::Unregistered {
                scene: S::NAME.to_owned(),
            });
        }
        let previous = self.exit_current().await?;
        if let Some(previous) = previous.filter(|previous| previous != S::NAME) {
            self.store
                .update(move |record| {
                    record.history.push(previous);
                    Ok(())
                })
                .await?;
        }
        self.enter(S::NAME).await
    }

    pub async fn back(&self) -> Result<(), SceneError> {
        self.exit_current().await?;
        let mut previous = None;
        self.store
            .update(|record| {
                previous = record.history.pop();
                Ok(())
            })
            .await?;
        if let Some(previous) = previous {
            self.enter(&previous).await
        } else {
            Ok(self.store.clear().await?)
        }
    }

    pub async fn leave(&self) -> Result<(), SceneError> {
        self.exit_current().await?;
        Ok(self.store.clear().await?)
    }

    pub async fn data<D: DeserializeOwned + Default>(&self) -> Result<D, SceneError> {
        let current = self.current().await?.ok_or(SceneError::NotInScene)?;
        self.data_of(&current).await
    }

    pub async fn data_of<D: DeserializeOwned + Default>(
        &self,
        scene: &str,
    ) -> Result<D, SceneError> {
        let record = self.store.record().await?;
        match record.data.get(scene) {
            Some(value) => Ok(D::deserialize(value)?),
            None => Ok(D::default()),
        }
    }

    pub async fn update<D: Serialize + DeserializeOwned + Default>(
        &self,
        change: impl FnOnce(&mut D) + Send,
    ) -> Result<(), SceneError> {
        let current = self.current().await?.ok_or(SceneError::NotInScene)?;
        self.store
            .update(move |record| {
                let mut data = record
                    .data
                    .get(&current)
                    .map_or_else(|| Ok(D::default()), D::deserialize)?;
                change(&mut data);
                record.data.insert(current, serde_json::to_value(data)?);
                Ok(())
            })
            .await
    }

    pub(crate) async fn wizard_step(&self) -> Result<usize, SceneError> {
        let current = self.current().await?.ok_or(SceneError::NotInScene)?;
        let record = self.store.record().await?;
        Ok(record.steps.get(&current).copied().unwrap_or_default())
    }

    pub(crate) async fn set_wizard_step(&self, step: usize) -> Result<(), SceneError> {
        let current = self.current().await?.ok_or(SceneError::NotInScene)?;
        self.store
            .update(move |record| {
                record.steps.insert(current, step);
                Ok(())
            })
            .await
    }

    pub(crate) async fn run_current(
        &self,
        handler: Arc<dyn ErasedHandler>,
        stage: &'static str,
        context: Context,
    ) -> Result<(), SceneError> {
        let scene = self.current().await?.unwrap_or_default();
        handler
            .call(context)
            .await
            .map_err(|source| SceneError::Handler {
                scene,
                stage,
                source,
            })
    }

    async fn exit_current(&self) -> Result<Option<String>, SceneError> {
        let current = self.store.current().await?;
        if let Some(name) = &current
            && let Some(exit) = self.registry.get(name).and_then(|scene| scene.exit.clone())
        {
            self.run(exit, name, "exit").await?;
        }
        Ok(current)
    }

    async fn enter(&self, name: &str) -> Result<(), SceneError> {
        self.store.set_current(name).await?;
        if let Some(enter) = self
            .registry
            .get(name)
            .and_then(|scene| scene.enter.clone())
        {
            self.run(enter, name, "enter").await?;
        }
        Ok(())
    }

    async fn run(
        &self,
        handler: Arc<dyn ErasedHandler>,
        scene: &str,
        stage: &'static str,
    ) -> Result<(), SceneError> {
        handler
            .call(self.context.clone())
            .await
            .map_err(|source| SceneError::Handler {
                scene: scene.to_owned(),
                stage,
                source,
            })
    }
}

impl Scenes {
    pub(crate) fn of(context: &Context) -> Result<Self, Rejection> {
        let registry = context.extensions().get::<SceneRegistry>().cloned().ok_or(
            Rejection::MissingExtension {
                extension: "SceneRegistry",
            },
        )?;
        Ok(Self {
            registry,
            store: SceneStore::registered(context)?,
            context: context.clone(),
        })
    }
}

impl FromContext for Scenes {
    fn from_context(context: &Context) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(Self::of(context))
    }
}
