use std::time::Duration;

use paperplane_types::{ChatId, ResponseParameters};

use crate::TransportError;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error("{method} timed out after {timeout:?}")]
    Timeout {
        method: &'static str,
        timeout: Duration,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("telegram rejected {method}: {source}")]
    Api {
        method: &'static str,
        #[source]
        source: ApiError,
    },
    #[error("failed to encode the {method} request")]
    Encode {
        method: &'static str,
        #[source]
        source: serde_json::Error,
    },
    #[error("failed to decode the {method} response with HTTP status {status}")]
    Decode {
        method: &'static str,
        status: u16,
        body: String,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("telegram reported success for {method} without a result")]
    MissingResult { method: &'static str },
    #[error("transport failed during {method}")]
    Transport {
        method: &'static str,
        #[source]
        source: TransportError,
    },
}

impl Error {
    pub fn method(&self) -> &'static str {
        match self {
            Self::Timeout { method, .. }
            | Self::Api { method, .. }
            | Self::Encode { method, .. }
            | Self::Decode { method, .. }
            | Self::MissingResult { method }
            | Self::Transport { method, .. } => method,
        }
    }

    pub fn as_api(&self) -> Option<&ApiError> {
        match self {
            Self::Api { source, .. } => Some(source),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{code} {description}")]
#[non_exhaustive]
pub struct ApiError {
    pub code: i32,
    pub description: String,
    pub parameters: ResponseParameters,
}

impl ApiError {
    #[must_use]
    pub fn new(code: impl Into<i32>, description: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            description: description.into(),
            parameters: ResponseParameters::default(),
        }
    }

    #[must_use]
    pub fn parameters(mut self, parameters: impl Into<ResponseParameters>) -> Self {
        self.parameters = parameters.into();
        self
    }

    pub fn kind(&self) -> ApiErrorKind {
        if self.code == 429 {
            return ApiErrorKind::RetryAfter;
        }
        if self.code == 401 {
            return ApiErrorKind::Unauthorized;
        }
        if self.parameters.migrate_to_chat_id.is_some() {
            return ApiErrorKind::MigrateToChat;
        }
        let description = self
            .description
            .strip_prefix("Bad Request: ")
            .or_else(|| self.description.strip_prefix("Forbidden: "))
            .unwrap_or(&self.description);
        match description {
            "bot was blocked by the user" => ApiErrorKind::BotBlocked,
            "bot was kicked from the group chat"
            | "bot was kicked from the supergroup chat"
            | "bot was kicked from the channel chat" => ApiErrorKind::BotKicked,
            "user is deactivated" => ApiErrorKind::UserDeactivated,
            "chat not found" => ApiErrorKind::ChatNotFound,
            "message is not modified"
            | "message is not modified: specified new message content and reply markup are exactly the same as a current content and reply markup of the message" => {
                ApiErrorKind::MessageNotModified
            }
            "message to edit not found" => ApiErrorKind::MessageToEditNotFound,
            "query is too old"
            | "query is too old and response timeout expired or query ID is invalid" => {
                ApiErrorKind::QueryTooOld
            }
            "not enough rights to send text messages to the chat"
            | "not enough rights to delete messages in the chat" => ApiErrorKind::NotEnoughRights,
            _ => ApiErrorKind::Other,
        }
    }

    pub fn retry_after(&self) -> Option<Duration> {
        match self.parameters.retry_after {
            Some(seconds) if seconds >= 0 => Some(Duration::from_secs(seconds.unsigned_abs())),
            _ => None,
        }
    }

    pub fn migrate_to_chat_id(&self) -> Option<ChatId> {
        self.parameters.migrate_to_chat_id
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ApiErrorKind {
    BotBlocked,
    BotKicked,
    UserDeactivated,
    ChatNotFound,
    MessageNotModified,
    MessageToEditNotFound,
    QueryTooOld,
    NotEnoughRights,
    Unauthorized,
    RetryAfter,
    MigrateToChat,
    Other,
}
