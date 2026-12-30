mod business;
mod command_arguments;
mod command_set;
mod context;
mod dispatcher;
mod execution;
mod extract;
pub mod filters;
mod generated;
mod handler;
mod lifecycle;
mod media_group;
pub mod middleware;
#[cfg(feature = "metrics")]
mod observe;
mod polling;
mod router;
mod signal;
mod streaming;
mod webhook_reply;

pub use business::{Business, BusinessConnections};
pub use command_arguments::{CommandArguments, CommandParseError};
pub use command_set::CommandSet;
pub use context::{Context, Extensions};
pub use dispatcher::{Bots, BotsError, Dispatcher, DispatcherError, Extension, IntoBots};
#[cfg(feature = "webhook")]
pub use dispatcher::{Webhook, WebhookBuilder, WebhookError, WebhookHandler};
pub use execution::{
    Concurrency, DispatchTask, ExecutionError, InvalidConcurrency, UpdateExecutor,
};
pub use extract::{Ctx, Data, FromContext, Rejection, Text};
pub use filters::{
    BotCommands, BotUser, Captures, CommandMatch, DeepLink, DeepLinkKind, Filter, FilterOutcome,
    FilterResult,
};
pub use handler::{
    ErasedHandler, ErasedLifecycleHandler, Handler, HandlerError, HandlerFuture, HandlerResult,
    LifecycleHandler, Skip, WithChatAction,
};
pub use lifecycle::LifecycleContext;
pub use media_group::MediaGroup;
pub use middleware::{
    CallbackAnswerError, CallbackAnswerMiddleware, ChatActionError, ChatActionMiddleware,
    ChatActionSender, ErasedMiddleware, FromFn, Middleware, Next, TracingMiddleware, from_fn,
};
pub use polling::{Polling, PollingError, PollingRunError};
pub use router::{ErrorEvent, ErrorHandlingError, LifecycleError, RouteOutcome, Router};
pub use signal::shutdown_signal;
pub use streaming::{StreamedAnswer, StreamingAnswer, StreamingError};
pub use webhook_reply::WebhookReply;
#[doc(hidden)]
pub mod __private {
    pub use paperplane_types::{
        BotCommand, BotCommandScopeAllChatAdministrators, BotCommandScopeAllGroupChats,
        BotCommandScopeAllPrivateChats, BotCommandScopeChat, BotCommandScopeChatAdministrators,
        BotCommandScopeChatMember, CallbackData, CallbackDataError, CallbackDataReader,
        CallbackDataWriter, ChatId, UserId,
    };

    pub use crate::{
        BotCommands, CommandArguments, CommandMatch, CommandSet, Context, FromContext,
        HandlerError, Rejection,
    };
}
