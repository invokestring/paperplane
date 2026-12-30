pub mod prelude;

#[cfg(feature = "utils")]
pub use paperplane_utils as utils;
#[cfg(feature = "utils")]
pub use paperplane_utils::extensions::*;
#[cfg(feature = "utils")]
pub use paperplane_utils::formatting::*;
#[cfg(feature = "utils")]
pub use paperplane_utils::keyboard::*;
#[cfg(feature = "utils")]
pub use paperplane_utils::payments::{self, SuccessfulPaymentExt};
#[cfg(feature = "utils")]
pub use paperplane_utils::{
    MediaGroupBuilder, RichMessage, ValidationError, login_widget, rich, web_app,
};
#[cfg(feature = "utils")]
pub use paperplane_utils::{deep_link, guest};

#[cfg(feature = "fsm")]
pub use paperplane_fsm as fsm;
#[cfg(feature = "fsm")]
pub use paperplane_fsm::{
    Broadcast, BroadcastError, BroadcastFailure, BroadcastReport, Fsm, FsmError, FsmExtension,
    MemoryStorage, Scene, SceneError, SceneHandlers, SceneRegistry, Scenes, States, Storage,
    StorageError, StorageKey, StorageKeyError, Strategy, Wizard, WizardSteps,
};
#[cfg(feature = "fsm")]
pub use paperplane_fsm::{NoStateFilter, StateFilter, no_state, state, state_in};
#[cfg(feature = "postgres")]
pub use paperplane_fsm::{PostgresStorage, PostgresStorageError};
#[cfg(feature = "sqlite")]
pub use paperplane_fsm::{SqliteStorage, SqliteStorageError};

#[cfg(feature = "redis")]
pub use paperplane_fsm::{RedisStorage, RedisStorageConfig, RedisStorageError};
#[cfg(feature = "i18n")]
pub use paperplane_i18n as i18n;
#[cfg(feature = "i18n")]
pub use paperplane_i18n::{Argument, I18n, I18nError};

#[doc(hidden)]
pub mod __private {
    #[cfg(feature = "dispatch")]
    pub use paperplane_dispatch::__private::*;
    #[cfg(feature = "fsm")]
    pub use paperplane_fsm::__private::*;
}

#[cfg(feature = "macros")]
pub use paperplane_macros::{BotCommands, CallbackData};

#[cfg(all(feature = "macros", feature = "fsm"))]
pub use paperplane_macros::States;

#[cfg(feature = "i18n")]
pub use paperplane_macros::t;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync + 'static>>;

pub use paperplane_client as client;
pub use paperplane_client::{
    ApiError, ApiErrorKind, Bot, BotBuilder, BotFromEnvError, CallbackAnswerWatch, Defaults,
    DraftWatch, Environment, Error, InvalidToken, ManagedBotError, Method, Request, Retry, Token,
};
#[cfg(feature = "throttle")]
pub use paperplane_client::{InvalidRate, Rate, Throttle};
pub use paperplane_types as types;
pub use paperplane_types::{
    CallbackData, CallbackDataError, ContentType, FormattedText, Html, LinkPreview, MarkdownV2,
};

#[cfg(feature = "webhook")]
pub use paperplane_dispatch::{Webhook, WebhookBuilder, WebhookError, WebhookHandler};

#[cfg(feature = "dispatch")]
pub use paperplane_dispatch as dispatch;
#[cfg(feature = "dispatch")]
pub use paperplane_dispatch::filters;
#[cfg(feature = "dispatch")]
pub use paperplane_dispatch::middleware::{
    self, CallbackAnswerError, CallbackAnswerMiddleware, ChatActionError, ChatActionMiddleware,
    ChatActionSender, ErasedMiddleware, FromFn, Middleware, Next, TracingMiddleware, from_fn,
};
#[cfg(feature = "dispatch")]
pub use paperplane_dispatch::{
    BotCommands, BotUser, Bots, BotsError, Business, BusinessConnections, Captures,
    CommandArguments, CommandMatch, CommandParseError, CommandSet, Concurrency, Context, Ctx, Data,
    DeepLink, DeepLinkKind, DispatchTask, Dispatcher, DispatcherError, ErasedHandler,
    ErasedLifecycleHandler, ErrorEvent, ErrorHandlingError, ExecutionError, Extension, Extensions,
    Filter, FilterOutcome, FilterResult, FromContext, Handler, HandlerError, HandlerFuture,
    HandlerResult, IntoBots, InvalidConcurrency, LifecycleContext, LifecycleError,
    LifecycleHandler, MediaGroup, Polling, PollingError, PollingRunError, Rejection, RouteOutcome,
    Router, Skip, StreamedAnswer, StreamingAnswer, StreamingError, Text, UpdateExecutor,
    WebhookReply, WithChatAction, shutdown_signal,
};
