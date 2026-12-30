use paperplane_types::{Chat, ChatType, Community, Message, User};

use crate::{StyledText, mention};

const CHANNEL_ID_BASE: i64 = -1_000_000_000_000;

pub trait UserExt {
    fn full_name(&self) -> String;

    fn mention(&self) -> StyledText;
}

impl UserExt for User {
    fn full_name(&self) -> String {
        joined_name(Some(&self.first_name), self.last_name.as_deref()).unwrap_or_default()
    }

    fn mention(&self) -> StyledText {
        mention(self.full_name(), self.id)
    }
}

pub trait ChatExt {
    fn title_or_name(&self) -> String;
}

impl ChatExt for Chat {
    fn title_or_name(&self) -> String {
        non_empty(self.title.as_deref())
            .map(str::to_owned)
            .or_else(|| joined_name(self.first_name.as_deref(), self.last_name.as_deref()))
            .or_else(|| non_empty(self.username.as_deref()).map(|username| format!("@{username}")))
            .unwrap_or_else(|| self.id.to_string())
    }
}

pub trait MessageLinkExt {
    fn link(&self) -> Option<String>;
}

impl MessageLinkExt for Message {
    fn link(&self) -> Option<String> {
        if !matches!(self.chat.kind, ChatType::Supergroup | ChatType::Channel) {
            return None;
        }
        let chat = match non_empty(self.chat.username.as_deref()) {
            Some(username) => username.to_owned(),
            None => format!("c/{}", internal_chat_id(self.chat.id.0)?),
        };
        let topic = self
            .message_thread_id
            .filter(|_| self.is_topic_message)
            .map(|thread| format!("{thread}/"))
            .unwrap_or_default();
        Some(format!("https://t.me/{chat}/{topic}{}", self.message_id))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommunityEvent<'a> {
    ChatAdded(&'a Community),
    ChatJoined(&'a Community),
    ChatRemoved,
}

pub trait MessageCommunityExt {
    fn community_event(&self) -> Option<CommunityEvent<'_>>;
}

impl MessageCommunityExt for Message {
    fn community_event(&self) -> Option<CommunityEvent<'_>> {
        if let Some(added) = &self.community_chat_added {
            return Some(CommunityEvent::ChatAdded(&added.community));
        }
        if let Some(joined) = &self.community_chat_joined {
            return Some(CommunityEvent::ChatJoined(&joined.community));
        }
        self.community_chat_removed
            .as_ref()
            .map(|_| CommunityEvent::ChatRemoved)
    }
}

fn internal_chat_id(chat_id: i64) -> Option<i64> {
    CHANNEL_ID_BASE
        .checked_sub(chat_id)
        .filter(|internal| *internal > 0)
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.is_empty())
}

fn joined_name(first: Option<&str>, last: Option<&str>) -> Option<String> {
    match (non_empty(first), non_empty(last)) {
        (Some(first), Some(last)) => Some(format!("{first} {last}")),
        (Some(name), None) | (None, Some(name)) => Some(name.to_owned()),
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_identifiers_exist_only_below_the_channel_base() {
        assert_eq!(internal_chat_id(-1_001_234_567_890), Some(1_234_567_890));
        assert_eq!(internal_chat_id(-1_000_000_000_001), Some(1));
        for other in [-1_000_000_000_000, -999_999_999_999, -5, 0, 5, i64::MAX] {
            assert_eq!(internal_chat_id(other), None, "{other}");
        }
    }

    #[test]
    fn names_skip_empty_parts() {
        assert_eq!(joined_name(Some("a"), Some("b")), Some("a b".to_owned()));
        assert_eq!(joined_name(Some(""), Some("b")), Some("b".to_owned()));
        assert_eq!(joined_name(Some("a"), None), Some("a".to_owned()));
        assert_eq!(joined_name(None, Some("")), None);
    }

    fn service_message(fields: serde_json::Value) -> Message {
        let mut message = serde_json::json!({
            "message_id": 1,
            "date": 1,
            "chat": {"id": -100_123, "type": "supergroup", "title": "Клуб"}
        });
        if let (Some(message), serde_json::Value::Object(fields)) =
            (message.as_object_mut(), fields)
        {
            message.extend(fields);
        }
        serde_json::from_value(message).unwrap()
    }

    #[test]
    fn community_service_messages_are_read_as_one_event() {
        let community = serde_json::json!({"id": 77, "name": "Сообщество"});
        let added =
            service_message(serde_json::json!({"community_chat_added": {"community": community}}));
        let joined =
            service_message(serde_json::json!({"community_chat_joined": {"community": community}}));
        let removed = service_message(serde_json::json!({"community_chat_removed": {}}));
        let plain = service_message(serde_json::json!({"text": "привет"}));
        let expected: Community = serde_json::from_value(community).unwrap();
        assert_eq!(
            added.community_event(),
            Some(CommunityEvent::ChatAdded(&expected))
        );
        assert_eq!(
            joined.community_event(),
            Some(CommunityEvent::ChatJoined(&expected))
        );
        assert_eq!(removed.community_event(), Some(CommunityEvent::ChatRemoved));
        assert_eq!(plain.community_event(), None);
    }
}
