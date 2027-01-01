use std::any::type_name;
use std::error::Error;
use std::fmt;
use std::future::Future;
use std::ops::Deref;
use std::sync::Arc;

use paperplane_client::Bot;
use paperplane_types::Update;

use crate::{Context, Extensions, LifecycleContext};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Rejection {
    #[error("event {event} is not present in this update")]
    MissingEvent { event: &'static str },
    #[error("data {data_type} is not registered; register it with Dispatcher::data")]
    MissingData { data_type: &'static str },
    #[error("extension {extension} is not registered; register it with Dispatcher::extension")]
    MissingExtension { extension: &'static str },
    #[error("field {field} is not present in this update")]
    MissingField { field: &'static str },
    #[error("cannot extract {extractor}: {source}")]
    Invalid {
        extractor: &'static str,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}

impl Rejection {
    fn is_missing(&self) -> bool {
        matches!(
            self,
            Self::MissingEvent { .. }
                | Self::MissingData { .. }
                | Self::MissingExtension { .. }
                | Self::MissingField { .. }
        )
    }
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a paperplane extractor",
    note = "implement FromContext or wrap shared dependencies in Data<T> and register them with Dispatcher::data"
)]
pub trait FromContext<Source = Context>: Sized + Send {
    fn from_context(context: &Source) -> impl Future<Output = Result<Self, Rejection>> + Send;

    #[doc(hidden)]
    fn shared_ctx(_context: &Context) -> Option<Ctx<Self>> {
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Text(pub String);

impl Deref for Text {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl FromContext for Context {
    fn from_context(context: &Context) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(Ok(context.clone()))
    }
}

impl FromContext for Bot {
    fn from_context(context: &Context) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(Ok(context.bot().clone()))
    }
}

impl FromContext<LifecycleContext> for Bot {
    fn from_context(
        context: &LifecycleContext,
    ) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(Ok(context.bot().clone()))
    }
}

impl FromContext for Update {
    fn from_context(context: &Context) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(Ok(context.update().clone()))
    }

    fn shared_ctx(context: &Context) -> Option<Ctx<Self>> {
        Ctx::project(context, |update| Some(update))
    }
}

#[derive(Debug)]
pub struct Data<T>(pub Arc<T>);

impl<T> Data<T> {
    #[must_use]
    pub fn new(value: T) -> Self {
        Self(Arc::new(value))
    }
}

impl<T> Clone for Data<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T> Deref for Data<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: Send + Sync + 'static> FromContext for Data<T> {
    fn from_context(context: &Context) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(registered_data(context.extensions()))
    }
}

impl<T: Send + Sync + 'static> FromContext<LifecycleContext> for Data<T> {
    fn from_context(
        context: &LifecycleContext,
    ) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(registered_data(context.extensions()))
    }
}

fn registered_data<T: Send + Sync + 'static>(
    extensions: &Extensions,
) -> Result<Data<T>, Rejection> {
    extensions
        .get_arc::<T>()
        .map(Data)
        .ok_or_else(|| Rejection::MissingData {
            data_type: type_name::<T>(),
        })
}

impl<Source: Sync, T: FromContext<Source>> FromContext<Source> for Option<T> {
    async fn from_context(context: &Source) -> Result<Self, Rejection> {
        match T::from_context(context).await {
            Ok(value) => Ok(Some(value)),
            Err(error) if error.is_missing() => Ok(None),
            Err(error) => Err(error),
        }
    }
}

impl<Source: Sync, T: FromContext<Source>> FromContext<Source> for Result<T, Rejection> {
    async fn from_context(context: &Source) -> Result<Self, Rejection> {
        Ok(T::from_context(context).await)
    }
}

pub struct Ctx<E> {
    bot: Bot,
    event: Event<E>,
}

enum Event<E> {
    Owned(Arc<E>),
    Shared {
        update: Arc<Update>,
        select: fn(&Update) -> Option<&E>,
    },
}

impl<E: fmt::Debug> fmt::Debug for Ctx<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Ctx")
            .field("bot", &self.bot)
            .field("event", &**self)
            .finish()
    }
}

impl<E> Ctx<E> {
    #[must_use]
    pub fn new(bot: Bot, event: E) -> Self {
        Self {
            bot,
            event: Event::Owned(Arc::new(event)),
        }
    }

    pub(crate) fn project(context: &Context, select: fn(&Update) -> Option<&E>) -> Option<Self> {
        select(context.update())?;
        Some(Self {
            bot: context.bot().clone(),
            event: Event::Shared {
                update: context.shared_update(),
                select,
            },
        })
    }

    pub fn bot(&self) -> &Bot {
        &self.bot
    }
}

impl<E> Clone for Ctx<E> {
    fn clone(&self) -> Self {
        Self {
            bot: self.bot.clone(),
            event: match &self.event {
                Event::Owned(event) => Event::Owned(Arc::clone(event)),
                Event::Shared { update, select } => Event::Shared {
                    update: Arc::clone(update),
                    select: *select,
                },
            },
        }
    }
}

impl<E> Deref for Ctx<E> {
    type Target = E;

    fn deref(&self) -> &Self::Target {
        match &self.event {
            Event::Owned(event) => event,
            Event::Shared { update, select } => {
                select(update).expect("the selected event belongs to this immutable update")
            }
        }
    }
}

impl<E: FromContext + Sync> FromContext for Ctx<E> {
    async fn from_context(context: &Context) -> Result<Self, Rejection> {
        if let Some(shared) = E::shared_ctx(context) {
            return Ok(shared);
        }
        let event = E::from_context(context).await?;
        Ok(Self::new(context.bot().clone(), event))
    }
}
