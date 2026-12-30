use std::fmt;
use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::sync::Arc;

use crate::{
    ChatActionMiddleware, Context, ErasedMiddleware, FromContext, LifecycleContext, Middleware,
    Next,
};

pub type HandlerError = Box<dyn std::error::Error + Send + Sync + 'static>;
pub type HandlerResult = Result<(), HandlerError>;
pub type HandlerFuture = Pin<Box<dyn Future<Output = HandlerResult> + Send + 'static>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[error("handler skipped the route")]
pub struct Skip;

#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a paperplane handler",
    note = "use an async function or closure returning HandlerResult with up to 16 arguments implementing FromContext; wrap shared dependencies in Data<T> and register them with Dispatcher::data"
)]
pub trait Handler<Args: 'static>: Send + Sync + 'static {
    fn call(&self, context: Context) -> impl Future<Output = HandlerResult> + Send;

    #[must_use]
    fn with(self, action: impl Into<paperplane_types::ChatAction>) -> WithChatAction
    where
        Self: Sized,
    {
        WithChatAction {
            handler: self.erase(),
            middleware: vec![ChatActionMiddleware::new(action).erase()].into(),
        }
    }

    fn erase(self) -> Arc<dyn ErasedHandler>
    where
        Self: Sized,
    {
        Arc::new(TypedHandler {
            handler: self,
            arguments: PhantomData::<fn() -> Args>,
        })
    }
}

pub trait ErasedHandler: fmt::Debug + Send + Sync + 'static {
    fn call(self: Arc<Self>, context: Context) -> HandlerFuture;
}

#[derive(Debug, Clone)]
pub struct WithChatAction {
    handler: Arc<dyn ErasedHandler>,
    middleware: Arc<[Arc<dyn ErasedMiddleware>]>,
}

impl Handler<()> for WithChatAction {
    fn call(&self, context: Context) -> impl Future<Output = HandlerResult> + Send {
        Next::new(Arc::clone(&self.handler), Arc::clone(&self.middleware)).run(context)
    }
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a paperplane lifecycle handler",
    note = "use an async function returning HandlerResult with Bot, Data<T>, LifecycleContext or custom FromContext<LifecycleContext> arguments"
)]
pub trait LifecycleHandler<Args: 'static>: Send + Sync + 'static {
    fn call_lifecycle(
        &self,
        context: LifecycleContext,
    ) -> impl Future<Output = HandlerResult> + Send;

    fn erase_lifecycle(self) -> Arc<dyn ErasedLifecycleHandler>
    where
        Self: Sized,
    {
        Arc::new(TypedHandler {
            handler: self,
            arguments: PhantomData::<fn() -> Args>,
        })
    }
}

pub trait ErasedLifecycleHandler: fmt::Debug + Send + Sync + 'static {
    fn call_lifecycle(self: Arc<Self>, context: LifecycleContext) -> HandlerFuture;
}

struct TypedHandler<H, Args> {
    handler: H,
    arguments: PhantomData<fn() -> Args>,
}

impl<H, Args> fmt::Debug for TypedHandler<H, Args> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ErasedHandler")
            .field("handler", &std::any::type_name::<H>())
            .finish_non_exhaustive()
    }
}

impl<H: Handler<Args>, Args: 'static> ErasedHandler for TypedHandler<H, Args> {
    fn call(self: Arc<Self>, context: Context) -> HandlerFuture {
        Box::pin(async move { self.handler.call(context).await })
    }
}

impl<H: LifecycleHandler<Args>, Args: 'static> ErasedLifecycleHandler for TypedHandler<H, Args> {
    fn call_lifecycle(self: Arc<Self>, context: LifecycleContext) -> HandlerFuture {
        Box::pin(async move { self.handler.call_lifecycle(context).await })
    }
}

macro_rules! impl_handlers {
    (@one [$($argument_type:ident:$argument:ident),*]) => {
        impl_handlers!(@source Handler, call, Context; [$($argument_type:$argument),*]);
        impl_handlers!(@source LifecycleHandler, call_lifecycle, LifecycleContext; [$($argument_type:$argument),*]);
    };
    (@source $handler:ident, $call:ident, $source:ty; [$($argument_type:ident:$argument:ident),*]) => {
        impl<F, Fut, $($argument_type,)*> $handler<($($argument_type,)*)> for F
        where
            F: Fn($($argument_type),*) -> Fut + Send + Sync + 'static,
            Fut: Future<Output = HandlerResult> + Send + 'static,
            $($argument_type: FromContext<$source> + 'static,)*
        {
            fn $call(&self, context: $source) -> impl Future<Output = HandlerResult> + Send {
                async move {
                    $(let $argument = <$argument_type as FromContext<$source>>::from_context(&context).await?;)*
                    let result = self($($argument),*).await;
                    drop(context);
                    result
                }
            }
        }
    };
    (@walk [$($done:ident:$done_argument:ident,)*]; $next:ident:$next_argument:ident $(,$rest:ident:$rest_argument:ident)*) => {
        impl_handlers!(@one [$($done:$done_argument),*]);
        impl_handlers!(@walk [$($done:$done_argument,)* $next:$next_argument,]; $($rest:$rest_argument),*);
    };
    (@walk [$($done:ident:$done_argument:ident,)*];) => {
        impl_handlers!(@one [$($done:$done_argument),*]);
    };
    ($($argument_type:ident:$argument:ident),*) => {
        impl_handlers!(@walk []; $($argument_type:$argument),*);
    };
}

impl_handlers!(A:a, B:b, C:c, D:d, E:e, FArg:f, G:g, H:h, I:i, J:j, K:k, L:l, M:m, N:n, O:o, P:p);
