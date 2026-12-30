use std::error::Error as StdError;
use std::future::Future;
use std::task::Poll;

use paperplane_client::{ApiError, ApiErrorKind};

use super::{Filter, FilterExpr, FilterResult};
use crate::{Context, ErrorEvent};

pub fn api_error(kind: ApiErrorKind) -> FilterExpr<ApiErrorKind> {
    FilterExpr::new(kind)
}

impl Filter<ErrorEvent> for ApiErrorKind {
    fn check(&self, event: &ErrorEvent, _: &Context) -> impl Future<Output = FilterResult> + Send {
        std::future::poll_fn(move |_| {
            let mut source: Option<&(dyn StdError + 'static)> = Some(event.error());
            while let Some(error) = source {
                if error
                    .downcast_ref::<ApiError>()
                    .is_some_and(|error| error.kind() == *self)
                {
                    return Poll::Ready(Ok(true.into()));
                }
                source = error.source();
            }
            Poll::Ready(Ok(false.into()))
        })
    }
}
