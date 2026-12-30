#[test]
fn fixture_generated_methods_add_sticker_to_set() {
    let source = include_str!("../generated/methods/AddStickerToSet.json");
    let value = round_trip::<AddStickerToSet>(source);
    assert_eq!(
        <AddStickerToSet as paperplane_client::Method>::NAME,
        "addStickerToSet"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_answer_callback_query() {
    let source = include_str!("../generated/methods/AnswerCallbackQuery.json");
    let value = round_trip::<AnswerCallbackQuery>(source);
    assert_eq!(
        <AnswerCallbackQuery as paperplane_client::Method>::NAME,
        "answerCallbackQuery"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_answer_chat_join_request_query() {
    let source = include_str!("../generated/methods/AnswerChatJoinRequestQuery.json");
    let value = round_trip::<AnswerChatJoinRequestQuery>(source);
    assert_eq!(
        <AnswerChatJoinRequestQuery as paperplane_client::Method>::NAME,
        "answerChatJoinRequestQuery"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_answer_guest_query() {
    let source = include_str!("../generated/methods/AnswerGuestQuery.json");
    let value = round_trip::<AnswerGuestQuery>(source);
    assert_eq!(
        <AnswerGuestQuery as paperplane_client::Method>::NAME,
        "answerGuestQuery"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_answer_inline_query() {
    let source = include_str!("../generated/methods/AnswerInlineQuery.json");
    let value = round_trip::<AnswerInlineQuery>(source);
    assert_eq!(
        <AnswerInlineQuery as paperplane_client::Method>::NAME,
        "answerInlineQuery"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_answer_pre_checkout_query() {
    let source = include_str!("../generated/methods/AnswerPreCheckoutQuery.json");
    let value = round_trip::<AnswerPreCheckoutQuery>(source);
    assert_eq!(
        <AnswerPreCheckoutQuery as paperplane_client::Method>::NAME,
        "answerPreCheckoutQuery"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_answer_shipping_query() {
    let source = include_str!("../generated/methods/AnswerShippingQuery.json");
    let value = round_trip::<AnswerShippingQuery>(source);
    assert_eq!(
        <AnswerShippingQuery as paperplane_client::Method>::NAME,
        "answerShippingQuery"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_answer_web_app_query() {
    let source = include_str!("../generated/methods/AnswerWebAppQuery.json");
    let value = round_trip::<AnswerWebAppQuery>(source);
    assert_eq!(
        <AnswerWebAppQuery as paperplane_client::Method>::NAME,
        "answerWebAppQuery"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_answer_widget_query() {
    let source = include_str!("../generated/methods/AnswerWidgetQuery.json");
    let value = round_trip::<AnswerWidgetQuery>(source);
    assert_eq!(
        <AnswerWidgetQuery as paperplane_client::Method>::NAME,
        "answerWidgetQuery"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_approve_chat_join_request() {
    let source = include_str!("../generated/methods/ApproveChatJoinRequest.json");
    let value = round_trip::<ApproveChatJoinRequest>(source);
    assert_eq!(
        <ApproveChatJoinRequest as paperplane_client::Method>::NAME,
        "approveChatJoinRequest"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_approve_suggested_post() {
    let source = include_str!("../generated/methods/ApproveSuggestedPost.json");
    let value = round_trip::<ApproveSuggestedPost>(source);
    assert_eq!(
        <ApproveSuggestedPost as paperplane_client::Method>::NAME,
        "approveSuggestedPost"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_ban_chat_member() {
    let source = include_str!("../generated/methods/BanChatMember.json");
    let value = round_trip::<BanChatMember>(source);
    assert_eq!(
        <BanChatMember as paperplane_client::Method>::NAME,
        "banChatMember"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_ban_chat_sender_chat() {
    let source = include_str!("../generated/methods/BanChatSenderChat.json");
    let value = round_trip::<BanChatSenderChat>(source);
    assert_eq!(
        <BanChatSenderChat as paperplane_client::Method>::NAME,
        "banChatSenderChat"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_close() {
    let source = include_str!("../generated/methods/Close.json");
    let value = round_trip::<Close>(source);
    assert_eq!(<Close as paperplane_client::Method>::NAME, "close");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_close_forum_topic() {
    let source = include_str!("../generated/methods/CloseForumTopic.json");
    let value = round_trip::<CloseForumTopic>(source);
    assert_eq!(
        <CloseForumTopic as paperplane_client::Method>::NAME,
        "closeForumTopic"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_close_general_forum_topic() {
    let source = include_str!("../generated/methods/CloseGeneralForumTopic.json");
    let value = round_trip::<CloseGeneralForumTopic>(source);
    assert_eq!(
        <CloseGeneralForumTopic as paperplane_client::Method>::NAME,
        "closeGeneralForumTopic"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_convert_gift_to_stars() {
    let source = include_str!("../generated/methods/ConvertGiftToStars.json");
    let value = round_trip::<ConvertGiftToStars>(source);
    assert_eq!(
        <ConvertGiftToStars as paperplane_client::Method>::NAME,
        "convertGiftToStars"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_copy_message() {
    let source = include_str!("../generated/methods/CopyMessage.json");
    let value = round_trip::<CopyMessage>(source);
    assert_eq!(
        <CopyMessage as paperplane_client::Method>::NAME,
        "copyMessage"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_copy_messages() {
    let source = include_str!("../generated/methods/CopyMessages.json");
    let value = round_trip::<CopyMessages>(source);
    assert_eq!(
        <CopyMessages as paperplane_client::Method>::NAME,
        "copyMessages"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_create_chat_invite_link() {
    let source = include_str!("../generated/methods/CreateChatInviteLink.json");
    let value = round_trip::<CreateChatInviteLink>(source);
    assert_eq!(
        <CreateChatInviteLink as paperplane_client::Method>::NAME,
        "createChatInviteLink"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_create_chat_subscription_invite_link() {
    let source = include_str!("../generated/methods/CreateChatSubscriptionInviteLink.json");
    let value = round_trip::<CreateChatSubscriptionInviteLink>(source);
    assert_eq!(
        <CreateChatSubscriptionInviteLink as paperplane_client::Method>::NAME,
        "createChatSubscriptionInviteLink"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_create_forum_topic() {
    let source = include_str!("../generated/methods/CreateForumTopic.json");
    let value = round_trip::<CreateForumTopic>(source);
    assert_eq!(
        <CreateForumTopic as paperplane_client::Method>::NAME,
        "createForumTopic"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_create_invoice_link() {
    let source = include_str!("../generated/methods/CreateInvoiceLink.json");
    let value = round_trip::<CreateInvoiceLink>(source);
    assert_eq!(
        <CreateInvoiceLink as paperplane_client::Method>::NAME,
        "createInvoiceLink"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_create_new_sticker_set() {
    let source = include_str!("../generated/methods/CreateNewStickerSet.json");
    let value = round_trip::<CreateNewStickerSet>(source);
    assert_eq!(
        <CreateNewStickerSet as paperplane_client::Method>::NAME,
        "createNewStickerSet"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_decline_chat_join_request() {
    let source = include_str!("../generated/methods/DeclineChatJoinRequest.json");
    let value = round_trip::<DeclineChatJoinRequest>(source);
    assert_eq!(
        <DeclineChatJoinRequest as paperplane_client::Method>::NAME,
        "declineChatJoinRequest"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_decline_suggested_post() {
    let source = include_str!("../generated/methods/DeclineSuggestedPost.json");
    let value = round_trip::<DeclineSuggestedPost>(source);
    assert_eq!(
        <DeclineSuggestedPost as paperplane_client::Method>::NAME,
        "declineSuggestedPost"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_delete_all_message_reactions() {
    let source = include_str!("../generated/methods/DeleteAllMessageReactions.json");
    let value = round_trip::<DeleteAllMessageReactions>(source);
    assert_eq!(
        <DeleteAllMessageReactions as paperplane_client::Method>::NAME,
        "deleteAllMessageReactions"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_delete_business_account_gift() {
    let source = include_str!("../generated/methods/DeleteBusinessAccountGift.json");
    let value = round_trip::<DeleteBusinessAccountGift>(source);
    assert_eq!(
        <DeleteBusinessAccountGift as paperplane_client::Method>::NAME,
        "deleteBusinessAccountGift"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_delete_business_messages() {
    let source = include_str!("../generated/methods/DeleteBusinessMessages.json");
    let value = round_trip::<DeleteBusinessMessages>(source);
    assert_eq!(
        <DeleteBusinessMessages as paperplane_client::Method>::NAME,
        "deleteBusinessMessages"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_delete_chat_photo() {
    let source = include_str!("../generated/methods/DeleteChatPhoto.json");
    let value = round_trip::<DeleteChatPhoto>(source);
    assert_eq!(
        <DeleteChatPhoto as paperplane_client::Method>::NAME,
        "deleteChatPhoto"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_delete_chat_sticker_set() {
    let source = include_str!("../generated/methods/DeleteChatStickerSet.json");
    let value = round_trip::<DeleteChatStickerSet>(source);
    assert_eq!(
        <DeleteChatStickerSet as paperplane_client::Method>::NAME,
        "deleteChatStickerSet"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_delete_ephemeral_message() {
    let source = include_str!("../generated/methods/DeleteEphemeralMessage.json");
    let value = round_trip::<DeleteEphemeralMessage>(source);
    assert_eq!(
        <DeleteEphemeralMessage as paperplane_client::Method>::NAME,
        "deleteEphemeralMessage"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_delete_forum_topic() {
    let source = include_str!("../generated/methods/DeleteForumTopic.json");
    let value = round_trip::<DeleteForumTopic>(source);
    assert_eq!(
        <DeleteForumTopic as paperplane_client::Method>::NAME,
        "deleteForumTopic"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_delete_message() {
    let source = include_str!("../generated/methods/DeleteMessage.json");
    let value = round_trip::<DeleteMessage>(source);
    assert_eq!(
        <DeleteMessage as paperplane_client::Method>::NAME,
        "deleteMessage"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_delete_message_reaction() {
    let source = include_str!("../generated/methods/DeleteMessageReaction.json");
    let value = round_trip::<DeleteMessageReaction>(source);
    assert_eq!(
        <DeleteMessageReaction as paperplane_client::Method>::NAME,
        "deleteMessageReaction"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_delete_messages() {
    let source = include_str!("../generated/methods/DeleteMessages.json");
    let value = round_trip::<DeleteMessages>(source);
    assert_eq!(
        <DeleteMessages as paperplane_client::Method>::NAME,
        "deleteMessages"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_delete_my_commands() {
    let source = include_str!("../generated/methods/DeleteMyCommands.json");
    let value = round_trip::<DeleteMyCommands>(source);
    assert_eq!(
        <DeleteMyCommands as paperplane_client::Method>::NAME,
        "deleteMyCommands"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_delete_sticker_from_set() {
    let source = include_str!("../generated/methods/DeleteStickerFromSet.json");
    let value = round_trip::<DeleteStickerFromSet>(source);
    assert_eq!(
        <DeleteStickerFromSet as paperplane_client::Method>::NAME,
        "deleteStickerFromSet"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_delete_sticker_set() {
    let source = include_str!("../generated/methods/DeleteStickerSet.json");
    let value = round_trip::<DeleteStickerSet>(source);
    assert_eq!(
        <DeleteStickerSet as paperplane_client::Method>::NAME,
        "deleteStickerSet"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_delete_story() {
    let source = include_str!("../generated/methods/DeleteStory.json");
    let value = round_trip::<DeleteStory>(source);
    assert_eq!(
        <DeleteStory as paperplane_client::Method>::NAME,
        "deleteStory"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_delete_webhook() {
    let source = include_str!("../generated/methods/DeleteWebhook.json");
    let value = round_trip::<DeleteWebhook>(source);
    assert_eq!(
        <DeleteWebhook as paperplane_client::Method>::NAME,
        "deleteWebhook"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_chat_invite_link() {
    let source = include_str!("../generated/methods/EditChatInviteLink.json");
    let value = round_trip::<EditChatInviteLink>(source);
    assert_eq!(
        <EditChatInviteLink as paperplane_client::Method>::NAME,
        "editChatInviteLink"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_chat_subscription_invite_link() {
    let source = include_str!("../generated/methods/EditChatSubscriptionInviteLink.json");
    let value = round_trip::<EditChatSubscriptionInviteLink>(source);
    assert_eq!(
        <EditChatSubscriptionInviteLink as paperplane_client::Method>::NAME,
        "editChatSubscriptionInviteLink"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_ephemeral_message_caption() {
    let source = include_str!("../generated/methods/EditEphemeralMessageCaption.json");
    let value = round_trip::<EditEphemeralMessageCaption>(source);
    assert_eq!(
        <EditEphemeralMessageCaption as paperplane_client::Method>::NAME,
        "editEphemeralMessageCaption"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_ephemeral_message_media() {
    let source = include_str!("../generated/methods/EditEphemeralMessageMedia.json");
    let value = round_trip::<EditEphemeralMessageMedia>(source);
    assert_eq!(
        <EditEphemeralMessageMedia as paperplane_client::Method>::NAME,
        "editEphemeralMessageMedia"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_ephemeral_message_reply_markup() {
    let source = include_str!("../generated/methods/EditEphemeralMessageReplyMarkup.json");
    let value = round_trip::<EditEphemeralMessageReplyMarkup>(source);
    assert_eq!(
        <EditEphemeralMessageReplyMarkup as paperplane_client::Method>::NAME,
        "editEphemeralMessageReplyMarkup"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_ephemeral_message_text() {
    let source = include_str!("../generated/methods/EditEphemeralMessageText.json");
    let value = round_trip::<EditEphemeralMessageText>(source);
    assert_eq!(
        <EditEphemeralMessageText as paperplane_client::Method>::NAME,
        "editEphemeralMessageText"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_forum_topic() {
    let source = include_str!("../generated/methods/EditForumTopic.json");
    let value = round_trip::<EditForumTopic>(source);
    assert_eq!(
        <EditForumTopic as paperplane_client::Method>::NAME,
        "editForumTopic"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_general_forum_topic() {
    let source = include_str!("../generated/methods/EditGeneralForumTopic.json");
    let value = round_trip::<EditGeneralForumTopic>(source);
    assert_eq!(
        <EditGeneralForumTopic as paperplane_client::Method>::NAME,
        "editGeneralForumTopic"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_message_caption() {
    let source = include_str!("../generated/methods/EditMessageCaption.json");
    let value = round_trip::<EditMessageCaption>(source);
    assert_eq!(
        <EditMessageCaption as paperplane_client::Method>::NAME,
        "editMessageCaption"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_message_checklist() {
    let source = include_str!("../generated/methods/EditMessageChecklist.json");
    let value = round_trip::<EditMessageChecklist>(source);
    assert_eq!(
        <EditMessageChecklist as paperplane_client::Method>::NAME,
        "editMessageChecklist"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_message_live_location() {
    let source = include_str!("../generated/methods/EditMessageLiveLocation.json");
    let value = round_trip::<EditMessageLiveLocation>(source);
    assert_eq!(
        <EditMessageLiveLocation as paperplane_client::Method>::NAME,
        "editMessageLiveLocation"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_message_media() {
    let source = include_str!("../generated/methods/EditMessageMedia.json");
    let value = round_trip::<EditMessageMedia>(source);
    assert_eq!(
        <EditMessageMedia as paperplane_client::Method>::NAME,
        "editMessageMedia"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_message_reply_markup() {
    let source = include_str!("../generated/methods/EditMessageReplyMarkup.json");
    let value = round_trip::<EditMessageReplyMarkup>(source);
    assert_eq!(
        <EditMessageReplyMarkup as paperplane_client::Method>::NAME,
        "editMessageReplyMarkup"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_message_text() {
    let source = include_str!("../generated/methods/EditMessageText.json");
    let value = round_trip::<EditMessageText>(source);
    assert_eq!(
        <EditMessageText as paperplane_client::Method>::NAME,
        "editMessageText"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_message_widget_data() {
    let source = include_str!("../generated/methods/EditMessageWidgetData.json");
    let value = round_trip::<EditMessageWidgetData>(source);
    assert_eq!(
        <EditMessageWidgetData as paperplane_client::Method>::NAME,
        "editMessageWidgetData"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_shared_widget_data() {
    let source = include_str!("../generated/methods/EditSharedWidgetData.json");
    let value = round_trip::<EditSharedWidgetData>(source);
    assert_eq!(
        <EditSharedWidgetData as paperplane_client::Method>::NAME,
        "editSharedWidgetData"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_story() {
    let source = include_str!("../generated/methods/EditStory.json");
    let value = round_trip::<EditStory>(source);
    assert_eq!(<EditStory as paperplane_client::Method>::NAME, "editStory");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_edit_user_star_subscription() {
    let source = include_str!("../generated/methods/EditUserStarSubscription.json");
    let value = round_trip::<EditUserStarSubscription>(source);
    assert_eq!(
        <EditUserStarSubscription as paperplane_client::Method>::NAME,
        "editUserStarSubscription"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_export_chat_invite_link() {
    let source = include_str!("../generated/methods/ExportChatInviteLink.json");
    let value = round_trip::<ExportChatInviteLink>(source);
    assert_eq!(
        <ExportChatInviteLink as paperplane_client::Method>::NAME,
        "exportChatInviteLink"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_forward_message() {
    let source = include_str!("../generated/methods/ForwardMessage.json");
    let value = round_trip::<ForwardMessage>(source);
    assert_eq!(
        <ForwardMessage as paperplane_client::Method>::NAME,
        "forwardMessage"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_forward_messages() {
    let source = include_str!("../generated/methods/ForwardMessages.json");
    let value = round_trip::<ForwardMessages>(source);
    assert_eq!(
        <ForwardMessages as paperplane_client::Method>::NAME,
        "forwardMessages"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_available_gifts() {
    let source = include_str!("../generated/methods/GetAvailableGifts.json");
    let value = round_trip::<GetAvailableGifts>(source);
    assert_eq!(
        <GetAvailableGifts as paperplane_client::Method>::NAME,
        "getAvailableGifts"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_business_account_gifts() {
    let source = include_str!("../generated/methods/GetBusinessAccountGifts.json");
    let value = round_trip::<GetBusinessAccountGifts>(source);
    assert_eq!(
        <GetBusinessAccountGifts as paperplane_client::Method>::NAME,
        "getBusinessAccountGifts"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_business_account_star_balance() {
    let source = include_str!("../generated/methods/GetBusinessAccountStarBalance.json");
    let value = round_trip::<GetBusinessAccountStarBalance>(source);
    assert_eq!(
        <GetBusinessAccountStarBalance as paperplane_client::Method>::NAME,
        "getBusinessAccountStarBalance"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_business_connection() {
    let source = include_str!("../generated/methods/GetBusinessConnection.json");
    let value = round_trip::<GetBusinessConnection>(source);
    assert_eq!(
        <GetBusinessConnection as paperplane_client::Method>::NAME,
        "getBusinessConnection"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_chat() {
    let source = include_str!("../generated/methods/GetChat.json");
    let value = round_trip::<GetChat>(source);
    assert_eq!(<GetChat as paperplane_client::Method>::NAME, "getChat");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_chat_administrators() {
    let source = include_str!("../generated/methods/GetChatAdministrators.json");
    let value = round_trip::<GetChatAdministrators>(source);
    assert_eq!(
        <GetChatAdministrators as paperplane_client::Method>::NAME,
        "getChatAdministrators"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_chat_gifts() {
    let source = include_str!("../generated/methods/GetChatGifts.json");
    let value = round_trip::<GetChatGifts>(source);
    assert_eq!(
        <GetChatGifts as paperplane_client::Method>::NAME,
        "getChatGifts"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_chat_member() {
    let source = include_str!("../generated/methods/GetChatMember.json");
    let value = round_trip::<GetChatMember>(source);
    assert_eq!(
        <GetChatMember as paperplane_client::Method>::NAME,
        "getChatMember"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_chat_member_count() {
    let source = include_str!("../generated/methods/GetChatMemberCount.json");
    let value = round_trip::<GetChatMemberCount>(source);
    assert_eq!(
        <GetChatMemberCount as paperplane_client::Method>::NAME,
        "getChatMemberCount"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_chat_menu_button() {
    let source = include_str!("../generated/methods/GetChatMenuButton.json");
    let value = round_trip::<GetChatMenuButton>(source);
    assert_eq!(
        <GetChatMenuButton as paperplane_client::Method>::NAME,
        "getChatMenuButton"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_chat_share_theme_backdrops() {
    let source = include_str!("../generated/methods/GetChatShareThemeBackdrops.json");
    let value = round_trip::<GetChatShareThemeBackdrops>(source);
    assert_eq!(
        <GetChatShareThemeBackdrops as paperplane_client::Method>::NAME,
        "getChatShareThemeBackdrops"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_custom_emoji_stickers() {
    let source = include_str!("../generated/methods/GetCustomEmojiStickers.json");
    let value = round_trip::<GetCustomEmojiStickers>(source);
    assert_eq!(
        <GetCustomEmojiStickers as paperplane_client::Method>::NAME,
        "getCustomEmojiStickers"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_file() {
    let source = include_str!("../generated/methods/GetFile.json");
    let value = round_trip::<GetFile>(source);
    assert_eq!(<GetFile as paperplane_client::Method>::NAME, "getFile");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_forum_topic_icon_stickers() {
    let source = include_str!("../generated/methods/GetForumTopicIconStickers.json");
    let value = round_trip::<GetForumTopicIconStickers>(source);
    assert_eq!(
        <GetForumTopicIconStickers as paperplane_client::Method>::NAME,
        "getForumTopicIconStickers"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_game_high_scores() {
    let source = include_str!("../generated/methods/GetGameHighScores.json");
    let value = round_trip::<GetGameHighScores>(source);
    assert_eq!(
        <GetGameHighScores as paperplane_client::Method>::NAME,
        "getGameHighScores"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_managed_bot_access_settings() {
    let source = include_str!("../generated/methods/GetManagedBotAccessSettings.json");
    let value = round_trip::<GetManagedBotAccessSettings>(source);
    assert_eq!(
        <GetManagedBotAccessSettings as paperplane_client::Method>::NAME,
        "getManagedBotAccessSettings"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_managed_bot_token() {
    let source = include_str!("../generated/methods/GetManagedBotToken.json");
    let value = round_trip::<GetManagedBotToken>(source);
    assert_eq!(
        <GetManagedBotToken as paperplane_client::Method>::NAME,
        "getManagedBotToken"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_me() {
    let source = include_str!("../generated/methods/GetMe.json");
    let value = round_trip::<GetMeFull>(source);
    assert_eq!(<GetMeFull as paperplane_client::Method>::NAME, "getMe");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_my_commands() {
    let source = include_str!("../generated/methods/GetMyCommands.json");
    let value = round_trip::<GetMyCommands>(source);
    assert_eq!(
        <GetMyCommands as paperplane_client::Method>::NAME,
        "getMyCommands"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_my_default_administrator_rights() {
    let source = include_str!("../generated/methods/GetMyDefaultAdministratorRights.json");
    let value = round_trip::<GetMyDefaultAdministratorRights>(source);
    assert_eq!(
        <GetMyDefaultAdministratorRights as paperplane_client::Method>::NAME,
        "getMyDefaultAdministratorRights"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_my_description() {
    let source = include_str!("../generated/methods/GetMyDescription.json");
    let value = round_trip::<GetMyDescription>(source);
    assert_eq!(
        <GetMyDescription as paperplane_client::Method>::NAME,
        "getMyDescription"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_my_name() {
    let source = include_str!("../generated/methods/GetMyName.json");
    let value = round_trip::<GetMyName>(source);
    assert_eq!(<GetMyName as paperplane_client::Method>::NAME, "getMyName");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_my_short_description() {
    let source = include_str!("../generated/methods/GetMyShortDescription.json");
    let value = round_trip::<GetMyShortDescription>(source);
    assert_eq!(
        <GetMyShortDescription as paperplane_client::Method>::NAME,
        "getMyShortDescription"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_my_star_balance() {
    let source = include_str!("../generated/methods/GetMyStarBalance.json");
    let value = round_trip::<GetMyStarBalance>(source);
    assert_eq!(
        <GetMyStarBalance as paperplane_client::Method>::NAME,
        "getMyStarBalance"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_star_transactions() {
    let source = include_str!("../generated/methods/GetStarTransactions.json");
    let value = round_trip::<GetStarTransactions>(source);
    assert_eq!(
        <GetStarTransactions as paperplane_client::Method>::NAME,
        "getStarTransactions"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_sticker_set() {
    let source = include_str!("../generated/methods/GetStickerSet.json");
    let value = round_trip::<GetStickerSet>(source);
    assert_eq!(
        <GetStickerSet as paperplane_client::Method>::NAME,
        "getStickerSet"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_unique_gift() {
    let source = include_str!("../generated/methods/GetUniqueGift.json");
    let value = round_trip::<GetUniqueGift>(source);
    assert_eq!(
        <GetUniqueGift as paperplane_client::Method>::NAME,
        "getUniqueGift"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_updates() {
    let source = include_str!("../generated/methods/GetUpdates.json");
    let value = round_trip::<GetUpdates>(source);
    assert_eq!(
        <GetUpdates as paperplane_client::Method>::NAME,
        "getUpdates"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_user_chat_boosts() {
    let source = include_str!("../generated/methods/GetUserChatBoosts.json");
    let value = round_trip::<GetUserChatBoosts>(source);
    assert_eq!(
        <GetUserChatBoosts as paperplane_client::Method>::NAME,
        "getUserChatBoosts"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_user_gifts() {
    let source = include_str!("../generated/methods/GetUserGifts.json");
    let value = round_trip::<GetUserGifts>(source);
    assert_eq!(
        <GetUserGifts as paperplane_client::Method>::NAME,
        "getUserGifts"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_user_personal_chat_messages() {
    let source = include_str!("../generated/methods/GetUserPersonalChatMessages.json");
    let value = round_trip::<GetUserPersonalChatMessages>(source);
    assert_eq!(
        <GetUserPersonalChatMessages as paperplane_client::Method>::NAME,
        "getUserPersonalChatMessages"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_user_profile_audios() {
    let source = include_str!("../generated/methods/GetUserProfileAudios.json");
    let value = round_trip::<GetUserProfileAudios>(source);
    assert_eq!(
        <GetUserProfileAudios as paperplane_client::Method>::NAME,
        "getUserProfileAudios"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_user_profile_photos() {
    let source = include_str!("../generated/methods/GetUserProfilePhotos.json");
    let value = round_trip::<GetUserProfilePhotos>(source);
    assert_eq!(
        <GetUserProfilePhotos as paperplane_client::Method>::NAME,
        "getUserProfilePhotos"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_get_webhook_info() {
    let source = include_str!("../generated/methods/GetWebhookInfo.json");
    let value = round_trip::<GetWebhookInfo>(source);
    assert_eq!(
        <GetWebhookInfo as paperplane_client::Method>::NAME,
        "getWebhookInfo"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_gift_premium_subscription() {
    let source = include_str!("../generated/methods/GiftPremiumSubscription.json");
    let value = round_trip::<GiftPremiumSubscription>(source);
    assert_eq!(
        <GiftPremiumSubscription as paperplane_client::Method>::NAME,
        "giftPremiumSubscription"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_hide_general_forum_topic() {
    let source = include_str!("../generated/methods/HideGeneralForumTopic.json");
    let value = round_trip::<HideGeneralForumTopic>(source);
    assert_eq!(
        <HideGeneralForumTopic as paperplane_client::Method>::NAME,
        "hideGeneralForumTopic"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_leave_chat() {
    let source = include_str!("../generated/methods/LeaveChat.json");
    let value = round_trip::<LeaveChat>(source);
    assert_eq!(<LeaveChat as paperplane_client::Method>::NAME, "leaveChat");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_log_out() {
    let source = include_str!("../generated/methods/LogOut.json");
    let value = round_trip::<LogOut>(source);
    assert_eq!(<LogOut as paperplane_client::Method>::NAME, "logOut");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_pin_chat_message() {
    let source = include_str!("../generated/methods/PinChatMessage.json");
    let value = round_trip::<PinChatMessage>(source);
    assert_eq!(
        <PinChatMessage as paperplane_client::Method>::NAME,
        "pinChatMessage"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_post_story() {
    let source = include_str!("../generated/methods/PostStory.json");
    let value = round_trip::<PostStory>(source);
    assert_eq!(<PostStory as paperplane_client::Method>::NAME, "postStory");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_promote_chat_member() {
    let source = include_str!("../generated/methods/PromoteChatMember.json");
    let value = round_trip::<PromoteChatMember>(source);
    assert_eq!(
        <PromoteChatMember as paperplane_client::Method>::NAME,
        "promoteChatMember"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_read_business_message() {
    let source = include_str!("../generated/methods/ReadBusinessMessage.json");
    let value = round_trip::<ReadBusinessMessage>(source);
    assert_eq!(
        <ReadBusinessMessage as paperplane_client::Method>::NAME,
        "readBusinessMessage"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_refund_star_payment() {
    let source = include_str!("../generated/methods/RefundStarPayment.json");
    let value = round_trip::<RefundStarPayment>(source);
    assert_eq!(
        <RefundStarPayment as paperplane_client::Method>::NAME,
        "refundStarPayment"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_remove_business_account_profile_photo() {
    let source = include_str!("../generated/methods/RemoveBusinessAccountProfilePhoto.json");
    let value = round_trip::<RemoveBusinessAccountProfilePhoto>(source);
    assert_eq!(
        <RemoveBusinessAccountProfilePhoto as paperplane_client::Method>::NAME,
        "removeBusinessAccountProfilePhoto"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_remove_chat_verification() {
    let source = include_str!("../generated/methods/RemoveChatVerification.json");
    let value = round_trip::<RemoveChatVerification>(source);
    assert_eq!(
        <RemoveChatVerification as paperplane_client::Method>::NAME,
        "removeChatVerification"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_remove_my_profile_photo() {
    let source = include_str!("../generated/methods/RemoveMyProfilePhoto.json");
    let value = round_trip::<RemoveMyProfilePhoto>(source);
    assert_eq!(
        <RemoveMyProfilePhoto as paperplane_client::Method>::NAME,
        "removeMyProfilePhoto"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_remove_user_verification() {
    let source = include_str!("../generated/methods/RemoveUserVerification.json");
    let value = round_trip::<RemoveUserVerification>(source);
    assert_eq!(
        <RemoveUserVerification as paperplane_client::Method>::NAME,
        "removeUserVerification"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_reopen_forum_topic() {
    let source = include_str!("../generated/methods/ReopenForumTopic.json");
    let value = round_trip::<ReopenForumTopic>(source);
    assert_eq!(
        <ReopenForumTopic as paperplane_client::Method>::NAME,
        "reopenForumTopic"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_reopen_general_forum_topic() {
    let source = include_str!("../generated/methods/ReopenGeneralForumTopic.json");
    let value = round_trip::<ReopenGeneralForumTopic>(source);
    assert_eq!(
        <ReopenGeneralForumTopic as paperplane_client::Method>::NAME,
        "reopenGeneralForumTopic"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_replace_managed_bot_token() {
    let source = include_str!("../generated/methods/ReplaceManagedBotToken.json");
    let value = round_trip::<ReplaceManagedBotToken>(source);
    assert_eq!(
        <ReplaceManagedBotToken as paperplane_client::Method>::NAME,
        "replaceManagedBotToken"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_replace_sticker_in_set() {
    let source = include_str!("../generated/methods/ReplaceStickerInSet.json");
    let value = round_trip::<ReplaceStickerInSet>(source);
    assert_eq!(
        <ReplaceStickerInSet as paperplane_client::Method>::NAME,
        "replaceStickerInSet"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_repost_story() {
    let source = include_str!("../generated/methods/RepostStory.json");
    let value = round_trip::<RepostStory>(source);
    assert_eq!(
        <RepostStory as paperplane_client::Method>::NAME,
        "repostStory"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_restrict_chat_member() {
    let source = include_str!("../generated/methods/RestrictChatMember.json");
    let value = round_trip::<RestrictChatMember>(source);
    assert_eq!(
        <RestrictChatMember as paperplane_client::Method>::NAME,
        "restrictChatMember"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_revoke_chat_invite_link() {
    let source = include_str!("../generated/methods/RevokeChatInviteLink.json");
    let value = round_trip::<RevokeChatInviteLink>(source);
    assert_eq!(
        <RevokeChatInviteLink as paperplane_client::Method>::NAME,
        "revokeChatInviteLink"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_save_prepared_inline_message() {
    let source = include_str!("../generated/methods/SavePreparedInlineMessage.json");
    let value = round_trip::<SavePreparedInlineMessage>(source);
    assert_eq!(
        <SavePreparedInlineMessage as paperplane_client::Method>::NAME,
        "savePreparedInlineMessage"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_save_prepared_keyboard_button() {
    let source = include_str!("../generated/methods/SavePreparedKeyboardButton.json");
    let value = round_trip::<SavePreparedKeyboardButton>(source);
    assert_eq!(
        <SavePreparedKeyboardButton as paperplane_client::Method>::NAME,
        "savePreparedKeyboardButton"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_animation() {
    let source = include_str!("../generated/methods/SendAnimation.json");
    let value = round_trip::<SendAnimation>(source);
    assert_eq!(
        <SendAnimation as paperplane_client::Method>::NAME,
        "sendAnimation"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_audio() {
    let source = include_str!("../generated/methods/SendAudio.json");
    let value = round_trip::<SendAudio>(source);
    assert_eq!(<SendAudio as paperplane_client::Method>::NAME, "sendAudio");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_chat_action() {
    let source = include_str!("../generated/methods/SendChatAction.json");
    let value = round_trip::<SendChatAction>(source);
    assert_eq!(
        <SendChatAction as paperplane_client::Method>::NAME,
        "sendChatAction"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_chat_join_request_web_app() {
    let source = include_str!("../generated/methods/SendChatJoinRequestWebApp.json");
    let value = round_trip::<SendChatJoinRequestWebApp>(source);
    assert_eq!(
        <SendChatJoinRequestWebApp as paperplane_client::Method>::NAME,
        "sendChatJoinRequestWebApp"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_checklist() {
    let source = include_str!("../generated/methods/SendChecklist.json");
    let value = round_trip::<SendChecklist>(source);
    assert_eq!(
        <SendChecklist as paperplane_client::Method>::NAME,
        "sendChecklist"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_contact() {
    let source = include_str!("../generated/methods/SendContact.json");
    let value = round_trip::<SendContact>(source);
    assert_eq!(
        <SendContact as paperplane_client::Method>::NAME,
        "sendContact"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_dice() {
    let source = include_str!("../generated/methods/SendDice.json");
    let value = round_trip::<SendDice>(source);
    assert_eq!(<SendDice as paperplane_client::Method>::NAME, "sendDice");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_document() {
    let source = include_str!("../generated/methods/SendDocument.json");
    let value = round_trip::<SendDocument>(source);
    assert_eq!(
        <SendDocument as paperplane_client::Method>::NAME,
        "sendDocument"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_game() {
    let source = include_str!("../generated/methods/SendGame.json");
    let value = round_trip::<SendGame>(source);
    assert_eq!(<SendGame as paperplane_client::Method>::NAME, "sendGame");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_gift() {
    let source = include_str!("../generated/methods/SendGift.json");
    let value = round_trip::<SendGift>(source);
    assert_eq!(<SendGift as paperplane_client::Method>::NAME, "sendGift");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_invoice() {
    let source = include_str!("../generated/methods/SendInvoice.json");
    let value = round_trip::<SendInvoice>(source);
    assert_eq!(
        <SendInvoice as paperplane_client::Method>::NAME,
        "sendInvoice"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_live_photo() {
    let source = include_str!("../generated/methods/SendLivePhoto.json");
    let value = round_trip::<SendLivePhoto>(source);
    assert_eq!(
        <SendLivePhoto as paperplane_client::Method>::NAME,
        "sendLivePhoto"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_location() {
    let source = include_str!("../generated/methods/SendLocation.json");
    let value = round_trip::<SendLocation>(source);
    assert_eq!(
        <SendLocation as paperplane_client::Method>::NAME,
        "sendLocation"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_media_group() {
    let source = include_str!("../generated/methods/SendMediaGroup.json");
    let value = round_trip::<SendMediaGroup>(source);
    assert_eq!(
        <SendMediaGroup as paperplane_client::Method>::NAME,
        "sendMediaGroup"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_message() {
    let source = include_str!("../generated/methods/SendMessage.json");
    let value = round_trip::<SendMessage>(source);
    assert_eq!(
        <SendMessage as paperplane_client::Method>::NAME,
        "sendMessage"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_message_draft() {
    let source = include_str!("../generated/methods/SendMessageDraft.json");
    let value = round_trip::<SendMessageDraft>(source);
    assert_eq!(
        <SendMessageDraft as paperplane_client::Method>::NAME,
        "sendMessageDraft"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_paid_media() {
    let source = include_str!("../generated/methods/SendPaidMedia.json");
    let value = round_trip::<SendPaidMedia>(source);
    assert_eq!(
        <SendPaidMedia as paperplane_client::Method>::NAME,
        "sendPaidMedia"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_photo() {
    let source = include_str!("../generated/methods/SendPhoto.json");
    let value = round_trip::<SendPhoto>(source);
    assert_eq!(<SendPhoto as paperplane_client::Method>::NAME, "sendPhoto");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_poll() {
    let source = include_str!("../generated/methods/SendPoll.json");
    let value = round_trip::<SendPoll>(source);
    assert_eq!(<SendPoll as paperplane_client::Method>::NAME, "sendPoll");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_rich_message() {
    let source = include_str!("../generated/methods/SendRichMessage.json");
    let value = round_trip::<SendRichMessage>(source);
    assert_eq!(
        <SendRichMessage as paperplane_client::Method>::NAME,
        "sendRichMessage"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_rich_message_draft() {
    let source = include_str!("../generated/methods/SendRichMessageDraft.json");
    let value = round_trip::<SendRichMessageDraft>(source);
    assert_eq!(
        <SendRichMessageDraft as paperplane_client::Method>::NAME,
        "sendRichMessageDraft"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_shared_widget() {
    let source = include_str!("../generated/methods/SendSharedWidget.json");
    let value = round_trip::<SendSharedWidget>(source);
    assert_eq!(
        <SendSharedWidget as paperplane_client::Method>::NAME,
        "sendSharedWidget"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_sticker() {
    let source = include_str!("../generated/methods/SendSticker.json");
    let value = round_trip::<SendSticker>(source);
    assert_eq!(
        <SendSticker as paperplane_client::Method>::NAME,
        "sendSticker"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_venue() {
    let source = include_str!("../generated/methods/SendVenue.json");
    let value = round_trip::<SendVenue>(source);
    assert_eq!(<SendVenue as paperplane_client::Method>::NAME, "sendVenue");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_video() {
    let source = include_str!("../generated/methods/SendVideo.json");
    let value = round_trip::<SendVideo>(source);
    assert_eq!(<SendVideo as paperplane_client::Method>::NAME, "sendVideo");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_video_note() {
    let source = include_str!("../generated/methods/SendVideoNote.json");
    let value = round_trip::<SendVideoNote>(source);
    assert_eq!(
        <SendVideoNote as paperplane_client::Method>::NAME,
        "sendVideoNote"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_voice() {
    let source = include_str!("../generated/methods/SendVoice.json");
    let value = round_trip::<SendVoice>(source);
    assert_eq!(<SendVoice as paperplane_client::Method>::NAME, "sendVoice");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_send_widget() {
    let source = include_str!("../generated/methods/SendWidget.json");
    let value = round_trip::<SendWidget>(source);
    assert_eq!(
        <SendWidget as paperplane_client::Method>::NAME,
        "sendWidget"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_business_account_bio() {
    let source = include_str!("../generated/methods/SetBusinessAccountBio.json");
    let value = round_trip::<SetBusinessAccountBio>(source);
    assert_eq!(
        <SetBusinessAccountBio as paperplane_client::Method>::NAME,
        "setBusinessAccountBio"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_business_account_gift_settings() {
    let source = include_str!("../generated/methods/SetBusinessAccountGiftSettings.json");
    let value = round_trip::<SetBusinessAccountGiftSettings>(source);
    assert_eq!(
        <SetBusinessAccountGiftSettings as paperplane_client::Method>::NAME,
        "setBusinessAccountGiftSettings"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_business_account_name() {
    let source = include_str!("../generated/methods/SetBusinessAccountName.json");
    let value = round_trip::<SetBusinessAccountName>(source);
    assert_eq!(
        <SetBusinessAccountName as paperplane_client::Method>::NAME,
        "setBusinessAccountName"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_business_account_profile_photo() {
    let source = include_str!("../generated/methods/SetBusinessAccountProfilePhoto.json");
    let value = round_trip::<SetBusinessAccountProfilePhoto>(source);
    assert_eq!(
        <SetBusinessAccountProfilePhoto as paperplane_client::Method>::NAME,
        "setBusinessAccountProfilePhoto"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_business_account_username() {
    let source = include_str!("../generated/methods/SetBusinessAccountUsername.json");
    let value = round_trip::<SetBusinessAccountUsername>(source);
    assert_eq!(
        <SetBusinessAccountUsername as paperplane_client::Method>::NAME,
        "setBusinessAccountUsername"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_chat_administrator_custom_title() {
    let source = include_str!("../generated/methods/SetChatAdministratorCustomTitle.json");
    let value = round_trip::<SetChatAdministratorCustomTitle>(source);
    assert_eq!(
        <SetChatAdministratorCustomTitle as paperplane_client::Method>::NAME,
        "setChatAdministratorCustomTitle"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_chat_description() {
    let source = include_str!("../generated/methods/SetChatDescription.json");
    let value = round_trip::<SetChatDescription>(source);
    assert_eq!(
        <SetChatDescription as paperplane_client::Method>::NAME,
        "setChatDescription"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_chat_member_tag() {
    let source = include_str!("../generated/methods/SetChatMemberTag.json");
    let value = round_trip::<SetChatMemberTag>(source);
    assert_eq!(
        <SetChatMemberTag as paperplane_client::Method>::NAME,
        "setChatMemberTag"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_chat_menu_button() {
    let source = include_str!("../generated/methods/SetChatMenuButton.json");
    let value = round_trip::<SetChatMenuButton>(source);
    assert_eq!(
        <SetChatMenuButton as paperplane_client::Method>::NAME,
        "setChatMenuButton"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_chat_permissions() {
    let source = include_str!("../generated/methods/SetChatPermissions.json");
    let value = round_trip::<SetChatPermissions>(source);
    assert_eq!(
        <SetChatPermissions as paperplane_client::Method>::NAME,
        "setChatPermissions"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_chat_photo() {
    let source = include_str!("../generated/methods/SetChatPhoto.json");
    let value = round_trip::<SetChatPhoto>(source);
    assert_eq!(
        <SetChatPhoto as paperplane_client::Method>::NAME,
        "setChatPhoto"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_chat_sticker_set() {
    let source = include_str!("../generated/methods/SetChatStickerSet.json");
    let value = round_trip::<SetChatStickerSet>(source);
    assert_eq!(
        <SetChatStickerSet as paperplane_client::Method>::NAME,
        "setChatStickerSet"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_chat_title() {
    let source = include_str!("../generated/methods/SetChatTitle.json");
    let value = round_trip::<SetChatTitle>(source);
    assert_eq!(
        <SetChatTitle as paperplane_client::Method>::NAME,
        "setChatTitle"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_custom_emoji_sticker_set_thumbnail() {
    let source = include_str!("../generated/methods/SetCustomEmojiStickerSetThumbnail.json");
    let value = round_trip::<SetCustomEmojiStickerSetThumbnail>(source);
    assert_eq!(
        <SetCustomEmojiStickerSetThumbnail as paperplane_client::Method>::NAME,
        "setCustomEmojiStickerSetThumbnail"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_game_score() {
    let source = include_str!("../generated/methods/SetGameScore.json");
    let value = round_trip::<SetGameScore>(source);
    assert_eq!(
        <SetGameScore as paperplane_client::Method>::NAME,
        "setGameScore"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_managed_bot_access_settings() {
    let source = include_str!("../generated/methods/SetManagedBotAccessSettings.json");
    let value = round_trip::<SetManagedBotAccessSettings>(source);
    assert_eq!(
        <SetManagedBotAccessSettings as paperplane_client::Method>::NAME,
        "setManagedBotAccessSettings"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_message_reaction() {
    let source = include_str!("../generated/methods/SetMessageReaction.json");
    let value = round_trip::<SetMessageReaction>(source);
    assert_eq!(
        <SetMessageReaction as paperplane_client::Method>::NAME,
        "setMessageReaction"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_my_commands() {
    let source = include_str!("../generated/methods/SetMyCommands.json");
    let value = round_trip::<SetMyCommands>(source);
    assert_eq!(
        <SetMyCommands as paperplane_client::Method>::NAME,
        "setMyCommands"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_my_default_administrator_rights() {
    let source = include_str!("../generated/methods/SetMyDefaultAdministratorRights.json");
    let value = round_trip::<SetMyDefaultAdministratorRights>(source);
    assert_eq!(
        <SetMyDefaultAdministratorRights as paperplane_client::Method>::NAME,
        "setMyDefaultAdministratorRights"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_my_description() {
    let source = include_str!("../generated/methods/SetMyDescription.json");
    let value = round_trip::<SetMyDescription>(source);
    assert_eq!(
        <SetMyDescription as paperplane_client::Method>::NAME,
        "setMyDescription"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_my_name() {
    let source = include_str!("../generated/methods/SetMyName.json");
    let value = round_trip::<SetMyName>(source);
    assert_eq!(<SetMyName as paperplane_client::Method>::NAME, "setMyName");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_my_profile_photo() {
    let source = include_str!("../generated/methods/SetMyProfilePhoto.json");
    let value = round_trip::<SetMyProfilePhoto>(source);
    assert_eq!(
        <SetMyProfilePhoto as paperplane_client::Method>::NAME,
        "setMyProfilePhoto"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_my_settings() {
    let source = include_str!("../generated/methods/SetMySettings.json");
    let value = round_trip::<SetMySettings>(source);
    assert_eq!(
        <SetMySettings as paperplane_client::Method>::NAME,
        "setMySettings"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_my_short_description() {
    let source = include_str!("../generated/methods/SetMyShortDescription.json");
    let value = round_trip::<SetMyShortDescription>(source);
    assert_eq!(
        <SetMyShortDescription as paperplane_client::Method>::NAME,
        "setMyShortDescription"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_passport_data_errors() {
    let source = include_str!("../generated/methods/SetPassportDataErrors.json");
    let value = round_trip::<SetPassportDataErrors>(source);
    assert_eq!(
        <SetPassportDataErrors as paperplane_client::Method>::NAME,
        "setPassportDataErrors"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_sticker_emoji_list() {
    let source = include_str!("../generated/methods/SetStickerEmojiList.json");
    let value = round_trip::<SetStickerEmojiList>(source);
    assert_eq!(
        <SetStickerEmojiList as paperplane_client::Method>::NAME,
        "setStickerEmojiList"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_sticker_keywords() {
    let source = include_str!("../generated/methods/SetStickerKeywords.json");
    let value = round_trip::<SetStickerKeywords>(source);
    assert_eq!(
        <SetStickerKeywords as paperplane_client::Method>::NAME,
        "setStickerKeywords"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_sticker_mask_position() {
    let source = include_str!("../generated/methods/SetStickerMaskPosition.json");
    let value = round_trip::<SetStickerMaskPosition>(source);
    assert_eq!(
        <SetStickerMaskPosition as paperplane_client::Method>::NAME,
        "setStickerMaskPosition"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_sticker_position_in_set() {
    let source = include_str!("../generated/methods/SetStickerPositionInSet.json");
    let value = round_trip::<SetStickerPositionInSet>(source);
    assert_eq!(
        <SetStickerPositionInSet as paperplane_client::Method>::NAME,
        "setStickerPositionInSet"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_sticker_set_thumbnail() {
    let source = include_str!("../generated/methods/SetStickerSetThumbnail.json");
    let value = round_trip::<SetStickerSetThumbnail>(source);
    assert_eq!(
        <SetStickerSetThumbnail as paperplane_client::Method>::NAME,
        "setStickerSetThumbnail"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_sticker_set_title() {
    let source = include_str!("../generated/methods/SetStickerSetTitle.json");
    let value = round_trip::<SetStickerSetTitle>(source);
    assert_eq!(
        <SetStickerSetTitle as paperplane_client::Method>::NAME,
        "setStickerSetTitle"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_user_emoji_status() {
    let source = include_str!("../generated/methods/SetUserEmojiStatus.json");
    let value = round_trip::<SetUserEmojiStatus>(source);
    assert_eq!(
        <SetUserEmojiStatus as paperplane_client::Method>::NAME,
        "setUserEmojiStatus"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_set_webhook() {
    let source = include_str!("../generated/methods/SetWebhook.json");
    let value = round_trip::<SetWebhook>(source);
    assert_eq!(
        <SetWebhook as paperplane_client::Method>::NAME,
        "setWebhook"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_stop_message_live_location() {
    let source = include_str!("../generated/methods/StopMessageLiveLocation.json");
    let value = round_trip::<StopMessageLiveLocation>(source);
    assert_eq!(
        <StopMessageLiveLocation as paperplane_client::Method>::NAME,
        "stopMessageLiveLocation"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_stop_poll() {
    let source = include_str!("../generated/methods/StopPoll.json");
    let value = round_trip::<StopPoll>(source);
    assert_eq!(<StopPoll as paperplane_client::Method>::NAME, "stopPoll");
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_transfer_business_account_stars() {
    let source = include_str!("../generated/methods/TransferBusinessAccountStars.json");
    let value = round_trip::<TransferBusinessAccountStars>(source);
    assert_eq!(
        <TransferBusinessAccountStars as paperplane_client::Method>::NAME,
        "transferBusinessAccountStars"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_transfer_gift() {
    let source = include_str!("../generated/methods/TransferGift.json");
    let value = round_trip::<TransferGift>(source);
    assert_eq!(
        <TransferGift as paperplane_client::Method>::NAME,
        "transferGift"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_unban_chat_member() {
    let source = include_str!("../generated/methods/UnbanChatMember.json");
    let value = round_trip::<UnbanChatMember>(source);
    assert_eq!(
        <UnbanChatMember as paperplane_client::Method>::NAME,
        "unbanChatMember"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_unban_chat_sender_chat() {
    let source = include_str!("../generated/methods/UnbanChatSenderChat.json");
    let value = round_trip::<UnbanChatSenderChat>(source);
    assert_eq!(
        <UnbanChatSenderChat as paperplane_client::Method>::NAME,
        "unbanChatSenderChat"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_unhide_general_forum_topic() {
    let source = include_str!("../generated/methods/UnhideGeneralForumTopic.json");
    let value = round_trip::<UnhideGeneralForumTopic>(source);
    assert_eq!(
        <UnhideGeneralForumTopic as paperplane_client::Method>::NAME,
        "unhideGeneralForumTopic"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_unpin_all_chat_messages() {
    let source = include_str!("../generated/methods/UnpinAllChatMessages.json");
    let value = round_trip::<UnpinAllChatMessages>(source);
    assert_eq!(
        <UnpinAllChatMessages as paperplane_client::Method>::NAME,
        "unpinAllChatMessages"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_unpin_all_forum_topic_messages() {
    let source = include_str!("../generated/methods/UnpinAllForumTopicMessages.json");
    let value = round_trip::<UnpinAllForumTopicMessages>(source);
    assert_eq!(
        <UnpinAllForumTopicMessages as paperplane_client::Method>::NAME,
        "unpinAllForumTopicMessages"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_unpin_all_general_forum_topic_messages() {
    let source = include_str!("../generated/methods/UnpinAllGeneralForumTopicMessages.json");
    let value = round_trip::<UnpinAllGeneralForumTopicMessages>(source);
    assert_eq!(
        <UnpinAllGeneralForumTopicMessages as paperplane_client::Method>::NAME,
        "unpinAllGeneralForumTopicMessages"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_unpin_chat_message() {
    let source = include_str!("../generated/methods/UnpinChatMessage.json");
    let value = round_trip::<UnpinChatMessage>(source);
    assert_eq!(
        <UnpinChatMessage as paperplane_client::Method>::NAME,
        "unpinChatMessage"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_upgrade_gift() {
    let source = include_str!("../generated/methods/UpgradeGift.json");
    let value = round_trip::<UpgradeGift>(source);
    assert_eq!(
        <UpgradeGift as paperplane_client::Method>::NAME,
        "upgradeGift"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_upload_sticker_file() {
    let source = include_str!("../generated/methods/UploadStickerFile.json");
    let value = round_trip::<UploadStickerFile>(source);
    assert_eq!(
        <UploadStickerFile as paperplane_client::Method>::NAME,
        "uploadStickerFile"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_verify_chat() {
    let source = include_str!("../generated/methods/VerifyChat.json");
    let value = round_trip::<VerifyChat>(source);
    assert_eq!(
        <VerifyChat as paperplane_client::Method>::NAME,
        "verifyChat"
    );
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_methods_verify_user() {
    let source = include_str!("../generated/methods/VerifyUser.json");
    let value = round_trip::<VerifyUser>(source);
    assert_eq!(
        <VerifyUser as paperplane_client::Method>::NAME,
        "verifyUser"
    );
    preserves_keys(&value, source);
}
