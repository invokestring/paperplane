use std::collections::HashMap;
use std::future::Future;
use std::io;
use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use paperplane_client::{Bot, Error as ClientError};
use paperplane_types::{Update, UserId};
use tokio_util::sync::CancellationToken;

use crate::{
    BotCommands, CommandSet, Concurrency, Context, ExecutionError, Extensions, HandlerError,
    InvalidConcurrency, LifecycleError, PollingRunError, RouteOutcome, Router, UpdateExecutor,
};

mod bots;
mod members;
mod polling;
#[cfg(feature = "webhook")]
mod webhook;

pub use bots::{Bots, BotsError};
pub use polling::IntoBots;
#[cfg(feature = "webhook")]
pub use webhook::{Webhook, WebhookBuilder, WebhookError, WebhookHandler};

#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a paperplane extension",
    note = "implement Extension::register to register middleware on Router and dependencies in Extensions"
)]
pub trait Extension {
    fn register(self, router: Router, data: &mut Extensions) -> Router;
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DispatcherError {
    #[error("failed to finish dispatcher work: {source}")]
    Drain {
        #[source]
        source: ExecutionError,
    },
    #[error("dispatcher work did not finish within {timeout:?}")]
    ShutdownTimeout {
        timeout: Duration,
        #[source]
        source: tokio::time::error::Elapsed,
    },
    #[error("at least one bot is required")]
    NoBots,
    #[error("bot {bot_id} was supplied more than once")]
    DuplicateBot { bot_id: UserId },
    #[error("this dispatcher already has an active polling run")]
    AlreadyRunning,
    #[error("this dispatcher is shutting down")]
    ShuttingDown,
    #[error("failed to get metadata for bot {bot_id}: {source}")]
    Metadata {
        bot_id: UserId,
        #[source]
        source: ClientError,
    },
    #[error("getMe returned user {actual}, is_bot={is_bot}, for bot {expected}")]
    UnexpectedBotUser {
        expected: UserId,
        actual: UserId,
        is_bot: bool,
    },
    #[error("failed to publish commands for bot {bot_id}: {source}")]
    Commands {
        bot_id: UserId,
        #[source]
        source: ClientError,
    },
    #[error("Telegram did not confirm publication of commands for bot {bot_id}")]
    CommandsNotPublished { bot_id: UserId },
    #[error("startup for bot {bot_id} failed: {source}")]
    Startup {
        bot_id: UserId,
        #[source]
        source: LifecycleError,
    },
    #[error("shutdown for bot {bot_id} failed: {source}")]
    Shutdown {
        bot_id: UserId,
        #[source]
        source: LifecycleError,
    },
    #[error("polling for bot {bot_id} failed: {source}")]
    Polling {
        bot_id: UserId,
        #[source]
        source: PollingRunError,
    },
    #[error("failed to receive an OS shutdown signal: {source}")]
    Signal {
        #[source]
        source: io::Error,
    },
    #[error("dispatcher stopped with multiple failures: {source}")]
    Multiple {
        #[source]
        source: Box<Self>,
        other_errors: Vec<Self>,
    },
    #[error("invalid dispatcher concurrency: {source}")]
    InvalidConcurrency {
        #[source]
        source: InvalidConcurrency,
    },
    #[error("handler for bot {bot_id}, update {update_id} failed: {source}")]
    Handler {
        bot_id: UserId,
        update_id: i64,
        #[source]
        source: HandlerError,
    },
}

#[derive(Debug)]
pub struct Dispatcher {
    router: Router,
    extensions: Extensions,
    bot_extensions: HashMap<UserId, Extensions>,
    concurrency: Concurrency,
    handler_timeout: Option<Duration>,
    media_group_timeout: Option<Duration>,
    executor: OnceLock<Result<UpdateExecutor, InvalidConcurrency>>,
    commands: Option<Vec<CommandSet>>,
    drop_pending_updates: bool,
    callback_autoanswer: bool,
    shutdown_timeout: Duration,
    shutdown: CancellationToken,
    running: AtomicBool,
}

impl Dispatcher {
    #[must_use]
    pub fn new(router: Router) -> Self {
        Self {
            router,
            extensions: Extensions::default(),
            bot_extensions: HashMap::new(),
            concurrency: Concurrency::default(),
            handler_timeout: None,
            media_group_timeout: None,
            executor: OnceLock::new(),
            commands: None,
            drop_pending_updates: false,
            callback_autoanswer: true,
            shutdown_timeout: Duration::from_secs(30),
            shutdown: CancellationToken::new(),
            running: AtomicBool::new(false),
        }
    }

    #[must_use]
    pub fn data<T: Send + Sync + 'static>(mut self, value: T) -> Self {
        if self.extensions.insert(value).is_some() {
            tracing::warn!(
                data_type = std::any::type_name::<T>(),
                "dispatcher data of this type was already registered and has been replaced"
            );
        }
        self
    }

    #[must_use]
    pub fn bot_data<T: Send + Sync + 'static>(
        mut self,
        bot_id: impl Into<UserId>,
        value: T,
    ) -> Self {
        let bot_id = bot_id.into();
        let replaced = self
            .bot_extensions
            .entry(bot_id)
            .or_default()
            .insert(value)
            .is_some();
        if replaced {
            tracing::warn!(
                bot_id = bot_id.0,
                data_type = std::any::type_name::<T>(),
                "data of this type was already registered for this bot and has been replaced"
            );
        }
        self
    }

    fn extensions_for(&self, bot_id: UserId) -> Extensions {
        let mut extensions = self.extensions.clone();
        if let Some(own) = self.bot_extensions.get(&bot_id) {
            extensions.extend(own.clone());
        }
        extensions
    }

    #[must_use]
    pub fn extension<E: Extension>(mut self, extension: E) -> Self {
        self.router = extension.register(self.router, &mut self.extensions);
        self.executor.take();
        self
    }

    #[must_use]
    pub fn concurrency(mut self, concurrency: impl Into<Concurrency>) -> Self {
        self.concurrency = concurrency.into();
        self.executor.take();
        self
    }

    #[must_use]
    pub fn handler_timeout(mut self, timeout: impl Into<Duration>) -> Self {
        self.handler_timeout = Some(timeout.into());
        self.executor.take();
        self
    }

    #[must_use]
    pub fn media_group_timeout(mut self, timeout: impl Into<Duration>) -> Self {
        self.media_group_timeout = Some(timeout.into());
        self.executor.take();
        self
    }

    pub async fn feed(&self, bot: Bot, update: Update) -> Result<RouteOutcome, DispatcherError> {
        if self.shutdown.is_cancelled() {
            return Err(DispatcherError::ShuttingDown);
        }
        let executor = self.executor()?;
        let bot_id = bot.id();
        let update_id = update.update_id;
        let mut context = Context::new(bot, update);
        context.extensions_mut().extend(self.extensions_for(bot_id));
        executor
            .submit(context)
            .await
            .map_err(|source| DispatcherError::Handler {
                bot_id,
                update_id,
                source,
            })
    }

    #[must_use]
    pub fn publish_commands<C: BotCommands>(mut self) -> Self {
        self.commands = Some(C::command_sets());
        self
    }

    #[must_use]
    pub fn publish_command_sets(mut self, sets: impl IntoIterator<Item = CommandSet>) -> Self {
        self.commands = Some(sets.into_iter().collect());
        self
    }

    #[must_use]
    pub fn drop_pending_updates(mut self, value: impl Into<bool>) -> Self {
        self.drop_pending_updates = value.into();
        self
    }

    #[must_use]
    pub fn shutdown_timeout(mut self, timeout: impl Into<Duration>) -> Self {
        self.shutdown_timeout = timeout.into();
        self
    }

    pub fn shutdown(&self) {
        self.shutdown.cancel();
    }

    pub fn shutdown_requested(&self) -> impl Future<Output = ()> + Send + 'static {
        self.shutdown.clone().cancelled_owned()
    }

    #[deprecated(since = "0.2.0", note = "use Dispatcher::shutdown_requested")]
    pub fn shutdown_signal(&self) -> impl Future<Output = ()> + Send + 'static {
        self.shutdown_requested()
    }

    pub fn shutdown_on_signal(&self) -> impl Future<Output = ()> + Send + 'static {
        cancel_on_signal(self.shutdown.clone(), crate::shutdown_signal())
    }

    #[must_use]
    pub fn callback_autoanswer(mut self, enabled: impl Into<bool>) -> Self {
        self.callback_autoanswer = enabled.into();
        self.executor.take();
        self
    }

    fn router(&self) -> Router {
        let mut router = self.router.clone();
        if self.callback_autoanswer {
            if !router.allowed_updates().is_empty() {
                router = router.allow_updates(["callback_query"]);
            }
            router = router.with_callback_autoanswer();
        }
        router
    }

    fn executor(&self) -> Result<&UpdateExecutor, DispatcherError> {
        self.executor
            .get_or_init(|| {
                let mut executor = UpdateExecutor::new(self.router(), self.concurrency)?;
                if let Some(timeout) = self.handler_timeout {
                    executor = executor.handler_timeout(timeout);
                }
                if let Some(timeout) = self.media_group_timeout {
                    executor = executor.media_group_timeout(timeout);
                }
                Ok(executor)
            })
            .as_ref()
            .map_err(|source| DispatcherError::InvalidConcurrency { source: *source })
    }
}

async fn cancel_on_signal(
    shutdown: CancellationToken,
    signalled: impl Future<Output = io::Result<()>> + Send + 'static,
) {
    tokio::select! {
        biased;
        () = shutdown.cancelled() => {}
        result = signalled => {
            if let Err(source) = result {
                tracing::error!(error = %source, "failed to receive an OS shutdown signal");
            }
            shutdown.cancel();
        }
    }
}

impl DispatcherError {
    fn finish(mut errors: Vec<Self>) -> Result<(), Self> {
        match errors.len() {
            0 => Ok(()),
            1 => Err(errors.remove(0)),
            _ => Err(Self::Multiple {
                source: Box::new(errors.remove(0)),
                other_errors: errors,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::future::{pending, ready};

    use super::*;
    use crate::Router;

    #[tokio::test]
    async fn an_os_signal_requests_the_dispatcher_shutdown() {
        let dispatcher = Dispatcher::new(Router::new());
        cancel_on_signal(dispatcher.shutdown.clone(), ready(Ok(()))).await;
        dispatcher.shutdown_requested().await;
    }

    #[tokio::test]
    async fn an_explicit_shutdown_completes_the_wait_for_an_os_signal() {
        let dispatcher = Dispatcher::new(Router::new());
        let waiting = tokio::spawn(cancel_on_signal(dispatcher.shutdown.clone(), pending()));
        dispatcher.shutdown();
        waiting.await.unwrap();
    }

    #[tokio::test]
    async fn a_signal_that_cannot_be_received_still_requests_the_shutdown() {
        let dispatcher = Dispatcher::new(Router::new());
        cancel_on_signal(
            dispatcher.shutdown.clone(),
            ready(Err(io::Error::other("signal failed"))),
        )
        .await;
        assert!(dispatcher.shutdown.is_cancelled());
    }
}
