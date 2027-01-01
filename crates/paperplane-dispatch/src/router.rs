use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use paperplane_types::{Update, UpdateKind};

use crate::{
    Context, ErasedHandler, ErasedLifecycleHandler, ErasedMiddleware, Filter, FilterResult,
    Handler, HandlerError,
};

mod dispatch;
mod errors;
mod index;
mod lifecycle;
mod pipeline;

pub use errors::{ErrorEvent, ErrorHandlingError};
use index::Routes;
pub use lifecycle::LifecycleError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RouteOutcome {
    Handled,
    Unhandled,
}

#[derive(Debug, Clone, Default)]
pub struct Router {
    inner: Arc<Registrations>,
}

#[derive(Debug, Clone, Default)]
struct Registrations {
    routes: BTreeMap<&'static str, Routes>,
    filters: Vec<Arc<dyn ErasedEventFilter>>,
    children: Vec<Arc<Router>>,
    unknown: Routes,
    errors: Routes,
    startup: Vec<Arc<dyn ErasedLifecycleHandler>>,
    shutdown: Vec<Arc<dyn ErasedLifecycleHandler>>,
    outer_update: Vec<Arc<dyn ErasedMiddleware>>,
    callback_autoanswer: bool,
    inner_update: Vec<Arc<dyn ErasedMiddleware>>,
    outer_event: Vec<Arc<dyn ErasedMiddleware>>,
    inner_event: Vec<Arc<dyn ErasedMiddleware>>,
    allowed: BTreeSet<&'static str>,
}

impl Router {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn allowed_updates(&self) -> Vec<&'static str> {
        let mut routers = vec![self];
        let mut kinds = BTreeSet::new();
        while let Some(router) = routers.pop() {
            kinds.extend(
                router
                    .inner
                    .routes
                    .keys()
                    .copied()
                    .map(crate::media_group::update_kind),
            );
            kinds.extend(router.inner.allowed.iter().copied());
            routers.extend(router.inner.children.iter().map(AsRef::as_ref));
        }
        kinds.into_iter().collect()
    }

    pub(crate) fn has_media_groups(&self) -> bool {
        self.inner
            .routes
            .contains_key(crate::media_group::MEDIA_GROUP_KIND)
            || self
                .inner
                .children
                .iter()
                .any(|child| child.has_media_groups())
    }

    #[must_use]
    pub fn allow_updates(mut self, kinds: impl IntoIterator<Item = &'static str>) -> Self {
        Arc::make_mut(&mut self.inner).allowed.extend(kinds);
        self
    }

    #[must_use]
    pub fn include(mut self, router: impl Into<Arc<Self>>) -> Self {
        Arc::make_mut(&mut self.inner).children.push(router.into());
        self
    }

    #[must_use]
    pub fn filter<F: Filter<Update> + 'static>(mut self, filter: F) -> Self {
        Arc::make_mut(&mut self.inner)
            .filters
            .push(Arc::new(EventFilter {
                filter,
                select: |context| Some(context.update()),
            }));
        self
    }

    pub async fn dispatch(&self, context: Context) -> Result<RouteOutcome, HandlerError> {
        dispatch::run(self, context).await
    }

    fn outer_update(&self, context: &Context) -> &[Arc<dyn ErasedMiddleware>] {
        if self.inner.callback_autoanswer
            && !matches!(context.update().kind, UpdateKind::CallbackQuery(_))
        {
            &self.inner.outer_update[1..]
        } else {
            &self.inner.outer_update
        }
    }

    #[must_use]
    pub fn unknown<F, H, Args>(mut self, filter: F, handler: H) -> Self
    where
        F: Filter<Update> + 'static,
        H: Handler<Args>,
        Args: 'static,
    {
        Arc::make_mut(&mut self.inner).unknown.push(Route::new(
            |context| Some(context.update()),
            filter,
            handler,
        ));
        self
    }

    #[must_use]
    pub fn error<F, H, Args>(mut self, filter: F, handler: H) -> Self
    where
        F: Filter<ErrorEvent> + 'static,
        H: Handler<Args>,
        Args: 'static,
    {
        Arc::make_mut(&mut self.inner).errors.push(Route::new(
            |context| context.extensions().get::<ErrorEvent>(),
            filter,
            handler,
        ));
        self
    }

    pub(crate) fn register<E, F, H, Args>(
        mut self,
        kind: &'static str,
        select: for<'a> fn(&'a Context) -> Option<&'a E>,
        filter: F,
        handler: H,
    ) -> Self
    where
        E: Sync + 'static,
        F: Filter<E> + 'static,
        H: Handler<Args>,
        Args: 'static,
    {
        Arc::make_mut(&mut self.inner)
            .routes
            .entry(kind)
            .or_default()
            .push(Route::new(select, filter, handler));
        self
    }
}

#[derive(Debug, Clone)]
struct Route {
    filter: Arc<dyn ErasedEventFilter>,
    handler: Arc<dyn ErasedHandler>,
}

impl Route {
    fn new<E, F, H, Args>(
        select: for<'a> fn(&'a Context) -> Option<&'a E>,
        filter: F,
        handler: H,
    ) -> Self
    where
        E: Sync + 'static,
        F: Filter<E> + 'static,
        H: Handler<Args>,
        Args: 'static,
    {
        Self {
            filter: Arc::new(EventFilter { filter, select }),
            handler: handler.erase(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Entry {
    Outer,
    Filters,
    Body,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ErrorRouting {
    Pending,
    Attempted,
}

#[derive(Clone, Copy)]
enum FailureStage {
    Filter,
    Handler,
    Middleware,
}

struct RouteFailure {
    context: Context,
    error: HandlerError,
    stage: FailureStage,
}

struct TreeFailure {
    failure: RouteFailure,
    path: Vec<Router>,
    routing: ErrorRouting,
}

type FilterFuture<'a> = stackfuture::StackFuture<'a, FilterResult, 64>;

trait ErasedEventFilter: fmt::Debug + Send + Sync {
    fn route_key(&self) -> Option<crate::filters::RouteKey<'_>>;

    fn check<'a>(&'a self, context: &'a Context) -> FilterFuture<'a>;
}

struct EventFilter<E, F> {
    filter: F,
    select: for<'a> fn(&'a Context) -> Option<&'a E>,
}

impl<E, F> fmt::Debug for EventFilter<E, F> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("EventFilter")
            .field("event", &std::any::type_name::<E>())
            .field("filter", &std::any::type_name::<F>())
            .finish_non_exhaustive()
    }
}

impl<E: Sync, F: Filter<E> + 'static> ErasedEventFilter for EventFilter<E, F> {
    fn route_key(&self) -> Option<crate::filters::RouteKey<'_>> {
        crate::filters::route_key(&self.filter)
    }
    fn check<'a>(&'a self, context: &'a Context) -> FilterFuture<'a> {
        match (self.select)(context) {
            Some(event) => FilterFuture::from_or_box(self.filter.check(event, context)),
            None => FilterFuture::from_or_box(std::future::ready(Ok(false.into()))),
        }
    }
}
