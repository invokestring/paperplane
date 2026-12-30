use paperplane_client::Bot;
use paperplane_dispatch::Context;
use paperplane_test::MockTransport;
use paperplane_types::{MaybeInaccessibleMessage, UpdateKind, UserId};
use serde_json::json;

fn context(value: serde_json::Value) -> Context {
    let bot =
        Bot::with_transport("42:origin-secret".parse().unwrap(), MockTransport::new([])).build();
    Context::new(bot, serde_json::from_value(value).unwrap())
}

#[test]
fn callback_origin_borrows_the_message_but_keeps_the_callback_actor() {
    let context = context(
        json!({"update_id":1,"callback_query":{"id":"callback","from":{"id":7,"is_bot":false,"first_name":"actor"},"chat_instance":"instance","data":"data","message":{"message_id":1,"date":1,"chat":{"id":-100,"type":"supergroup"},"from":{"id":99,"is_bot":false,"first_name":"author"},"message_thread_id":19,"business_connection_id":"connection"}}}),
    );
    let UpdateKind::CallbackQuery(callback) = &context.update().kind else {
        panic!("expected callback")
    };
    let Some(MaybeInaccessibleMessage::Message(message)) = &callback.message else {
        panic!("expected accessible message")
    };
    assert!(std::ptr::eq(
        context.origin_message().unwrap(),
        message.as_ref()
    ));
    assert!(std::ptr::eq(
        context.sender().unwrap(),
        std::ptr::from_ref(&callback.from)
    ));
    assert!(std::ptr::eq(
        context.chat().unwrap(),
        std::ptr::from_ref(&message.chat)
    ));
    assert_eq!(context.sender().unwrap().id, UserId(7));
    assert_eq!(
        context.origin_message().unwrap().message_thread_id,
        Some(19)
    );
}

#[test]
fn inaccessible_callbacks_keep_the_chat_and_unknown_updates_have_no_invented_origin() {
    let callback = context(
        json!({"update_id":1,"callback_query":{"id":"callback","from":{"id":7,"is_bot":false,"first_name":"actor"},"chat_instance":"instance","message":{"message_id":1,"date":0,"chat":{"id":-100,"type":"supergroup"}}}}),
    );
    assert!(callback.origin_message().is_none());
    assert_eq!(callback.chat().unwrap().id.0, -100);
    let unknown = context(json!({"update_id":2,"future_event":{"id":7}}));
    assert!(unknown.origin_message().is_none());
    assert!(unknown.chat().is_none());
    assert!(unknown.sender().is_none());
}
