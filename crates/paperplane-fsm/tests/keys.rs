use std::collections::HashSet;

use paperplane_fsm::{StorageKey, StorageKeyError, Strategy};
use paperplane_types::{ChatId, UserId};

fn full_key() -> StorageKey {
    StorageKey::new(UserId(42))
        .chat_id(ChatId(-100))
        .user_id(UserId(7))
        .message_thread_id(19)
        .business_connection_id("connection")
        .destiny("signup")
}

#[test]
fn each_strategy_normalizes_only_its_chat_user_and_topic_dimensions() {
    for (strategy, chat, user, topic) in [
        (
            Strategy::UserInChat,
            Some(ChatId(-100)),
            Some(UserId(7)),
            None,
        ),
        (Strategy::Chat, Some(ChatId(-100)), None, None),
        (Strategy::GlobalUser, None, Some(UserId(7)), None),
        (
            Strategy::UserInTopic,
            Some(ChatId(-100)),
            Some(UserId(7)),
            Some(19),
        ),
        (Strategy::ChatTopic, Some(ChatId(-100)), None, Some(19)),
    ] {
        let key = strategy.apply(full_key()).unwrap();
        assert_eq!(key.bot_id, UserId(42));
        assert_eq!(key.chat_id, chat);
        assert_eq!(key.user_id, user);
        assert_eq!(key.message_thread_id, topic);
        assert_eq!(key.business_connection_id.as_deref(), Some("connection"));
        assert_eq!(key.destiny, "signup");
    }
    assert_eq!(Strategy::default(), Strategy::UserInChat);
}

#[test]
fn missing_required_identity_is_an_error_and_topics_remain_optional() {
    assert!(matches!(
        Strategy::UserInChat.apply(StorageKey::new(UserId(42)).chat_id(ChatId(1))),
        Err(StorageKeyError::MissingUser)
    ));
    assert!(matches!(
        Strategy::Chat.apply(StorageKey::new(UserId(42)).user_id(UserId(7))),
        Err(StorageKeyError::MissingChat)
    ));
    assert!(
        Strategy::GlobalUser
            .apply(StorageKey::new(UserId(42)).user_id(UserId(7)))
            .is_ok()
    );
    assert!(
        Strategy::Chat
            .apply(StorageKey::new(UserId(42)).chat_id(ChatId(1)))
            .is_ok()
    );
    for strategy in [Strategy::UserInTopic, Strategy::ChatTopic] {
        assert_eq!(
            strategy
                .apply(
                    StorageKey::new(UserId(42))
                        .chat_id(ChatId(1))
                        .user_id(UserId(7))
                )
                .unwrap()
                .message_thread_id,
            None
        );
    }
}

#[test]
fn every_storage_dimension_participates_in_equality_hashing_and_serialization() {
    let original = full_key();
    let keys = [
        original.clone(),
        original.clone().chat_id(ChatId(-101)),
        original.clone().user_id(UserId(8)),
        original.clone().message_thread_id(20),
        original.clone().business_connection_id("other"),
        original.clone().destiny("other"),
        StorageKey::new(UserId(43))
            .chat_id(ChatId(-100))
            .user_id(UserId(7))
            .message_thread_id(19)
            .business_connection_id("connection")
            .destiny("signup"),
    ];
    assert_eq!(keys.iter().collect::<HashSet<_>>().len(), keys.len());
    for key in keys {
        let encoded = serde_json::to_string(&key).unwrap();
        assert_eq!(serde_json::from_str::<StorageKey>(&encoded).unwrap(), key);
    }
    assert_eq!(StorageKey::new(UserId(42)).destiny, "default");
}
