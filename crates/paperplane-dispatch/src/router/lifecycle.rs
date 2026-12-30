use std::sync::Arc;

use super::Router;
use crate::{HandlerError, LifecycleContext, LifecycleHandler};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum LifecycleError {
    #[error("startup hook failed: {source}")]
    Startup {
        #[source]
        source: HandlerError,
    },
    #[error("shutdown hooks failed: {source}")]
    Shutdown {
        #[source]
        source: HandlerError,
        other_errors: Vec<HandlerError>,
    },
}

impl Router {
    #[must_use]
    pub fn on_startup<H: LifecycleHandler<Args>, Args: 'static>(mut self, handler: H) -> Self {
        Arc::make_mut(&mut self.inner)
            .startup
            .push(handler.erase_lifecycle());
        self
    }

    #[must_use]
    pub fn on_shutdown<H: LifecycleHandler<Args>, Args: 'static>(mut self, handler: H) -> Self {
        Arc::make_mut(&mut self.inner)
            .shutdown
            .push(handler.erase_lifecycle());
        self
    }

    pub async fn run_startup(&self, context: LifecycleContext) -> Result<(), LifecycleError> {
        let mut pending = vec![self];
        while let Some(router) = pending.pop() {
            for handler in &router.inner.startup {
                crate::execution::isolate(async {
                    Arc::clone(handler).call_lifecycle(context.clone()).await
                })
                .await
                .map_err(|source| LifecycleError::Startup { source })?;
            }
            pending.extend(router.inner.children.iter().rev().map(AsRef::as_ref));
        }
        Ok(())
    }

    pub async fn run_shutdown(&self, context: LifecycleContext) -> Result<(), LifecycleError> {
        let mut pending = vec![self];
        let mut ordered = Vec::new();
        while let Some(router) = pending.pop() {
            ordered.push(router);
            pending.extend(router.inner.children.iter().rev().map(AsRef::as_ref));
        }
        let mut first = None;
        let mut other_errors = Vec::new();
        for router in ordered.into_iter().rev() {
            for handler in router.inner.shutdown.iter().rev() {
                if let Err(error) = crate::execution::isolate(async {
                    Arc::clone(handler).call_lifecycle(context.clone()).await
                })
                .await
                {
                    if first.is_none() {
                        first = Some(error);
                    } else {
                        other_errors.push(error);
                    }
                }
            }
        }
        match first {
            Some(source) => Err(LifecycleError::Shutdown {
                source,
                other_errors,
            }),
            None => Ok(()),
        }
    }
}
