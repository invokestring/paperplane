use std::borrow::Cow;
use std::fmt;
use std::sync::{Arc, Mutex};

use super::{
    Entry, ErrorRouting, FailureStage, Route, RouteFailure, RouteOutcome, Router, TreeFailure,
    dispatch,
};
use crate::execution::{isolate, run_handler};
use crate::{
    Context, ErasedHandler, ErasedMiddleware, FilterOutcome, HandlerError, HandlerFuture,
    HandlerResult, Middleware, Next, Skip,
};

type Layers = Arc<[Arc<dyn ErasedMiddleware>]>;

macro_rules! layer_methods {
    ($($method:ident: $field:ident),*) => {
        impl Router {
            $(
                #[must_use]
                pub fn $method<M: Middleware>(mut self, middleware: M) -> Self {
                    Arc::make_mut(&mut self.inner).$field.push(middleware.erase());
                    self
                }
            )*
        }
    };
}

layer_methods!(layer: outer_update, inner_layer: inner_update, event_layer: outer_event, inner_event_layer: inner_event);

impl Router {
    #[must_use]
    pub(crate) fn with_callback_autoanswer(mut self) -> Self {
        let registrations = Arc::make_mut(&mut self.inner);
        registrations
            .outer_update
            .insert(0, crate::CallbackAnswerMiddleware.erase());
        registrations.callback_autoanswer = true;
        self
    }
}

#[derive(Clone, Copy)]
enum EventPosition {
    Outer,
    Inner,
}

fn event_layers(path: &[&Router], position: EventPosition) -> Option<Layers> {
    let middleware: Vec<_> = path
        .iter()
        .flat_map(|router| match position {
            EventPosition::Outer => &router.inner.outer_event,
            EventPosition::Inner => &router.inner.inner_event,
        })
        .cloned()
        .collect();
    (!middleware.is_empty()).then(|| middleware.into())
}

impl super::Routes {
    pub(super) async fn invoke_all(
        &self,
        context: &Context,
        path: &[&Router],
    ) -> Result<RouteOutcome, RouteFailure> {
        if self.ordered.is_empty() {
            return Ok(RouteOutcome::Unhandled);
        }
        let outer = event_layers(path, EventPosition::Outer);
        if outer.is_none()
            && let Some(index) = &self.index
        {
            for position in index.candidates(context) {
                let route = &self.ordered[position];
                if route.invoke_filtered(context, path).await? == RouteOutcome::Handled {
                    return Ok(RouteOutcome::Handled);
                }
            }
            return Ok(RouteOutcome::Unhandled);
        }
        for route in &self.ordered {
            let outcome = match &outer {
                Some(layers) => {
                    route
                        .invoke_outer(context, path, Arc::clone(layers))
                        .await?
                }
                None => route.invoke_filtered(context, path).await?,
            };
            if outcome == RouteOutcome::Handled {
                return Ok(outcome);
            }
        }
        Ok(RouteOutcome::Unhandled)
    }
}

impl Route {
    async fn invoke_outer(
        &self,
        context: &Context,
        path: &[&Router],
        layers: Layers,
    ) -> Result<RouteOutcome, RouteFailure> {
        let invocation = Arc::new(Invocation::new(context.clone()));
        let action = Action::Route {
            route: self.clone(),
            path: owned_path(path),
        };
        let terminal = Arc::new(Continuation {
            action,
            invocation: Arc::clone(&invocation),
        });
        let result =
            isolate(async { Next::new(terminal, layers).run(context.clone()).await }).await;
        invocation
            .complete(result, path)
            .map_err(|failure| failure.failure)
    }

    async fn invoke_filtered(
        &self,
        context: &Context,
        path: &[&Router],
    ) -> Result<RouteOutcome, RouteFailure> {
        let outcome = isolate(async { self.filter.check(context).await })
            .await
            .map_err(|error| RouteFailure {
                context: context.clone(),
                error,
                stage: FailureStage::Filter,
            })?;
        let FilterOutcome::Matched(data) = outcome else {
            return Ok(RouteOutcome::Unhandled);
        };
        let mut scoped = Cow::Borrowed(context);
        if !data.is_empty() {
            scoped.to_mut().extensions_mut().extend(data);
        }
        let Some(layers) = event_layers(path, EventPosition::Inner) else {
            return match run_handler(Arc::clone(&self.handler), scoped.as_ref().clone()).await {
                Ok(()) => Ok(RouteOutcome::Handled),
                Err(error) if error.is::<Skip>() => Ok(RouteOutcome::Unhandled),
                Err(error) => Err(RouteFailure {
                    context: scoped.into_owned(),
                    error,
                    stage: FailureStage::Handler,
                }),
            };
        };
        let scoped = scoped.into_owned();
        let invocation = Arc::new(Invocation::new(scoped.clone()));
        let terminal = Arc::new(Continuation {
            action: Action::Handler(Arc::clone(&self.handler)),
            invocation: Arc::clone(&invocation),
        });
        let result = isolate(async { Next::new(terminal, layers).run(scoped).await }).await;
        invocation
            .complete(result, path)
            .map_err(|failure| failure.failure)
    }
}

pub(super) async fn run_tree(
    router: &Router,
    context: Context,
    prefix: &[&Router],
    entry: Entry,
    boundary: bool,
    middleware: &[Arc<dyn ErasedMiddleware>],
) -> Result<RouteOutcome, TreeFailure> {
    let invocation = Arc::new(Invocation::new(context.clone()));
    let action = Action::Tree {
        router: router.clone(),
        prefix: owned_path(prefix),
        entry,
        boundary,
    };
    let terminal = Arc::new(Continuation {
        action,
        invocation: Arc::clone(&invocation),
    });
    let result = isolate(async {
        Next::new(terminal, middleware.to_vec().into())
            .run(context)
            .await
    })
    .await;
    let mut path = prefix.to_vec();
    path.push(router);
    invocation.complete(result, &path)
}

fn owned_path(path: &[&Router]) -> Vec<Router> {
    path.iter().map(|router| (*router).clone()).collect()
}

struct FailureLocation {
    context: Context,
    path: Option<Vec<Router>>,
    stage: FailureStage,
    was_skip: bool,
}

struct InvocationState {
    context: Context,
    failure: Option<FailureLocation>,
    propagated: Option<bool>,
}

struct Invocation {
    state: Mutex<InvocationState>,
}

impl Invocation {
    fn new(context: Context) -> Self {
        Self {
            state: Mutex::new(InvocationState {
                context,
                failure: None,
                propagated: None,
            }),
        }
    }

    fn enter(&self, context: &Context) {
        let current = context.clone();
        let previous = {
            let mut state = self
                .state
                .lock()
                .expect("middleware snapshots are never accessed by user code while locked");
            std::mem::replace(&mut state.context, current)
        };
        drop(previous);
    }

    fn record(&self, failure: RouteFailure, path: Option<Vec<Router>>) -> HandlerError {
        let RouteFailure {
            context,
            error,
            stage,
        } = failure;
        let location = FailureLocation {
            context,
            path,
            stage,
            was_skip: error.is::<Skip>(),
        };
        let previous = self
            .state
            .lock()
            .expect("middleware snapshots are never accessed by user code while locked")
            .failure
            .replace(location);
        drop(previous);
        error
    }

    fn propagated(&self, error: &HandlerError) {
        self.state
            .lock()
            .expect("middleware snapshots are never accessed by user code while locked")
            .propagated = Some(error.is::<Skip>());
    }

    fn complete(
        &self,
        result: HandlerResult,
        path: &[&Router],
    ) -> Result<RouteOutcome, TreeFailure> {
        let Err(error) = result else {
            return Ok(RouteOutcome::Handled);
        };
        let (context, failure, propagated) = {
            let mut state = self
                .state
                .lock()
                .expect("middleware snapshots are never accessed by user code while locked");
            (
                state.context.clone(),
                state.failure.take(),
                state.propagated,
            )
        };
        let operational_skip =
            failure.as_ref().is_some_and(|failure| failure.was_skip) || propagated == Some(true);
        if error.is::<Skip>() && !operational_skip {
            return Ok(RouteOutcome::Unhandled);
        }
        let location = failure.unwrap_or(FailureLocation {
            context,
            path: None,
            stage: FailureStage::Middleware,
            was_skip: false,
        });
        Err(TreeFailure {
            failure: RouteFailure {
                context: location.context,
                error,
                stage: location.stage,
            },
            path: location.path.unwrap_or_else(|| owned_path(path)),
            routing: if propagated.is_some() {
                ErrorRouting::Attempted
            } else {
                ErrorRouting::Pending
            },
        })
    }
}

enum Action {
    Tree {
        router: Router,
        prefix: Vec<Router>,
        entry: Entry,
        boundary: bool,
    },
    Route {
        route: Route,
        path: Vec<Router>,
    },
    Handler(Arc<dyn ErasedHandler>),
}

struct Continuation {
    action: Action,
    invocation: Arc<Invocation>,
}

impl fmt::Debug for Continuation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MiddlewareContinuation")
            .finish_non_exhaustive()
    }
}

impl ErasedHandler for Continuation {
    fn call(self: Arc<Self>, context: Context) -> HandlerFuture {
        Box::pin(async move {
            self.invocation.enter(&context);
            match &self.action {
                Action::Tree {
                    router,
                    prefix,
                    entry,
                    boundary,
                } => {
                    let result = router.dispatch_tree(context, prefix, *entry).await;
                    if *boundary {
                        let result = dispatch::resolve(result).await;
                        if let Err(error) = &result {
                            self.invocation.propagated(error);
                        }
                        outcome_result(result)
                    } else {
                        match result {
                            Ok(outcome) => outcome_result(Ok(outcome)),
                            Err(failure) => {
                                Err(self.invocation.record(failure.failure, Some(failure.path)))
                            }
                        }
                    }
                }
                Action::Route { route, path } => {
                    let path: Vec<_> = path.iter().collect();
                    match route.invoke_filtered(&context, &path).await {
                        Ok(outcome) => outcome_result(Ok(outcome)),
                        Err(failure) => Err(self.invocation.record(failure, None)),
                    }
                }
                Action::Handler(handler) => {
                    match run_handler(Arc::clone(handler), context.clone()).await {
                        Err(error) if !error.is::<Skip>() => Err(self.invocation.record(
                            RouteFailure {
                                context,
                                error,
                                stage: FailureStage::Handler,
                            },
                            None,
                        )),
                        result => result,
                    }
                }
            }
        })
    }
}

fn outcome_result(result: Result<RouteOutcome, HandlerError>) -> HandlerResult {
    match result {
        Ok(RouteOutcome::Handled) => Ok(()),
        Ok(RouteOutcome::Unhandled) => Err(Skip.into()),
        Err(error) => Err(error),
    }
}
