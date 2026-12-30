use paperplane_test::fake;
use paperplane_types::{
    ChatId, MaybeInaccessibleMessage, Message, UnixTime, Update, UpdateKind, User, UserId,
};

#[test]
fn message_factory_preserves_typed_ids_senders_context_and_array_setters() {
    let sender: User = fake::user().id(UserId(7)).first_name("Иван").into();
    let message = fake::message()
        .text("/start")
        .from(sender.clone())
        .chat(
            fake::chat()
                .id(ChatId(-100))
                .kind("supergroup")
                .title("Group"),
        )
        .message_id(17)
        .date(UnixTime(42))
        .message_thread_id(3)
        .business_connection_id("business")
        .new_chat_members([fake::user().id(UserId(8)), fake::user().id(UserId(9))])
        .build();
    assert_eq!(message.from, Some(sender));
    assert_eq!(message.text.as_deref(), Some("/start"));
    assert_eq!(message.message_id, 17);
    assert_eq!(message.chat.id, ChatId(-100));
    assert_eq!(message.chat.title.as_deref(), Some("Group"));
    assert_eq!(message.date, UnixTime(42));
    assert_eq!(message.message_thread_id, Some(3));
    assert_eq!(message.business_connection_id.as_deref(), Some("business"));
    assert_eq!(
        message
            .new_chat_members
            .iter()
            .map(|user| user.id)
            .collect::<Vec<_>>(),
        [UserId(8), UserId(9)]
    );
}

#[test]
fn callback_factories_keep_only_the_selected_message_address() {
    let inline = fake::callback_query().inline_message_id("inline-42");
    assert!(inline.message.is_none());
    assert_eq!(inline.inline_message_id.as_deref(), Some("inline-42"));
    let chat = inline.message(fake::message().message_id(42));
    assert!(chat.inline_message_id.is_none());
    assert!(matches!(
        chat.message.as_ref(),
        Some(MaybeInaccessibleMessage::Message(message)) if message.message_id == 42
    ));
}

#[test]
fn nested_messages_and_union_fields_accept_factories_without_manual_boxing() {
    let message = fake::message()
        .reply_to_message(fake::message().text("original"))
        .pinned_message(fake::message().text("pinned"))
        .build();
    assert_eq!(
        message.reply_to_message.as_ref().unwrap().text.as_deref(),
        Some("original")
    );
    let MaybeInaccessibleMessage::Message(pinned) = message.pinned_message.as_deref().unwrap()
    else {
        panic!("expected accessible message")
    };
    assert_eq!(pinned.text.as_deref(), Some("pinned"));
    let callback = fake::callback_query()
        .from(fake::user().id(UserId(8)))
        .message(
            fake::message()
                .message_id(19)
                .chat(fake::chat().id(ChatId(23))),
        )
        .data("tap")
        .build();
    assert_eq!(callback.from.id, UserId(8));
    assert_eq!(callback.data.as_deref(), Some("tap"));
    let MaybeInaccessibleMessage::Message(message) = callback.message.unwrap() else {
        panic!("expected accessible message")
    };
    assert_eq!(message.message_id, 19);
    assert_eq!(message.chat.id, ChatId(23));
}

#[test]
fn shared_payload_factories_retain_the_selected_update_kind_after_setters_and_clone() {
    let edited = fake::edited_message().text("edited").clone().update(17);
    assert!(
        matches!(&edited.kind,UpdateKind::EditedMessage(message) if message.text.as_deref()==Some("edited"))
    );
    let my_member = fake::my_chat_member().update(18);
    assert!(matches!(my_member.kind, UpdateKind::MyChatMember(_)));
    let json = serde_json::to_value(&edited).unwrap();
    assert_eq!(json["update_id"], 17);
    assert!(json.get("edited_message").is_some());
    assert!(json.get("message").is_none());
    assert_eq!(serde_json::from_value::<Update>(json).unwrap(), edited);
}

#[test]
fn builders_are_small_independent_and_allow_explicitly_clearing_optional_fields() {
    assert!(std::mem::size_of::<fake::Event<Message>>() <= 2 * std::mem::size_of::<usize>());
    let original = fake::message().text("first");
    let mut changed = original.clone().text("second");
    changed.from = None;
    assert_eq!(changed.text.as_deref(), Some("second"));
    assert!(changed.from.is_none());
    assert_eq!(original.text.as_deref(), Some("first"));
    assert!(original.from.is_some());
    let plain = fake::message();
    assert!(plain.text.is_none());
    assert_eq!(plain.photo, []);
    assert!(!fake::user().is_bot);
    assert_eq!(fake::message().build(), fake::message().build());
}
