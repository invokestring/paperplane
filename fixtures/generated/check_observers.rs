#[tokio::test]
async fn observe_message() {
    let source = include_str!("../updates/generated/update_message.json");
    let router = Router::new().message(|_: &paperplane_types::Message| true, mark);
    assert_observer(router, source, "message").await;
}
#[tokio::test]
async fn observe_edited_message() {
    let source = include_str!("../updates/generated/update_edited_message.json");
    let router = Router::new().edited_message(|_: &paperplane_types::Message| true, mark);
    assert_observer(router, source, "edited_message").await;
}
#[tokio::test]
async fn observe_channel_post() {
    let source = include_str!("../updates/generated/update_channel_post.json");
    let router = Router::new().channel_post(|_: &paperplane_types::Message| true, mark);
    assert_observer(router, source, "channel_post").await;
}
#[tokio::test]
async fn observe_edited_channel_post() {
    let source = include_str!("../updates/generated/update_edited_channel_post.json");
    let router = Router::new().edited_channel_post(|_: &paperplane_types::Message| true, mark);
    assert_observer(router, source, "edited_channel_post").await;
}
#[tokio::test]
async fn observe_business_connection() {
    let source = include_str!("../updates/generated/update_business_connection.json");
    let router =
        Router::new().business_connection(|_: &paperplane_types::BusinessConnection| true, mark);
    assert_observer(router, source, "business_connection").await;
}
#[tokio::test]
async fn observe_business_message() {
    let source = include_str!("../updates/generated/update_business_message.json");
    let router = Router::new().business_message(|_: &paperplane_types::Message| true, mark);
    assert_observer(router, source, "business_message").await;
}
#[tokio::test]
async fn observe_edited_business_message() {
    let source = include_str!("../updates/generated/update_edited_business_message.json");
    let router = Router::new().edited_business_message(|_: &paperplane_types::Message| true, mark);
    assert_observer(router, source, "edited_business_message").await;
}
#[tokio::test]
async fn observe_deleted_business_messages() {
    let source = include_str!("../updates/generated/update_deleted_business_messages.json");
    let router = Router::new()
        .deleted_business_messages(|_: &paperplane_types::BusinessMessagesDeleted| true, mark);
    assert_observer(router, source, "deleted_business_messages").await;
}
#[tokio::test]
async fn observe_guest_message() {
    let source = include_str!("../updates/generated/update_guest_message.json");
    let router = Router::new().guest_message(|_: &paperplane_types::Message| true, mark);
    assert_observer(router, source, "guest_message").await;
}
#[tokio::test]
async fn observe_message_reaction() {
    let source = include_str!("../updates/generated/update_message_reaction.json");
    let router =
        Router::new().message_reaction(|_: &paperplane_types::MessageReactionUpdated| true, mark);
    assert_observer(router, source, "message_reaction").await;
}
#[tokio::test]
async fn observe_message_reaction_count() {
    let source = include_str!("../updates/generated/update_message_reaction_count.json");
    let router = Router::new().message_reaction_count(
        |_: &paperplane_types::MessageReactionCountUpdated| true,
        mark,
    );
    assert_observer(router, source, "message_reaction_count").await;
}
#[tokio::test]
async fn observe_inline_query() {
    let source = include_str!("../updates/generated/update_inline_query.json");
    let router = Router::new().inline_query(|_: &paperplane_types::InlineQuery| true, mark);
    assert_observer(router, source, "inline_query").await;
}
#[tokio::test]
async fn observe_chosen_inline_result() {
    let source = include_str!("../updates/generated/update_chosen_inline_result.json");
    let router =
        Router::new().chosen_inline_result(|_: &paperplane_types::ChosenInlineResult| true, mark);
    assert_observer(router, source, "chosen_inline_result").await;
}
#[tokio::test]
async fn observe_callback_query() {
    let source = include_str!("../updates/generated/update_callback_query.json");
    let router = Router::new().callback_query(|_: &paperplane_types::CallbackQuery| true, mark);
    assert_observer(router, source, "callback_query").await;
}
#[tokio::test]
async fn observe_widget_query() {
    let source = include_str!("../updates/generated/update_widget_query.json");
    let router = Router::new().widget_query(|_: &paperplane_types::WidgetQuery| true, mark);
    assert_observer(router, source, "widget_query").await;
}
#[tokio::test]
async fn observe_shared_widget_query() {
    let source = include_str!("../updates/generated/update_shared_widget_query.json");
    let router =
        Router::new().shared_widget_query(|_: &paperplane_types::SharedWidgetQuery| true, mark);
    assert_observer(router, source, "shared_widget_query").await;
}
#[tokio::test]
async fn observe_shipping_query() {
    let source = include_str!("../updates/generated/update_shipping_query.json");
    let router = Router::new().shipping_query(|_: &paperplane_types::ShippingQuery| true, mark);
    assert_observer(router, source, "shipping_query").await;
}
#[tokio::test]
async fn observe_pre_checkout_query() {
    let source = include_str!("../updates/generated/update_pre_checkout_query.json");
    let router =
        Router::new().pre_checkout_query(|_: &paperplane_types::PreCheckoutQuery| true, mark);
    assert_observer(router, source, "pre_checkout_query").await;
}
#[tokio::test]
async fn observe_purchased_paid_media() {
    let source = include_str!("../updates/generated/update_purchased_paid_media.json");
    let router =
        Router::new().purchased_paid_media(|_: &paperplane_types::PaidMediaPurchased| true, mark);
    assert_observer(router, source, "purchased_paid_media").await;
}
#[tokio::test]
async fn observe_poll() {
    let source = include_str!("../updates/generated/update_poll.json");
    let router = Router::new().poll(|_: &paperplane_types::Poll| true, mark);
    assert_observer(router, source, "poll").await;
}
#[tokio::test]
async fn observe_poll_answer() {
    let source = include_str!("../updates/generated/update_poll_answer.json");
    let router = Router::new().poll_answer(|_: &paperplane_types::PollAnswer| true, mark);
    assert_observer(router, source, "poll_answer").await;
}
#[tokio::test]
async fn observe_my_chat_member() {
    let source = include_str!("../updates/generated/update_my_chat_member.json");
    let router = Router::new().my_chat_member(|_: &paperplane_types::ChatMemberUpdated| true, mark);
    assert_observer(router, source, "my_chat_member").await;
}
#[tokio::test]
async fn observe_chat_member() {
    let source = include_str!("../updates/generated/update_chat_member.json");
    let router = Router::new().chat_member(|_: &paperplane_types::ChatMemberUpdated| true, mark);
    assert_observer(router, source, "chat_member").await;
}
#[tokio::test]
async fn observe_chat_join_request() {
    let source = include_str!("../updates/generated/update_chat_join_request.json");
    let router =
        Router::new().chat_join_request(|_: &paperplane_types::ChatJoinRequest| true, mark);
    assert_observer(router, source, "chat_join_request").await;
}
#[tokio::test]
async fn observe_chat_boost() {
    let source = include_str!("../updates/generated/update_chat_boost.json");
    let router = Router::new().chat_boost(|_: &paperplane_types::ChatBoostUpdated| true, mark);
    assert_observer(router, source, "chat_boost").await;
}
#[tokio::test]
async fn observe_removed_chat_boost() {
    let source = include_str!("../updates/generated/update_removed_chat_boost.json");
    let router =
        Router::new().removed_chat_boost(|_: &paperplane_types::ChatBoostRemoved| true, mark);
    assert_observer(router, source, "removed_chat_boost").await;
}
#[tokio::test]
async fn observe_managed_bot() {
    let source = include_str!("../updates/generated/update_managed_bot.json");
    let router = Router::new().managed_bot(|_: &paperplane_types::ManagedBotUpdated| true, mark);
    assert_observer(router, source, "managed_bot").await;
}
#[tokio::test]
async fn observe_subscription() {
    let source = include_str!("../updates/generated/update_subscription.json");
    let router =
        Router::new().subscription(|_: &paperplane_types::BotSubscriptionUpdated| true, mark);
    assert_observer(router, source, "subscription").await;
}
#[tokio::test]
async fn observe_stopped_message_generation() {
    let source = include_str!("../updates/generated/update_stopped_message_generation.json");
    let router = Router::new()
        .stopped_message_generation(|_: &paperplane_types::MessageGenerationStopped| true, mark);
    assert_observer(router, source, "stopped_message_generation").await;
}
