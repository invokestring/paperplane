use std::fmt;
use std::future::Future;
use std::sync::Arc;

use crate::{Context, ErasedHandler, HandlerFuture, HandlerResult};

mod callback;
mod chat_action;
mod trace;

pub use callback::{CallbackAnswerError, CallbackAnswerMiddleware};
pub use chat_action::{ChatActionError, ChatActionMiddleware, ChatActionSender};
pub use trace::TracingMiddleware;

#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a paperplane middleware",
    note = "use from_fn with an async function Fn(Context, Next) -> HandlerResult or implement Middleware"
)]
pub trait Middleware: Send + Sync + 'static {
    fn handle(&self, context: Context, next: Next) -> impl Future<Output = HandlerResult> + Send;

    fn erase(self) -> Arc<dyn ErasedMiddleware>
    where
        Self: Sized,
    {
        Arc::new(TypedMiddleware { middleware: self })
    }
}

pub trait ErasedMiddleware: fmt::Debug + Send + Sync + 'static {
    fn handle(self: Arc<Self>, context: Context, next: Next) -> HandlerFuture;
}

struct TypedMiddleware<M> {
    middleware: M,
}

impl<M> fmt::Debug for TypedMiddleware<M> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ErasedMiddleware")
            .field("middleware", &std::any::type_name::<M>())
            .finish_non_exhaustive()
    }
}

impl<M: Middleware> ErasedMiddleware for TypedMiddleware<M> {
    fn handle(self: Arc<Self>, context: Context, next: Next) -> HandlerFuture {
        Box::pin(async move { self.middleware.handle(context, next).await })
    }
}

#[derive(Clone)]
pub struct FromFn<F> {
    function: F,
}

impl<F> fmt::Debug for FromFn<F> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FromFn")
            .field("function", &std::any::type_name::<F>())
            .finish_non_exhaustive()
    }
}

pub fn from_fn<F>(function: F) -> FromFn<F> {
    FromFn { function }
}

impl<F, Fut> Middleware for FromFn<F>
where
    F: Fn(Context, Next) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = HandlerResult> + Send + 'static,
{
    fn handle(&self, context: Context, next: Next) -> impl Future<Output = HandlerResult> + Send {
        (self.function)(context, next)
    }
}

pub struct Next {
    handler: Arc<dyn ErasedHandler>,
    middleware: Arc<[Arc<dyn ErasedMiddleware>]>,
    index: usize,
}

impl fmt::Debug for Next {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Next")
            .field("remaining", &(self.middleware.len() - self.index))
            .field("handler", &self.handler)
            .finish_non_exhaustive()
    }
}

impl Next {
    #[must_use]
    pub fn new(
        handler: Arc<dyn ErasedHandler>,
        middleware: Arc<[Arc<dyn ErasedMiddleware>]>,
    ) -> Self {
        Self {
            handler,
            middleware,
            index: 0,
        }
    }

    pub async fn run(mut self, context: Context) -> HandlerResult {
        let Some(middleware) = self.middleware.get(self.index).cloned() else {
            return self.handler.call(context).await;
        };
        self.index += 1;
        middleware.handle(context, self).await
    }
}
