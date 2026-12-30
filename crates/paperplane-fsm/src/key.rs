use paperplane_types::{ChatId, UserId};
use serde::{Deserialize, Serialize};

pub(crate) const DEFAULT_DESTINY: &str = "default";

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StorageKey {
    pub bot_id: UserId,
    pub chat_id: Option<ChatId>,
    pub user_id: Option<UserId>,
    pub message_thread_id: Option<i64>,
    pub business_connection_id: Option<String>,
    pub destiny: String,
}

impl StorageKey {
    #[must_use]
    pub fn new(bot_id: UserId) -> Self {
        Self {
            bot_id,
            chat_id: None,
            user_id: None,
            message_thread_id: None,
            business_connection_id: None,
            destiny: DEFAULT_DESTINY.into(),
        }
    }

    #[must_use]
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.chat_id = Some(chat_id.into());
        self
    }

    #[must_use]
    pub fn user_id(mut self, user_id: impl Into<UserId>) -> Self {
        self.user_id = Some(user_id.into());
        self
    }

    #[must_use]
    pub fn message_thread_id(mut self, message_thread_id: impl Into<i64>) -> Self {
        self.message_thread_id = Some(message_thread_id.into());
        self
    }

    #[must_use]
    pub fn business_connection_id(mut self, business_connection_id: impl Into<String>) -> Self {
        self.business_connection_id = Some(business_connection_id.into());
        self
    }

    #[must_use]
    pub fn destiny(mut self, destiny: impl Into<String>) -> Self {
        self.destiny = destiny.into();
        self
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Strategy {
    #[default]
    UserInChat,
    Chat,
    GlobalUser,
    UserInTopic,
    ChatTopic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum StorageKeyError {
    #[error("this FSM strategy requires a chat")]
    MissingChat,
    #[error("this FSM strategy requires a user")]
    MissingUser,
}

impl Strategy {
    pub fn apply(self, mut key: StorageKey) -> Result<StorageKey, StorageKeyError> {
        if !matches!(self, Self::GlobalUser) && key.chat_id.is_none() {
            return Err(StorageKeyError::MissingChat);
        }
        if matches!(
            self,
            Self::UserInChat | Self::GlobalUser | Self::UserInTopic
        ) && key.user_id.is_none()
        {
            return Err(StorageKeyError::MissingUser);
        }
        if matches!(self, Self::Chat | Self::ChatTopic) {
            key.user_id = None;
        }
        if matches!(self, Self::GlobalUser) {
            key.chat_id = None;
        }
        if !matches!(self, Self::UserInTopic | Self::ChatTopic) {
            key.message_thread_id = None;
        }
        Ok(key)
    }
}
