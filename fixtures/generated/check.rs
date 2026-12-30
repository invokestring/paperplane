#[test]
fn fixture_enums_generated_future_answer_chat_join_request_query_result() {
    let source =
        include_str!("../enums/generated/future_answer_chat_join_request_query_result.json");
    let value = round_trip::<AnswerChatJoinRequestQueryResult>(source);
    assert!(matches!(
        &value,
        AnswerChatJoinRequestQueryResult::Unknown(_)
    ));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_bot_subscription_updated_state() {
    let source = include_str!("../enums/generated/future_bot_subscription_updated_state.json");
    let value = round_trip::<BotSubscriptionUpdatedState>(source);
    assert!(matches!(&value, BotSubscriptionUpdatedState::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_callback_query_mode() {
    let source = include_str!("../enums/generated/future_callback_query_mode.json");
    let value = round_trip::<CallbackQueryMode>(source);
    assert!(matches!(&value, CallbackQueryMode::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_chat_action() {
    let source = include_str!("../enums/generated/future_chat_action.json");
    let value = round_trip::<ChatAction>(source);
    assert!(matches!(&value, ChatAction::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_chat_type() {
    let source = include_str!("../enums/generated/future_chat_type.json");
    let value = round_trip::<ChatType>(source);
    assert!(matches!(&value, ChatType::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_inline_keyboard_button_style() {
    let source = include_str!("../enums/generated/future_inline_keyboard_button_style.json");
    let value = round_trip::<InlineKeyboardButtonStyle>(source);
    assert!(matches!(&value, InlineKeyboardButtonStyle::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_inline_query_chat_type() {
    let source = include_str!("../enums/generated/future_inline_query_chat_type.json");
    let value = round_trip::<InlineQueryChatType>(source);
    assert!(matches!(&value, InlineQueryChatType::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_inline_query_result_document_mime_type() {
    let source =
        include_str!("../enums/generated/future_inline_query_result_document_mime_type.json");
    let value = round_trip::<InlineQueryResultDocumentMimeType>(source);
    assert!(matches!(
        &value,
        InlineQueryResultDocumentMimeType::Unknown(_)
    ));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_inline_query_result_gif_thumbnail_mime_type() {
    let source =
        include_str!("../enums/generated/future_inline_query_result_gif_thumbnail_mime_type.json");
    let value = round_trip::<InlineQueryResultGifThumbnailMimeType>(source);
    assert!(matches!(
        &value,
        InlineQueryResultGifThumbnailMimeType::Unknown(_)
    ));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_input_rich_block_buttons_align() {
    let source = include_str!("../enums/generated/future_input_rich_block_buttons_align.json");
    let value = round_trip::<InputRichBlockButtonsAlign>(source);
    assert!(matches!(&value, InputRichBlockButtonsAlign::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_input_rich_block_list_item_type() {
    let source = include_str!("../enums/generated/future_input_rich_block_list_item_type.json");
    let value = round_trip::<InputRichBlockListItemType>(source);
    assert!(matches!(&value, InputRichBlockListItemType::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_input_sticker_format() {
    let source = include_str!("../enums/generated/future_input_sticker_format.json");
    let value = round_trip::<InputStickerFormat>(source);
    assert!(matches!(&value, InputStickerFormat::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_message_entity_type() {
    let source = include_str!("../enums/generated/future_message_entity_type.json");
    let value = round_trip::<MessageEntityType>(source);
    assert!(matches!(&value, MessageEntityType::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_parse_mode() {
    let source = include_str!("../enums/generated/future_parse_mode.json");
    let value = round_trip::<ParseMode>(source);
    assert!(matches!(&value, ParseMode::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_poll_type() {
    let source = include_str!("../enums/generated/future_poll_type.json");
    let value = round_trip::<PollType>(source);
    assert!(matches!(&value, PollType::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_reaction_type_emoji_emoji() {
    let source = include_str!("../enums/generated/future_reaction_type_emoji_emoji.json");
    let value = round_trip::<ReactionTypeEmojiEmoji>(source);
    assert!(matches!(&value, ReactionTypeEmojiEmoji::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_rich_block_table_cell_valign() {
    let source = include_str!("../enums/generated/future_rich_block_table_cell_valign.json");
    let value = round_trip::<RichBlockTableCellValign>(source);
    assert!(matches!(&value, RichBlockTableCellValign::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_rich_message_button_style() {
    let source = include_str!("../enums/generated/future_rich_message_button_style.json");
    let value = round_trip::<RichMessageButtonStyle>(source);
    assert!(matches!(&value, RichMessageButtonStyle::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_send_dice_emoji() {
    let source = include_str!("../enums/generated/future_send_dice_emoji.json");
    let value = round_trip::<SendDiceEmoji>(source);
    assert!(matches!(&value, SendDiceEmoji::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_sticker_type() {
    let source = include_str!("../enums/generated/future_sticker_type.json");
    let value = round_trip::<StickerType>(source);
    assert!(matches!(&value, StickerType::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_suggested_post_info_state() {
    let source = include_str!("../enums/generated/future_suggested_post_info_state.json");
    let value = round_trip::<SuggestedPostInfoState>(source);
    assert!(matches!(&value, SuggestedPostInfoState::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_suggested_post_paid_currency() {
    let source = include_str!("../enums/generated/future_suggested_post_paid_currency.json");
    let value = round_trip::<SuggestedPostPaidCurrency>(source);
    assert!(matches!(&value, SuggestedPostPaidCurrency::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_suggested_post_refunded_reason() {
    let source = include_str!("../enums/generated/future_suggested_post_refunded_reason.json");
    let value = round_trip::<SuggestedPostRefundedReason>(source);
    assert!(matches!(&value, SuggestedPostRefundedReason::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_transaction_partner_user_transaction_type() {
    let source =
        include_str!("../enums/generated/future_transaction_partner_user_transaction_type.json");
    let value = round_trip::<TransactionPartnerUserTransactionType>(source);
    assert!(matches!(
        &value,
        TransactionPartnerUserTransactionType::Unknown(_)
    ));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_unique_gift_info_origin() {
    let source = include_str!("../enums/generated/future_unique_gift_info_origin.json");
    let value = round_trip::<UniqueGiftInfoOrigin>(source);
    assert!(matches!(&value, UniqueGiftInfoOrigin::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_enums_generated_future_unique_gift_model_rarity() {
    let source = include_str!("../enums/generated/future_unique_gift_model_rarity.json");
    let value = round_trip::<UniqueGiftModelRarity>(source);
    assert!(matches!(&value, UniqueGiftModelRarity::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_generated_types_accepted_gift_types() {
    let source = include_str!("../generated/types/AcceptedGiftTypes.json");
    let value = round_trip::<AcceptedGiftTypes>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_affiliate_info() {
    let source = include_str!("../generated/types/AffiliateInfo.json");
    let value = round_trip::<AffiliateInfo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_animation() {
    let source = include_str!("../generated/types/Animation.json");
    let value = round_trip::<Animation>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_area_position() {
    let source = include_str!("../generated/types/AreaPosition.json");
    let value = round_trip::<AreaPosition>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_audio() {
    let source = include_str!("../generated/types/Audio.json");
    let value = round_trip::<Audio>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_background_fill() {
    let source = include_str!("../generated/types/BackgroundFill.json");
    let value = round_trip::<BackgroundFill>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_background_fill_freeform_gradient() {
    let source = include_str!("../generated/types/BackgroundFillFreeformGradient.json");
    let value = round_trip::<BackgroundFillFreeformGradient>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_background_fill_gradient() {
    let source = include_str!("../generated/types/BackgroundFillGradient.json");
    let value = round_trip::<BackgroundFillGradient>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_background_fill_solid() {
    let source = include_str!("../generated/types/BackgroundFillSolid.json");
    let value = round_trip::<BackgroundFillSolid>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_background_type() {
    let source = include_str!("../generated/types/BackgroundType.json");
    let value = round_trip::<BackgroundType>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_background_type_chat_theme() {
    let source = include_str!("../generated/types/BackgroundTypeChatTheme.json");
    let value = round_trip::<BackgroundTypeChatTheme>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_background_type_fill() {
    let source = include_str!("../generated/types/BackgroundTypeFill.json");
    let value = round_trip::<BackgroundTypeFill>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_background_type_pattern() {
    let source = include_str!("../generated/types/BackgroundTypePattern.json");
    let value = round_trip::<BackgroundTypePattern>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_background_type_wallpaper() {
    let source = include_str!("../generated/types/BackgroundTypeWallpaper.json");
    let value = round_trip::<BackgroundTypeWallpaper>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_birthdate() {
    let source = include_str!("../generated/types/Birthdate.json");
    let value = round_trip::<Birthdate>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_bot_access_settings() {
    let source = include_str!("../generated/types/BotAccessSettings.json");
    let value = round_trip::<BotAccessSettings>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_bot_command() {
    let source = include_str!("../generated/types/BotCommand.json");
    let value = round_trip::<BotCommand>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_bot_command_scope() {
    let source = include_str!("../generated/types/BotCommandScope.json");
    let value = round_trip::<BotCommandScope>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_bot_command_scope_all_chat_administrators() {
    let source = include_str!("../generated/types/BotCommandScopeAllChatAdministrators.json");
    let value = round_trip::<BotCommandScopeAllChatAdministrators>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_bot_command_scope_all_group_chats() {
    let source = include_str!("../generated/types/BotCommandScopeAllGroupChats.json");
    let value = round_trip::<BotCommandScopeAllGroupChats>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_bot_command_scope_all_private_chats() {
    let source = include_str!("../generated/types/BotCommandScopeAllPrivateChats.json");
    let value = round_trip::<BotCommandScopeAllPrivateChats>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_bot_command_scope_chat() {
    let source = include_str!("../generated/types/BotCommandScopeChat.json");
    let value = round_trip::<BotCommandScopeChat>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_bot_command_scope_chat_administrators() {
    let source = include_str!("../generated/types/BotCommandScopeChatAdministrators.json");
    let value = round_trip::<BotCommandScopeChatAdministrators>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_bot_command_scope_chat_member() {
    let source = include_str!("../generated/types/BotCommandScopeChatMember.json");
    let value = round_trip::<BotCommandScopeChatMember>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_bot_command_scope_default() {
    let source = include_str!("../generated/types/BotCommandScopeDefault.json");
    let value = round_trip::<BotCommandScopeDefault>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_bot_description() {
    let source = include_str!("../generated/types/BotDescription.json");
    let value = round_trip::<BotDescription>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_bot_full_info() {
    let source = include_str!("../generated/types/BotFullInfo.json");
    let value = round_trip::<BotFullInfo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_bot_name() {
    let source = include_str!("../generated/types/BotName.json");
    let value = round_trip::<BotName>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_bot_short_description() {
    let source = include_str!("../generated/types/BotShortDescription.json");
    let value = round_trip::<BotShortDescription>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_bot_subscription_updated() {
    let source = include_str!("../generated/types/BotSubscriptionUpdated.json");
    let value = round_trip::<BotSubscriptionUpdated>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_business_bot_rights() {
    let source = include_str!("../generated/types/BusinessBotRights.json");
    let value = round_trip::<BusinessBotRights>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_business_connection() {
    let source = include_str!("../generated/types/BusinessConnection.json");
    let value = round_trip::<BusinessConnection>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_business_intro() {
    let source = include_str!("../generated/types/BusinessIntro.json");
    let value = round_trip::<BusinessIntro>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_business_location() {
    let source = include_str!("../generated/types/BusinessLocation.json");
    let value = round_trip::<BusinessLocation>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_business_messages_deleted() {
    let source = include_str!("../generated/types/BusinessMessagesDeleted.json");
    let value = round_trip::<BusinessMessagesDeleted>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_business_opening_hours() {
    let source = include_str!("../generated/types/BusinessOpeningHours.json");
    let value = round_trip::<BusinessOpeningHours>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_business_opening_hours_interval() {
    let source = include_str!("../generated/types/BusinessOpeningHoursInterval.json");
    let value = round_trip::<BusinessOpeningHoursInterval>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_callback_game() {
    let source = include_str!("../generated/types/CallbackGame.json");
    let value = round_trip::<CallbackGame>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_callback_query() {
    let source = include_str!("../generated/types/CallbackQuery.json");
    let value = round_trip::<CallbackQuery>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat() {
    let source = include_str!("../generated/types/Chat.json");
    let value = round_trip::<Chat>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_administrator_rights() {
    let source = include_str!("../generated/types/ChatAdministratorRights.json");
    let value = round_trip::<ChatAdministratorRights>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_background() {
    let source = include_str!("../generated/types/ChatBackground.json");
    let value = round_trip::<ChatBackground>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_boost() {
    let source = include_str!("../generated/types/ChatBoost.json");
    let value = round_trip::<ChatBoost>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_boost_added() {
    let source = include_str!("../generated/types/ChatBoostAdded.json");
    let value = round_trip::<ChatBoostAdded>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_boost_removed() {
    let source = include_str!("../generated/types/ChatBoostRemoved.json");
    let value = round_trip::<ChatBoostRemoved>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_boost_source() {
    let source = include_str!("../generated/types/ChatBoostSource.json");
    let value = round_trip::<ChatBoostSource>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_boost_source_gift_code() {
    let source = include_str!("../generated/types/ChatBoostSourceGiftCode.json");
    let value = round_trip::<ChatBoostSourceGiftCode>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_boost_source_giveaway() {
    let source = include_str!("../generated/types/ChatBoostSourceGiveaway.json");
    let value = round_trip::<ChatBoostSourceGiveaway>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_boost_source_premium() {
    let source = include_str!("../generated/types/ChatBoostSourcePremium.json");
    let value = round_trip::<ChatBoostSourcePremium>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_boost_updated() {
    let source = include_str!("../generated/types/ChatBoostUpdated.json");
    let value = round_trip::<ChatBoostUpdated>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_full_info() {
    let source = include_str!("../generated/types/ChatFullInfo.json");
    let value = round_trip::<ChatFullInfo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_invite_link() {
    let source = include_str!("../generated/types/ChatInviteLink.json");
    let value = round_trip::<ChatInviteLink>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_join_request() {
    let source = include_str!("../generated/types/ChatJoinRequest.json");
    let value = round_trip::<ChatJoinRequest>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_location() {
    let source = include_str!("../generated/types/ChatLocation.json");
    let value = round_trip::<ChatLocation>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_member() {
    let source = include_str!("../generated/types/ChatMember.json");
    let value = round_trip::<ChatMember>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_member_administrator() {
    let source = include_str!("../generated/types/ChatMemberAdministrator.json");
    let value = round_trip::<ChatMemberAdministrator>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_member_banned() {
    let source = include_str!("../generated/types/ChatMemberBanned.json");
    let value = round_trip::<ChatMemberBanned>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_member_left() {
    let source = include_str!("../generated/types/ChatMemberLeft.json");
    let value = round_trip::<ChatMemberLeft>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_member_member() {
    let source = include_str!("../generated/types/ChatMemberMember.json");
    let value = round_trip::<ChatMemberMember>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_member_owner() {
    let source = include_str!("../generated/types/ChatMemberOwner.json");
    let value = round_trip::<ChatMemberOwner>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_member_restricted() {
    let source = include_str!("../generated/types/ChatMemberRestricted.json");
    let value = round_trip::<ChatMemberRestricted>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_member_updated() {
    let source = include_str!("../generated/types/ChatMemberUpdated.json");
    let value = round_trip::<ChatMemberUpdated>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_owner_changed() {
    let source = include_str!("../generated/types/ChatOwnerChanged.json");
    let value = round_trip::<ChatOwnerChanged>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_owner_left() {
    let source = include_str!("../generated/types/ChatOwnerLeft.json");
    let value = round_trip::<ChatOwnerLeft>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_permissions() {
    let source = include_str!("../generated/types/ChatPermissions.json");
    let value = round_trip::<ChatPermissions>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_photo() {
    let source = include_str!("../generated/types/ChatPhoto.json");
    let value = round_trip::<ChatPhoto>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_share_theme() {
    let source = include_str!("../generated/types/ChatShareTheme.json");
    let value = round_trip::<ChatShareTheme>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_share_theme_backdrop() {
    let source = include_str!("../generated/types/ChatShareThemeBackdrop.json");
    let value = round_trip::<ChatShareThemeBackdrop>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_share_theme_backdrops() {
    let source = include_str!("../generated/types/ChatShareThemeBackdrops.json");
    let value = round_trip::<ChatShareThemeBackdrops>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_share_theme_emoji() {
    let source = include_str!("../generated/types/ChatShareThemeEmoji.json");
    let value = round_trip::<ChatShareThemeEmoji>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_share_theme_unique_gift() {
    let source = include_str!("../generated/types/ChatShareThemeUniqueGift.json");
    let value = round_trip::<ChatShareThemeUniqueGift>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chat_shared() {
    let source = include_str!("../generated/types/ChatShared.json");
    let value = round_trip::<ChatShared>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_checklist() {
    let source = include_str!("../generated/types/Checklist.json");
    let value = round_trip::<Checklist>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_checklist_task() {
    let source = include_str!("../generated/types/ChecklistTask.json");
    let value = round_trip::<ChecklistTask>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_checklist_tasks_added() {
    let source = include_str!("../generated/types/ChecklistTasksAdded.json");
    let value = round_trip::<ChecklistTasksAdded>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_checklist_tasks_done() {
    let source = include_str!("../generated/types/ChecklistTasksDone.json");
    let value = round_trip::<ChecklistTasksDone>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_chosen_inline_result() {
    let source = include_str!("../generated/types/ChosenInlineResult.json");
    let value = round_trip::<ChosenInlineResult>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_community() {
    let source = include_str!("../generated/types/Community.json");
    let value = round_trip::<Community>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_community_chat_added() {
    let source = include_str!("../generated/types/CommunityChatAdded.json");
    let value = round_trip::<CommunityChatAdded>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_community_chat_joined() {
    let source = include_str!("../generated/types/CommunityChatJoined.json");
    let value = round_trip::<CommunityChatJoined>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_community_chat_removed() {
    let source = include_str!("../generated/types/CommunityChatRemoved.json");
    let value = round_trip::<CommunityChatRemoved>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_contact() {
    let source = include_str!("../generated/types/Contact.json");
    let value = round_trip::<Contact>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_copy_text_button() {
    let source = include_str!("../generated/types/CopyTextButton.json");
    let value = round_trip::<CopyTextButton>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_dice() {
    let source = include_str!("../generated/types/Dice.json");
    let value = round_trip::<Dice>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_direct_message_price_changed() {
    let source = include_str!("../generated/types/DirectMessagePriceChanged.json");
    let value = round_trip::<DirectMessagePriceChanged>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_direct_messages_topic() {
    let source = include_str!("../generated/types/DirectMessagesTopic.json");
    let value = round_trip::<DirectMessagesTopic>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_disabled_button() {
    let source = include_str!("../generated/types/DisabledButton.json");
    let value = round_trip::<DisabledButton>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_document() {
    let source = include_str!("../generated/types/Document.json");
    let value = round_trip::<Document>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_emoji_type() {
    let source = include_str!("../generated/types/EmojiType.json");
    let value = round_trip::<EmojiType>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_emoji_type_custom_emoji() {
    let source = include_str!("../generated/types/EmojiTypeCustomEmoji.json");
    let value = round_trip::<EmojiTypeCustomEmoji>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_emoji_type_emoji() {
    let source = include_str!("../generated/types/EmojiTypeEmoji.json");
    let value = round_trip::<EmojiTypeEmoji>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_encrypted_credentials() {
    let source = include_str!("../generated/types/EncryptedCredentials.json");
    let value = round_trip::<EncryptedCredentials>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_encrypted_passport_element() {
    let source = include_str!("../generated/types/EncryptedPassportElement.json");
    let value = round_trip::<EncryptedPassportElement>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_ephemeral_message_parameters() {
    let source = include_str!("../generated/types/EphemeralMessageParameters.json");
    let value = round_trip::<EphemeralMessageParameters>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_external_reply_info() {
    let source = include_str!("../generated/types/ExternalReplyInfo.json");
    let value = round_trip::<ExternalReplyInfo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_file() {
    let source = include_str!("../generated/types/File.json");
    let value = round_trip::<File>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_force_reply() {
    let source = include_str!("../generated/types/ForceReply.json");
    let value = round_trip::<ForceReply>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_forum_topic() {
    let source = include_str!("../generated/types/ForumTopic.json");
    let value = round_trip::<ForumTopic>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_forum_topic_closed() {
    let source = include_str!("../generated/types/ForumTopicClosed.json");
    let value = round_trip::<ForumTopicClosed>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_forum_topic_created() {
    let source = include_str!("../generated/types/ForumTopicCreated.json");
    let value = round_trip::<ForumTopicCreated>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_forum_topic_edited() {
    let source = include_str!("../generated/types/ForumTopicEdited.json");
    let value = round_trip::<ForumTopicEdited>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_forum_topic_reopened() {
    let source = include_str!("../generated/types/ForumTopicReopened.json");
    let value = round_trip::<ForumTopicReopened>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_game() {
    let source = include_str!("../generated/types/Game.json");
    let value = round_trip::<Game>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_game_high_score() {
    let source = include_str!("../generated/types/GameHighScore.json");
    let value = round_trip::<GameHighScore>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_general_forum_topic_hidden() {
    let source = include_str!("../generated/types/GeneralForumTopicHidden.json");
    let value = round_trip::<GeneralForumTopicHidden>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_general_forum_topic_unhidden() {
    let source = include_str!("../generated/types/GeneralForumTopicUnhidden.json");
    let value = round_trip::<GeneralForumTopicUnhidden>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_gift() {
    let source = include_str!("../generated/types/Gift.json");
    let value = round_trip::<Gift>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_gift_background() {
    let source = include_str!("../generated/types/GiftBackground.json");
    let value = round_trip::<GiftBackground>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_gift_info() {
    let source = include_str!("../generated/types/GiftInfo.json");
    let value = round_trip::<GiftInfo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_gifts() {
    let source = include_str!("../generated/types/Gifts.json");
    let value = round_trip::<Gifts>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_giveaway() {
    let source = include_str!("../generated/types/Giveaway.json");
    let value = round_trip::<Giveaway>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_giveaway_completed() {
    let source = include_str!("../generated/types/GiveawayCompleted.json");
    let value = round_trip::<GiveawayCompleted>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_giveaway_created() {
    let source = include_str!("../generated/types/GiveawayCreated.json");
    let value = round_trip::<GiveawayCreated>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_giveaway_winners() {
    let source = include_str!("../generated/types/GiveawayWinners.json");
    let value = round_trip::<GiveawayWinners>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inaccessible_message() {
    let source = include_str!("../generated/types/InaccessibleMessage.json");
    let value = round_trip::<InaccessibleMessage>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_keyboard_button() {
    let source = include_str!("../generated/types/InlineKeyboardButton.json");
    let value = round_trip::<InlineKeyboardButton>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_keyboard_markup() {
    let source = include_str!("../generated/types/InlineKeyboardMarkup.json");
    let value = round_trip::<InlineKeyboardMarkup>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query() {
    let source = include_str!("../generated/types/InlineQuery.json");
    let value = round_trip::<InlineQuery>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result() {
    let source = include_str!("../generated/types/InlineQueryResult.json");
    let value = round_trip::<InlineQueryResult>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_article() {
    let source = include_str!("../generated/types/InlineQueryResultArticle.json");
    let value = round_trip::<InlineQueryResultArticle>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_audio() {
    let source = include_str!("../generated/types/InlineQueryResultAudio.json");
    let value = round_trip::<InlineQueryResultAudio>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_cached_audio() {
    let source = include_str!("../generated/types/InlineQueryResultCachedAudio.json");
    let value = round_trip::<InlineQueryResultCachedAudio>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_cached_document() {
    let source = include_str!("../generated/types/InlineQueryResultCachedDocument.json");
    let value = round_trip::<InlineQueryResultCachedDocument>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_cached_gif() {
    let source = include_str!("../generated/types/InlineQueryResultCachedGif.json");
    let value = round_trip::<InlineQueryResultCachedGif>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_cached_mpeg4_gif() {
    let source = include_str!("../generated/types/InlineQueryResultCachedMpeg4Gif.json");
    let value = round_trip::<InlineQueryResultCachedMpeg4Gif>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_cached_photo() {
    let source = include_str!("../generated/types/InlineQueryResultCachedPhoto.json");
    let value = round_trip::<InlineQueryResultCachedPhoto>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_cached_sticker() {
    let source = include_str!("../generated/types/InlineQueryResultCachedSticker.json");
    let value = round_trip::<InlineQueryResultCachedSticker>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_cached_video() {
    let source = include_str!("../generated/types/InlineQueryResultCachedVideo.json");
    let value = round_trip::<InlineQueryResultCachedVideo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_cached_voice() {
    let source = include_str!("../generated/types/InlineQueryResultCachedVoice.json");
    let value = round_trip::<InlineQueryResultCachedVoice>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_contact() {
    let source = include_str!("../generated/types/InlineQueryResultContact.json");
    let value = round_trip::<InlineQueryResultContact>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_document() {
    let source = include_str!("../generated/types/InlineQueryResultDocument.json");
    let value = round_trip::<InlineQueryResultDocument>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_game() {
    let source = include_str!("../generated/types/InlineQueryResultGame.json");
    let value = round_trip::<InlineQueryResultGame>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_gif() {
    let source = include_str!("../generated/types/InlineQueryResultGif.json");
    let value = round_trip::<InlineQueryResultGif>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_location() {
    let source = include_str!("../generated/types/InlineQueryResultLocation.json");
    let value = round_trip::<InlineQueryResultLocation>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_mpeg4_gif() {
    let source = include_str!("../generated/types/InlineQueryResultMpeg4Gif.json");
    let value = round_trip::<InlineQueryResultMpeg4Gif>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_photo() {
    let source = include_str!("../generated/types/InlineQueryResultPhoto.json");
    let value = round_trip::<InlineQueryResultPhoto>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_venue() {
    let source = include_str!("../generated/types/InlineQueryResultVenue.json");
    let value = round_trip::<InlineQueryResultVenue>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_video() {
    let source = include_str!("../generated/types/InlineQueryResultVideo.json");
    let value = round_trip::<InlineQueryResultVideo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_result_voice() {
    let source = include_str!("../generated/types/InlineQueryResultVoice.json");
    let value = round_trip::<InlineQueryResultVoice>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_inline_query_results_button() {
    let source = include_str!("../generated/types/InlineQueryResultsButton.json");
    let value = round_trip::<InlineQueryResultsButton>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_checklist() {
    let source = include_str!("../generated/types/InputChecklist.json");
    let value = round_trip::<InputChecklist>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_checklist_task() {
    let source = include_str!("../generated/types/InputChecklistTask.json");
    let value = round_trip::<InputChecklistTask>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_contact_message_content() {
    let source = include_str!("../generated/types/InputContactMessageContent.json");
    let value = round_trip::<InputContactMessageContent>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_file() {
    let source = include_str!("../generated/types/InputFile.json");
    let value = round_trip::<InputFile>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_invoice_message_content() {
    let source = include_str!("../generated/types/InputInvoiceMessageContent.json");
    let value = round_trip::<InputInvoiceMessageContent>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_location_message_content() {
    let source = include_str!("../generated/types/InputLocationMessageContent.json");
    let value = round_trip::<InputLocationMessageContent>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_media() {
    let source = include_str!("../generated/types/InputMedia.json");
    let value = round_trip::<InputMedia>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_media_animation() {
    let source = include_str!("../generated/types/InputMediaAnimation.json");
    let value = round_trip::<InputMediaAnimation>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_media_audio() {
    let source = include_str!("../generated/types/InputMediaAudio.json");
    let value = round_trip::<InputMediaAudio>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_media_document() {
    let source = include_str!("../generated/types/InputMediaDocument.json");
    let value = round_trip::<InputMediaDocument>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_media_link() {
    let source = include_str!("../generated/types/InputMediaLink.json");
    let value = round_trip::<InputMediaLink>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_media_live_photo() {
    let source = include_str!("../generated/types/InputMediaLivePhoto.json");
    let value = round_trip::<InputMediaLivePhoto>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_media_location() {
    let source = include_str!("../generated/types/InputMediaLocation.json");
    let value = round_trip::<InputMediaLocation>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_media_photo() {
    let source = include_str!("../generated/types/InputMediaPhoto.json");
    let value = round_trip::<InputMediaPhoto>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_media_sticker() {
    let source = include_str!("../generated/types/InputMediaSticker.json");
    let value = round_trip::<InputMediaSticker>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_media_venue() {
    let source = include_str!("../generated/types/InputMediaVenue.json");
    let value = round_trip::<InputMediaVenue>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_media_video() {
    let source = include_str!("../generated/types/InputMediaVideo.json");
    let value = round_trip::<InputMediaVideo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_media_voice_note() {
    let source = include_str!("../generated/types/InputMediaVoiceNote.json");
    let value = round_trip::<InputMediaVoiceNote>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_message_content() {
    let source = include_str!("../generated/types/InputMessageContent.json");
    let value = round_trip::<InputMessageContent>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_paid_media() {
    let source = include_str!("../generated/types/InputPaidMedia.json");
    let value = round_trip::<InputPaidMedia>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_paid_media_live_photo() {
    let source = include_str!("../generated/types/InputPaidMediaLivePhoto.json");
    let value = round_trip::<InputPaidMediaLivePhoto>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_paid_media_photo() {
    let source = include_str!("../generated/types/InputPaidMediaPhoto.json");
    let value = round_trip::<InputPaidMediaPhoto>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_paid_media_video() {
    let source = include_str!("../generated/types/InputPaidMediaVideo.json");
    let value = round_trip::<InputPaidMediaVideo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_poll_media() {
    let source = include_str!("../generated/types/InputPollMedia.json");
    let value = round_trip::<InputPollMedia>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_poll_option() {
    let source = include_str!("../generated/types/InputPollOption.json");
    let value = round_trip::<InputPollOption>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_poll_option_media() {
    let source = include_str!("../generated/types/InputPollOptionMedia.json");
    let value = round_trip::<InputPollOptionMedia>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_profile_photo() {
    let source = include_str!("../generated/types/InputProfilePhoto.json");
    let value = round_trip::<InputProfilePhoto>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_profile_photo_animated() {
    let source = include_str!("../generated/types/InputProfilePhotoAnimated.json");
    let value = round_trip::<InputProfilePhotoAnimated>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_profile_photo_static() {
    let source = include_str!("../generated/types/InputProfilePhotoStatic.json");
    let value = round_trip::<InputProfilePhotoStatic>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block() {
    let source = include_str!("../generated/types/InputRichBlock.json");
    let value = round_trip::<InputRichBlock>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_anchor() {
    let source = include_str!("../generated/types/InputRichBlockAnchor.json");
    let value = round_trip::<InputRichBlockAnchor>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_animation() {
    let source = include_str!("../generated/types/InputRichBlockAnimation.json");
    let value = round_trip::<InputRichBlockAnimation>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_audio() {
    let source = include_str!("../generated/types/InputRichBlockAudio.json");
    let value = round_trip::<InputRichBlockAudio>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_block_quotation() {
    let source = include_str!("../generated/types/InputRichBlockBlockQuotation.json");
    let value = round_trip::<InputRichBlockBlockQuotation>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_buttons() {
    let source = include_str!("../generated/types/InputRichBlockButtons.json");
    let value = round_trip::<InputRichBlockButtons>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_collage() {
    let source = include_str!("../generated/types/InputRichBlockCollage.json");
    let value = round_trip::<InputRichBlockCollage>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_details() {
    let source = include_str!("../generated/types/InputRichBlockDetails.json");
    let value = round_trip::<InputRichBlockDetails>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_divider() {
    let source = include_str!("../generated/types/InputRichBlockDivider.json");
    let value = round_trip::<InputRichBlockDivider>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_document() {
    let source = include_str!("../generated/types/InputRichBlockDocument.json");
    let value = round_trip::<InputRichBlockDocument>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_expandable_block_quotation() {
    let source = include_str!("../generated/types/InputRichBlockExpandableBlockQuotation.json");
    let value = round_trip::<InputRichBlockExpandableBlockQuotationWithBlocks>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_footer() {
    let source = include_str!("../generated/types/InputRichBlockFooter.json");
    let value = round_trip::<InputRichBlockFooter>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_list() {
    let source = include_str!("../generated/types/InputRichBlockList.json");
    let value = round_trip::<InputRichBlockList>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_list_item() {
    let source = include_str!("../generated/types/InputRichBlockListItem.json");
    let value = round_trip::<InputRichBlockListItem>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_map() {
    let source = include_str!("../generated/types/InputRichBlockMap.json");
    let value = round_trip::<InputRichBlockMap>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_mathematical_expression() {
    let source = include_str!("../generated/types/InputRichBlockMathematicalExpression.json");
    let value = round_trip::<InputRichBlockMathematicalExpression>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_paragraph() {
    let source = include_str!("../generated/types/InputRichBlockParagraph.json");
    let value = round_trip::<InputRichBlockParagraph>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_photo() {
    let source = include_str!("../generated/types/InputRichBlockPhoto.json");
    let value = round_trip::<InputRichBlockPhoto>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_preformatted() {
    let source = include_str!("../generated/types/InputRichBlockPreformatted.json");
    let value = round_trip::<InputRichBlockPreformatted>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_pull_quotation() {
    let source = include_str!("../generated/types/InputRichBlockPullQuotation.json");
    let value = round_trip::<InputRichBlockPullQuotation>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_section_heading() {
    let source = include_str!("../generated/types/InputRichBlockSectionHeading.json");
    let value = round_trip::<InputRichBlockSectionHeading>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_slideshow() {
    let source = include_str!("../generated/types/InputRichBlockSlideshow.json");
    let value = round_trip::<InputRichBlockSlideshow>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_table() {
    let source = include_str!("../generated/types/InputRichBlockTable.json");
    let value = round_trip::<InputRichBlockTable>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_thinking() {
    let source = include_str!("../generated/types/InputRichBlockThinking.json");
    let value = round_trip::<InputRichBlockThinking>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_video() {
    let source = include_str!("../generated/types/InputRichBlockVideo.json");
    let value = round_trip::<InputRichBlockVideo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_block_voice_note() {
    let source = include_str!("../generated/types/InputRichBlockVoiceNote.json");
    let value = round_trip::<InputRichBlockVoiceNote>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_message() {
    let source = include_str!("../generated/types/InputRichMessage.json");
    let value = round_trip::<InputRichMessage>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_message_content() {
    let source = include_str!("../generated/types/InputRichMessageContent.json");
    let value = round_trip::<InputRichMessageContent>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_rich_message_media() {
    let source = include_str!("../generated/types/InputRichMessageMedia.json");
    let value = round_trip::<InputRichMessageMedia>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_shared_widget_message_content() {
    let source = include_str!("../generated/types/InputSharedWidgetMessageContent.json");
    let value = round_trip::<InputSharedWidgetMessageContent>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_sticker() {
    let source = include_str!("../generated/types/InputSticker.json");
    let value = round_trip::<InputSticker>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_story_content() {
    let source = include_str!("../generated/types/InputStoryContent.json");
    let value = round_trip::<InputStoryContent>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_story_content_photo() {
    let source = include_str!("../generated/types/InputStoryContentPhoto.json");
    let value = round_trip::<InputStoryContentPhoto>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_story_content_video() {
    let source = include_str!("../generated/types/InputStoryContentVideo.json");
    let value = round_trip::<InputStoryContentVideo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_text_message_content() {
    let source = include_str!("../generated/types/InputTextMessageContent.json");
    let value = round_trip::<InputTextMessageContent>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_venue_message_content() {
    let source = include_str!("../generated/types/InputVenueMessageContent.json");
    let value = round_trip::<InputVenueMessageContent>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_input_widget_message_content() {
    let source = include_str!("../generated/types/InputWidgetMessageContent.json");
    let value = round_trip::<InputWidgetMessageContent>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_invoice() {
    let source = include_str!("../generated/types/Invoice.json");
    let value = round_trip::<Invoice>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_keyboard_button() {
    let source = include_str!("../generated/types/KeyboardButton.json");
    let value = round_trip::<KeyboardButton>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_keyboard_button_poll_type() {
    let source = include_str!("../generated/types/KeyboardButtonPollType.json");
    let value = round_trip::<KeyboardButtonPollType>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_keyboard_button_request_chat() {
    let source = include_str!("../generated/types/KeyboardButtonRequestChat.json");
    let value = round_trip::<KeyboardButtonRequestChat>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_keyboard_button_request_managed_bot() {
    let source = include_str!("../generated/types/KeyboardButtonRequestManagedBot.json");
    let value = round_trip::<KeyboardButtonRequestManagedBot>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_keyboard_button_request_users() {
    let source = include_str!("../generated/types/KeyboardButtonRequestUsers.json");
    let value = round_trip::<KeyboardButtonRequestUsers>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_labeled_price() {
    let source = include_str!("../generated/types/LabeledPrice.json");
    let value = round_trip::<LabeledPrice>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_link() {
    let source = include_str!("../generated/types/Link.json");
    let value = round_trip::<Link>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_link_preview_options() {
    let source = include_str!("../generated/types/LinkPreviewOptions.json");
    let value = round_trip::<LinkPreviewOptions>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_live_photo() {
    let source = include_str!("../generated/types/LivePhoto.json");
    let value = round_trip::<LivePhoto>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_location() {
    let source = include_str!("../generated/types/Location.json");
    let value = round_trip::<Location>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_location_address() {
    let source = include_str!("../generated/types/LocationAddress.json");
    let value = round_trip::<LocationAddress>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_login_url() {
    let source = include_str!("../generated/types/LoginUrl.json");
    let value = round_trip::<LoginUrl>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_managed_bot_created() {
    let source = include_str!("../generated/types/ManagedBotCreated.json");
    let value = round_trip::<ManagedBotCreated>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_managed_bot_updated() {
    let source = include_str!("../generated/types/ManagedBotUpdated.json");
    let value = round_trip::<ManagedBotUpdated>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_mask_position() {
    let source = include_str!("../generated/types/MaskPosition.json");
    let value = round_trip::<MaskPosition>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_maybe_inaccessible_message() {
    let source = include_str!("../generated/types/MaybeInaccessibleMessage.json");
    let value = round_trip::<MaybeInaccessibleMessage>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_menu_button() {
    let source = include_str!("../generated/types/MenuButton.json");
    let value = round_trip::<MenuButton>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_menu_button_commands() {
    let source = include_str!("../generated/types/MenuButtonCommands.json");
    let value = round_trip::<MenuButtonCommands>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_menu_button_default() {
    let source = include_str!("../generated/types/MenuButtonDefault.json");
    let value = round_trip::<MenuButtonDefault>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_menu_button_web_app() {
    let source = include_str!("../generated/types/MenuButtonWebApp.json");
    let value = round_trip::<MenuButtonWebApp>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_message() {
    let source = include_str!("../generated/types/Message.json");
    let value = round_trip::<Message>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_message_auto_delete_timer_changed() {
    let source = include_str!("../generated/types/MessageAutoDeleteTimerChanged.json");
    let value = round_trip::<MessageAutoDeleteTimerChanged>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_message_entity() {
    let source = include_str!("../generated/types/MessageEntity.json");
    let value = round_trip::<MessageEntity>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_message_generation_stopped() {
    let source = include_str!("../generated/types/MessageGenerationStopped.json");
    let value = round_trip::<MessageGenerationStopped>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_message_id() {
    let source = include_str!("../generated/types/MessageId.json");
    let value = round_trip::<MessageId>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_message_origin() {
    let source = include_str!("../generated/types/MessageOrigin.json");
    let value = round_trip::<MessageOrigin>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_message_origin_channel() {
    let source = include_str!("../generated/types/MessageOriginChannel.json");
    let value = round_trip::<MessageOriginChannel>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_message_origin_chat() {
    let source = include_str!("../generated/types/MessageOriginChat.json");
    let value = round_trip::<MessageOriginChat>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_message_origin_hidden_user() {
    let source = include_str!("../generated/types/MessageOriginHiddenUser.json");
    let value = round_trip::<MessageOriginHiddenUser>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_message_origin_user() {
    let source = include_str!("../generated/types/MessageOriginUser.json");
    let value = round_trip::<MessageOriginUser>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_message_reaction_count_updated() {
    let source = include_str!("../generated/types/MessageReactionCountUpdated.json");
    let value = round_trip::<MessageReactionCountUpdated>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_message_reaction_updated() {
    let source = include_str!("../generated/types/MessageReactionUpdated.json");
    let value = round_trip::<MessageReactionUpdated>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_order_info() {
    let source = include_str!("../generated/types/OrderInfo.json");
    let value = round_trip::<OrderInfo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_owned_gift() {
    let source = include_str!("../generated/types/OwnedGift.json");
    let value = round_trip::<OwnedGift>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_owned_gift_regular() {
    let source = include_str!("../generated/types/OwnedGiftRegular.json");
    let value = round_trip::<OwnedGiftRegular>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_owned_gift_unique() {
    let source = include_str!("../generated/types/OwnedGiftUnique.json");
    let value = round_trip::<OwnedGiftUnique>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_owned_gifts() {
    let source = include_str!("../generated/types/OwnedGifts.json");
    let value = round_trip::<OwnedGifts>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_paid_media() {
    let source = include_str!("../generated/types/PaidMedia.json");
    let value = round_trip::<PaidMedia>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_paid_media_info() {
    let source = include_str!("../generated/types/PaidMediaInfo.json");
    let value = round_trip::<PaidMediaInfo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_paid_media_live_photo() {
    let source = include_str!("../generated/types/PaidMediaLivePhoto.json");
    let value = round_trip::<PaidMediaLivePhoto>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_paid_media_photo() {
    let source = include_str!("../generated/types/PaidMediaPhoto.json");
    let value = round_trip::<PaidMediaPhoto>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_paid_media_preview() {
    let source = include_str!("../generated/types/PaidMediaPreview.json");
    let value = round_trip::<PaidMediaPreview>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_paid_media_purchased() {
    let source = include_str!("../generated/types/PaidMediaPurchased.json");
    let value = round_trip::<PaidMediaPurchased>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_paid_media_video() {
    let source = include_str!("../generated/types/PaidMediaVideo.json");
    let value = round_trip::<PaidMediaVideo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_paid_message_price_changed() {
    let source = include_str!("../generated/types/PaidMessagePriceChanged.json");
    let value = round_trip::<PaidMessagePriceChanged>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_paid_messages_waived() {
    let source = include_str!("../generated/types/PaidMessagesWaived.json");
    let value = round_trip::<PaidMessagesWaived>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_passport_data() {
    let source = include_str!("../generated/types/PassportData.json");
    let value = round_trip::<PassportData>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_passport_element_error() {
    let source = include_str!("../generated/types/PassportElementError.json");
    let value = round_trip::<PassportElementError>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_passport_element_error_data_field() {
    let source = include_str!("../generated/types/PassportElementErrorDataField.json");
    let value = round_trip::<PassportElementErrorDataField>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_passport_element_error_file() {
    let source = include_str!("../generated/types/PassportElementErrorFile.json");
    let value = round_trip::<PassportElementErrorFile>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_passport_element_error_files() {
    let source = include_str!("../generated/types/PassportElementErrorFiles.json");
    let value = round_trip::<PassportElementErrorFiles>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_passport_element_error_front_side() {
    let source = include_str!("../generated/types/PassportElementErrorFrontSide.json");
    let value = round_trip::<PassportElementErrorFrontSide>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_passport_element_error_reverse_side() {
    let source = include_str!("../generated/types/PassportElementErrorReverseSide.json");
    let value = round_trip::<PassportElementErrorReverseSide>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_passport_element_error_selfie() {
    let source = include_str!("../generated/types/PassportElementErrorSelfie.json");
    let value = round_trip::<PassportElementErrorSelfie>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_passport_element_error_translation_file() {
    let source = include_str!("../generated/types/PassportElementErrorTranslationFile.json");
    let value = round_trip::<PassportElementErrorTranslationFile>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_passport_element_error_translation_files() {
    let source = include_str!("../generated/types/PassportElementErrorTranslationFiles.json");
    let value = round_trip::<PassportElementErrorTranslationFiles>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_passport_element_error_unspecified() {
    let source = include_str!("../generated/types/PassportElementErrorUnspecified.json");
    let value = round_trip::<PassportElementErrorUnspecified>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_passport_file() {
    let source = include_str!("../generated/types/PassportFile.json");
    let value = round_trip::<PassportFile>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_photo_size() {
    let source = include_str!("../generated/types/PhotoSize.json");
    let value = round_trip::<PhotoSize>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_poll() {
    let source = include_str!("../generated/types/Poll.json");
    let value = round_trip::<Poll>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_poll_answer() {
    let source = include_str!("../generated/types/PollAnswer.json");
    let value = round_trip::<PollAnswer>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_poll_media() {
    let source = include_str!("../generated/types/PollMedia.json");
    let value = round_trip::<PollMedia>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_poll_option() {
    let source = include_str!("../generated/types/PollOption.json");
    let value = round_trip::<PollOption>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_poll_option_added() {
    let source = include_str!("../generated/types/PollOptionAdded.json");
    let value = round_trip::<PollOptionAdded>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_poll_option_deleted() {
    let source = include_str!("../generated/types/PollOptionDeleted.json");
    let value = round_trip::<PollOptionDeleted>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_pre_checkout_query() {
    let source = include_str!("../generated/types/PreCheckoutQuery.json");
    let value = round_trip::<PreCheckoutQuery>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_prepared_inline_message() {
    let source = include_str!("../generated/types/PreparedInlineMessage.json");
    let value = round_trip::<PreparedInlineMessage>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_prepared_keyboard_button() {
    let source = include_str!("../generated/types/PreparedKeyboardButton.json");
    let value = round_trip::<PreparedKeyboardButton>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_proximity_alert_triggered() {
    let source = include_str!("../generated/types/ProximityAlertTriggered.json");
    let value = round_trip::<ProximityAlertTriggered>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_reaction_count() {
    let source = include_str!("../generated/types/ReactionCount.json");
    let value = round_trip::<ReactionCount>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_reaction_type() {
    let source = include_str!("../generated/types/ReactionType.json");
    let value = round_trip::<ReactionType>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_reaction_type_custom_emoji() {
    let source = include_str!("../generated/types/ReactionTypeCustomEmoji.json");
    let value = round_trip::<ReactionTypeCustomEmoji>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_reaction_type_emoji() {
    let source = include_str!("../generated/types/ReactionTypeEmoji.json");
    let value = round_trip::<ReactionTypeEmoji>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_reaction_type_paid() {
    let source = include_str!("../generated/types/ReactionTypePaid.json");
    let value = round_trip::<ReactionTypePaid>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_refunded_payment() {
    let source = include_str!("../generated/types/RefundedPayment.json");
    let value = round_trip::<RefundedPayment>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_reply_keyboard_markup() {
    let source = include_str!("../generated/types/ReplyKeyboardMarkup.json");
    let value = round_trip::<ReplyKeyboardMarkup>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_reply_keyboard_remove() {
    let source = include_str!("../generated/types/ReplyKeyboardRemove.json");
    let value = round_trip::<ReplyKeyboardRemove>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_reply_parameters() {
    let source = include_str!("../generated/types/ReplyParameters.json");
    let value = round_trip::<ReplyParameters>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_response_parameters() {
    let source = include_str!("../generated/types/ResponseParameters.json");
    let value = round_trip::<ResponseParameters>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_revenue_withdrawal_state() {
    let source = include_str!("../generated/types/RevenueWithdrawalState.json");
    let value = round_trip::<RevenueWithdrawalState>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_revenue_withdrawal_state_failed() {
    let source = include_str!("../generated/types/RevenueWithdrawalStateFailed.json");
    let value = round_trip::<RevenueWithdrawalStateFailed>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_revenue_withdrawal_state_pending() {
    let source = include_str!("../generated/types/RevenueWithdrawalStatePending.json");
    let value = round_trip::<RevenueWithdrawalStatePending>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_revenue_withdrawal_state_succeeded() {
    let source = include_str!("../generated/types/RevenueWithdrawalStateSucceeded.json");
    let value = round_trip::<RevenueWithdrawalStateSucceeded>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block() {
    let source = include_str!("../generated/types/RichBlock.json");
    let value = round_trip::<RichBlock>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_anchor() {
    let source = include_str!("../generated/types/RichBlockAnchor.json");
    let value = round_trip::<RichBlockAnchor>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_animation() {
    let source = include_str!("../generated/types/RichBlockAnimation.json");
    let value = round_trip::<RichBlockAnimation>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_audio() {
    let source = include_str!("../generated/types/RichBlockAudio.json");
    let value = round_trip::<RichBlockAudio>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_block_quotation() {
    let source = include_str!("../generated/types/RichBlockBlockQuotation.json");
    let value = round_trip::<RichBlockBlockQuotation>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_buttons() {
    let source = include_str!("../generated/types/RichBlockButtons.json");
    let value = round_trip::<RichBlockButtons>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_caption() {
    let source = include_str!("../generated/types/RichBlockCaption.json");
    let value = round_trip::<RichBlockCaption>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_collage() {
    let source = include_str!("../generated/types/RichBlockCollage.json");
    let value = round_trip::<RichBlockCollage>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_details() {
    let source = include_str!("../generated/types/RichBlockDetails.json");
    let value = round_trip::<RichBlockDetails>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_divider() {
    let source = include_str!("../generated/types/RichBlockDivider.json");
    let value = round_trip::<RichBlockDivider>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_document() {
    let source = include_str!("../generated/types/RichBlockDocument.json");
    let value = round_trip::<RichBlockDocument>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_expandable_block_quotation() {
    let source = include_str!("../generated/types/RichBlockExpandableBlockQuotation.json");
    let value = round_trip::<RichBlockExpandableBlockQuotationWithBlocks>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_footer() {
    let source = include_str!("../generated/types/RichBlockFooter.json");
    let value = round_trip::<RichBlockFooter>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_list() {
    let source = include_str!("../generated/types/RichBlockList.json");
    let value = round_trip::<RichBlockList>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_list_item() {
    let source = include_str!("../generated/types/RichBlockListItem.json");
    let value = round_trip::<RichBlockListItem>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_map() {
    let source = include_str!("../generated/types/RichBlockMap.json");
    let value = round_trip::<RichBlockMap>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_mathematical_expression() {
    let source = include_str!("../generated/types/RichBlockMathematicalExpression.json");
    let value = round_trip::<RichBlockMathematicalExpression>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_paragraph() {
    let source = include_str!("../generated/types/RichBlockParagraph.json");
    let value = round_trip::<RichBlockParagraph>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_photo() {
    let source = include_str!("../generated/types/RichBlockPhoto.json");
    let value = round_trip::<RichBlockPhoto>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_preformatted() {
    let source = include_str!("../generated/types/RichBlockPreformatted.json");
    let value = round_trip::<RichBlockPreformatted>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_pull_quotation() {
    let source = include_str!("../generated/types/RichBlockPullQuotation.json");
    let value = round_trip::<RichBlockPullQuotation>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_section_heading() {
    let source = include_str!("../generated/types/RichBlockSectionHeading.json");
    let value = round_trip::<RichBlockSectionHeading>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_slideshow() {
    let source = include_str!("../generated/types/RichBlockSlideshow.json");
    let value = round_trip::<RichBlockSlideshow>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_table() {
    let source = include_str!("../generated/types/RichBlockTable.json");
    let value = round_trip::<RichBlockTable>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_table_cell() {
    let source = include_str!("../generated/types/RichBlockTableCell.json");
    let value = round_trip::<RichBlockTableCell>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_thinking() {
    let source = include_str!("../generated/types/RichBlockThinking.json");
    let value = round_trip::<RichBlockThinking>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_video() {
    let source = include_str!("../generated/types/RichBlockVideo.json");
    let value = round_trip::<RichBlockVideo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_block_voice_note() {
    let source = include_str!("../generated/types/RichBlockVoiceNote.json");
    let value = round_trip::<RichBlockVoiceNote>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_message() {
    let source = include_str!("../generated/types/RichMessage.json");
    let value = round_trip::<RichMessage>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_message_button() {
    let source = include_str!("../generated/types/RichMessageButton.json");
    let value = round_trip::<RichMessageButton>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text() {
    let source = include_str!("../generated/types/RichText.json");
    let value = round_trip::<RichText>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_anchor() {
    let source = include_str!("../generated/types/RichTextAnchor.json");
    let value = round_trip::<RichTextAnchor>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_anchor_link() {
    let source = include_str!("../generated/types/RichTextAnchorLink.json");
    let value = round_trip::<RichTextAnchorLink>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_bank_card_number() {
    let source = include_str!("../generated/types/RichTextBankCardNumber.json");
    let value = round_trip::<RichTextBankCardNumber>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_bold() {
    let source = include_str!("../generated/types/RichTextBold.json");
    let value = round_trip::<RichTextBold>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_bot_command() {
    let source = include_str!("../generated/types/RichTextBotCommand.json");
    let value = round_trip::<RichTextBotCommand>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_button() {
    let source = include_str!("../generated/types/RichTextButton.json");
    let value = round_trip::<RichTextButton>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_cashtag() {
    let source = include_str!("../generated/types/RichTextCashtag.json");
    let value = round_trip::<RichTextCashtag>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_code() {
    let source = include_str!("../generated/types/RichTextCode.json");
    let value = round_trip::<RichTextCode>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_custom_emoji() {
    let source = include_str!("../generated/types/RichTextCustomEmoji.json");
    let value = round_trip::<RichTextCustomEmoji>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_date_time() {
    let source = include_str!("../generated/types/RichTextDateTime.json");
    let value = round_trip::<RichTextDateTime>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_email_address() {
    let source = include_str!("../generated/types/RichTextEmailAddress.json");
    let value = round_trip::<RichTextEmailAddress>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_hashtag() {
    let source = include_str!("../generated/types/RichTextHashtag.json");
    let value = round_trip::<RichTextHashtag>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_italic() {
    let source = include_str!("../generated/types/RichTextItalic.json");
    let value = round_trip::<RichTextItalic>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_marked() {
    let source = include_str!("../generated/types/RichTextMarked.json");
    let value = round_trip::<RichTextMarked>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_mathematical_expression() {
    let source = include_str!("../generated/types/RichTextMathematicalExpression.json");
    let value = round_trip::<RichTextMathematicalExpression>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_mention() {
    let source = include_str!("../generated/types/RichTextMention.json");
    let value = round_trip::<RichTextMention>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_phone_number() {
    let source = include_str!("../generated/types/RichTextPhoneNumber.json");
    let value = round_trip::<RichTextPhoneNumber>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_reference() {
    let source = include_str!("../generated/types/RichTextReference.json");
    let value = round_trip::<RichTextReference>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_reference_link() {
    let source = include_str!("../generated/types/RichTextReferenceLink.json");
    let value = round_trip::<RichTextReferenceLink>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_spoiler() {
    let source = include_str!("../generated/types/RichTextSpoiler.json");
    let value = round_trip::<RichTextSpoiler>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_strikethrough() {
    let source = include_str!("../generated/types/RichTextStrikethrough.json");
    let value = round_trip::<RichTextStrikethrough>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_subscript() {
    let source = include_str!("../generated/types/RichTextSubscript.json");
    let value = round_trip::<RichTextSubscript>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_superscript() {
    let source = include_str!("../generated/types/RichTextSuperscript.json");
    let value = round_trip::<RichTextSuperscript>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_text_mention() {
    let source = include_str!("../generated/types/RichTextTextMention.json");
    let value = round_trip::<RichTextTextMention>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_ton_address() {
    let source = include_str!("../generated/types/RichTextTonAddress.json");
    let value = round_trip::<RichTextTonAddress>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_underline() {
    let source = include_str!("../generated/types/RichTextUnderline.json");
    let value = round_trip::<RichTextUnderline>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_rich_text_url() {
    let source = include_str!("../generated/types/RichTextUrl.json");
    let value = round_trip::<RichTextUrl>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_sent_guest_message() {
    let source = include_str!("../generated/types/SentGuestMessage.json");
    let value = round_trip::<SentGuestMessage>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_sent_web_app_message() {
    let source = include_str!("../generated/types/SentWebAppMessage.json");
    let value = round_trip::<SentWebAppMessage>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_shared_user() {
    let source = include_str!("../generated/types/SharedUser.json");
    let value = round_trip::<SharedUser>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_shared_widget_query() {
    let source = include_str!("../generated/types/SharedWidgetQuery.json");
    let value = round_trip::<SharedWidgetQuery>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_shipping_address() {
    let source = include_str!("../generated/types/ShippingAddress.json");
    let value = round_trip::<ShippingAddress>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_shipping_option() {
    let source = include_str!("../generated/types/ShippingOption.json");
    let value = round_trip::<ShippingOption>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_shipping_query() {
    let source = include_str!("../generated/types/ShippingQuery.json");
    let value = round_trip::<ShippingQuery>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_star_amount() {
    let source = include_str!("../generated/types/StarAmount.json");
    let value = round_trip::<StarAmount>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_star_transaction() {
    let source = include_str!("../generated/types/StarTransaction.json");
    let value = round_trip::<StarTransaction>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_star_transactions() {
    let source = include_str!("../generated/types/StarTransactions.json");
    let value = round_trip::<StarTransactions>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_sticker() {
    let source = include_str!("../generated/types/Sticker.json");
    let value = round_trip::<Sticker>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_sticker_set() {
    let source = include_str!("../generated/types/StickerSet.json");
    let value = round_trip::<StickerSet>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_story() {
    let source = include_str!("../generated/types/Story.json");
    let value = round_trip::<Story>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_story_area() {
    let source = include_str!("../generated/types/StoryArea.json");
    let value = round_trip::<StoryArea>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_story_area_type() {
    let source = include_str!("../generated/types/StoryAreaType.json");
    let value = round_trip::<StoryAreaType>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_story_area_type_link() {
    let source = include_str!("../generated/types/StoryAreaTypeLink.json");
    let value = round_trip::<StoryAreaTypeLink>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_story_area_type_location() {
    let source = include_str!("../generated/types/StoryAreaTypeLocation.json");
    let value = round_trip::<StoryAreaTypeLocation>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_story_area_type_suggested_reaction() {
    let source = include_str!("../generated/types/StoryAreaTypeSuggestedReaction.json");
    let value = round_trip::<StoryAreaTypeSuggestedReaction>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_story_area_type_unique_gift() {
    let source = include_str!("../generated/types/StoryAreaTypeUniqueGift.json");
    let value = round_trip::<StoryAreaTypeUniqueGift>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_story_area_type_weather() {
    let source = include_str!("../generated/types/StoryAreaTypeWeather.json");
    let value = round_trip::<StoryAreaTypeWeather>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_successful_payment() {
    let source = include_str!("../generated/types/SuccessfulPayment.json");
    let value = round_trip::<SuccessfulPayment>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_suggested_post_approval_failed() {
    let source = include_str!("../generated/types/SuggestedPostApprovalFailed.json");
    let value = round_trip::<SuggestedPostApprovalFailed>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_suggested_post_approved() {
    let source = include_str!("../generated/types/SuggestedPostApproved.json");
    let value = round_trip::<SuggestedPostApproved>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_suggested_post_declined() {
    let source = include_str!("../generated/types/SuggestedPostDeclined.json");
    let value = round_trip::<SuggestedPostDeclined>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_suggested_post_info() {
    let source = include_str!("../generated/types/SuggestedPostInfo.json");
    let value = round_trip::<SuggestedPostInfo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_suggested_post_paid() {
    let source = include_str!("../generated/types/SuggestedPostPaid.json");
    let value = round_trip::<SuggestedPostPaid>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_suggested_post_parameters() {
    let source = include_str!("../generated/types/SuggestedPostParameters.json");
    let value = round_trip::<SuggestedPostParameters>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_suggested_post_price() {
    let source = include_str!("../generated/types/SuggestedPostPrice.json");
    let value = round_trip::<SuggestedPostPrice>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_suggested_post_refunded() {
    let source = include_str!("../generated/types/SuggestedPostRefunded.json");
    let value = round_trip::<SuggestedPostRefunded>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_switch_inline_query_chosen_chat() {
    let source = include_str!("../generated/types/SwitchInlineQueryChosenChat.json");
    let value = round_trip::<SwitchInlineQueryChosenChat>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_text_quote() {
    let source = include_str!("../generated/types/TextQuote.json");
    let value = round_trip::<TextQuote>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_ton_nft() {
    let source = include_str!("../generated/types/TonNft.json");
    let value = round_trip::<TonNft>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_ton_nft_attribute() {
    let source = include_str!("../generated/types/TonNftAttribute.json");
    let value = round_trip::<TonNftAttribute>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_ton_wallet_card() {
    let source = include_str!("../generated/types/TonWalletCard.json");
    let value = round_trip::<TonWalletCard>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_ton_wallet_card_sticker() {
    let source = include_str!("../generated/types/TonWalletCardSticker.json");
    let value = round_trip::<TonWalletCardSticker>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_ton_wallet_transfer() {
    let source = include_str!("../generated/types/TonWalletTransfer.json");
    let value = round_trip::<TonWalletTransfer>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_transaction_partner() {
    let source = include_str!("../generated/types/TransactionPartner.json");
    let value = round_trip::<TransactionPartner>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_transaction_partner_affiliate_program() {
    let source = include_str!("../generated/types/TransactionPartnerAffiliateProgram.json");
    let value = round_trip::<TransactionPartnerAffiliateProgram>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_transaction_partner_chat() {
    let source = include_str!("../generated/types/TransactionPartnerChat.json");
    let value = round_trip::<TransactionPartnerChat>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_transaction_partner_fragment() {
    let source = include_str!("../generated/types/TransactionPartnerFragment.json");
    let value = round_trip::<TransactionPartnerFragment>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_transaction_partner_other() {
    let source = include_str!("../generated/types/TransactionPartnerOther.json");
    let value = round_trip::<TransactionPartnerOther>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_transaction_partner_telegram_ads() {
    let source = include_str!("../generated/types/TransactionPartnerTelegramAds.json");
    let value = round_trip::<TransactionPartnerTelegramAds>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_transaction_partner_telegram_api() {
    let source = include_str!("../generated/types/TransactionPartnerTelegramApi.json");
    let value = round_trip::<TransactionPartnerTelegramApi>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_transaction_partner_user() {
    let source = include_str!("../generated/types/TransactionPartnerUser.json");
    let value = round_trip::<TransactionPartnerUser>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_unique_gift() {
    let source = include_str!("../generated/types/UniqueGift.json");
    let value = round_trip::<UniqueGift>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_unique_gift_backdrop() {
    let source = include_str!("../generated/types/UniqueGiftBackdrop.json");
    let value = round_trip::<UniqueGiftBackdrop>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_unique_gift_backdrop_colors() {
    let source = include_str!("../generated/types/UniqueGiftBackdropColors.json");
    let value = round_trip::<UniqueGiftBackdropColors>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_unique_gift_colors() {
    let source = include_str!("../generated/types/UniqueGiftColors.json");
    let value = round_trip::<UniqueGiftColors>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_unique_gift_info() {
    let source = include_str!("../generated/types/UniqueGiftInfo.json");
    let value = round_trip::<UniqueGiftInfo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_unique_gift_model() {
    let source = include_str!("../generated/types/UniqueGiftModel.json");
    let value = round_trip::<UniqueGiftModel>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_unique_gift_symbol() {
    let source = include_str!("../generated/types/UniqueGiftSymbol.json");
    let value = round_trip::<UniqueGiftSymbol>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_update() {
    let source = include_str!("../generated/types/Update.json");
    let value = round_trip::<Update>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_user() {
    let source = include_str!("../generated/types/User.json");
    let value = round_trip::<User>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_user_chat_boosts() {
    let source = include_str!("../generated/types/UserChatBoosts.json");
    let value = round_trip::<UserChatBoosts>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_user_profile_audios() {
    let source = include_str!("../generated/types/UserProfileAudios.json");
    let value = round_trip::<UserProfileAudios>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_user_profile_photos() {
    let source = include_str!("../generated/types/UserProfilePhotos.json");
    let value = round_trip::<UserProfilePhotos>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_user_rating() {
    let source = include_str!("../generated/types/UserRating.json");
    let value = round_trip::<UserRating>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_users_shared() {
    let source = include_str!("../generated/types/UsersShared.json");
    let value = round_trip::<UsersShared>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_venue() {
    let source = include_str!("../generated/types/Venue.json");
    let value = round_trip::<Venue>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_video() {
    let source = include_str!("../generated/types/Video.json");
    let value = round_trip::<Video>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_video_chat_ended() {
    let source = include_str!("../generated/types/VideoChatEnded.json");
    let value = round_trip::<VideoChatEnded>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_video_chat_participants_invited() {
    let source = include_str!("../generated/types/VideoChatParticipantsInvited.json");
    let value = round_trip::<VideoChatParticipantsInvited>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_video_chat_scheduled() {
    let source = include_str!("../generated/types/VideoChatScheduled.json");
    let value = round_trip::<VideoChatScheduled>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_video_chat_started() {
    let source = include_str!("../generated/types/VideoChatStarted.json");
    let value = round_trip::<VideoChatStarted>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_video_note() {
    let source = include_str!("../generated/types/VideoNote.json");
    let value = round_trip::<VideoNote>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_video_quality() {
    let source = include_str!("../generated/types/VideoQuality.json");
    let value = round_trip::<VideoQuality>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_voice() {
    let source = include_str!("../generated/types/Voice.json");
    let value = round_trip::<Voice>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_web_app_data() {
    let source = include_str!("../generated/types/WebAppData.json");
    let value = round_trip::<WebAppData>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_web_app_info() {
    let source = include_str!("../generated/types/WebAppInfo.json");
    let value = round_trip::<WebAppInfo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_webhook_info() {
    let source = include_str!("../generated/types/WebhookInfo.json");
    let value = round_trip::<WebhookInfo>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_widget() {
    let source = include_str!("../generated/types/Widget.json");
    let value = round_trip::<Widget>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_widget_query() {
    let source = include_str!("../generated/types/WidgetQuery.json");
    let value = round_trip::<WidgetQuery>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_widget_query_type() {
    let source = include_str!("../generated/types/WidgetQueryType.json");
    let value = round_trip::<WidgetQueryType>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_widget_query_type_data() {
    let source = include_str!("../generated/types/WidgetQueryTypeData.json");
    let value = round_trip::<WidgetQueryTypeData>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_widget_query_type_sent_transaction() {
    let source = include_str!("../generated/types/WidgetQueryTypeSentTransaction.json");
    let value = round_trip::<WidgetQueryTypeSentTransaction>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_widget_query_type_sign_data() {
    let source = include_str!("../generated/types/WidgetQueryTypeSignData.json");
    let value = round_trip::<WidgetQueryTypeSignData>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_widget_query_wallet() {
    let source = include_str!("../generated/types/WidgetQueryWallet.json");
    let value = round_trip::<WidgetQueryWallet>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_generated_types_write_access_allowed() {
    let source = include_str!("../generated/types/WriteAccessAllowed.json");
    let value = round_trip::<WriteAccessAllowed>(source);
    preserves_keys(&value, source);
}
#[test]
fn fixture_unions_generated_future_background_fill() {
    let source = include_str!("../unions/generated/future_background_fill.json");
    let value = round_trip::<BackgroundFill>(source);
    assert!(matches!(&value, BackgroundFill::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_background_type() {
    let source = include_str!("../unions/generated/future_background_type.json");
    let value = round_trip::<BackgroundType>(source);
    assert!(matches!(&value, BackgroundType::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_bot_command_scope() {
    let source = include_str!("../unions/generated/future_bot_command_scope.json");
    let value = round_trip::<BotCommandScope>(source);
    assert!(matches!(&value, BotCommandScope::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_chat_boost_source() {
    let source = include_str!("../unions/generated/future_chat_boost_source.json");
    let value = round_trip::<ChatBoostSource>(source);
    assert!(matches!(&value, ChatBoostSource::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_chat_member() {
    let source = include_str!("../unions/generated/future_chat_member.json");
    let value = round_trip::<ChatMember>(source);
    assert!(matches!(&value, ChatMember::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_chat_share_theme() {
    let source = include_str!("../unions/generated/future_chat_share_theme.json");
    let value = round_trip::<ChatShareTheme>(source);
    assert!(matches!(&value, ChatShareTheme::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_emoji_type() {
    let source = include_str!("../unions/generated/future_emoji_type.json");
    let value = round_trip::<EmojiType>(source);
    assert!(matches!(&value, EmojiType::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_inline_query_result() {
    let source = include_str!("../unions/generated/future_inline_query_result.json");
    let value = round_trip::<InlineQueryResult>(source);
    assert!(matches!(&value, InlineQueryResult::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_input_media() {
    let source = include_str!("../unions/generated/future_input_media.json");
    let value = round_trip::<InputMedia>(source);
    assert!(matches!(&value, InputMedia::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_input_message_content() {
    let source = include_str!("../unions/generated/future_input_message_content.json");
    let value = round_trip::<InputMessageContent>(source);
    assert!(matches!(&value, InputMessageContent::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_input_paid_media() {
    let source = include_str!("../unions/generated/future_input_paid_media.json");
    let value = round_trip::<InputPaidMedia>(source);
    assert!(matches!(&value, InputPaidMedia::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_input_poll_media() {
    let source = include_str!("../unions/generated/future_input_poll_media.json");
    let value = round_trip::<InputPollMedia>(source);
    assert!(matches!(&value, InputPollMedia::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_input_poll_option_media() {
    let source = include_str!("../unions/generated/future_input_poll_option_media.json");
    let value = round_trip::<InputPollOptionMedia>(source);
    assert!(matches!(&value, InputPollOptionMedia::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_input_profile_photo() {
    let source = include_str!("../unions/generated/future_input_profile_photo.json");
    let value = round_trip::<InputProfilePhoto>(source);
    assert!(matches!(&value, InputProfilePhoto::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_input_rich_block() {
    let source = include_str!("../unions/generated/future_input_rich_block.json");
    let value = round_trip::<InputRichBlock>(source);
    assert!(matches!(&value, InputRichBlock::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_input_story_content() {
    let source = include_str!("../unions/generated/future_input_story_content.json");
    let value = round_trip::<InputStoryContent>(source);
    assert!(matches!(&value, InputStoryContent::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_maybe_inaccessible_message() {
    let source = include_str!("../unions/generated/future_maybe_inaccessible_message.json");
    let value = round_trip::<MaybeInaccessibleMessage>(source);
    assert!(matches!(&value, MaybeInaccessibleMessage::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_menu_button() {
    let source = include_str!("../unions/generated/future_menu_button.json");
    let value = round_trip::<MenuButton>(source);
    assert!(matches!(&value, MenuButton::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_message_origin() {
    let source = include_str!("../unions/generated/future_message_origin.json");
    let value = round_trip::<MessageOrigin>(source);
    assert!(matches!(&value, MessageOrigin::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_owned_gift() {
    let source = include_str!("../unions/generated/future_owned_gift.json");
    let value = round_trip::<OwnedGift>(source);
    assert!(matches!(&value, OwnedGift::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_paid_media() {
    let source = include_str!("../unions/generated/future_paid_media.json");
    let value = round_trip::<PaidMedia>(source);
    assert!(matches!(&value, PaidMedia::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_passport_element_error() {
    let source = include_str!("../unions/generated/future_passport_element_error.json");
    let value = round_trip::<PassportElementError>(source);
    assert!(matches!(&value, PassportElementError::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_reaction_type() {
    let source = include_str!("../unions/generated/future_reaction_type.json");
    let value = round_trip::<ReactionType>(source);
    assert!(matches!(&value, ReactionType::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_revenue_withdrawal_state() {
    let source = include_str!("../unions/generated/future_revenue_withdrawal_state.json");
    let value = round_trip::<RevenueWithdrawalState>(source);
    assert!(matches!(&value, RevenueWithdrawalState::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_rich_block() {
    let source = include_str!("../unions/generated/future_rich_block.json");
    let value = round_trip::<RichBlock>(source);
    assert!(matches!(&value, RichBlock::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_rich_text() {
    let source = include_str!("../unions/generated/future_rich_text.json");
    let value = round_trip::<RichText>(source);
    assert!(matches!(&value, RichText::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_story_area_type() {
    let source = include_str!("../unions/generated/future_story_area_type.json");
    let value = round_trip::<StoryAreaType>(source);
    assert!(matches!(&value, StoryAreaType::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_transaction_partner() {
    let source = include_str!("../unions/generated/future_transaction_partner.json");
    let value = round_trip::<TransactionPartner>(source);
    assert!(matches!(&value, TransactionPartner::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_future_widget_query_type() {
    let source = include_str!("../unions/generated/future_widget_query_type.json");
    let value = round_trip::<WidgetQueryType>(source);
    assert!(matches!(&value, WidgetQueryType::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_unions_generated_known_background_fill_background_fill_freeform_gradient() {
    let source = include_str!(
        "../unions/generated/known_background_fill_background_fill_freeform_gradient.json"
    );
    let value = round_trip::<BackgroundFill>(source);
    let _: BackgroundFillFreeformGradient = round_trip(source);
    assert!(matches!(value, BackgroundFill::FreeformGradient(_)));
}
#[test]
fn fixture_unions_generated_known_background_fill_background_fill_gradient() {
    let source =
        include_str!("../unions/generated/known_background_fill_background_fill_gradient.json");
    let value = round_trip::<BackgroundFill>(source);
    let _: BackgroundFillGradient = round_trip(source);
    assert!(matches!(value, BackgroundFill::Gradient(_)));
}
#[test]
fn fixture_unions_generated_known_background_fill_background_fill_solid() {
    let source =
        include_str!("../unions/generated/known_background_fill_background_fill_solid.json");
    let value = round_trip::<BackgroundFill>(source);
    let _: BackgroundFillSolid = round_trip(source);
    assert!(matches!(value, BackgroundFill::Solid(_)));
}
#[test]
fn fixture_unions_generated_known_background_type_background_type_chat_theme() {
    let source =
        include_str!("../unions/generated/known_background_type_background_type_chat_theme.json");
    let value = round_trip::<BackgroundType>(source);
    let _: BackgroundTypeChatTheme = round_trip(source);
    assert!(matches!(value, BackgroundType::ChatTheme(_)));
}
#[test]
fn fixture_unions_generated_known_background_type_background_type_fill() {
    let source =
        include_str!("../unions/generated/known_background_type_background_type_fill.json");
    let value = round_trip::<BackgroundType>(source);
    let _: BackgroundTypeFill = round_trip(source);
    assert!(matches!(value, BackgroundType::Fill(_)));
}
#[test]
fn fixture_unions_generated_known_background_type_background_type_pattern() {
    let source =
        include_str!("../unions/generated/known_background_type_background_type_pattern.json");
    let value = round_trip::<BackgroundType>(source);
    let _: BackgroundTypePattern = round_trip(source);
    assert!(matches!(value, BackgroundType::Pattern(_)));
}
#[test]
fn fixture_unions_generated_known_background_type_background_type_wallpaper() {
    let source =
        include_str!("../unions/generated/known_background_type_background_type_wallpaper.json");
    let value = round_trip::<BackgroundType>(source);
    let _: BackgroundTypeWallpaper = round_trip(source);
    assert!(matches!(value, BackgroundType::Wallpaper(_)));
}
#[test]
fn fixture_unions_generated_known_bot_command_scope_bot_command_scope_all_chat_administrators() {
    let source = include_str!(
        "../unions/generated/known_bot_command_scope_bot_command_scope_all_chat_administrators.json"
    );
    let value = round_trip::<BotCommandScope>(source);
    let _: BotCommandScopeAllChatAdministrators = round_trip(source);
    assert!(matches!(value, BotCommandScope::AllChatAdministrators(_)));
}
#[test]
fn fixture_unions_generated_known_bot_command_scope_bot_command_scope_all_group_chats() {
    let source = include_str!(
        "../unions/generated/known_bot_command_scope_bot_command_scope_all_group_chats.json"
    );
    let value = round_trip::<BotCommandScope>(source);
    let _: BotCommandScopeAllGroupChats = round_trip(source);
    assert!(matches!(value, BotCommandScope::AllGroupChats(_)));
}
#[test]
fn fixture_unions_generated_known_bot_command_scope_bot_command_scope_all_private_chats() {
    let source = include_str!(
        "../unions/generated/known_bot_command_scope_bot_command_scope_all_private_chats.json"
    );
    let value = round_trip::<BotCommandScope>(source);
    let _: BotCommandScopeAllPrivateChats = round_trip(source);
    assert!(matches!(value, BotCommandScope::AllPrivateChats(_)));
}
#[test]
fn fixture_unions_generated_known_bot_command_scope_bot_command_scope_chat() {
    let source =
        include_str!("../unions/generated/known_bot_command_scope_bot_command_scope_chat.json");
    let value = round_trip::<BotCommandScope>(source);
    let _: BotCommandScopeChat = round_trip(source);
    assert!(matches!(value, BotCommandScope::Chat(_)));
}
#[test]
fn fixture_unions_generated_known_bot_command_scope_bot_command_scope_chat_administrators() {
    let source = include_str!(
        "../unions/generated/known_bot_command_scope_bot_command_scope_chat_administrators.json"
    );
    let value = round_trip::<BotCommandScope>(source);
    let _: BotCommandScopeChatAdministrators = round_trip(source);
    assert!(matches!(value, BotCommandScope::ChatAdministrators(_)));
}
#[test]
fn fixture_unions_generated_known_bot_command_scope_bot_command_scope_chat_member() {
    let source = include_str!(
        "../unions/generated/known_bot_command_scope_bot_command_scope_chat_member.json"
    );
    let value = round_trip::<BotCommandScope>(source);
    let _: BotCommandScopeChatMember = round_trip(source);
    assert!(matches!(value, BotCommandScope::ChatMember(_)));
}
#[test]
fn fixture_unions_generated_known_bot_command_scope_bot_command_scope_default() {
    let source =
        include_str!("../unions/generated/known_bot_command_scope_bot_command_scope_default.json");
    let value = round_trip::<BotCommandScope>(source);
    let _: BotCommandScopeDefault = round_trip(source);
    assert!(matches!(value, BotCommandScope::Default(_)));
}
#[test]
fn fixture_unions_generated_known_chat_boost_source_chat_boost_source_gift_code() {
    let source = include_str!(
        "../unions/generated/known_chat_boost_source_chat_boost_source_gift_code.json"
    );
    let value = round_trip::<ChatBoostSource>(source);
    let _: ChatBoostSourceGiftCode = round_trip(source);
    assert!(matches!(value, ChatBoostSource::GiftCode(_)));
}
#[test]
fn fixture_unions_generated_known_chat_boost_source_chat_boost_source_giveaway() {
    let source =
        include_str!("../unions/generated/known_chat_boost_source_chat_boost_source_giveaway.json");
    let value = round_trip::<ChatBoostSource>(source);
    let _: ChatBoostSourceGiveaway = round_trip(source);
    assert!(matches!(value, ChatBoostSource::Giveaway(_)));
}
#[test]
fn fixture_unions_generated_known_chat_boost_source_chat_boost_source_premium() {
    let source =
        include_str!("../unions/generated/known_chat_boost_source_chat_boost_source_premium.json");
    let value = round_trip::<ChatBoostSource>(source);
    let _: ChatBoostSourcePremium = round_trip(source);
    assert!(matches!(value, ChatBoostSource::Premium(_)));
}
#[test]
fn fixture_unions_generated_known_chat_member_chat_member_administrator() {
    let source =
        include_str!("../unions/generated/known_chat_member_chat_member_administrator.json");
    let value = round_trip::<ChatMember>(source);
    let _: ChatMemberAdministrator = round_trip(source);
    assert!(matches!(value, ChatMember::Administrator(_)));
}
#[test]
fn fixture_unions_generated_known_chat_member_chat_member_banned() {
    let source = include_str!("../unions/generated/known_chat_member_chat_member_banned.json");
    let value = round_trip::<ChatMember>(source);
    let _: ChatMemberBanned = round_trip(source);
    assert!(matches!(value, ChatMember::Banned(_)));
}
#[test]
fn fixture_unions_generated_known_chat_member_chat_member_left() {
    let source = include_str!("../unions/generated/known_chat_member_chat_member_left.json");
    let value = round_trip::<ChatMember>(source);
    let _: ChatMemberLeft = round_trip(source);
    assert!(matches!(value, ChatMember::Left(_)));
}
#[test]
fn fixture_unions_generated_known_chat_member_chat_member_member() {
    let source = include_str!("../unions/generated/known_chat_member_chat_member_member.json");
    let value = round_trip::<ChatMember>(source);
    let _: ChatMemberMember = round_trip(source);
    assert!(matches!(value, ChatMember::Member(_)));
}
#[test]
fn fixture_unions_generated_known_chat_member_chat_member_owner() {
    let source = include_str!("../unions/generated/known_chat_member_chat_member_owner.json");
    let value = round_trip::<ChatMember>(source);
    let _: ChatMemberOwner = round_trip(source);
    assert!(matches!(value, ChatMember::Owner(_)));
}
#[test]
fn fixture_unions_generated_known_chat_member_chat_member_restricted() {
    let source = include_str!("../unions/generated/known_chat_member_chat_member_restricted.json");
    let value = round_trip::<ChatMember>(source);
    let _: ChatMemberRestricted = round_trip(source);
    assert!(matches!(value, ChatMember::Restricted(_)));
}
#[test]
fn fixture_unions_generated_known_chat_share_theme_chat_share_theme_emoji() {
    let source =
        include_str!("../unions/generated/known_chat_share_theme_chat_share_theme_emoji.json");
    let value = round_trip::<ChatShareTheme>(source);
    let _: ChatShareThemeEmoji = round_trip(source);
    assert!(matches!(value, ChatShareTheme::Emoji(_)));
}
#[test]
fn fixture_unions_generated_known_chat_share_theme_chat_share_theme_unique_gift() {
    let source = include_str!(
        "../unions/generated/known_chat_share_theme_chat_share_theme_unique_gift.json"
    );
    let value = round_trip::<ChatShareTheme>(source);
    let _: ChatShareThemeUniqueGift = round_trip(source);
    assert!(matches!(value, ChatShareTheme::UniqueGift(_)));
}
#[test]
fn fixture_unions_generated_known_emoji_type_emoji_type_custom_emoji() {
    let source = include_str!("../unions/generated/known_emoji_type_emoji_type_custom_emoji.json");
    let value = round_trip::<EmojiType>(source);
    let _: EmojiTypeCustomEmoji = round_trip(source);
    assert!(matches!(value, EmojiType::CustomEmoji(_)));
}
#[test]
fn fixture_unions_generated_known_emoji_type_emoji_type_emoji() {
    let source = include_str!("../unions/generated/known_emoji_type_emoji_type_emoji.json");
    let value = round_trip::<EmojiType>(source);
    let _: EmojiTypeEmoji = round_trip(source);
    assert!(matches!(value, EmojiType::Emoji(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_article() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_article.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultArticle = round_trip(source);
    assert!(matches!(value, InlineQueryResult::Article(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_audio() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_audio.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultAudio = round_trip(source);
    assert!(matches!(value, InlineQueryResult::Audio(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_cached_audio() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_cached_audio.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultCachedAudio = round_trip(source);
    assert!(matches!(value, InlineQueryResult::CachedAudio(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_cached_document() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_cached_document.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultCachedDocument = round_trip(source);
    assert!(matches!(value, InlineQueryResult::CachedDocument(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_cached_gif() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_cached_gif.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultCachedGif = round_trip(source);
    assert!(matches!(value, InlineQueryResult::CachedGif(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_cached_mpeg4_gif() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_cached_mpeg4_gif.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultCachedMpeg4Gif = round_trip(source);
    assert!(matches!(value, InlineQueryResult::CachedMpeg4Gif(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_cached_photo() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_cached_photo.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultCachedPhoto = round_trip(source);
    assert!(matches!(value, InlineQueryResult::CachedPhoto(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_cached_sticker() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_cached_sticker.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultCachedSticker = round_trip(source);
    assert!(matches!(value, InlineQueryResult::CachedSticker(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_cached_video() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_cached_video.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultCachedVideo = round_trip(source);
    assert!(matches!(value, InlineQueryResult::CachedVideo(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_cached_voice() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_cached_voice.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultCachedVoice = round_trip(source);
    assert!(matches!(value, InlineQueryResult::CachedVoice(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_contact() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_contact.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultContact = round_trip(source);
    assert!(matches!(value, InlineQueryResult::Contact(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_document() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_document.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultDocument = round_trip(source);
    assert!(matches!(value, InlineQueryResult::Document(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_game() {
    let source =
        include_str!("../unions/generated/known_inline_query_result_inline_query_result_game.json");
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultGame = round_trip(source);
    assert!(matches!(value, InlineQueryResult::Game(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_gif() {
    let source =
        include_str!("../unions/generated/known_inline_query_result_inline_query_result_gif.json");
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultGif = round_trip(source);
    assert!(matches!(value, InlineQueryResult::Gif(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_location() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_location.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultLocation = round_trip(source);
    assert!(matches!(value, InlineQueryResult::Location(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_mpeg4_gif() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_mpeg4_gif.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultMpeg4Gif = round_trip(source);
    assert!(matches!(value, InlineQueryResult::Mpeg4Gif(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_photo() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_photo.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultPhoto = round_trip(source);
    assert!(matches!(value, InlineQueryResult::Photo(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_venue() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_venue.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultVenue = round_trip(source);
    assert!(matches!(value, InlineQueryResult::Venue(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_video() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_video.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultVideo = round_trip(source);
    assert!(matches!(value, InlineQueryResult::Video(_)));
}
#[test]
fn fixture_unions_generated_known_inline_query_result_inline_query_result_voice() {
    let source = include_str!(
        "../unions/generated/known_inline_query_result_inline_query_result_voice.json"
    );
    let value = round_trip::<InlineQueryResult>(source);
    let _: InlineQueryResultVoice = round_trip(source);
    assert!(matches!(value, InlineQueryResult::Voice(_)));
}
#[test]
fn fixture_unions_generated_known_input_media_input_media_animation() {
    let source = include_str!("../unions/generated/known_input_media_input_media_animation.json");
    let value = round_trip::<InputMedia>(source);
    let _: InputMediaAnimation = round_trip(source);
    assert!(matches!(value, InputMedia::Animation(_)));
}
#[test]
fn fixture_unions_generated_known_input_media_input_media_audio() {
    let source = include_str!("../unions/generated/known_input_media_input_media_audio.json");
    let value = round_trip::<InputMedia>(source);
    let _: InputMediaAudio = round_trip(source);
    assert!(matches!(value, InputMedia::Audio(_)));
}
#[test]
fn fixture_unions_generated_known_input_media_input_media_document() {
    let source = include_str!("../unions/generated/known_input_media_input_media_document.json");
    let value = round_trip::<InputMedia>(source);
    let _: InputMediaDocument = round_trip(source);
    assert!(matches!(value, InputMedia::Document(_)));
}
#[test]
fn fixture_unions_generated_known_input_media_input_media_live_photo() {
    let source = include_str!("../unions/generated/known_input_media_input_media_live_photo.json");
    let value = round_trip::<InputMedia>(source);
    let _: InputMediaLivePhoto = round_trip(source);
    assert!(matches!(value, InputMedia::LivePhoto(_)));
}
#[test]
fn fixture_unions_generated_known_input_media_input_media_photo() {
    let source = include_str!("../unions/generated/known_input_media_input_media_photo.json");
    let value = round_trip::<InputMedia>(source);
    let _: InputMediaPhoto = round_trip(source);
    assert!(matches!(value, InputMedia::Photo(_)));
}
#[test]
fn fixture_unions_generated_known_input_media_input_media_video() {
    let source = include_str!("../unions/generated/known_input_media_input_media_video.json");
    let value = round_trip::<InputMedia>(source);
    let _: InputMediaVideo = round_trip(source);
    assert!(matches!(value, InputMedia::Video(_)));
}
#[test]
fn fixture_unions_generated_known_input_message_content_input_contact_message_content() {
    let source = include_str!(
        "../unions/generated/known_input_message_content_input_contact_message_content.json"
    );
    let value = round_trip::<InputMessageContent>(source);
    let _: InputContactMessageContent = round_trip(source);
    assert!(matches!(value, InputMessageContent::Unknown(_)));
}
#[test]
fn fixture_unions_generated_known_input_message_content_input_invoice_message_content() {
    let source = include_str!(
        "../unions/generated/known_input_message_content_input_invoice_message_content.json"
    );
    let value = round_trip::<InputMessageContent>(source);
    let _: InputInvoiceMessageContent = round_trip(source);
    assert!(matches!(value, InputMessageContent::Unknown(_)));
}
#[test]
fn fixture_unions_generated_known_input_message_content_input_location_message_content() {
    let source = include_str!(
        "../unions/generated/known_input_message_content_input_location_message_content.json"
    );
    let value = round_trip::<InputMessageContent>(source);
    let _: InputLocationMessageContent = round_trip(source);
    assert!(matches!(value, InputMessageContent::Unknown(_)));
}
#[test]
fn fixture_unions_generated_known_input_message_content_input_rich_message_content() {
    let source = include_str!(
        "../unions/generated/known_input_message_content_input_rich_message_content.json"
    );
    let value = round_trip::<InputMessageContent>(source);
    let _: InputRichMessageContent = round_trip(source);
    assert!(matches!(value, InputMessageContent::Unknown(_)));
}
#[test]
fn fixture_unions_generated_known_input_message_content_input_shared_widget_message_content() {
    let source = include_str!(
        "../unions/generated/known_input_message_content_input_shared_widget_message_content.json"
    );
    let value = round_trip::<InputMessageContent>(source);
    let _: InputSharedWidgetMessageContent = round_trip(source);
    assert!(matches!(value, InputMessageContent::Unknown(_)));
}
#[test]
fn fixture_unions_generated_known_input_message_content_input_text_message_content() {
    let source = include_str!(
        "../unions/generated/known_input_message_content_input_text_message_content.json"
    );
    let value = round_trip::<InputMessageContent>(source);
    let _: InputTextMessageContent = round_trip(source);
    assert!(matches!(value, InputMessageContent::Unknown(_)));
}
#[test]
fn fixture_unions_generated_known_input_message_content_input_venue_message_content() {
    let source = include_str!(
        "../unions/generated/known_input_message_content_input_venue_message_content.json"
    );
    let value = round_trip::<InputMessageContent>(source);
    let _: InputVenueMessageContent = round_trip(source);
    assert!(matches!(value, InputMessageContent::Unknown(_)));
}
#[test]
fn fixture_unions_generated_known_input_message_content_input_widget_message_content() {
    let source = include_str!(
        "../unions/generated/known_input_message_content_input_widget_message_content.json"
    );
    let value = round_trip::<InputMessageContent>(source);
    let _: InputWidgetMessageContent = round_trip(source);
    assert!(matches!(value, InputMessageContent::Unknown(_)));
}
#[test]
fn fixture_unions_generated_known_input_paid_media_input_paid_media_live_photo() {
    let source =
        include_str!("../unions/generated/known_input_paid_media_input_paid_media_live_photo.json");
    let value = round_trip::<InputPaidMedia>(source);
    let _: InputPaidMediaLivePhoto = round_trip(source);
    assert!(matches!(value, InputPaidMedia::LivePhoto(_)));
}
#[test]
fn fixture_unions_generated_known_input_paid_media_input_paid_media_photo() {
    let source =
        include_str!("../unions/generated/known_input_paid_media_input_paid_media_photo.json");
    let value = round_trip::<InputPaidMedia>(source);
    let _: InputPaidMediaPhoto = round_trip(source);
    assert!(matches!(value, InputPaidMedia::Photo(_)));
}
#[test]
fn fixture_unions_generated_known_input_paid_media_input_paid_media_video() {
    let source =
        include_str!("../unions/generated/known_input_paid_media_input_paid_media_video.json");
    let value = round_trip::<InputPaidMedia>(source);
    let _: InputPaidMediaVideo = round_trip(source);
    assert!(matches!(value, InputPaidMedia::Video(_)));
}
#[test]
fn fixture_unions_generated_known_input_poll_media_input_media_animation() {
    let source =
        include_str!("../unions/generated/known_input_poll_media_input_media_animation.json");
    let value = round_trip::<InputPollMedia>(source);
    let _: InputMediaAnimation = round_trip(source);
    assert!(matches!(value, InputPollMedia::InputMediaAnimation(_)));
}
#[test]
fn fixture_unions_generated_known_input_poll_media_input_media_audio() {
    let source = include_str!("../unions/generated/known_input_poll_media_input_media_audio.json");
    let value = round_trip::<InputPollMedia>(source);
    let _: InputMediaAudio = round_trip(source);
    assert!(matches!(value, InputPollMedia::InputMediaAudio(_)));
}
#[test]
fn fixture_unions_generated_known_input_poll_media_input_media_document() {
    let source =
        include_str!("../unions/generated/known_input_poll_media_input_media_document.json");
    let value = round_trip::<InputPollMedia>(source);
    let _: InputMediaDocument = round_trip(source);
    assert!(matches!(value, InputPollMedia::InputMediaDocument(_)));
}
#[test]
fn fixture_unions_generated_known_input_poll_media_input_media_live_photo() {
    let source =
        include_str!("../unions/generated/known_input_poll_media_input_media_live_photo.json");
    let value = round_trip::<InputPollMedia>(source);
    let _: InputMediaLivePhoto = round_trip(source);
    assert!(matches!(value, InputPollMedia::InputMediaLivePhoto(_)));
}
#[test]
fn fixture_unions_generated_known_input_poll_media_input_media_location() {
    let source =
        include_str!("../unions/generated/known_input_poll_media_input_media_location.json");
    let value = round_trip::<InputPollMedia>(source);
    let _: InputMediaLocation = round_trip(source);
    assert!(matches!(value, InputPollMedia::InputMediaLocation(_)));
}
#[test]
fn fixture_unions_generated_known_input_poll_media_input_media_photo() {
    let source = include_str!("../unions/generated/known_input_poll_media_input_media_photo.json");
    let value = round_trip::<InputPollMedia>(source);
    let _: InputMediaPhoto = round_trip(source);
    assert!(matches!(value, InputPollMedia::InputMediaPhoto(_)));
}
#[test]
fn fixture_unions_generated_known_input_poll_media_input_media_venue() {
    let source = include_str!("../unions/generated/known_input_poll_media_input_media_venue.json");
    let value = round_trip::<InputPollMedia>(source);
    let _: InputMediaVenue = round_trip(source);
    assert!(matches!(value, InputPollMedia::InputMediaVenue(_)));
}
#[test]
fn fixture_unions_generated_known_input_poll_media_input_media_video() {
    let source = include_str!("../unions/generated/known_input_poll_media_input_media_video.json");
    let value = round_trip::<InputPollMedia>(source);
    let _: InputMediaVideo = round_trip(source);
    assert!(matches!(value, InputPollMedia::InputMediaVideo(_)));
}
#[test]
fn fixture_unions_generated_known_input_poll_option_media_input_media_animation() {
    let source = include_str!(
        "../unions/generated/known_input_poll_option_media_input_media_animation.json"
    );
    let value = round_trip::<InputPollOptionMedia>(source);
    let _: InputMediaAnimation = round_trip(source);
    assert!(matches!(
        value,
        InputPollOptionMedia::InputMediaAnimation(_)
    ));
}
#[test]
fn fixture_unions_generated_known_input_poll_option_media_input_media_link() {
    let source =
        include_str!("../unions/generated/known_input_poll_option_media_input_media_link.json");
    let value = round_trip::<InputPollOptionMedia>(source);
    let _: InputMediaLink = round_trip(source);
    assert!(matches!(value, InputPollOptionMedia::InputMediaLink(_)));
}
#[test]
fn fixture_unions_generated_known_input_poll_option_media_input_media_live_photo() {
    let source = include_str!(
        "../unions/generated/known_input_poll_option_media_input_media_live_photo.json"
    );
    let value = round_trip::<InputPollOptionMedia>(source);
    let _: InputMediaLivePhoto = round_trip(source);
    assert!(matches!(
        value,
        InputPollOptionMedia::InputMediaLivePhoto(_)
    ));
}
#[test]
fn fixture_unions_generated_known_input_poll_option_media_input_media_location() {
    let source =
        include_str!("../unions/generated/known_input_poll_option_media_input_media_location.json");
    let value = round_trip::<InputPollOptionMedia>(source);
    let _: InputMediaLocation = round_trip(source);
    assert!(matches!(value, InputPollOptionMedia::InputMediaLocation(_)));
}
#[test]
fn fixture_unions_generated_known_input_poll_option_media_input_media_photo() {
    let source =
        include_str!("../unions/generated/known_input_poll_option_media_input_media_photo.json");
    let value = round_trip::<InputPollOptionMedia>(source);
    let _: InputMediaPhoto = round_trip(source);
    assert!(matches!(value, InputPollOptionMedia::InputMediaPhoto(_)));
}
#[test]
fn fixture_unions_generated_known_input_poll_option_media_input_media_sticker() {
    let source =
        include_str!("../unions/generated/known_input_poll_option_media_input_media_sticker.json");
    let value = round_trip::<InputPollOptionMedia>(source);
    let _: InputMediaSticker = round_trip(source);
    assert!(matches!(value, InputPollOptionMedia::InputMediaSticker(_)));
}
#[test]
fn fixture_unions_generated_known_input_poll_option_media_input_media_venue() {
    let source =
        include_str!("../unions/generated/known_input_poll_option_media_input_media_venue.json");
    let value = round_trip::<InputPollOptionMedia>(source);
    let _: InputMediaVenue = round_trip(source);
    assert!(matches!(value, InputPollOptionMedia::InputMediaVenue(_)));
}
#[test]
fn fixture_unions_generated_known_input_poll_option_media_input_media_video() {
    let source =
        include_str!("../unions/generated/known_input_poll_option_media_input_media_video.json");
    let value = round_trip::<InputPollOptionMedia>(source);
    let _: InputMediaVideo = round_trip(source);
    assert!(matches!(value, InputPollOptionMedia::InputMediaVideo(_)));
}
#[test]
fn fixture_unions_generated_known_input_profile_photo_input_profile_photo_animated() {
    let source = include_str!(
        "../unions/generated/known_input_profile_photo_input_profile_photo_animated.json"
    );
    let value = round_trip::<InputProfilePhoto>(source);
    let _: InputProfilePhotoAnimated = round_trip(source);
    assert!(matches!(value, InputProfilePhoto::Animated(_)));
}
#[test]
fn fixture_unions_generated_known_input_profile_photo_input_profile_photo_static() {
    let source = include_str!(
        "../unions/generated/known_input_profile_photo_input_profile_photo_static.json"
    );
    let value = round_trip::<InputProfilePhoto>(source);
    let _: InputProfilePhotoStatic = round_trip(source);
    assert!(matches!(value, InputProfilePhoto::Static(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_anchor() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_anchor.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockAnchor = round_trip(source);
    assert!(matches!(value, InputRichBlock::Anchor(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_animation() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_animation.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockAnimation = round_trip(source);
    assert!(matches!(value, InputRichBlock::Animation(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_audio() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_audio.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockAudio = round_trip(source);
    assert!(matches!(value, InputRichBlock::Audio(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_block_quotation() {
    let source = include_str!(
        "../unions/generated/known_input_rich_block_input_rich_block_block_quotation.json"
    );
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockBlockQuotation = round_trip(source);
    assert!(matches!(value, InputRichBlock::BlockQuotation(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_buttons() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_buttons.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockButtons = round_trip(source);
    assert!(matches!(value, InputRichBlock::Buttons(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_collage() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_collage.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockCollage = round_trip(source);
    assert!(matches!(value, InputRichBlock::Collage(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_details() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_details.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockDetails = round_trip(source);
    assert!(matches!(value, InputRichBlock::Details(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_divider() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_divider.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockDivider = round_trip(source);
    assert!(matches!(value, InputRichBlock::Divider(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_document() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_document.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockDocument = round_trip(source);
    assert!(matches!(value, InputRichBlock::Document(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_expandable_block_quotation() {
    let source = include_str!(
        "../unions/generated/known_input_rich_block_input_rich_block_expandable_block_quotation.json"
    );
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockExpandableBlockQuotationWithBlocks = round_trip(source);
    assert!(matches!(
        value,
        InputRichBlock::ExpandableBlockQuotationWithBlocks(_)
    ));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_footer() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_footer.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockFooter = round_trip(source);
    assert!(matches!(value, InputRichBlock::Footer(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_list() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_list.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockList = round_trip(source);
    assert!(matches!(value, InputRichBlock::List(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_map() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_map.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockMap = round_trip(source);
    assert!(matches!(value, InputRichBlock::Map(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_mathematical_expression() {
    let source = include_str!(
        "../unions/generated/known_input_rich_block_input_rich_block_mathematical_expression.json"
    );
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockMathematicalExpression = round_trip(source);
    assert!(matches!(value, InputRichBlock::MathematicalExpression(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_paragraph() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_paragraph.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockParagraph = round_trip(source);
    assert!(matches!(value, InputRichBlock::Paragraph(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_photo() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_photo.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockPhoto = round_trip(source);
    assert!(matches!(value, InputRichBlock::Photo(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_preformatted() {
    let source = include_str!(
        "../unions/generated/known_input_rich_block_input_rich_block_preformatted.json"
    );
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockPreformatted = round_trip(source);
    assert!(matches!(value, InputRichBlock::Preformatted(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_pull_quotation() {
    let source = include_str!(
        "../unions/generated/known_input_rich_block_input_rich_block_pull_quotation.json"
    );
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockPullQuotation = round_trip(source);
    assert!(matches!(value, InputRichBlock::PullQuotation(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_section_heading() {
    let source = include_str!(
        "../unions/generated/known_input_rich_block_input_rich_block_section_heading.json"
    );
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockSectionHeading = round_trip(source);
    assert!(matches!(value, InputRichBlock::SectionHeading(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_slideshow() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_slideshow.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockSlideshow = round_trip(source);
    assert!(matches!(value, InputRichBlock::Slideshow(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_table() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_table.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockTable = round_trip(source);
    assert!(matches!(value, InputRichBlock::Table(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_thinking() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_thinking.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockThinking = round_trip(source);
    assert!(matches!(value, InputRichBlock::Thinking(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_video() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_video.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockVideo = round_trip(source);
    assert!(matches!(value, InputRichBlock::Video(_)));
}
#[test]
fn fixture_unions_generated_known_input_rich_block_input_rich_block_voice_note() {
    let source =
        include_str!("../unions/generated/known_input_rich_block_input_rich_block_voice_note.json");
    let value = round_trip::<InputRichBlock>(source);
    let _: InputRichBlockVoiceNote = round_trip(source);
    assert!(matches!(value, InputRichBlock::VoiceNote(_)));
}
#[test]
fn fixture_unions_generated_known_input_story_content_input_story_content_photo() {
    let source = include_str!(
        "../unions/generated/known_input_story_content_input_story_content_photo.json"
    );
    let value = round_trip::<InputStoryContent>(source);
    let _: InputStoryContentPhoto = round_trip(source);
    assert!(matches!(value, InputStoryContent::Photo(_)));
}
#[test]
fn fixture_unions_generated_known_input_story_content_input_story_content_video() {
    let source = include_str!(
        "../unions/generated/known_input_story_content_input_story_content_video.json"
    );
    let value = round_trip::<InputStoryContent>(source);
    let _: InputStoryContentVideo = round_trip(source);
    assert!(matches!(value, InputStoryContent::Video(_)));
}
#[test]
fn fixture_unions_generated_known_maybe_inaccessible_message_inaccessible_message() {
    let source = include_str!(
        "../unions/generated/known_maybe_inaccessible_message_inaccessible_message.json"
    );
    let value = round_trip::<MaybeInaccessibleMessage>(source);
    let _: InaccessibleMessage = round_trip(source);
    assert!(matches!(
        value,
        MaybeInaccessibleMessage::InaccessibleMessage(_)
    ));
}
#[test]
fn fixture_unions_generated_known_maybe_inaccessible_message_message() {
    let source = include_str!("../unions/generated/known_maybe_inaccessible_message_message.json");
    let value = round_trip::<MaybeInaccessibleMessage>(source);
    let _: Message = round_trip(source);
    assert!(matches!(value, MaybeInaccessibleMessage::Message(_)));
}
#[test]
fn fixture_unions_generated_known_menu_button_menu_button_commands() {
    let source = include_str!("../unions/generated/known_menu_button_menu_button_commands.json");
    let value = round_trip::<MenuButton>(source);
    let _: MenuButtonCommands = round_trip(source);
    assert!(matches!(value, MenuButton::Commands(_)));
}
#[test]
fn fixture_unions_generated_known_menu_button_menu_button_default() {
    let source = include_str!("../unions/generated/known_menu_button_menu_button_default.json");
    let value = round_trip::<MenuButton>(source);
    let _: MenuButtonDefault = round_trip(source);
    assert!(matches!(value, MenuButton::Default(_)));
}
#[test]
fn fixture_unions_generated_known_menu_button_menu_button_web_app() {
    let source = include_str!("../unions/generated/known_menu_button_menu_button_web_app.json");
    let value = round_trip::<MenuButton>(source);
    let _: MenuButtonWebApp = round_trip(source);
    assert!(matches!(value, MenuButton::WebApp(_)));
}
#[test]
fn fixture_unions_generated_known_message_origin_message_origin_channel() {
    let source =
        include_str!("../unions/generated/known_message_origin_message_origin_channel.json");
    let value = round_trip::<MessageOrigin>(source);
    let _: MessageOriginChannel = round_trip(source);
    assert!(matches!(value, MessageOrigin::Channel(_)));
}
#[test]
fn fixture_unions_generated_known_message_origin_message_origin_chat() {
    let source = include_str!("../unions/generated/known_message_origin_message_origin_chat.json");
    let value = round_trip::<MessageOrigin>(source);
    let _: MessageOriginChat = round_trip(source);
    assert!(matches!(value, MessageOrigin::Chat(_)));
}
#[test]
fn fixture_unions_generated_known_message_origin_message_origin_hidden_user() {
    let source =
        include_str!("../unions/generated/known_message_origin_message_origin_hidden_user.json");
    let value = round_trip::<MessageOrigin>(source);
    let _: MessageOriginHiddenUser = round_trip(source);
    assert!(matches!(value, MessageOrigin::HiddenUser(_)));
}
#[test]
fn fixture_unions_generated_known_message_origin_message_origin_user() {
    let source = include_str!("../unions/generated/known_message_origin_message_origin_user.json");
    let value = round_trip::<MessageOrigin>(source);
    let _: MessageOriginUser = round_trip(source);
    assert!(matches!(value, MessageOrigin::User(_)));
}
#[test]
fn fixture_unions_generated_known_owned_gift_owned_gift_regular() {
    let source = include_str!("../unions/generated/known_owned_gift_owned_gift_regular.json");
    let value = round_trip::<OwnedGift>(source);
    let _: OwnedGiftRegular = round_trip(source);
    assert!(matches!(value, OwnedGift::Regular(_)));
}
#[test]
fn fixture_unions_generated_known_owned_gift_owned_gift_unique() {
    let source = include_str!("../unions/generated/known_owned_gift_owned_gift_unique.json");
    let value = round_trip::<OwnedGift>(source);
    let _: OwnedGiftUnique = round_trip(source);
    assert!(matches!(value, OwnedGift::Unique(_)));
}
#[test]
fn fixture_unions_generated_known_paid_media_paid_media_live_photo() {
    let source = include_str!("../unions/generated/known_paid_media_paid_media_live_photo.json");
    let value = round_trip::<PaidMedia>(source);
    let _: PaidMediaLivePhoto = round_trip(source);
    assert!(matches!(value, PaidMedia::LivePhoto(_)));
}
#[test]
fn fixture_unions_generated_known_paid_media_paid_media_photo() {
    let source = include_str!("../unions/generated/known_paid_media_paid_media_photo.json");
    let value = round_trip::<PaidMedia>(source);
    let _: PaidMediaPhoto = round_trip(source);
    assert!(matches!(value, PaidMedia::Photo(_)));
}
#[test]
fn fixture_unions_generated_known_paid_media_paid_media_preview() {
    let source = include_str!("../unions/generated/known_paid_media_paid_media_preview.json");
    let value = round_trip::<PaidMedia>(source);
    let _: PaidMediaPreview = round_trip(source);
    assert!(matches!(value, PaidMedia::Preview(_)));
}
#[test]
fn fixture_unions_generated_known_paid_media_paid_media_video() {
    let source = include_str!("../unions/generated/known_paid_media_paid_media_video.json");
    let value = round_trip::<PaidMedia>(source);
    let _: PaidMediaVideo = round_trip(source);
    assert!(matches!(value, PaidMedia::Video(_)));
}
#[test]
fn fixture_unions_generated_known_passport_element_error_passport_element_error_data_field() {
    let source = include_str!(
        "../unions/generated/known_passport_element_error_passport_element_error_data_field.json"
    );
    let value = round_trip::<PassportElementError>(source);
    let _: PassportElementErrorDataField = round_trip(source);
    assert!(matches!(value, PassportElementError::DataField(_)));
}
#[test]
fn fixture_unions_generated_known_passport_element_error_passport_element_error_file() {
    let source = include_str!(
        "../unions/generated/known_passport_element_error_passport_element_error_file.json"
    );
    let value = round_trip::<PassportElementError>(source);
    let _: PassportElementErrorFile = round_trip(source);
    assert!(matches!(value, PassportElementError::File(_)));
}
#[test]
fn fixture_unions_generated_known_passport_element_error_passport_element_error_files() {
    let source = include_str!(
        "../unions/generated/known_passport_element_error_passport_element_error_files.json"
    );
    let value = round_trip::<PassportElementError>(source);
    let _: PassportElementErrorFiles = round_trip(source);
    assert!(matches!(value, PassportElementError::Files(_)));
}
#[test]
fn fixture_unions_generated_known_passport_element_error_passport_element_error_front_side() {
    let source = include_str!(
        "../unions/generated/known_passport_element_error_passport_element_error_front_side.json"
    );
    let value = round_trip::<PassportElementError>(source);
    let _: PassportElementErrorFrontSide = round_trip(source);
    assert!(matches!(value, PassportElementError::FrontSide(_)));
}
#[test]
fn fixture_unions_generated_known_passport_element_error_passport_element_error_reverse_side() {
    let source = include_str!(
        "../unions/generated/known_passport_element_error_passport_element_error_reverse_side.json"
    );
    let value = round_trip::<PassportElementError>(source);
    let _: PassportElementErrorReverseSide = round_trip(source);
    assert!(matches!(value, PassportElementError::ReverseSide(_)));
}
#[test]
fn fixture_unions_generated_known_passport_element_error_passport_element_error_selfie() {
    let source = include_str!(
        "../unions/generated/known_passport_element_error_passport_element_error_selfie.json"
    );
    let value = round_trip::<PassportElementError>(source);
    let _: PassportElementErrorSelfie = round_trip(source);
    assert!(matches!(value, PassportElementError::Selfie(_)));
}
#[test]
fn fixture_unions_generated_known_passport_element_error_passport_element_error_translation_file() {
    let source = include_str!(
        "../unions/generated/known_passport_element_error_passport_element_error_translation_file.json"
    );
    let value = round_trip::<PassportElementError>(source);
    let _: PassportElementErrorTranslationFile = round_trip(source);
    assert!(matches!(value, PassportElementError::TranslationFile(_)));
}
#[test]
fn fixture_unions_generated_known_passport_element_error_passport_element_error_translation_files()
{
    let source = include_str!(
        "../unions/generated/known_passport_element_error_passport_element_error_translation_files.json"
    );
    let value = round_trip::<PassportElementError>(source);
    let _: PassportElementErrorTranslationFiles = round_trip(source);
    assert!(matches!(value, PassportElementError::TranslationFiles(_)));
}
#[test]
fn fixture_unions_generated_known_passport_element_error_passport_element_error_unspecified() {
    let source = include_str!(
        "../unions/generated/known_passport_element_error_passport_element_error_unspecified.json"
    );
    let value = round_trip::<PassportElementError>(source);
    let _: PassportElementErrorUnspecified = round_trip(source);
    assert!(matches!(value, PassportElementError::Unspecified(_)));
}
#[test]
fn fixture_unions_generated_known_reaction_type_reaction_type_custom_emoji() {
    let source =
        include_str!("../unions/generated/known_reaction_type_reaction_type_custom_emoji.json");
    let value = round_trip::<ReactionType>(source);
    let _: ReactionTypeCustomEmoji = round_trip(source);
    assert!(matches!(value, ReactionType::CustomEmoji(_)));
}
#[test]
fn fixture_unions_generated_known_reaction_type_reaction_type_emoji() {
    let source = include_str!("../unions/generated/known_reaction_type_reaction_type_emoji.json");
    let value = round_trip::<ReactionType>(source);
    let _: ReactionTypeEmoji = round_trip(source);
    assert!(matches!(value, ReactionType::Emoji(_)));
}
#[test]
fn fixture_unions_generated_known_reaction_type_reaction_type_paid() {
    let source = include_str!("../unions/generated/known_reaction_type_reaction_type_paid.json");
    let value = round_trip::<ReactionType>(source);
    let _: ReactionTypePaid = round_trip(source);
    assert!(matches!(value, ReactionType::Paid(_)));
}
#[test]
fn fixture_unions_generated_known_revenue_withdrawal_state_revenue_withdrawal_state_failed() {
    let source = include_str!(
        "../unions/generated/known_revenue_withdrawal_state_revenue_withdrawal_state_failed.json"
    );
    let value = round_trip::<RevenueWithdrawalState>(source);
    let _: RevenueWithdrawalStateFailed = round_trip(source);
    assert!(matches!(value, RevenueWithdrawalState::Failed(_)));
}
#[test]
fn fixture_unions_generated_known_revenue_withdrawal_state_revenue_withdrawal_state_pending() {
    let source = include_str!(
        "../unions/generated/known_revenue_withdrawal_state_revenue_withdrawal_state_pending.json"
    );
    let value = round_trip::<RevenueWithdrawalState>(source);
    let _: RevenueWithdrawalStatePending = round_trip(source);
    assert!(matches!(value, RevenueWithdrawalState::Pending(_)));
}
#[test]
fn fixture_unions_generated_known_revenue_withdrawal_state_revenue_withdrawal_state_succeeded() {
    let source = include_str!(
        "../unions/generated/known_revenue_withdrawal_state_revenue_withdrawal_state_succeeded.json"
    );
    let value = round_trip::<RevenueWithdrawalState>(source);
    let _: RevenueWithdrawalStateSucceeded = round_trip(source);
    assert!(matches!(value, RevenueWithdrawalState::Succeeded(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_anchor() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_anchor.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockAnchor = round_trip(source);
    assert!(matches!(value, RichBlock::Anchor(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_animation() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_animation.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockAnimation = round_trip(source);
    assert!(matches!(value, RichBlock::Animation(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_audio() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_audio.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockAudio = round_trip(source);
    assert!(matches!(value, RichBlock::Audio(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_block_quotation() {
    let source =
        include_str!("../unions/generated/known_rich_block_rich_block_block_quotation.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockBlockQuotation = round_trip(source);
    assert!(matches!(value, RichBlock::BlockQuotation(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_buttons() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_buttons.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockButtons = round_trip(source);
    assert!(matches!(value, RichBlock::Buttons(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_collage() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_collage.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockCollage = round_trip(source);
    assert!(matches!(value, RichBlock::Collage(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_details() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_details.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockDetails = round_trip(source);
    assert!(matches!(value, RichBlock::Details(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_divider() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_divider.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockDivider = round_trip(source);
    assert!(matches!(value, RichBlock::Divider(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_document() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_document.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockDocument = round_trip(source);
    assert!(matches!(value, RichBlock::Document(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_expandable_block_quotation() {
    let source = include_str!(
        "../unions/generated/known_rich_block_rich_block_expandable_block_quotation.json"
    );
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockExpandableBlockQuotationWithBlocks = round_trip(source);
    assert!(matches!(
        value,
        RichBlock::ExpandableBlockQuotationWithBlocks(_)
    ));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_footer() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_footer.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockFooter = round_trip(source);
    assert!(matches!(value, RichBlock::Footer(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_list() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_list.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockList = round_trip(source);
    assert!(matches!(value, RichBlock::List(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_map() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_map.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockMap = round_trip(source);
    assert!(matches!(value, RichBlock::Map(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_mathematical_expression() {
    let source = include_str!(
        "../unions/generated/known_rich_block_rich_block_mathematical_expression.json"
    );
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockMathematicalExpression = round_trip(source);
    assert!(matches!(value, RichBlock::MathematicalExpression(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_paragraph() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_paragraph.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockParagraph = round_trip(source);
    assert!(matches!(value, RichBlock::Paragraph(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_photo() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_photo.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockPhoto = round_trip(source);
    assert!(matches!(value, RichBlock::Photo(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_preformatted() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_preformatted.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockPreformatted = round_trip(source);
    assert!(matches!(value, RichBlock::Preformatted(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_pull_quotation() {
    let source =
        include_str!("../unions/generated/known_rich_block_rich_block_pull_quotation.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockPullQuotation = round_trip(source);
    assert!(matches!(value, RichBlock::PullQuotation(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_section_heading() {
    let source =
        include_str!("../unions/generated/known_rich_block_rich_block_section_heading.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockSectionHeading = round_trip(source);
    assert!(matches!(value, RichBlock::SectionHeading(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_slideshow() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_slideshow.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockSlideshow = round_trip(source);
    assert!(matches!(value, RichBlock::Slideshow(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_table() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_table.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockTable = round_trip(source);
    assert!(matches!(value, RichBlock::Table(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_thinking() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_thinking.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockThinking = round_trip(source);
    assert!(matches!(value, RichBlock::Thinking(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_video() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_video.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockVideo = round_trip(source);
    assert!(matches!(value, RichBlock::Video(_)));
}
#[test]
fn fixture_unions_generated_known_rich_block_rich_block_voice_note() {
    let source = include_str!("../unions/generated/known_rich_block_rich_block_voice_note.json");
    let value = round_trip::<RichBlock>(source);
    let _: RichBlockVoiceNote = round_trip(source);
    assert!(matches!(value, RichBlock::VoiceNote(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_array() {
    let source = include_str!("../unions/generated/known_rich_text_array.json");
    let value = round_trip::<RichText>(source);
    assert!(matches!(value, RichText::Array(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_anchor() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_anchor.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextAnchor = round_trip(source);
    assert!(matches!(value, RichText::Anchor(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_anchor_link() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_anchor_link.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextAnchorLink = round_trip(source);
    assert!(matches!(value, RichText::AnchorLink(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_bank_card_number() {
    let source =
        include_str!("../unions/generated/known_rich_text_rich_text_bank_card_number.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextBankCardNumber = round_trip(source);
    assert!(matches!(value, RichText::BankCardNumber(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_bold() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_bold.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextBold = round_trip(source);
    assert!(matches!(value, RichText::Bold(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_bot_command() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_bot_command.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextBotCommand = round_trip(source);
    assert!(matches!(value, RichText::BotCommand(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_button() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_button.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextButton = round_trip(source);
    assert!(matches!(value, RichText::Button(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_cashtag() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_cashtag.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextCashtag = round_trip(source);
    assert!(matches!(value, RichText::Cashtag(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_code() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_code.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextCode = round_trip(source);
    assert!(matches!(value, RichText::Code(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_custom_emoji() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_custom_emoji.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextCustomEmoji = round_trip(source);
    assert!(matches!(value, RichText::CustomEmoji(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_date_time() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_date_time.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextDateTime = round_trip(source);
    assert!(matches!(value, RichText::DateTime(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_email_address() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_email_address.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextEmailAddress = round_trip(source);
    assert!(matches!(value, RichText::EmailAddress(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_hashtag() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_hashtag.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextHashtag = round_trip(source);
    assert!(matches!(value, RichText::Hashtag(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_italic() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_italic.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextItalic = round_trip(source);
    assert!(matches!(value, RichText::Italic(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_marked() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_marked.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextMarked = round_trip(source);
    assert!(matches!(value, RichText::Marked(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_mathematical_expression() {
    let source =
        include_str!("../unions/generated/known_rich_text_rich_text_mathematical_expression.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextMathematicalExpression = round_trip(source);
    assert!(matches!(value, RichText::MathematicalExpression(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_mention() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_mention.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextMention = round_trip(source);
    assert!(matches!(value, RichText::Mention(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_phone_number() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_phone_number.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextPhoneNumber = round_trip(source);
    assert!(matches!(value, RichText::PhoneNumber(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_reference() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_reference.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextReference = round_trip(source);
    assert!(matches!(value, RichText::Reference(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_reference_link() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_reference_link.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextReferenceLink = round_trip(source);
    assert!(matches!(value, RichText::ReferenceLink(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_spoiler() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_spoiler.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextSpoiler = round_trip(source);
    assert!(matches!(value, RichText::Spoiler(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_strikethrough() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_strikethrough.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextStrikethrough = round_trip(source);
    assert!(matches!(value, RichText::Strikethrough(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_subscript() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_subscript.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextSubscript = round_trip(source);
    assert!(matches!(value, RichText::Subscript(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_superscript() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_superscript.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextSuperscript = round_trip(source);
    assert!(matches!(value, RichText::Superscript(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_text_mention() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_text_mention.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextTextMention = round_trip(source);
    assert!(matches!(value, RichText::TextMention(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_ton_address() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_ton_address.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextTonAddress = round_trip(source);
    assert!(matches!(value, RichText::TonAddress(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_underline() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_underline.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextUnderline = round_trip(source);
    assert!(matches!(value, RichText::Underline(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_rich_text_url() {
    let source = include_str!("../unions/generated/known_rich_text_rich_text_url.json");
    let value = round_trip::<RichText>(source);
    let _: RichTextUrl = round_trip(source);
    assert!(matches!(value, RichText::Url(_)));
}
#[test]
fn fixture_unions_generated_known_rich_text_string() {
    let source = include_str!("../unions/generated/known_rich_text_string.json");
    let value = round_trip::<RichText>(source);
    assert!(matches!(value, RichText::String(_)));
}
#[test]
fn fixture_unions_generated_known_story_area_type_story_area_type_link() {
    let source =
        include_str!("../unions/generated/known_story_area_type_story_area_type_link.json");
    let value = round_trip::<StoryAreaType>(source);
    let _: StoryAreaTypeLink = round_trip(source);
    assert!(matches!(value, StoryAreaType::Link(_)));
}
#[test]
fn fixture_unions_generated_known_story_area_type_story_area_type_location() {
    let source =
        include_str!("../unions/generated/known_story_area_type_story_area_type_location.json");
    let value = round_trip::<StoryAreaType>(source);
    let _: StoryAreaTypeLocation = round_trip(source);
    assert!(matches!(value, StoryAreaType::Location(_)));
}
#[test]
fn fixture_unions_generated_known_story_area_type_story_area_type_suggested_reaction() {
    let source = include_str!(
        "../unions/generated/known_story_area_type_story_area_type_suggested_reaction.json"
    );
    let value = round_trip::<StoryAreaType>(source);
    let _: StoryAreaTypeSuggestedReaction = round_trip(source);
    assert!(matches!(value, StoryAreaType::SuggestedReaction(_)));
}
#[test]
fn fixture_unions_generated_known_story_area_type_story_area_type_unique_gift() {
    let source =
        include_str!("../unions/generated/known_story_area_type_story_area_type_unique_gift.json");
    let value = round_trip::<StoryAreaType>(source);
    let _: StoryAreaTypeUniqueGift = round_trip(source);
    assert!(matches!(value, StoryAreaType::UniqueGift(_)));
}
#[test]
fn fixture_unions_generated_known_story_area_type_story_area_type_weather() {
    let source =
        include_str!("../unions/generated/known_story_area_type_story_area_type_weather.json");
    let value = round_trip::<StoryAreaType>(source);
    let _: StoryAreaTypeWeather = round_trip(source);
    assert!(matches!(value, StoryAreaType::Weather(_)));
}
#[test]
fn fixture_unions_generated_known_transaction_partner_transaction_partner_affiliate_program() {
    let source = include_str!(
        "../unions/generated/known_transaction_partner_transaction_partner_affiliate_program.json"
    );
    let value = round_trip::<TransactionPartner>(source);
    let _: TransactionPartnerAffiliateProgram = round_trip(source);
    assert!(matches!(value, TransactionPartner::AffiliateProgram(_)));
}
#[test]
fn fixture_unions_generated_known_transaction_partner_transaction_partner_chat() {
    let source =
        include_str!("../unions/generated/known_transaction_partner_transaction_partner_chat.json");
    let value = round_trip::<TransactionPartner>(source);
    let _: TransactionPartnerChat = round_trip(source);
    assert!(matches!(value, TransactionPartner::Chat(_)));
}
#[test]
fn fixture_unions_generated_known_transaction_partner_transaction_partner_fragment() {
    let source = include_str!(
        "../unions/generated/known_transaction_partner_transaction_partner_fragment.json"
    );
    let value = round_trip::<TransactionPartner>(source);
    let _: TransactionPartnerFragment = round_trip(source);
    assert!(matches!(value, TransactionPartner::Fragment(_)));
}
#[test]
fn fixture_unions_generated_known_transaction_partner_transaction_partner_other() {
    let source = include_str!(
        "../unions/generated/known_transaction_partner_transaction_partner_other.json"
    );
    let value = round_trip::<TransactionPartner>(source);
    let _: TransactionPartnerOther = round_trip(source);
    assert!(matches!(value, TransactionPartner::Other(_)));
}
#[test]
fn fixture_unions_generated_known_transaction_partner_transaction_partner_telegram_ads() {
    let source = include_str!(
        "../unions/generated/known_transaction_partner_transaction_partner_telegram_ads.json"
    );
    let value = round_trip::<TransactionPartner>(source);
    let _: TransactionPartnerTelegramAds = round_trip(source);
    assert!(matches!(value, TransactionPartner::TelegramAds(_)));
}
#[test]
fn fixture_unions_generated_known_transaction_partner_transaction_partner_telegram_api() {
    let source = include_str!(
        "../unions/generated/known_transaction_partner_transaction_partner_telegram_api.json"
    );
    let value = round_trip::<TransactionPartner>(source);
    let _: TransactionPartnerTelegramApi = round_trip(source);
    assert!(matches!(value, TransactionPartner::TelegramApi(_)));
}
#[test]
fn fixture_unions_generated_known_transaction_partner_transaction_partner_user() {
    let source =
        include_str!("../unions/generated/known_transaction_partner_transaction_partner_user.json");
    let value = round_trip::<TransactionPartner>(source);
    let _: TransactionPartnerUser = round_trip(source);
    assert!(matches!(value, TransactionPartner::User(_)));
}
#[test]
fn fixture_unions_generated_known_widget_query_type_widget_query_type_data() {
    let source =
        include_str!("../unions/generated/known_widget_query_type_widget_query_type_data.json");
    let value = round_trip::<WidgetQueryType>(source);
    let _: WidgetQueryTypeData = round_trip(source);
    assert!(matches!(value, WidgetQueryType::Data(_)));
}
#[test]
fn fixture_unions_generated_known_widget_query_type_widget_query_type_sent_transaction() {
    let source = include_str!(
        "../unions/generated/known_widget_query_type_widget_query_type_sent_transaction.json"
    );
    let value = round_trip::<WidgetQueryType>(source);
    let _: WidgetQueryTypeSentTransaction = round_trip(source);
    assert!(matches!(value, WidgetQueryType::SentTransaction(_)));
}
#[test]
fn fixture_unions_generated_known_widget_query_type_widget_query_type_sign_data() {
    let source = include_str!(
        "../unions/generated/known_widget_query_type_widget_query_type_sign_data.json"
    );
    let value = round_trip::<WidgetQueryType>(source);
    let _: WidgetQueryTypeSignData = round_trip(source);
    assert!(matches!(value, WidgetQueryType::SignData(_)));
}
#[test]
fn fixture_updates_generated_future_fields() {
    let source = include_str!("../updates/generated/future_fields.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::Message(_)));
}
#[test]
fn fixture_updates_generated_future_float_round_trip() {
    let source = include_str!("../updates/generated/future_float_round_trip.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(&value.kind, UpdateKind::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_updates_generated_future_nested_messages() {
    let source = include_str!("../updates/generated/future_nested_messages.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::Message(_)));
}
#[test]
fn fixture_updates_generated_future_update() {
    let source = include_str!("../updates/generated/future_update.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(&value.kind, UpdateKind::Unknown(_)));
    preserves_json(&value, source);
}
#[test]
fn fixture_updates_generated_message_animation() {
    let source = include_str!("../updates/generated/message_animation.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Animation(_)));
    assert_eq!(message.content_type(), ContentType::Animation);
}
#[test]
fn fixture_updates_generated_message_audio() {
    let source = include_str!("../updates/generated/message_audio.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Audio(_)));
    assert_eq!(message.content_type(), ContentType::Audio);
}
#[test]
fn fixture_updates_generated_message_boost_added() {
    let source = include_str!("../updates/generated/message_boost_added.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::BoostAdded(_)));
    assert_eq!(message.content_type(), ContentType::BoostAdded);
}
#[test]
fn fixture_updates_generated_message_channel_chat_created() {
    let source = include_str!("../updates/generated/message_channel_chat_created.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::ChannelChatCreated
    ));
    assert_eq!(message.content_type(), ContentType::ChannelChatCreated);
}
#[test]
fn fixture_updates_generated_message_chat_background_set() {
    let source = include_str!("../updates/generated/message_chat_background_set.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::ChatBackgroundSet(_)
    ));
    assert_eq!(message.content_type(), ContentType::ChatBackgroundSet);
}
#[test]
fn fixture_updates_generated_message_chat_owner_changed() {
    let source = include_str!("../updates/generated/message_chat_owner_changed.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::ChatOwnerChanged(_)
    ));
    assert_eq!(message.content_type(), ContentType::ChatOwnerChanged);
}
#[test]
fn fixture_updates_generated_message_chat_owner_left() {
    let source = include_str!("../updates/generated/message_chat_owner_left.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::ChatOwnerLeft(_)
    ));
    assert_eq!(message.content_type(), ContentType::ChatOwnerLeft);
}
#[test]
fn fixture_updates_generated_message_chat_shared() {
    let source = include_str!("../updates/generated/message_chat_shared.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::ChatShared(_)));
    assert_eq!(message.content_type(), ContentType::ChatShared);
}
#[test]
fn fixture_updates_generated_message_checklist() {
    let source = include_str!("../updates/generated/message_checklist.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Checklist(_)));
    assert_eq!(message.content_type(), ContentType::Checklist);
}
#[test]
fn fixture_updates_generated_message_checklist_tasks_added() {
    let source = include_str!("../updates/generated/message_checklist_tasks_added.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::ChecklistTasksAdded(_)
    ));
    assert_eq!(message.content_type(), ContentType::ChecklistTasksAdded);
}
#[test]
fn fixture_updates_generated_message_checklist_tasks_done() {
    let source = include_str!("../updates/generated/message_checklist_tasks_done.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::ChecklistTasksDone(_)
    ));
    assert_eq!(message.content_type(), ContentType::ChecklistTasksDone);
}
#[test]
fn fixture_updates_generated_message_community_chat_added() {
    let source = include_str!("../updates/generated/message_community_chat_added.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::CommunityChatAdded(_)
    ));
    assert_eq!(message.content_type(), ContentType::CommunityChatAdded);
}
#[test]
fn fixture_updates_generated_message_community_chat_joined() {
    let source = include_str!("../updates/generated/message_community_chat_joined.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::CommunityChatJoined(_)
    ));
    assert_eq!(message.content_type(), ContentType::CommunityChatJoined);
}
#[test]
fn fixture_updates_generated_message_community_chat_removed() {
    let source = include_str!("../updates/generated/message_community_chat_removed.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::CommunityChatRemoved(_)
    ));
    assert_eq!(message.content_type(), ContentType::CommunityChatRemoved);
}
#[test]
fn fixture_updates_generated_message_connected_website() {
    let source = include_str!("../updates/generated/message_connected_website.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::ConnectedWebsite(_)
    ));
    assert_eq!(message.content_type(), ContentType::ConnectedWebsite);
}
#[test]
fn fixture_updates_generated_message_contact() {
    let source = include_str!("../updates/generated/message_contact.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Contact(_)));
    assert_eq!(message.content_type(), ContentType::Contact);
}
#[test]
fn fixture_updates_generated_message_delete_chat_photo() {
    let source = include_str!("../updates/generated/message_delete_chat_photo.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::DeleteChatPhoto));
    assert_eq!(message.content_type(), ContentType::DeleteChatPhoto);
}
#[test]
fn fixture_updates_generated_message_dice() {
    let source = include_str!("../updates/generated/message_dice.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Dice(_)));
    assert_eq!(message.content_type(), ContentType::Dice);
}
#[test]
fn fixture_updates_generated_message_direct_message_price_changed() {
    let source = include_str!("../updates/generated/message_direct_message_price_changed.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::DirectMessagePriceChanged(_)
    ));
    assert_eq!(
        message.content_type(),
        ContentType::DirectMessagePriceChanged
    );
}
#[test]
fn fixture_updates_generated_message_document() {
    let source = include_str!("../updates/generated/message_document.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Document(_)));
    assert_eq!(message.content_type(), ContentType::Document);
}
#[test]
fn fixture_updates_generated_message_forum_topic_closed() {
    let source = include_str!("../updates/generated/message_forum_topic_closed.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::ForumTopicClosed(_)
    ));
    assert_eq!(message.content_type(), ContentType::ForumTopicClosed);
}
#[test]
fn fixture_updates_generated_message_forum_topic_created() {
    let source = include_str!("../updates/generated/message_forum_topic_created.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::ForumTopicCreated(_)
    ));
    assert_eq!(message.content_type(), ContentType::ForumTopicCreated);
}
#[test]
fn fixture_updates_generated_message_forum_topic_edited() {
    let source = include_str!("../updates/generated/message_forum_topic_edited.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::ForumTopicEdited(_)
    ));
    assert_eq!(message.content_type(), ContentType::ForumTopicEdited);
}
#[test]
fn fixture_updates_generated_message_forum_topic_reopened() {
    let source = include_str!("../updates/generated/message_forum_topic_reopened.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::ForumTopicReopened(_)
    ));
    assert_eq!(message.content_type(), ContentType::ForumTopicReopened);
}
#[test]
fn fixture_updates_generated_message_game() {
    let source = include_str!("../updates/generated/message_game.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Game(_)));
    assert_eq!(message.content_type(), ContentType::Game);
}
#[test]
fn fixture_updates_generated_message_general_forum_topic_hidden() {
    let source = include_str!("../updates/generated/message_general_forum_topic_hidden.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::GeneralForumTopicHidden(_)
    ));
    assert_eq!(message.content_type(), ContentType::GeneralForumTopicHidden);
}
#[test]
fn fixture_updates_generated_message_general_forum_topic_unhidden() {
    let source = include_str!("../updates/generated/message_general_forum_topic_unhidden.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::GeneralForumTopicUnhidden(_)
    ));
    assert_eq!(
        message.content_type(),
        ContentType::GeneralForumTopicUnhidden
    );
}
#[test]
fn fixture_updates_generated_message_gift() {
    let source = include_str!("../updates/generated/message_gift.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Gift(_)));
    assert_eq!(message.content_type(), ContentType::Gift);
}
#[test]
fn fixture_updates_generated_message_gift_upgrade_sent() {
    let source = include_str!("../updates/generated/message_gift_upgrade_sent.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::GiftUpgradeSent(_)
    ));
    assert_eq!(message.content_type(), ContentType::GiftUpgradeSent);
}
#[test]
fn fixture_updates_generated_message_giveaway() {
    let source = include_str!("../updates/generated/message_giveaway.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Giveaway(_)));
    assert_eq!(message.content_type(), ContentType::Giveaway);
}
#[test]
fn fixture_updates_generated_message_giveaway_completed() {
    let source = include_str!("../updates/generated/message_giveaway_completed.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::GiveawayCompleted(_)
    ));
    assert_eq!(message.content_type(), ContentType::GiveawayCompleted);
}
#[test]
fn fixture_updates_generated_message_giveaway_created() {
    let source = include_str!("../updates/generated/message_giveaway_created.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::GiveawayCreated(_)
    ));
    assert_eq!(message.content_type(), ContentType::GiveawayCreated);
}
#[test]
fn fixture_updates_generated_message_giveaway_winners() {
    let source = include_str!("../updates/generated/message_giveaway_winners.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::GiveawayWinners(_)
    ));
    assert_eq!(message.content_type(), ContentType::GiveawayWinners);
}
#[test]
fn fixture_updates_generated_message_group_chat_created() {
    let source = include_str!("../updates/generated/message_group_chat_created.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::GroupChatCreated
    ));
    assert_eq!(message.content_type(), ContentType::GroupChatCreated);
}
#[test]
fn fixture_updates_generated_message_invoice() {
    let source = include_str!("../updates/generated/message_invoice.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Invoice(_)));
    assert_eq!(message.content_type(), ContentType::Invoice);
}
#[test]
fn fixture_updates_generated_message_left_chat_member() {
    let source = include_str!("../updates/generated/message_left_chat_member.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::LeftChatMember(_)
    ));
    assert_eq!(message.content_type(), ContentType::LeftChatMember);
}
#[test]
fn fixture_updates_generated_message_live_photo() {
    let source = include_str!("../updates/generated/message_live_photo.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::LivePhoto(_)));
    assert_eq!(message.content_type(), ContentType::LivePhoto);
}
#[test]
fn fixture_updates_generated_message_location() {
    let source = include_str!("../updates/generated/message_location.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Location(_)));
    assert_eq!(message.content_type(), ContentType::Location);
}
#[test]
fn fixture_updates_generated_message_managed_bot_created() {
    let source = include_str!("../updates/generated/message_managed_bot_created.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::ManagedBotCreated(_)
    ));
    assert_eq!(message.content_type(), ContentType::ManagedBotCreated);
}
#[test]
fn fixture_updates_generated_message_message_auto_delete_timer_changed() {
    let source =
        include_str!("../updates/generated/message_message_auto_delete_timer_changed.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::MessageAutoDeleteTimerChanged(_)
    ));
    assert_eq!(
        message.content_type(),
        ContentType::MessageAutoDeleteTimerChanged
    );
}
#[test]
fn fixture_updates_generated_message_migrate_from_chat_id() {
    let source = include_str!("../updates/generated/message_migrate_from_chat_id.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::MigrateFromChatId(_)
    ));
    assert_eq!(message.content_type(), ContentType::MigrateFromChatId);
}
#[test]
fn fixture_updates_generated_message_migrate_to_chat_id() {
    let source = include_str!("../updates/generated/message_migrate_to_chat_id.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::MigrateToChatId(_)
    ));
    assert_eq!(message.content_type(), ContentType::MigrateToChatId);
}
#[test]
fn fixture_updates_generated_message_new_chat_members() {
    let source = include_str!("../updates/generated/message_new_chat_members.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::NewChatMembers(_)
    ));
    assert_eq!(message.content_type(), ContentType::NewChatMembers);
}
#[test]
fn fixture_updates_generated_message_new_chat_photo() {
    let source = include_str!("../updates/generated/message_new_chat_photo.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::NewChatPhoto(_)));
    assert_eq!(message.content_type(), ContentType::NewChatPhoto);
}
#[test]
fn fixture_updates_generated_message_new_chat_title() {
    let source = include_str!("../updates/generated/message_new_chat_title.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::NewChatTitle(_)));
    assert_eq!(message.content_type(), ContentType::NewChatTitle);
}
#[test]
fn fixture_updates_generated_message_paid_media() {
    let source = include_str!("../updates/generated/message_paid_media.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::PaidMedia(_)));
    assert_eq!(message.content_type(), ContentType::PaidMedia);
}
#[test]
fn fixture_updates_generated_message_paid_message_price_changed() {
    let source = include_str!("../updates/generated/message_paid_message_price_changed.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::PaidMessagePriceChanged(_)
    ));
    assert_eq!(message.content_type(), ContentType::PaidMessagePriceChanged);
}
#[test]
fn fixture_updates_generated_message_paid_messages_waived() {
    let source = include_str!("../updates/generated/message_paid_messages_waived.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::PaidMessagesWaived(_)
    ));
    assert_eq!(message.content_type(), ContentType::PaidMessagesWaived);
}
#[test]
fn fixture_updates_generated_message_passport_data() {
    let source = include_str!("../updates/generated/message_passport_data.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::PassportData(_)));
    assert_eq!(message.content_type(), ContentType::PassportData);
}
#[test]
fn fixture_updates_generated_message_photo() {
    let source = include_str!("../updates/generated/message_photo.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Photo(_)));
    assert_eq!(message.content_type(), ContentType::Photo);
}
#[test]
fn fixture_updates_generated_message_pinned_message() {
    let source = include_str!("../updates/generated/message_pinned_message.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::PinnedMessage(_)
    ));
    assert_eq!(message.content_type(), ContentType::PinnedMessage);
}
#[test]
fn fixture_updates_generated_message_poll() {
    let source = include_str!("../updates/generated/message_poll.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Poll(_)));
    assert_eq!(message.content_type(), ContentType::Poll);
}
#[test]
fn fixture_updates_generated_message_poll_option_added() {
    let source = include_str!("../updates/generated/message_poll_option_added.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::PollOptionAdded(_)
    ));
    assert_eq!(message.content_type(), ContentType::PollOptionAdded);
}
#[test]
fn fixture_updates_generated_message_poll_option_deleted() {
    let source = include_str!("../updates/generated/message_poll_option_deleted.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::PollOptionDeleted(_)
    ));
    assert_eq!(message.content_type(), ContentType::PollOptionDeleted);
}
#[test]
fn fixture_updates_generated_message_proximity_alert_triggered() {
    let source = include_str!("../updates/generated/message_proximity_alert_triggered.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::ProximityAlertTriggered(_)
    ));
    assert_eq!(message.content_type(), ContentType::ProximityAlertTriggered);
}
#[test]
fn fixture_updates_generated_message_refunded_payment() {
    let source = include_str!("../updates/generated/message_refunded_payment.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::RefundedPayment(_)
    ));
    assert_eq!(message.content_type(), ContentType::RefundedPayment);
}
#[test]
fn fixture_updates_generated_message_rich_message() {
    let source = include_str!("../updates/generated/message_rich_message.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::RichMessage(_)));
    assert_eq!(message.content_type(), ContentType::RichMessage);
}
#[test]
fn fixture_updates_generated_message_sticker() {
    let source = include_str!("../updates/generated/message_sticker.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Sticker(_)));
    assert_eq!(message.content_type(), ContentType::Sticker);
}
#[test]
fn fixture_updates_generated_message_story() {
    let source = include_str!("../updates/generated/message_story.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Story(_)));
    assert_eq!(message.content_type(), ContentType::Story);
}
#[test]
fn fixture_updates_generated_message_successful_payment() {
    let source = include_str!("../updates/generated/message_successful_payment.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::SuccessfulPayment(_)
    ));
    assert_eq!(message.content_type(), ContentType::SuccessfulPayment);
}
#[test]
fn fixture_updates_generated_message_suggested_post_approval_failed() {
    let source = include_str!("../updates/generated/message_suggested_post_approval_failed.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::SuggestedPostApprovalFailed(_)
    ));
    assert_eq!(
        message.content_type(),
        ContentType::SuggestedPostApprovalFailed
    );
}
#[test]
fn fixture_updates_generated_message_suggested_post_approved() {
    let source = include_str!("../updates/generated/message_suggested_post_approved.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::SuggestedPostApproved(_)
    ));
    assert_eq!(message.content_type(), ContentType::SuggestedPostApproved);
}
#[test]
fn fixture_updates_generated_message_suggested_post_declined() {
    let source = include_str!("../updates/generated/message_suggested_post_declined.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::SuggestedPostDeclined(_)
    ));
    assert_eq!(message.content_type(), ContentType::SuggestedPostDeclined);
}
#[test]
fn fixture_updates_generated_message_suggested_post_paid() {
    let source = include_str!("../updates/generated/message_suggested_post_paid.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::SuggestedPostPaid(_)
    ));
    assert_eq!(message.content_type(), ContentType::SuggestedPostPaid);
}
#[test]
fn fixture_updates_generated_message_suggested_post_refunded() {
    let source = include_str!("../updates/generated/message_suggested_post_refunded.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::SuggestedPostRefunded(_)
    ));
    assert_eq!(message.content_type(), ContentType::SuggestedPostRefunded);
}
#[test]
fn fixture_updates_generated_message_supergroup_chat_created() {
    let source = include_str!("../updates/generated/message_supergroup_chat_created.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::SupergroupChatCreated
    ));
    assert_eq!(message.content_type(), ContentType::SupergroupChatCreated);
}
#[test]
fn fixture_updates_generated_message_text() {
    let source = include_str!("../updates/generated/message_text.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Text(_)));
    assert_eq!(message.content_type(), ContentType::Text);
}
#[test]
fn fixture_updates_generated_message_ton_wallet_transfer() {
    let source = include_str!("../updates/generated/message_ton_wallet_transfer.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::TonWalletTransfer(_)
    ));
    assert_eq!(message.content_type(), ContentType::TonWalletTransfer);
}
#[test]
fn fixture_updates_generated_message_unique_gift() {
    let source = include_str!("../updates/generated/message_unique_gift.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::UniqueGift(_)));
    assert_eq!(message.content_type(), ContentType::UniqueGift);
}
#[test]
fn fixture_updates_generated_message_users_shared() {
    let source = include_str!("../updates/generated/message_users_shared.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::UsersShared(_)));
    assert_eq!(message.content_type(), ContentType::UsersShared);
}
#[test]
fn fixture_updates_generated_message_venue() {
    let source = include_str!("../updates/generated/message_venue.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Venue(_)));
    assert_eq!(message.content_type(), ContentType::Venue);
}
#[test]
fn fixture_updates_generated_message_video() {
    let source = include_str!("../updates/generated/message_video.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Video(_)));
    assert_eq!(message.content_type(), ContentType::Video);
}
#[test]
fn fixture_updates_generated_message_video_chat_ended() {
    let source = include_str!("../updates/generated/message_video_chat_ended.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::VideoChatEnded(_)
    ));
    assert_eq!(message.content_type(), ContentType::VideoChatEnded);
}
#[test]
fn fixture_updates_generated_message_video_chat_participants_invited() {
    let source = include_str!("../updates/generated/message_video_chat_participants_invited.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::VideoChatParticipantsInvited(_)
    ));
    assert_eq!(
        message.content_type(),
        ContentType::VideoChatParticipantsInvited
    );
}
#[test]
fn fixture_updates_generated_message_video_chat_scheduled() {
    let source = include_str!("../updates/generated/message_video_chat_scheduled.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::VideoChatScheduled(_)
    ));
    assert_eq!(message.content_type(), ContentType::VideoChatScheduled);
}
#[test]
fn fixture_updates_generated_message_video_chat_started() {
    let source = include_str!("../updates/generated/message_video_chat_started.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::VideoChatStarted(_)
    ));
    assert_eq!(message.content_type(), ContentType::VideoChatStarted);
}
#[test]
fn fixture_updates_generated_message_video_note() {
    let source = include_str!("../updates/generated/message_video_note.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::VideoNote(_)));
    assert_eq!(message.content_type(), ContentType::VideoNote);
}
#[test]
fn fixture_updates_generated_message_voice() {
    let source = include_str!("../updates/generated/message_voice.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Voice(_)));
    assert_eq!(message.content_type(), ContentType::Voice);
}
#[test]
fn fixture_updates_generated_message_web_app_data() {
    let source = include_str!("../updates/generated/message_web_app_data.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::WebAppData(_)));
    assert_eq!(message.content_type(), ContentType::WebAppData);
}
#[test]
fn fixture_updates_generated_message_widget() {
    let source = include_str!("../updates/generated/message_widget.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(message.content(), MessageContent::Widget(_)));
    assert_eq!(message.content_type(), ContentType::Widget);
}
#[test]
fn fixture_updates_generated_message_write_access_allowed() {
    let source = include_str!("../updates/generated/message_write_access_allowed.json");
    let value = round_trip::<Update>(source);
    let UpdateKind::Message(message) = value.kind else {
        panic!("expected message update")
    };
    assert!(matches!(
        message.content(),
        MessageContent::WriteAccessAllowed(_)
    ));
    assert_eq!(message.content_type(), ContentType::WriteAccessAllowed);
}
#[test]
fn fixture_updates_generated_update_business_connection() {
    let source = include_str!("../updates/generated/update_business_connection.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::BusinessConnection(_)));
}
#[test]
fn fixture_updates_generated_update_business_message() {
    let source = include_str!("../updates/generated/update_business_message.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::BusinessMessage(_)));
}
#[test]
fn fixture_updates_generated_update_callback_query() {
    let source = include_str!("../updates/generated/update_callback_query.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::CallbackQuery(_)));
}
#[test]
fn fixture_updates_generated_update_channel_post() {
    let source = include_str!("../updates/generated/update_channel_post.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::ChannelPost(_)));
}
#[test]
fn fixture_updates_generated_update_chat_boost() {
    let source = include_str!("../updates/generated/update_chat_boost.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::ChatBoost(_)));
}
#[test]
fn fixture_updates_generated_update_chat_join_request() {
    let source = include_str!("../updates/generated/update_chat_join_request.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::ChatJoinRequest(_)));
}
#[test]
fn fixture_updates_generated_update_chat_member() {
    let source = include_str!("../updates/generated/update_chat_member.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::ChatMember(_)));
}
#[test]
fn fixture_updates_generated_update_chosen_inline_result() {
    let source = include_str!("../updates/generated/update_chosen_inline_result.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::ChosenInlineResult(_)));
}
#[test]
fn fixture_updates_generated_update_deleted_business_messages() {
    let source = include_str!("../updates/generated/update_deleted_business_messages.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::DeletedBusinessMessages(_)));
}
#[test]
fn fixture_updates_generated_update_edited_business_message() {
    let source = include_str!("../updates/generated/update_edited_business_message.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::EditedBusinessMessage(_)));
}
#[test]
fn fixture_updates_generated_update_edited_channel_post() {
    let source = include_str!("../updates/generated/update_edited_channel_post.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::EditedChannelPost(_)));
}
#[test]
fn fixture_updates_generated_update_edited_message() {
    let source = include_str!("../updates/generated/update_edited_message.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::EditedMessage(_)));
}
#[test]
fn fixture_updates_generated_update_guest_message() {
    let source = include_str!("../updates/generated/update_guest_message.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::GuestMessage(_)));
}
#[test]
fn fixture_updates_generated_update_inline_query() {
    let source = include_str!("../updates/generated/update_inline_query.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::InlineQuery(_)));
}
#[test]
fn fixture_updates_generated_update_managed_bot() {
    let source = include_str!("../updates/generated/update_managed_bot.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::ManagedBot(_)));
}
#[test]
fn fixture_updates_generated_update_message() {
    let source = include_str!("../updates/generated/update_message.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::Message(_)));
}
#[test]
fn fixture_updates_generated_update_message_reaction() {
    let source = include_str!("../updates/generated/update_message_reaction.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::MessageReaction(_)));
}
#[test]
fn fixture_updates_generated_update_message_reaction_count() {
    let source = include_str!("../updates/generated/update_message_reaction_count.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::MessageReactionCount(_)));
}
#[test]
fn fixture_updates_generated_update_my_chat_member() {
    let source = include_str!("../updates/generated/update_my_chat_member.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::MyChatMember(_)));
}
#[test]
fn fixture_updates_generated_update_poll() {
    let source = include_str!("../updates/generated/update_poll.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::Poll(_)));
}
#[test]
fn fixture_updates_generated_update_poll_answer() {
    let source = include_str!("../updates/generated/update_poll_answer.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::PollAnswer(_)));
}
#[test]
fn fixture_updates_generated_update_pre_checkout_query() {
    let source = include_str!("../updates/generated/update_pre_checkout_query.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::PreCheckoutQuery(_)));
}
#[test]
fn fixture_updates_generated_update_purchased_paid_media() {
    let source = include_str!("../updates/generated/update_purchased_paid_media.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::PurchasedPaidMedia(_)));
}
#[test]
fn fixture_updates_generated_update_removed_chat_boost() {
    let source = include_str!("../updates/generated/update_removed_chat_boost.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::RemovedChatBoost(_)));
}
#[test]
fn fixture_updates_generated_update_shared_widget_query() {
    let source = include_str!("../updates/generated/update_shared_widget_query.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::SharedWidgetQuery(_)));
}
#[test]
fn fixture_updates_generated_update_shipping_query() {
    let source = include_str!("../updates/generated/update_shipping_query.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::ShippingQuery(_)));
}
#[test]
fn fixture_updates_generated_update_stopped_message_generation() {
    let source = include_str!("../updates/generated/update_stopped_message_generation.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(
        value.kind,
        UpdateKind::StoppedMessageGeneration(_)
    ));
}
#[test]
fn fixture_updates_generated_update_subscription() {
    let source = include_str!("../updates/generated/update_subscription.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::Subscription(_)));
}
#[test]
fn fixture_updates_generated_update_widget_query() {
    let source = include_str!("../updates/generated/update_widget_query.json");
    let value = round_trip::<Update>(source);
    assert!(matches!(value.kind, UpdateKind::WidgetQuery(_)));
}
