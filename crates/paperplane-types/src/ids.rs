use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UserId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ChatId(pub i64);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Recipient {
    Id(ChatId),
    Username(String),
}

impl Recipient {
    #[must_use]
    pub fn username(name: impl Into<String>) -> Self {
        let name = name.into();
        if name.starts_with('@') {
            Self::Username(name)
        } else {
            Self::Username(format!("@{name}"))
        }
    }
}

impl fmt::Display for UserId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl fmt::Display for ChatId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl From<UserId> for ChatId {
    fn from(user: UserId) -> Self {
        Self(user.0)
    }
}

impl From<ChatId> for Recipient {
    fn from(chat: ChatId) -> Self {
        Self::Id(chat)
    }
}

impl From<UserId> for Recipient {
    fn from(user: UserId) -> Self {
        Self::Id(user.into())
    }
}

impl From<i64> for Recipient {
    fn from(id: i64) -> Self {
        Self::Id(ChatId(id))
    }
}

impl From<&str> for Recipient {
    fn from(name: &str) -> Self {
        Self::username(name)
    }
}

impl From<String> for Recipient {
    fn from(name: String) -> Self {
        Self::username(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_serialize_as_plain_numbers() {
        assert_eq!(
            serde_json::to_string(&ChatId(-1_001_234)).unwrap(),
            "-1001234"
        );
        assert_eq!(serde_json::from_str::<UserId>("42").unwrap(), UserId(42));
    }

    #[test]
    fn user_id_converts_to_private_chat_id() {
        assert_eq!(ChatId::from(UserId(777)), ChatId(777));
    }

    #[test]
    fn username_recipient_always_starts_with_at_sign() {
        assert_eq!(Recipient::from("news"), Recipient::Username("@news".into()));
        assert_eq!(
            Recipient::from("@news"),
            Recipient::Username("@news".into())
        );
    }

    #[test]
    fn recipient_serializes_untagged() {
        assert_eq!(
            serde_json::to_string(&Recipient::from(-5_i64)).unwrap(),
            "-5"
        );
        assert_eq!(
            serde_json::to_string(&Recipient::from("news")).unwrap(),
            "\"@news\""
        );
    }

    #[test]
    fn recipient_deserializes_both_forms() {
        assert_eq!(
            serde_json::from_str::<Recipient>("10").unwrap(),
            Recipient::Id(ChatId(10))
        );
        assert_eq!(
            serde_json::from_str::<Recipient>("\"@news\"").unwrap(),
            Recipient::Username("@news".into())
        );
    }
}
