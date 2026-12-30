use paperplane_types::{Chat, Message, MessageEntity, User, UserId};
use paperplane_utils::extensions::*;
use paperplane_utils::formatting::mention;
use serde_json::{Value, json};

fn user(fields: Value) -> User {
    let mut user = json!({"id": 42, "is_bot": false, "first_name": "Анна"});
    merge(&mut user, fields);
    serde_json::from_value(user).unwrap()
}

fn chat(fields: Value) -> Chat {
    serde_json::from_value(fields).unwrap()
}

fn message(chat: &Value, fields: Value) -> Message {
    let mut message = json!({"message_id": 42, "date": 1, "chat": chat});
    merge(&mut message, fields);
    serde_json::from_value(message).unwrap()
}

fn merge(target: &mut Value, fields: Value) {
    if let (Some(target), Value::Object(fields)) = (target.as_object_mut(), fields) {
        target.extend(fields);
    }
}

#[test]
fn full_name_joins_the_first_and_last_name_when_both_exist() {
    assert_eq!(user(json!({})).full_name(), "Анна");
    assert_eq!(
        user(json!({"last_name": "Каренина 😀"})).full_name(),
        "Анна Каренина 😀"
    );
    assert_eq!(user(json!({"last_name": ""})).full_name(), "Анна");
}

#[test]
fn mention_links_the_full_name_to_the_user_identifier() {
    let author = user(json!({"last_name": "<К> 😀"}));
    let text = author.mention();
    assert_eq!(text, mention("Анна <К> 😀", UserId(42)));
    assert_eq!(text.text(), "Анна <К> 😀");
    assert_eq!(
        text.entities(),
        [MessageEntity::new("text_link", 0, 11).url("tg://user?id=42")]
    );
}

#[test]
fn title_or_name_falls_back_from_title_to_name_to_username_to_identifier() {
    let cases = [
        (
            json!({"id": -100, "type": "supergroup", "title": "Клуб", "username": "club"}),
            "Клуб",
        ),
        (
            json!({"id": 7, "type": "private", "first_name": "Анна", "last_name": "К", "username": "anna"}),
            "Анна К",
        ),
        (
            json!({"id": 7, "type": "private", "first_name": "Анна"}),
            "Анна",
        ),
        (
            json!({"id": 7, "type": "private", "last_name": "К", "username": "anna"}),
            "К",
        ),
        (
            json!({"id": 7, "type": "private", "username": "anna"}),
            "@anna",
        ),
        (json!({"id": -1_001_234, "type": "channel"}), "-1001234"),
        (
            json!({"id": 7, "type": "private", "title": "", "first_name": "", "username": ""}),
            "7",
        ),
    ];
    for (fields, expected) in cases {
        assert_eq!(chat(fields).title_or_name(), expected);
    }
}

#[test]
fn links_address_messages_in_supergroups_and_channels_only() {
    let private_supergroup = json!({"id": -1_001_234_567_890_i64, "type": "supergroup"});
    let public_channel =
        json!({"id": -1_009_876_543_210_i64, "type": "channel", "username": "news"});
    let topic = json!({"message_thread_id": 7, "is_topic_message": true});
    let cases = [
        (
            private_supergroup.clone(),
            json!({}),
            Some("https://t.me/c/1234567890/42"),
        ),
        (
            private_supergroup.clone(),
            topic.clone(),
            Some("https://t.me/c/1234567890/7/42"),
        ),
        (
            private_supergroup,
            json!({"message_thread_id": 7}),
            Some("https://t.me/c/1234567890/42"),
        ),
        (
            public_channel.clone(),
            json!({}),
            Some("https://t.me/news/42"),
        ),
        (public_channel, topic, Some("https://t.me/news/7/42")),
        (
            json!({"id": 7, "type": "private", "username": "anna"}),
            json!({}),
            None,
        ),
        (json!({"id": -4_000_000, "type": "group"}), json!({}), None),
        (json!({"id": -5, "type": "supergroup"}), json!({}), None),
        (
            json!({"id": -1_000_000_000_000_i64, "type": "supergroup"}),
            json!({}),
            None,
        ),
        (
            json!({"id": 1_001_234_567_890_i64, "type": "channel"}),
            json!({}),
            None,
        ),
        (
            json!({"id": i64::MIN, "type": "channel"}),
            json!({}),
            Some("https://t.me/c/9223371036854775808/42"),
        ),
    ];
    for (chat, fields, expected) in cases {
        let description = chat.to_string();
        let message = Box::new(message(&chat, fields));
        assert_eq!(message.link().as_deref(), expected, "{description}");
    }
}
