use std::error::Error as StdError;
use std::fmt;
use std::future::Future;
use std::sync::Arc;
use std::task::Poll;

use paperplane_types::{Chat, Update, User};

use super::{FailureStage, RouteOutcome, TreeFailure};
use crate::{Context, FromContext, HandlerError, Rejection};

#[derive(Debug, Clone)]
pub struct ErrorEvent {
    context: Context,
    error: Arc<dyn StdError + Send + Sync>,
}

impl fmt::Display for ErrorEvent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(formatter)
    }
}

impl StdError for ErrorEvent {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(self.error.as_ref())
    }
}

impl ErrorEvent {
    pub fn context(&self) -> &Context {
        &self.context
    }

    pub fn error(&self) -> &(dyn StdError + Send + Sync + 'static) {
        self.error.as_ref()
    }

    pub fn update(&self) -> &Update {
        self.context.update()
    }

    pub fn update_id(&self) -> i64 {
        self.update().update_id
    }

    pub fn user(&self) -> Option<&User> {
        crate::generated::user_event(&self.context)
    }

    pub fn chat(&self) -> Option<&Chat> {
        crate::generated::chat_event(&self.context)
    }
}

impl FromContext for ErrorEvent {
    fn from_context(context: &Context) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::poll_fn(move |_| {
            Poll::Ready(context.extensions().get::<Self>().cloned().ok_or(
                Rejection::MissingField {
                    field: "error event",
                },
            ))
        })
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ErrorHandlingError {
    #[error("error filter failed: {source}")]
    Filter {
        event: ErrorEvent,
        #[source]
        source: HandlerError,
    },
    #[error("error handler failed: {source}")]
    Handler {
        event: ErrorEvent,
        #[source]
        source: HandlerError,
    },
    #[error("error middleware failed: {source}")]
    Middleware {
        event: ErrorEvent,
        #[source]
        source: HandlerError,
    },
}

pub(super) async fn handle(failure: TreeFailure) -> Result<RouteOutcome, HandlerError> {
    if failure
        .path
        .iter()
        .all(|router| router.inner.errors.is_empty())
    {
        return Err(failure.failure.error);
    }
    let event = ErrorEvent {
        context: failure.failure.context,
        error: Arc::from(failure.failure.error),
    };
    let mut context = event.context.clone();
    context.extensions_mut().insert(event.clone());
    for index in (0..failure.path.len()).rev() {
        let router = &failure.path[index];
        let path: Vec<_> = failure.path[..=index].iter().collect();
        for route in &router.inner.errors {
            match route.invoke(&context, &path).await {
                Ok(RouteOutcome::Handled) => return Ok(RouteOutcome::Handled),
                Ok(RouteOutcome::Unhandled) => {}
                Err(failure) => {
                    return Err(match failure.stage {
                        FailureStage::Filter => ErrorHandlingError::Filter {
                            event,
                            source: failure.error,
                        },
                        FailureStage::Handler => ErrorHandlingError::Handler {
                            event,
                            source: failure.error,
                        },
                        FailureStage::Middleware => ErrorHandlingError::Middleware {
                            event,
                            source: failure.error,
                        },
                    }
                    .into());
                }
            }
        }
    }
    Err(event.into())
}
