use super::{
    Entry, ErrorRouting, FailureStage, RouteFailure, RouteOutcome, Router, TreeFailure, errors,
    pipeline,
};
use crate::streaming::stop_watched_draft;
use crate::{Context, FilterOutcome, HandlerError};

pub(super) async fn run(router: &Router, context: Context) -> Result<RouteOutcome, HandlerError> {
    stop_watched_draft(context.bot(), context.update());
    let middleware = router.outer_update(&context);
    let result = if !middleware.is_empty() {
        pipeline::run_tree(router, context, &[], Entry::Filters, true, middleware).await
    } else if router.inner.children.is_empty()
        && router.inner.filters.is_empty()
        && router.inner.inner_update.is_empty()
    {
        router.dispatch_routes(&context, &[router]).await
    } else {
        router.dispatch_tree(context, &[], Entry::Filters).await
    };
    resolve(result).await
}

pub(super) async fn resolve(
    result: Result<RouteOutcome, TreeFailure>,
) -> Result<RouteOutcome, HandlerError> {
    match result {
        Ok(outcome) => Ok(outcome),
        Err(failure) if failure.routing == ErrorRouting::Attempted => Err(failure.failure.error),
        Err(failure) => errors::handle(failure).await,
    }
}

enum Visit<'a> {
    Enter(&'a Router, Context, Entry),
    Leave,
}

impl Router {
    async fn dispatch_routes(
        &self,
        context: &Context,
        path: &[&Router],
    ) -> Result<RouteOutcome, TreeFailure> {
        let candidates = match crate::media_group::route_kind(context) {
            Some(kind) => self.inner.routes.get(kind),
            None => Some(&self.inner.unknown),
        };
        let Some(routes) = candidates else {
            return Ok(RouteOutcome::Unhandled);
        };
        routes
            .invoke_all(context, path)
            .await
            .map_err(|failure| tree_failure(failure, path))
    }

    pub(super) async fn dispatch_tree<'a>(
        &'a self,
        context: Context,
        prefix: &'a [Router],
        entry: Entry,
    ) -> Result<RouteOutcome, TreeFailure> {
        let mut root = Some(Visit::Enter(self, context, entry));
        let mut pending = Vec::new();
        let mut path: Vec<&Router> = prefix.iter().collect();
        'routers: while let Some(visit) = root.take().or_else(|| pending.pop()) {
            let Visit::Enter(router, context, entry) = visit else {
                path.pop();
                continue;
            };
            path.push(router);
            let middleware = router.outer_update(&context);
            if entry == Entry::Outer && !middleware.is_empty() {
                match pipeline::run_tree(
                    router,
                    context,
                    &path[..path.len() - 1],
                    Entry::Filters,
                    false,
                    middleware,
                )
                .await
                {
                    Ok(RouteOutcome::Handled) => return Ok(RouteOutcome::Handled),
                    Ok(RouteOutcome::Unhandled) => {
                        path.pop();
                        continue 'routers;
                    }
                    Err(failure) => return Err(failure),
                }
            }
            let context = if entry == Entry::Body {
                context
            } else {
                match router.filtered(context).await {
                    Ok(Some(context)) => context,
                    Ok(None) => {
                        path.pop();
                        continue 'routers;
                    }
                    Err(failure) => return Err(tree_failure(failure, &path)),
                }
            };
            if entry != Entry::Body && !router.inner.inner_update.is_empty() {
                match pipeline::run_tree(
                    router,
                    context,
                    &path[..path.len() - 1],
                    Entry::Body,
                    false,
                    &router.inner.inner_update,
                )
                .await
                {
                    Ok(RouteOutcome::Handled) => return Ok(RouteOutcome::Handled),
                    Ok(RouteOutcome::Unhandled) => {
                        path.pop();
                        continue 'routers;
                    }
                    Err(failure) => return Err(failure),
                }
            }
            if router.dispatch_routes(&context, &path).await? == RouteOutcome::Handled {
                return Ok(RouteOutcome::Handled);
            }
            if router.inner.children.is_empty() {
                path.pop();
                continue;
            }
            pending.push(Visit::Leave);
            pending.extend(
                router
                    .inner
                    .children
                    .iter()
                    .rev()
                    .map(|child| Visit::Enter(child.as_ref(), context.clone(), Entry::Outer)),
            );
        }
        Ok(RouteOutcome::Unhandled)
    }

    async fn filtered(&self, mut context: Context) -> Result<Option<Context>, RouteFailure> {
        for filter in &self.inner.filters {
            let outcome = crate::execution::isolate(async { filter.check(&context).await }).await;
            match outcome {
                Ok(FilterOutcome::Matched(data)) => context.extensions_mut().extend(data),
                Ok(FilterOutcome::Rejected) => return Ok(None),
                Err(error) => {
                    return Err(RouteFailure {
                        context,
                        error,
                        stage: FailureStage::Filter,
                    });
                }
            }
        }
        Ok(Some(context))
    }
}

fn tree_failure(failure: RouteFailure, path: &[&Router]) -> TreeFailure {
    TreeFailure {
        failure,
        path: path.iter().map(|router| (*router).clone()).collect(),
        routing: ErrorRouting::Pending,
    }
}
