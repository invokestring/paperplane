#[test]
fn constructs_message() {
    let update = crate::fake::message().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::Message(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("message").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_edited_message() {
    let update = crate::fake::edited_message().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::EditedMessage(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("edited_message").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_channel_post() {
    let update = crate::fake::channel_post().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::ChannelPost(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("channel_post").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_edited_channel_post() {
    let update = crate::fake::edited_channel_post().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::EditedChannelPost(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("edited_channel_post").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_business_connection() {
    let update = crate::fake::business_connection().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::BusinessConnection(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("business_connection").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_business_message() {
    let update = crate::fake::business_message().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::BusinessMessage(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("business_message").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_edited_business_message() {
    let update = crate::fake::edited_business_message().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::EditedBusinessMessage(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("edited_business_message").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_deleted_business_messages() {
    let update = crate::fake::deleted_business_messages().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::DeletedBusinessMessages(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("deleted_business_messages").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_guest_message() {
    let update = crate::fake::guest_message().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::GuestMessage(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("guest_message").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_message_reaction() {
    let update = crate::fake::message_reaction().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::MessageReaction(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("message_reaction").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_message_reaction_count() {
    let update = crate::fake::message_reaction_count().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::MessageReactionCount(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("message_reaction_count").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_inline_query() {
    let update = crate::fake::inline_query().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::InlineQuery(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("inline_query").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_chosen_inline_result() {
    let update = crate::fake::chosen_inline_result().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::ChosenInlineResult(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("chosen_inline_result").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_callback_query() {
    let update = crate::fake::callback_query().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::CallbackQuery(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("callback_query").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_widget_query() {
    let update = crate::fake::widget_query().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::WidgetQuery(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("widget_query").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_shared_widget_query() {
    let update = crate::fake::shared_widget_query().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::SharedWidgetQuery(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("shared_widget_query").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_shipping_query() {
    let update = crate::fake::shipping_query().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::ShippingQuery(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("shipping_query").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_pre_checkout_query() {
    let update = crate::fake::pre_checkout_query().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::PreCheckoutQuery(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("pre_checkout_query").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_purchased_paid_media() {
    let update = crate::fake::purchased_paid_media().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::PurchasedPaidMedia(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("purchased_paid_media").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_poll() {
    let update = crate::fake::poll().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::Poll(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("poll").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_poll_answer() {
    let update = crate::fake::poll_answer().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::PollAnswer(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("poll_answer").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_my_chat_member() {
    let update = crate::fake::my_chat_member().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::MyChatMember(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("my_chat_member").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_chat_member() {
    let update = crate::fake::chat_member().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::ChatMember(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("chat_member").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_chat_join_request() {
    let update = crate::fake::chat_join_request().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::ChatJoinRequest(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("chat_join_request").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_chat_boost() {
    let update = crate::fake::chat_boost().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::ChatBoost(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("chat_boost").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_removed_chat_boost() {
    let update = crate::fake::removed_chat_boost().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::RemovedChatBoost(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("removed_chat_boost").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_managed_bot() {
    let update = crate::fake::managed_bot().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::ManagedBot(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("managed_bot").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_subscription() {
    let update = crate::fake::subscription().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::Subscription(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("subscription").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
#[test]
fn constructs_stopped_message_generation() {
    let update = crate::fake::stopped_message_generation().update(37);
    assert!(matches!(
        &update.kind,
        paperplane_types::UpdateKind::StoppedMessageGeneration(_)
    ));
    let json = serde_json::to_value(&update).unwrap();
    assert_eq!(json["update_id"], 37);
    assert!(json.get("stopped_message_generation").is_some());
    assert_eq!(
        serde_json::from_value::<paperplane_types::Update>(json).unwrap(),
        update
    );
}
