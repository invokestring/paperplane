use std::any::type_name;
use std::future::Future;

use paperplane_client::Bot;
use paperplane_types::UserId;
use tokio::sync::{mpsc, oneshot};

use super::DispatcherError;
#[cfg(feature = "webhook")]
use super::WebhookError;
use crate::{Context, Extensions, FromContext, LifecycleContext, Rejection};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum BotsError {
    #[error("the dispatcher stopped before the request was completed")]
    Stopped,
    #[error("the bot could not join the dispatcher: {source}")]
    Dispatcher {
        #[source]
        source: DispatcherError,
    },
    #[cfg(feature = "webhook")]
    #[error("the webhook could not change its bots: {source}")]
    Webhook {
        #[source]
        source: WebhookError,
    },
}

pub(super) type Answer<T> = oneshot::Sender<Result<T, BotsError>>;

#[derive(Debug)]
pub(super) struct Join {
    pub(super) bot: Bot,
    pub(super) done: Answer<()>,
}

#[derive(Debug)]
pub(super) enum Command {
    Add(Join),
    Remove { bot_id: UserId, done: Answer<bool> },
}

#[derive(Debug, Clone)]
pub struct Bots {
    commands: mpsc::UnboundedSender<Command>,
}

impl Bots {
    pub(super) fn channel() -> (Self, mpsc::UnboundedReceiver<Command>) {
        let (commands, received) = mpsc::unbounded_channel();
        (Self { commands }, received)
    }

    pub async fn add(&self, bot: Bot) -> Result<(), BotsError> {
        let (done, joined) = oneshot::channel();
        self.request(Command::Add(Join { bot, done }), joined).await
    }

    pub async fn remove(&self, bot_id: impl Into<UserId>) -> Result<bool, BotsError> {
        let (done, removed) = oneshot::channel();
        let bot_id = bot_id.into();
        self.request(Command::Remove { bot_id, done }, removed)
            .await
    }

    async fn request<T>(
        &self,
        command: Command,
        answer: oneshot::Receiver<Result<T, BotsError>>,
    ) -> Result<T, BotsError> {
        self.commands
            .send(command)
            .map_err(|_| BotsError::Stopped)?;
        answer.await.map_err(|_| BotsError::Stopped)?
    }
}

fn serving(extensions: &Extensions) -> Result<Bots, Rejection> {
    extensions
        .get::<Bots>()
        .cloned()
        .ok_or_else(|| Rejection::MissingData {
            data_type: type_name::<Bots>(),
        })
}

impl FromContext for Bots {
    fn from_context(context: &Context) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(serving(context.extensions()))
    }
}

impl FromContext<LifecycleContext> for Bots {
    fn from_context(
        context: &LifecycleContext,
    ) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(serving(context.extensions()))
    }
}
