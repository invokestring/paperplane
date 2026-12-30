use super::{
    Entry, ErrorRouting, FailureStage, RouteFailure, RouteOutcome, Router, TreeFailure, errors,
    pipeline,
};
use crate::streaming::stop_watched_draft;
use crate::{Context, FilterOutcome, HandlerError};

pub(super) async fn run(router: &Router, context: Context) -> Result<RouteOutcome, HandlerError> {
    stop_watched_draft(context.bot(), context.update());
    let middleware = router.outer_update(&context);
    let result = if middleware.is_empty() {
        router.dispatch_tree(context, &[], Entry::Outer).await
    } else {
        pipeline::run_tree(router, context, &[], Entry::Filters, true, middleware).await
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
    pub(super) async fn dispatch_tree<'a>(
        &'a self,
        context: Context,
        prefix: &'a [Router],
        entry: Entry,
    ) -> Result<RouteOutcome, TreeFailure> {
        let mut pending = vec![Visit::Enter(self, context, entry)];
        let mut path: Vec<&Router> = prefix.iter().collect();
        'routers: while let Some(visit) = pending.pop() {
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
            let candidates: &[super::Route] = match crate::media_group::route_kind(&context) {
                Some(kind) => router.inner.routes.get(kind).map_or(&[], Vec::as_slice),
                None => &router.inner.unknown,
            };
            for candidate in candidates {
                match candidate.invoke(&context, &path).await {
                    Ok(RouteOutcome::Handled) => return Ok(RouteOutcome::Handled),
                    Ok(RouteOutcome::Unhandled) => {}
                    Err(failure) => return Err(tree_failure(failure, &path)),
                }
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
