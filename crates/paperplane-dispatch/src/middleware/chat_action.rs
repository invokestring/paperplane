use std::future::Future;
use std::time::Duration;

use paperplane_client::{Request, SendChatAction};
use paperplane_types::{ChatAction, ChatType, MaybeInaccessibleMessage, UpdateKind};

use crate::{Context, HandlerResult, Middleware, Next, generated};

const REFRESH_INTERVAL: Duration = Duration::from_millis(4_500);

#[derive(Debug, Clone)]
pub struct ChatActionMiddleware {
    action: ChatAction,
}

impl ChatActionMiddleware {
    #[must_use]
    pub fn new(action: impl Into<ChatAction>) -> Self {
        Self {
            action: action.into(),
        }
    }

    fn request(&self, context: &Context) -> Option<Request<SendChatAction>> {
        let chat = generated::chat_event(context)?;
        if chat.kind == ChatType::Channel || chat.is_direct_messages {
            return None;
        }
        let message = generated::message_event(context).or_else(|| {
            let UpdateKind::CallbackQuery(query) = &context.update().kind else {
                return None;
            };
            match query.message.as_ref()? {
                MaybeInaccessibleMessage::Message(message) => Some(message.as_ref()),
                _ => None,
            }
        });
        if message.is_some_and(|message| message.direct_messages_topic.is_some()) {
            return None;
        }
        let (thread_id, connection_id) = if let Some(message) = message {
            (
                message.message_thread_id,
                message.business_connection_id.as_deref(),
            )
        } else {
            match &context.update().kind {
                UpdateKind::DeletedBusinessMessages(event) => {
                    (None, Some(event.business_connection_id.as_str()))
                }
                UpdateKind::StoppedMessageGeneration(event) => (event.message_thread_id, None),
                _ => (None, None),
            }
        };
        let mut request = context.bot().send_chat_action(chat.id, self.action.clone());
        if let Some(thread_id) = thread_id {
            request = request.message_thread_id(thread_id);
        }
        if let Some(connection_id) = connection_id {
            request = request.business_connection_id(connection_id);
        }
        Some(request)
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ChatActionError {
    #[error("chat action failed: {source}")]
    Request {
        #[source]
        source: paperplane_client::Error,
    },
    #[error("chat action was not confirmed")]
    NotConfirmed,
}

impl Middleware for ChatActionMiddleware {
    async fn handle(&self, context: Context, next: Next) -> HandlerResult {
        let Some(request) = self.request(&context) else {
            return next.run(context).await;
        };
        ChatActionSender::new(request)
            .run(next.run(context))
            .await?
    }
}

#[derive(Debug, Clone)]
pub struct ChatActionSender {
    request: Request<SendChatAction>,
    interval: Duration,
}

impl ChatActionSender {
    #[must_use]
    pub fn new(request: Request<SendChatAction>) -> Self {
        Self {
            request,
            interval: REFRESH_INTERVAL,
        }
    }

    #[must_use]
    pub fn interval(mut self, interval: impl Into<Duration>) -> Self {
        self.interval = interval.into();
        self
    }

    pub async fn run<F: Future>(self, work: F) -> Result<F::Output, ChatActionError> {
        tokio::select! {
            biased;
            output = work => Ok(output),
            error = self.repeat() => Err(error),
        }
    }

    async fn repeat(&self) -> ChatActionError {
        loop {
            match self.request.clone().await {
                Ok(true) => tokio::time::sleep(self.interval).await,
                Ok(false) => return ChatActionError::NotConfirmed,
                Err(source) => return ChatActionError::Request { source },
            }
        }
    }
}
