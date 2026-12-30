use paperplane_client::Bot;
use paperplane_dispatch::filters::{
    ChatMemberTransitions, callback_data_eq, callback_prefix, chat_member_transition, chat_type,
    contains, content, ephemeral, forwarded, from_users, guest, has_entity, in_chats, is_reply,
    starts_with, successful_payment, text, text_eq,
};
use paperplane_dispatch::{Context, Filter, FilterOutcome};
use paperplane_test::MockTransport;
use paperplane_types::{
    ChatId, ChatType, ContentType, Message, MessageEntityType, UpdateKind, UserId,
};
use serde_json::{Value, json};

macro_rules! fixture {
    ($name:ident) => {
        serde_json::from_str::<Value>(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/generated/types/",
            stringify!($name),
            ".json"
        )))
        .unwrap()
    };
}

fn make_context(kind: &str, event: Value) -> Context {
    let bot =
        Bot::with_transport("42:builtin-secret".parse().unwrap(), MockTransport::new([])).build();
    let mut value = json!({"update_id":17});
    value[kind] = event;
    Context::new(bot, serde_json::from_value(value).unwrap())
}

fn message_value() -> Value {
    json!({
        "message_id":3,"date":1,"chat":{"id":-20,"type":"group","title":"room"},
        "from":{"id":7,"is_bot":false,"first_name":"sender"}
    })
}

fn message(context: &Context) -> &Message {
    match &context.update().kind {
        UpdateKind::Message(message) | UpdateKind::GuestMessage(message) => message,
        _ => panic!("expected a message"),
    }
}

async fn accepts<E: Sync + ?Sized, F: Filter<E>>(filter: F, event: &E, context: &Context) -> bool {
    match filter.check(event, context).await.unwrap() {
        FilterOutcome::Matched(data) => {
            assert!(data.is_empty());
            true
        }
        FilterOutcome::Rejected => false,
        _ => panic!("unexpected filter outcome"),
    }
}

#[tokio::test]
async fn text_filters_match_unicode_exactly_and_do_not_use_captions() {
    let mut value = message_value();
    value["text"] = "Привет Rust 🦀".into();
    let context = make_context("message", value);
    let event = message(&context);
    assert!(accepts(text(), event, &context).await);
    assert!(accepts(text_eq("Привет Rust 🦀"), event, &context).await);
    assert!(!accepts(text_eq("привет Rust 🦀"), event, &context).await);
    assert!(accepts(starts_with("При"), event, &context).await);
    assert!(accepts(contains("🦀"), event, &context).await);
    assert!(!accepts(starts_with("Rust"), event, &context).await);
    let mut value = message_value();
    value["caption"] = "Привет Rust 🦀".into();
    let caption = make_context("message", value);
    assert!(!accepts(text(), message(&caption), &caption).await);
    assert!(!accepts(contains("Rust"), message(&caption), &caption).await);
}

#[tokio::test]
async fn empty_text_is_present_and_empty_patterns_keep_string_semantics() {
    let mut value = message_value();
    value["text"] = "".into();
    let context = make_context("message", value);
    let event = message(&context);
    assert!(accepts(text(), event, &context).await);
    assert!(accepts(text_eq(""), event, &context).await);
    assert!(accepts(starts_with(""), event, &context).await);
    assert!(accepts(contains(""), event, &context).await);
    let absent = make_context("message", message_value());
    assert!(!accepts(text_eq(""), message(&absent), &absent).await);
}

#[tokio::test]
async fn content_filters_use_the_generated_primary_content_kind() {
    let mut value = message_value();
    value["photo"] = json!([fixture!(PhotoSize)]);
    let context = make_context("message", value);
    let event = message(&context);
    assert_eq!(event.content_type(), ContentType::Photo);
    assert!(accepts(content(ContentType::Photo), event, &context).await);
    assert!(!accepts(content(ContentType::Text), event, &context).await);
    let unknown = make_context("message", message_value());
    assert!(accepts(content(ContentType::Unknown), message(&unknown), &unknown).await);
}

#[tokio::test]
async fn identity_filters_use_the_context_actor_and_origin_across_callbacks() {
    let mut value = message_value();
    value["date"] = 0.into();
    value["from"] = json!({"id":42,"is_bot":true,"first_name":"bot"});
    let callback = make_context(
        "callback_query",
        json!({
            "id":"query","chat_instance":"instance","from":{"id":9,"is_bot":false,"first_name":"clicker"},
            "message":value
        }),
    );
    assert!(accepts(from_users([UserId(9)]), callback.update(), &callback).await);
    assert!(!accepts(from_users([UserId(42)]), callback.update(), &callback).await);
    assert!(accepts(in_chats([ChatId(-20)]), callback.update(), &callback).await);
    assert!(accepts(chat_type(ChatType::Group), callback.update(), &callback).await);
    assert!(!accepts(chat_type(ChatType::Private), callback.update(), &callback).await);
    let inline = make_context(
        "callback_query",
        json!({
            "id":"query","chat_instance":"instance","from":{"id":9,"is_bot":false,"first_name":"clicker"},"inline_message_id":"inline"
        }),
    );
    assert!(!accepts(in_chats([ChatId(9)]), inline.update(), &inline).await);
    assert!(!accepts(chat_type(ChatType::Private), inline.update(), &inline).await);
    assert!(!accepts(from_users([] as [UserId; 0]), inline.update(), &inline).await);
}

#[tokio::test]
async fn forwarded_messages_include_automatic_forwards_and_unknown_origins() {
    for (field, value) in [
        ("forward_origin", fixture!(MessageOrigin)),
        ("forward_origin", json!({"type":"future_origin","date":1})),
        ("is_automatic_forward", json!(true)),
    ] {
        let mut event = message_value();
        event[field] = value;
        let context = make_context("message", event);
        assert!(accepts(forwarded(), message(&context), &context).await);
    }
    let context = make_context("message", message_value());
    assert!(!accepts(forwarded(), message(&context), &context).await);
}

#[tokio::test]
async fn reply_filters_recognize_all_explicit_reply_metadata() {
    for (field, value) in [
        ("reply_to_message", message_value()),
        ("external_reply", fixture!(ExternalReplyInfo)),
        ("quote", fixture!(TextQuote)),
        ("reply_to_story", fixture!(Story)),
        ("reply_to_checklist_task_id", json!(1)),
        ("reply_to_poll_option_id", json!("option")),
    ] {
        let mut event = message_value();
        event[field] = value;
        let context = make_context("message", event);
        assert!(
            accepts(is_reply(), message(&context), &context).await,
            "{field}"
        );
    }
    let context = make_context("message", message_value());
    assert!(!accepts(is_reply(), message(&context), &context).await);
}

#[tokio::test]
async fn entity_filters_search_text_and_caption_and_preserve_future_kinds() {
    for field in ["entities", "caption_entities"] {
        let mut value = message_value();
        value[field] = json!([{"type":"bold","offset":0,"length":1}]);
        let context = make_context("message", value);
        assert!(
            accepts(
                has_entity(MessageEntityType::Bold),
                message(&context),
                &context
            )
            .await
        );
        assert!(
            !accepts(
                has_entity(MessageEntityType::Italic),
                message(&context),
                &context
            )
            .await
        );
    }
    let mut value = message_value();
    value["entities"] = json!([{"type":"future_entity","offset":0,"length":1}]);
    let context = make_context("message", value);
    assert!(
        accepts(
            has_entity(MessageEntityType::Unknown("future_entity".into())),
            message(&context),
            &context
        )
        .await
    );
}

#[tokio::test]
async fn payment_ephemeral_and_guest_filters_use_real_api_markers() {
    let mut value = message_value();
    value["successful_payment"] = fixture!(SuccessfulPayment);
    let payment = make_context("message", value);
    assert!(accepts(successful_payment(), message(&payment), &payment).await);
    let mut value = message_value();
    value["message_id"] = 0.into();
    let scheduled = make_context("message", value.clone());
    assert!(!accepts(ephemeral(), message(&scheduled), &scheduled).await);
    value["ephemeral_message_id"] = 5.into();
    let ephemeral_context = make_context("message", value);
    assert!(accepts(ephemeral(), message(&ephemeral_context), &ephemeral_context).await);
    let guest_context = make_context("guest_message", message_value());
    assert!(accepts(guest(), message(&guest_context), &guest_context).await);
    let mut value = message_value();
    value["guest_query_id"] = "guest-query".into();
    let guest_query = make_context("message", value);
    assert!(accepts(guest(), message(&guest_query), &guest_query).await);
    let mut value = message_value();
    value["guest_query_id"] = "".into();
    let empty = make_context("message", value);
    assert!(!accepts(guest(), message(&empty), &empty).await);
}

#[tokio::test]
async fn callback_filters_require_data_and_keep_exact_and_prefix_matching_distinct() {
    let mut value = fixture!(CallbackQuery);
    value["data"] = "buy:42".into();
    let context = make_context("callback_query", value.clone());
    let UpdateKind::CallbackQuery(event) = &context.update().kind else {
        panic!("expected callback")
    };
    assert!(accepts(callback_data_eq("buy:42"), event.as_ref(), &context).await);
    assert!(!accepts(callback_data_eq("buy"), event.as_ref(), &context).await);
    assert!(accepts(callback_prefix("buy:"), event.as_ref(), &context).await);
    assert!(!accepts(callback_prefix("BUY:"), event.as_ref(), &context).await);
    value.as_object_mut().unwrap().remove("data");
    value["game_short_name"] = "game".into();
    let game = make_context("callback_query", value);
    let UpdateKind::CallbackQuery(event) = &game.update().kind else {
        panic!("expected callback")
    };
    assert!(!accepts(callback_prefix(""), event.as_ref(), &game).await);
}

fn member_event(old: &Value, new: &Value) -> Context {
    make_context(
        "chat_member",
        json!({
            "chat":{"id":-20,"type":"group","title":"room"},
            "from":{"id":7,"is_bot":false,"first_name":"actor"},"date":1,
            "old_chat_member":old,"new_chat_member":new
        }),
    )
}

#[tokio::test]
async fn membership_transitions_cover_restricted_membership_and_admin_rank() {
    let mut restricted_member = fixture!(ChatMemberRestricted);
    restricted_member["is_member"] = true.into();
    let mut restricted_outside = restricted_member.clone();
    restricted_outside["is_member"] = false.into();
    let cases = [
        (
            fixture!(ChatMemberLeft),
            fixture!(ChatMemberMember),
            [true, false, false],
        ),
        (
            restricted_outside.clone(),
            restricted_member.clone(),
            [true, false, false],
        ),
        (
            restricted_member.clone(),
            restricted_outside,
            [false, true, false],
        ),
        (
            fixture!(ChatMemberMember),
            fixture!(ChatMemberBanned),
            [false, true, false],
        ),
        (
            fixture!(ChatMemberMember),
            fixture!(ChatMemberAdministrator),
            [false, false, true],
        ),
        (
            fixture!(ChatMemberAdministrator),
            fixture!(ChatMemberOwner),
            [false, false, true],
        ),
        (
            fixture!(ChatMemberOwner),
            fixture!(ChatMemberAdministrator),
            [false, false, false],
        ),
        (
            fixture!(ChatMemberAdministrator),
            fixture!(ChatMemberMember),
            [false, false, false],
        ),
        (
            fixture!(ChatMemberMember),
            restricted_member,
            [false, false, false],
        ),
        (
            fixture!(ChatMemberBanned),
            fixture!(ChatMemberAdministrator),
            [true, false, true],
        ),
        (
            json!({"status":"future"}),
            fixture!(ChatMemberMember),
            [false, false, false],
        ),
        (
            fixture!(ChatMemberMember),
            json!({"status":"future"}),
            [false, false, false],
        ),
    ];
    for (old, new, expected) in cases {
        let context = member_event(&old, &new);
        let UpdateKind::ChatMember(event) = &context.update().kind else {
            panic!("expected member event")
        };
        for (transitions, expected) in [
            (ChatMemberTransitions::JOIN, expected[0]),
            (ChatMemberTransitions::LEAVE, expected[1]),
            (ChatMemberTransitions::PROMOTED, expected[2]),
            (
                ChatMemberTransitions::JOIN
                    | ChatMemberTransitions::LEAVE
                    | ChatMemberTransitions::PROMOTED,
                expected.into_iter().any(|value| value),
            ),
        ] {
            assert_eq!(
                accepts(
                    chat_member_transition(transitions),
                    event.as_ref(),
                    &context
                )
                .await,
                expected,
                "{old:?} -> {new:?}: {transitions:?}"
            );
        }
    }
}
