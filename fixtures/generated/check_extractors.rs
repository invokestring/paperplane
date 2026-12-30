#[tokio::test]
async fn extract_content_animation() {
    let source = include_str!("../updates/generated/message_animation.json");
    assert_content::<paperplane_types::Animation>(source, "animation").await;
}
#[tokio::test]
async fn extract_content_audio() {
    let source = include_str!("../updates/generated/message_audio.json");
    assert_content::<paperplane_types::Audio>(source, "audio").await;
}
#[tokio::test]
async fn extract_content_boost_added() {
    let source = include_str!("../updates/generated/message_boost_added.json");
    assert_content::<paperplane_types::ChatBoostAdded>(source, "boost_added").await;
}
#[tokio::test]
async fn extract_content_chat_background_set() {
    let source = include_str!("../updates/generated/message_chat_background_set.json");
    assert_content::<paperplane_types::ChatBackground>(source, "chat_background_set").await;
}
#[tokio::test]
async fn extract_content_chat_owner_changed() {
    let source = include_str!("../updates/generated/message_chat_owner_changed.json");
    assert_content::<paperplane_types::ChatOwnerChanged>(source, "chat_owner_changed").await;
}
#[tokio::test]
async fn extract_content_chat_owner_left() {
    let source = include_str!("../updates/generated/message_chat_owner_left.json");
    assert_content::<paperplane_types::ChatOwnerLeft>(source, "chat_owner_left").await;
}
#[tokio::test]
async fn extract_content_chat_shared() {
    let source = include_str!("../updates/generated/message_chat_shared.json");
    assert_content::<paperplane_types::ChatShared>(source, "chat_shared").await;
}
#[tokio::test]
async fn extract_content_checklist() {
    let source = include_str!("../updates/generated/message_checklist.json");
    assert_content::<paperplane_types::Checklist>(source, "checklist").await;
}
#[tokio::test]
async fn extract_content_checklist_tasks_added() {
    let source = include_str!("../updates/generated/message_checklist_tasks_added.json");
    assert_content::<paperplane_types::ChecklistTasksAdded>(source, "checklist_tasks_added").await;
}
#[tokio::test]
async fn extract_content_checklist_tasks_done() {
    let source = include_str!("../updates/generated/message_checklist_tasks_done.json");
    assert_content::<paperplane_types::ChecklistTasksDone>(source, "checklist_tasks_done").await;
}
#[tokio::test]
async fn extract_content_community_chat_added() {
    let source = include_str!("../updates/generated/message_community_chat_added.json");
    assert_content::<paperplane_types::CommunityChatAdded>(source, "community_chat_added").await;
}
#[tokio::test]
async fn extract_content_community_chat_joined() {
    let source = include_str!("../updates/generated/message_community_chat_joined.json");
    assert_content::<paperplane_types::CommunityChatJoined>(source, "community_chat_joined").await;
}
#[tokio::test]
async fn extract_content_community_chat_removed() {
    let source = include_str!("../updates/generated/message_community_chat_removed.json");
    assert_content::<paperplane_types::CommunityChatRemoved>(source, "community_chat_removed")
        .await;
}
#[tokio::test]
async fn extract_content_contact() {
    let source = include_str!("../updates/generated/message_contact.json");
    assert_content::<paperplane_types::Contact>(source, "contact").await;
}
#[tokio::test]
async fn extract_content_dice() {
    let source = include_str!("../updates/generated/message_dice.json");
    assert_content::<paperplane_types::Dice>(source, "dice").await;
}
#[tokio::test]
async fn extract_content_direct_message_price_changed() {
    let source = include_str!("../updates/generated/message_direct_message_price_changed.json");
    assert_content::<paperplane_types::DirectMessagePriceChanged>(
        source,
        "direct_message_price_changed",
    )
    .await;
}
#[tokio::test]
async fn extract_content_document() {
    let source = include_str!("../updates/generated/message_document.json");
    assert_content::<paperplane_types::Document>(source, "document").await;
}
#[tokio::test]
async fn extract_content_forum_topic_closed() {
    let source = include_str!("../updates/generated/message_forum_topic_closed.json");
    assert_content::<paperplane_types::ForumTopicClosed>(source, "forum_topic_closed").await;
}
#[tokio::test]
async fn extract_content_forum_topic_created() {
    let source = include_str!("../updates/generated/message_forum_topic_created.json");
    assert_content::<paperplane_types::ForumTopicCreated>(source, "forum_topic_created").await;
}
#[tokio::test]
async fn extract_content_forum_topic_edited() {
    let source = include_str!("../updates/generated/message_forum_topic_edited.json");
    assert_content::<paperplane_types::ForumTopicEdited>(source, "forum_topic_edited").await;
}
#[tokio::test]
async fn extract_content_forum_topic_reopened() {
    let source = include_str!("../updates/generated/message_forum_topic_reopened.json");
    assert_content::<paperplane_types::ForumTopicReopened>(source, "forum_topic_reopened").await;
}
#[tokio::test]
async fn extract_content_game() {
    let source = include_str!("../updates/generated/message_game.json");
    assert_content::<paperplane_types::Game>(source, "game").await;
}
#[tokio::test]
async fn extract_content_general_forum_topic_hidden() {
    let source = include_str!("../updates/generated/message_general_forum_topic_hidden.json");
    assert_content::<paperplane_types::GeneralForumTopicHidden>(
        source,
        "general_forum_topic_hidden",
    )
    .await;
}
#[tokio::test]
async fn extract_content_general_forum_topic_unhidden() {
    let source = include_str!("../updates/generated/message_general_forum_topic_unhidden.json");
    assert_content::<paperplane_types::GeneralForumTopicUnhidden>(
        source,
        "general_forum_topic_unhidden",
    )
    .await;
}
#[tokio::test]
async fn extract_content_gift() {
    let source = include_str!("../updates/generated/message_gift.json");
    assert_content::<paperplane_types::GiftInfo>(source, "gift").await;
}
#[tokio::test]
async fn extract_content_gift_upgrade_sent() {
    let source = include_str!("../updates/generated/message_gift_upgrade_sent.json");
    assert_content::<paperplane_types::GiftInfo>(source, "gift_upgrade_sent").await;
}
#[tokio::test]
async fn extract_content_giveaway() {
    let source = include_str!("../updates/generated/message_giveaway.json");
    assert_content::<paperplane_types::Giveaway>(source, "giveaway").await;
}
#[tokio::test]
async fn extract_content_giveaway_completed() {
    let source = include_str!("../updates/generated/message_giveaway_completed.json");
    assert_content::<paperplane_types::GiveawayCompleted>(source, "giveaway_completed").await;
}
#[tokio::test]
async fn extract_content_giveaway_created() {
    let source = include_str!("../updates/generated/message_giveaway_created.json");
    assert_content::<paperplane_types::GiveawayCreated>(source, "giveaway_created").await;
}
#[tokio::test]
async fn extract_content_giveaway_winners() {
    let source = include_str!("../updates/generated/message_giveaway_winners.json");
    assert_content::<paperplane_types::GiveawayWinners>(source, "giveaway_winners").await;
}
#[tokio::test]
async fn extract_content_invoice() {
    let source = include_str!("../updates/generated/message_invoice.json");
    assert_content::<paperplane_types::Invoice>(source, "invoice").await;
}
#[tokio::test]
async fn extract_content_live_photo() {
    let source = include_str!("../updates/generated/message_live_photo.json");
    assert_content::<paperplane_types::LivePhoto>(source, "live_photo").await;
}
#[tokio::test]
async fn extract_content_location() {
    let source = include_str!("../updates/generated/message_location.json");
    assert_content::<paperplane_types::Location>(source, "location").await;
}
#[tokio::test]
async fn extract_content_managed_bot_created() {
    let source = include_str!("../updates/generated/message_managed_bot_created.json");
    assert_content::<paperplane_types::ManagedBotCreated>(source, "managed_bot_created").await;
}
#[tokio::test]
async fn extract_content_message_auto_delete_timer_changed() {
    let source =
        include_str!("../updates/generated/message_message_auto_delete_timer_changed.json");
    assert_content::<paperplane_types::MessageAutoDeleteTimerChanged>(
        source,
        "message_auto_delete_timer_changed",
    )
    .await;
}
#[tokio::test]
async fn extract_content_new_chat_members() {
    let source = include_str!("../updates/generated/message_new_chat_members.json");
    assert_content::<Vec<paperplane_types::User>>(source, "new_chat_members").await;
}
#[tokio::test]
async fn extract_content_new_chat_photo() {
    let source = include_str!("../updates/generated/message_new_chat_photo.json");
    assert_content::<Vec<paperplane_types::PhotoSize>>(source, "new_chat_photo").await;
}
#[tokio::test]
async fn extract_content_paid_media() {
    let source = include_str!("../updates/generated/message_paid_media.json");
    assert_content::<paperplane_types::PaidMediaInfo>(source, "paid_media").await;
}
#[tokio::test]
async fn extract_content_paid_message_price_changed() {
    let source = include_str!("../updates/generated/message_paid_message_price_changed.json");
    assert_content::<paperplane_types::PaidMessagePriceChanged>(
        source,
        "paid_message_price_changed",
    )
    .await;
}
#[tokio::test]
async fn extract_content_paid_messages_waived() {
    let source = include_str!("../updates/generated/message_paid_messages_waived.json");
    assert_content::<paperplane_types::PaidMessagesWaived>(source, "paid_messages_waived").await;
}
#[tokio::test]
async fn extract_content_passport_data() {
    let source = include_str!("../updates/generated/message_passport_data.json");
    assert_content::<paperplane_types::PassportData>(source, "passport_data").await;
}
#[tokio::test]
async fn extract_content_photo() {
    let source = include_str!("../updates/generated/message_photo.json");
    assert_content::<Vec<paperplane_types::PhotoSize>>(source, "photo").await;
}
#[tokio::test]
async fn extract_content_pinned_message() {
    let source = include_str!("../updates/generated/message_pinned_message.json");
    assert_content::<paperplane_types::MaybeInaccessibleMessage>(source, "pinned_message").await;
}
#[tokio::test]
async fn extract_content_poll() {
    let source = include_str!("../updates/generated/message_poll.json");
    assert_content::<paperplane_types::Poll>(source, "poll").await;
}
#[tokio::test]
async fn extract_content_poll_option_added() {
    let source = include_str!("../updates/generated/message_poll_option_added.json");
    assert_content::<paperplane_types::PollOptionAdded>(source, "poll_option_added").await;
}
#[tokio::test]
async fn extract_content_poll_option_deleted() {
    let source = include_str!("../updates/generated/message_poll_option_deleted.json");
    assert_content::<paperplane_types::PollOptionDeleted>(source, "poll_option_deleted").await;
}
#[tokio::test]
async fn extract_content_proximity_alert_triggered() {
    let source = include_str!("../updates/generated/message_proximity_alert_triggered.json");
    assert_content::<paperplane_types::ProximityAlertTriggered>(
        source,
        "proximity_alert_triggered",
    )
    .await;
}
#[tokio::test]
async fn extract_content_refunded_payment() {
    let source = include_str!("../updates/generated/message_refunded_payment.json");
    assert_content::<paperplane_types::RefundedPayment>(source, "refunded_payment").await;
}
#[tokio::test]
async fn extract_content_rich_message() {
    let source = include_str!("../updates/generated/message_rich_message.json");
    assert_content::<paperplane_types::RichMessage>(source, "rich_message").await;
}
#[tokio::test]
async fn extract_content_sticker() {
    let source = include_str!("../updates/generated/message_sticker.json");
    assert_content::<paperplane_types::Sticker>(source, "sticker").await;
}
#[tokio::test]
async fn extract_content_story() {
    let source = include_str!("../updates/generated/message_story.json");
    assert_content::<paperplane_types::Story>(source, "story").await;
}
#[tokio::test]
async fn extract_content_successful_payment() {
    let source = include_str!("../updates/generated/message_successful_payment.json");
    assert_content::<paperplane_types::SuccessfulPayment>(source, "successful_payment").await;
}
#[tokio::test]
async fn extract_content_suggested_post_approval_failed() {
    let source = include_str!("../updates/generated/message_suggested_post_approval_failed.json");
    assert_content::<paperplane_types::SuggestedPostApprovalFailed>(
        source,
        "suggested_post_approval_failed",
    )
    .await;
}
#[tokio::test]
async fn extract_content_suggested_post_approved() {
    let source = include_str!("../updates/generated/message_suggested_post_approved.json");
    assert_content::<paperplane_types::SuggestedPostApproved>(source, "suggested_post_approved")
        .await;
}
#[tokio::test]
async fn extract_content_suggested_post_declined() {
    let source = include_str!("../updates/generated/message_suggested_post_declined.json");
    assert_content::<paperplane_types::SuggestedPostDeclined>(source, "suggested_post_declined")
        .await;
}
#[tokio::test]
async fn extract_content_suggested_post_paid() {
    let source = include_str!("../updates/generated/message_suggested_post_paid.json");
    assert_content::<paperplane_types::SuggestedPostPaid>(source, "suggested_post_paid").await;
}
#[tokio::test]
async fn extract_content_suggested_post_refunded() {
    let source = include_str!("../updates/generated/message_suggested_post_refunded.json");
    assert_content::<paperplane_types::SuggestedPostRefunded>(source, "suggested_post_refunded")
        .await;
}
#[tokio::test]
async fn extract_content_text() {
    let source = include_str!("../updates/generated/message_text.json");
    assert_text(source).await;
}
#[tokio::test]
async fn extract_content_ton_wallet_transfer() {
    let source = include_str!("../updates/generated/message_ton_wallet_transfer.json");
    assert_content::<paperplane_types::TonWalletTransfer>(source, "ton_wallet_transfer").await;
}
#[tokio::test]
async fn extract_content_unique_gift() {
    let source = include_str!("../updates/generated/message_unique_gift.json");
    assert_content::<paperplane_types::UniqueGiftInfo>(source, "unique_gift").await;
}
#[tokio::test]
async fn extract_content_users_shared() {
    let source = include_str!("../updates/generated/message_users_shared.json");
    assert_content::<paperplane_types::UsersShared>(source, "users_shared").await;
}
#[tokio::test]
async fn extract_content_venue() {
    let source = include_str!("../updates/generated/message_venue.json");
    assert_content::<paperplane_types::Venue>(source, "venue").await;
}
#[tokio::test]
async fn extract_content_video() {
    let source = include_str!("../updates/generated/message_video.json");
    assert_content::<paperplane_types::Video>(source, "video").await;
}
#[tokio::test]
async fn extract_content_video_chat_ended() {
    let source = include_str!("../updates/generated/message_video_chat_ended.json");
    assert_content::<paperplane_types::VideoChatEnded>(source, "video_chat_ended").await;
}
#[tokio::test]
async fn extract_content_video_chat_participants_invited() {
    let source = include_str!("../updates/generated/message_video_chat_participants_invited.json");
    assert_content::<paperplane_types::VideoChatParticipantsInvited>(
        source,
        "video_chat_participants_invited",
    )
    .await;
}
#[tokio::test]
async fn extract_content_video_chat_scheduled() {
    let source = include_str!("../updates/generated/message_video_chat_scheduled.json");
    assert_content::<paperplane_types::VideoChatScheduled>(source, "video_chat_scheduled").await;
}
#[tokio::test]
async fn extract_content_video_chat_started() {
    let source = include_str!("../updates/generated/message_video_chat_started.json");
    assert_content::<paperplane_types::VideoChatStarted>(source, "video_chat_started").await;
}
#[tokio::test]
async fn extract_content_video_note() {
    let source = include_str!("../updates/generated/message_video_note.json");
    assert_content::<paperplane_types::VideoNote>(source, "video_note").await;
}
#[tokio::test]
async fn extract_content_voice() {
    let source = include_str!("../updates/generated/message_voice.json");
    assert_content::<paperplane_types::Voice>(source, "voice").await;
}
#[tokio::test]
async fn extract_content_web_app_data() {
    let source = include_str!("../updates/generated/message_web_app_data.json");
    assert_content::<paperplane_types::WebAppData>(source, "web_app_data").await;
}
#[tokio::test]
async fn extract_content_widget() {
    let source = include_str!("../updates/generated/message_widget.json");
    assert_content::<paperplane_types::Widget>(source, "widget").await;
}
#[tokio::test]
async fn extract_content_write_access_allowed() {
    let source = include_str!("../updates/generated/message_write_access_allowed.json");
    assert_content::<paperplane_types::WriteAccessAllowed>(source, "write_access_allowed").await;
}
#[tokio::test]
async fn extract_update_business_connection() {
    let source = include_str!("../updates/generated/update_business_connection.json");
    assert_event::<paperplane_types::BusinessConnection>(source, "business_connection").await;
}
#[tokio::test]
async fn extract_update_business_message() {
    let source = include_str!("../updates/generated/update_business_message.json");
    assert_event::<paperplane_types::Message>(source, "business_message").await;
}
#[tokio::test]
async fn extract_update_callback_query() {
    let source = include_str!("../updates/generated/update_callback_query.json");
    assert_event::<paperplane_types::CallbackQuery>(source, "callback_query").await;
}
#[tokio::test]
async fn extract_update_channel_post() {
    let source = include_str!("../updates/generated/update_channel_post.json");
    assert_event::<paperplane_types::Message>(source, "channel_post").await;
}
#[tokio::test]
async fn extract_update_chat_boost() {
    let source = include_str!("../updates/generated/update_chat_boost.json");
    assert_event::<paperplane_types::ChatBoostUpdated>(source, "chat_boost").await;
}
#[tokio::test]
async fn extract_update_chat_join_request() {
    let source = include_str!("../updates/generated/update_chat_join_request.json");
    assert_event::<paperplane_types::ChatJoinRequest>(source, "chat_join_request").await;
}
#[tokio::test]
async fn extract_update_chat_member() {
    let source = include_str!("../updates/generated/update_chat_member.json");
    assert_event::<paperplane_types::ChatMemberUpdated>(source, "chat_member").await;
}
#[tokio::test]
async fn extract_update_chosen_inline_result() {
    let source = include_str!("../updates/generated/update_chosen_inline_result.json");
    assert_event::<paperplane_types::ChosenInlineResult>(source, "chosen_inline_result").await;
}
#[tokio::test]
async fn extract_update_deleted_business_messages() {
    let source = include_str!("../updates/generated/update_deleted_business_messages.json");
    assert_event::<paperplane_types::BusinessMessagesDeleted>(source, "deleted_business_messages")
        .await;
}
#[tokio::test]
async fn extract_update_edited_business_message() {
    let source = include_str!("../updates/generated/update_edited_business_message.json");
    assert_event::<paperplane_types::Message>(source, "edited_business_message").await;
}
#[tokio::test]
async fn extract_update_edited_channel_post() {
    let source = include_str!("../updates/generated/update_edited_channel_post.json");
    assert_event::<paperplane_types::Message>(source, "edited_channel_post").await;
}
#[tokio::test]
async fn extract_update_edited_message() {
    let source = include_str!("../updates/generated/update_edited_message.json");
    assert_event::<paperplane_types::Message>(source, "edited_message").await;
}
#[tokio::test]
async fn extract_update_guest_message() {
    let source = include_str!("../updates/generated/update_guest_message.json");
    assert_event::<paperplane_types::Message>(source, "guest_message").await;
}
#[tokio::test]
async fn extract_update_inline_query() {
    let source = include_str!("../updates/generated/update_inline_query.json");
    assert_event::<paperplane_types::InlineQuery>(source, "inline_query").await;
}
#[tokio::test]
async fn extract_update_managed_bot() {
    let source = include_str!("../updates/generated/update_managed_bot.json");
    assert_event::<paperplane_types::ManagedBotUpdated>(source, "managed_bot").await;
}
#[tokio::test]
async fn extract_update_message() {
    let source = include_str!("../updates/generated/update_message.json");
    assert_event::<paperplane_types::Message>(source, "message").await;
}
#[tokio::test]
async fn extract_update_message_reaction() {
    let source = include_str!("../updates/generated/update_message_reaction.json");
    assert_event::<paperplane_types::MessageReactionUpdated>(source, "message_reaction").await;
}
#[tokio::test]
async fn extract_update_message_reaction_count() {
    let source = include_str!("../updates/generated/update_message_reaction_count.json");
    assert_event::<paperplane_types::MessageReactionCountUpdated>(source, "message_reaction_count")
        .await;
}
#[tokio::test]
async fn extract_update_my_chat_member() {
    let source = include_str!("../updates/generated/update_my_chat_member.json");
    assert_event::<paperplane_types::ChatMemberUpdated>(source, "my_chat_member").await;
}
#[tokio::test]
async fn extract_update_poll() {
    let source = include_str!("../updates/generated/update_poll.json");
    assert_event::<paperplane_types::Poll>(source, "poll").await;
}
#[tokio::test]
async fn extract_update_poll_answer() {
    let source = include_str!("../updates/generated/update_poll_answer.json");
    assert_event::<paperplane_types::PollAnswer>(source, "poll_answer").await;
}
#[tokio::test]
async fn extract_update_pre_checkout_query() {
    let source = include_str!("../updates/generated/update_pre_checkout_query.json");
    assert_event::<paperplane_types::PreCheckoutQuery>(source, "pre_checkout_query").await;
}
#[tokio::test]
async fn extract_update_purchased_paid_media() {
    let source = include_str!("../updates/generated/update_purchased_paid_media.json");
    assert_event::<paperplane_types::PaidMediaPurchased>(source, "purchased_paid_media").await;
}
#[tokio::test]
async fn extract_update_removed_chat_boost() {
    let source = include_str!("../updates/generated/update_removed_chat_boost.json");
    assert_event::<paperplane_types::ChatBoostRemoved>(source, "removed_chat_boost").await;
}
#[tokio::test]
async fn extract_update_shared_widget_query() {
    let source = include_str!("../updates/generated/update_shared_widget_query.json");
    assert_event::<paperplane_types::SharedWidgetQuery>(source, "shared_widget_query").await;
}
#[tokio::test]
async fn extract_update_shipping_query() {
    let source = include_str!("../updates/generated/update_shipping_query.json");
    assert_event::<paperplane_types::ShippingQuery>(source, "shipping_query").await;
}
#[tokio::test]
async fn extract_update_stopped_message_generation() {
    let source = include_str!("../updates/generated/update_stopped_message_generation.json");
    assert_event::<paperplane_types::MessageGenerationStopped>(
        source,
        "stopped_message_generation",
    )
    .await;
}
#[tokio::test]
async fn extract_update_subscription() {
    let source = include_str!("../updates/generated/update_subscription.json");
    assert_event::<paperplane_types::BotSubscriptionUpdated>(source, "subscription").await;
}
#[tokio::test]
async fn extract_update_widget_query() {
    let source = include_str!("../updates/generated/update_widget_query.json");
    assert_event::<paperplane_types::WidgetQuery>(source, "widget_query").await;
}
