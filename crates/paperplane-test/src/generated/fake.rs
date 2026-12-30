/// This object represents a Telegram user or bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#user)
#[must_use]
pub fn user() -> crate::fake::Fake<paperplane_types::User> {
    crate::fake::from_json("{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false}", ())
}
/// This object represents a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
#[must_use]
pub fn chat() -> crate::fake::Fake<paperplane_types::Chat> {
    crate::fake::from_json("{\"id\":1,\"type\":\"private\"}", ())
}
/// This object contains full information about the bot itself.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
#[must_use]
pub fn bot_full_info() -> crate::fake::Fake<paperplane_types::BotFullInfo> {
    crate::fake::from_json(
        "{\"allows_users_to_create_topics\":false,\"can_connect_to_business\":false,\"can_join_groups\":false,\"can_manage_bots\":false,\"can_read_all_group_messages\":false,\"first_name\":\"sample\",\"has_main_web_app\":false,\"has_topic_sidebar\":false,\"has_topics_enabled\":false,\"id\":1,\"is_bot\":true,\"needs_inline_query_location\":false,\"supports_guest_queries\":false,\"supports_inline_queries\":false,\"supports_join_request_queries\":false}",
        (),
    )
}
/// This object represents a message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#message)
#[must_use]
pub fn message() -> crate::fake::Event<paperplane_types::Message> {
    crate::fake::from_json(
        "{\"chat\":{\"id\":1,\"type\":\"private\"},\"date\":1,\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"message_id\":1}",
        paperplane_types::UpdateKind::Message
            as fn(Box<paperplane_types::Message>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents a message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#message)
#[must_use]
pub fn edited_message() -> crate::fake::Event<paperplane_types::Message> {
    crate::fake::from_json(
        "{\"chat\":{\"id\":1,\"type\":\"private\"},\"date\":1,\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"message_id\":1}",
        paperplane_types::UpdateKind::EditedMessage
            as fn(Box<paperplane_types::Message>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents a message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#message)
#[must_use]
pub fn channel_post() -> crate::fake::Event<paperplane_types::Message> {
    crate::fake::from_json(
        "{\"chat\":{\"id\":1,\"type\":\"private\"},\"date\":1,\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"message_id\":1}",
        paperplane_types::UpdateKind::ChannelPost
            as fn(Box<paperplane_types::Message>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents a message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#message)
#[must_use]
pub fn edited_channel_post() -> crate::fake::Event<paperplane_types::Message> {
    crate::fake::from_json(
        "{\"chat\":{\"id\":1,\"type\":\"private\"},\"date\":1,\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"message_id\":1}",
        paperplane_types::UpdateKind::EditedChannelPost
            as fn(Box<paperplane_types::Message>) -> paperplane_types::UpdateKind,
    )
}
/// Describes the connection of the bot with a business account.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#businessconnection)
#[must_use]
pub fn business_connection() -> crate::fake::Event<paperplane_types::BusinessConnection> {
    crate::fake::from_json(
        "{\"date\":1,\"id\":\"sample\",\"is_enabled\":false,\"user\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"user_chat_id\":1}",
        paperplane_types::UpdateKind::BusinessConnection
            as fn(Box<paperplane_types::BusinessConnection>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents a message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#message)
#[must_use]
pub fn business_message() -> crate::fake::Event<paperplane_types::Message> {
    crate::fake::from_json(
        "{\"chat\":{\"id\":1,\"type\":\"private\"},\"date\":1,\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"message_id\":1}",
        paperplane_types::UpdateKind::BusinessMessage
            as fn(Box<paperplane_types::Message>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents a message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#message)
#[must_use]
pub fn edited_business_message() -> crate::fake::Event<paperplane_types::Message> {
    crate::fake::from_json(
        "{\"chat\":{\"id\":1,\"type\":\"private\"},\"date\":1,\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"message_id\":1}",
        paperplane_types::UpdateKind::EditedBusinessMessage
            as fn(Box<paperplane_types::Message>) -> paperplane_types::UpdateKind,
    )
}
/// This object is received when messages are deleted from a connected business account.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#businessmessagesdeleted)
#[must_use]
pub fn deleted_business_messages() -> crate::fake::Event<paperplane_types::BusinessMessagesDeleted>
{
    crate::fake::from_json(
        "{\"business_connection_id\":\"sample\",\"chat\":{\"id\":1,\"type\":\"private\"},\"message_ids\":[1]}",
        paperplane_types::UpdateKind::DeletedBusinessMessages
            as fn(Box<paperplane_types::BusinessMessagesDeleted>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents a message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#message)
#[must_use]
pub fn guest_message() -> crate::fake::Event<paperplane_types::Message> {
    crate::fake::from_json(
        "{\"chat\":{\"id\":1,\"type\":\"private\"},\"date\":1,\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"message_id\":1}",
        paperplane_types::UpdateKind::GuestMessage
            as fn(Box<paperplane_types::Message>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents a change of a reaction on a message performed by a user.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
#[must_use]
pub fn message_reaction() -> crate::fake::Event<paperplane_types::MessageReactionUpdated> {
    crate::fake::from_json(
        "{\"chat\":{\"id\":1,\"type\":\"private\"},\"date\":1,\"message_id\":1,\"new_reaction\":[{\"emoji\":\"❤\",\"type\":\"emoji\"}],\"old_reaction\":[{\"emoji\":\"❤\",\"type\":\"emoji\"}]}",
        paperplane_types::UpdateKind::MessageReaction
            as fn(Box<paperplane_types::MessageReactionUpdated>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents reaction changes on a message with anonymous reactions.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactioncountupdated)
#[must_use]
pub fn message_reaction_count() -> crate::fake::Event<paperplane_types::MessageReactionCountUpdated>
{
    crate::fake::from_json(
        "{\"chat\":{\"id\":1,\"type\":\"private\"},\"date\":1,\"message_id\":1,\"reactions\":[{\"total_count\":1,\"type\":{\"emoji\":\"❤\",\"type\":\"emoji\"}}]}",
        paperplane_types::UpdateKind::MessageReactionCount
            as fn(
                Box<paperplane_types::MessageReactionCountUpdated>,
            ) -> paperplane_types::UpdateKind,
    )
}
/// This object represents an incoming inline query. When the user sends an empty query, your bot could return some default or trending results.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequery)
#[must_use]
pub fn inline_query() -> crate::fake::Event<paperplane_types::InlineQuery> {
    crate::fake::from_json(
        "{\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"id\":\"sample\",\"offset\":\"sample\",\"query\":\"sample\"}",
        paperplane_types::UpdateKind::InlineQuery
            as fn(Box<paperplane_types::InlineQuery>) -> paperplane_types::UpdateKind,
    )
}
/// Represents a [result](https://core.telegram.org/bots/api#inlinequeryresult) of an inline query that was chosen by the user and sent to their chat partner.
///
/// **Note:** It is necessary to enable [inline feedback](https://core.telegram.org/bots/inline#collecting-feedback) via [@BotFather](https://t.me/botfather) or using the parameter _`inline_feedback_share_denominator`_ of the method [setMySettings](https://core.telegram.org/bots/api#setmysettings) in order to receive these objects in updates.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#choseninlineresult)
#[must_use]
pub fn chosen_inline_result() -> crate::fake::Event<paperplane_types::ChosenInlineResult> {
    crate::fake::from_json(
        "{\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"query\":\"sample\",\"result_id\":\"sample\"}",
        paperplane_types::UpdateKind::ChosenInlineResult
            as fn(Box<paperplane_types::ChosenInlineResult>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents an incoming callback query from a callback button in an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) or in a [rich message](https://core.telegram.org/bots/api#richmessage). If the button that originated the query belongs to a message sent by the bot, the field _message_ will be present, unless the field _`inline_message_id`_ is used instead as specified by the parameter _`callback_query_mode`_ of the method [setMySettings](https://core.telegram.org/bots/api#setmysettings). If the button belongs to a message sent via the bot (in [inline mode](https://core.telegram.org/bots/api#inline-mode)), the field _`inline_message_id`_ will be present. Exactly one of the fields _data_ or _`game_short_name`_ will be present.
///
/// > **NOTE:** After the user presses a callback button, Telegram clients will display a progress bar until you call [answerCallbackQuery](https://core.telegram.org/bots/api#answercallbackquery). It is, therefore, necessary to react by calling [answerCallbackQuery](https://core.telegram.org/bots/api#answercallbackquery) even if no notification to the user is needed (e.g., without specifying any of the optional parameters).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
#[must_use]
pub fn callback_query() -> crate::fake::Event<paperplane_types::CallbackQuery> {
    crate::fake::from_json(
        "{\"chat_instance\":\"sample\",\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"id\":\"sample\",\"message\":{\"chat\":{\"id\":1,\"type\":\"private\"},\"date\":1,\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"message_id\":1}}",
        paperplane_types::UpdateKind::CallbackQuery
            as fn(Box<paperplane_types::CallbackQuery>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents an incoming query from a widget in a message sent by the bot or via the bot. Use [answerWidgetQuery](https://core.telegram.org/bots/api#answerwidgetquery) to answer the query. Each user can send at most 5 queries per 5 seconds to the bot from all its widgets.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
#[must_use]
pub fn widget_query() -> crate::fake::Event<paperplane_types::WidgetQuery> {
    crate::fake::from_json(
        "{\"chat_instance\":\"sample\",\"data\":\"sample\",\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"id\":\"sample\",\"type\":{\"type\":\"data\"}}",
        paperplane_types::UpdateKind::WidgetQuery
            as fn(Box<paperplane_types::WidgetQuery>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents an incoming query from a forwarded message with a shared widget created by the bot. Use [answerWidgetQuery](https://core.telegram.org/bots/api#answerwidgetquery) to answer the query. Each user can send at most 5 queries per 5 seconds to the bot from all its widgets.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#sharedwidgetquery)
#[must_use]
pub fn shared_widget_query() -> crate::fake::Event<paperplane_types::SharedWidgetQuery> {
    crate::fake::from_json(
        "{\"data\":\"sample\",\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"id\":\"sample\",\"type\":{\"type\":\"data\"},\"widget_id\":\"sample\"}",
        paperplane_types::UpdateKind::SharedWidgetQuery
            as fn(Box<paperplane_types::SharedWidgetQuery>) -> paperplane_types::UpdateKind,
    )
}
/// This object contains information about an incoming shipping query.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#shippingquery)
#[must_use]
pub fn shipping_query() -> crate::fake::Event<paperplane_types::ShippingQuery> {
    crate::fake::from_json(
        "{\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"id\":\"sample\",\"invoice_payload\":\"sample\",\"shipping_address\":{\"city\":\"sample\",\"country_code\":\"sample\",\"post_code\":\"sample\",\"state\":\"sample\",\"street_line1\":\"sample\",\"street_line2\":\"sample\"}}",
        paperplane_types::UpdateKind::ShippingQuery
            as fn(Box<paperplane_types::ShippingQuery>) -> paperplane_types::UpdateKind,
    )
}
/// This object contains information about an incoming pre-checkout query.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
#[must_use]
pub fn pre_checkout_query() -> crate::fake::Event<paperplane_types::PreCheckoutQuery> {
    crate::fake::from_json(
        "{\"currency\":\"sample\",\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"id\":\"sample\",\"invoice_payload\":\"sample\",\"total_amount\":1}",
        paperplane_types::UpdateKind::PreCheckoutQuery
            as fn(Box<paperplane_types::PreCheckoutQuery>) -> paperplane_types::UpdateKind,
    )
}
/// This object contains information about a paid media purchase.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediapurchased)
#[must_use]
pub fn purchased_paid_media() -> crate::fake::Event<paperplane_types::PaidMediaPurchased> {
    crate::fake::from_json(
        "{\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"paid_media_payload\":\"sample\"}",
        paperplane_types::UpdateKind::PurchasedPaidMedia
            as fn(Box<paperplane_types::PaidMediaPurchased>) -> paperplane_types::UpdateKind,
    )
}
/// This object contains information about a poll.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
#[must_use]
pub fn poll() -> crate::fake::Event<paperplane_types::Poll> {
    crate::fake::from_json(
        "{\"allows_multiple_answers\":false,\"allows_revoting\":false,\"id\":\"sample\",\"is_anonymous\":false,\"is_closed\":false,\"members_only\":false,\"options\":[{\"persistent_id\":\"sample\",\"text\":\"sample\",\"voter_count\":1}],\"question\":\"sample\",\"total_voter_count\":1,\"type\":\"regular\"}",
        paperplane_types::UpdateKind::Poll
            as fn(Box<paperplane_types::Poll>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents an answer of a user in a non-anonymous poll.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#pollanswer)
#[must_use]
pub fn poll_answer() -> crate::fake::Event<paperplane_types::PollAnswer> {
    crate::fake::from_json(
        "{\"option_ids\":[1],\"option_persistent_ids\":[\"sample\"],\"poll_id\":\"sample\"}",
        paperplane_types::UpdateKind::PollAnswer
            as fn(Box<paperplane_types::PollAnswer>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents changes in the status of a chat member.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
#[must_use]
pub fn my_chat_member() -> crate::fake::Event<paperplane_types::ChatMemberUpdated> {
    crate::fake::from_json(
        "{\"chat\":{\"id\":1,\"type\":\"private\"},\"date\":1,\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"new_chat_member\":{\"is_anonymous\":false,\"status\":\"creator\",\"user\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false}},\"old_chat_member\":{\"is_anonymous\":false,\"status\":\"creator\",\"user\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false}}}",
        paperplane_types::UpdateKind::MyChatMember
            as fn(Box<paperplane_types::ChatMemberUpdated>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents changes in the status of a chat member.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
#[must_use]
pub fn chat_member() -> crate::fake::Event<paperplane_types::ChatMemberUpdated> {
    crate::fake::from_json(
        "{\"chat\":{\"id\":1,\"type\":\"private\"},\"date\":1,\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"new_chat_member\":{\"is_anonymous\":false,\"status\":\"creator\",\"user\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false}},\"old_chat_member\":{\"is_anonymous\":false,\"status\":\"creator\",\"user\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false}}}",
        paperplane_types::UpdateKind::ChatMember
            as fn(Box<paperplane_types::ChatMemberUpdated>) -> paperplane_types::UpdateKind,
    )
}
/// Represents a join request sent to a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
#[must_use]
pub fn chat_join_request() -> crate::fake::Event<paperplane_types::ChatJoinRequest> {
    crate::fake::from_json(
        "{\"chat\":{\"id\":1,\"type\":\"private\"},\"date\":1,\"from\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"user_chat_id\":1}",
        paperplane_types::UpdateKind::ChatJoinRequest
            as fn(Box<paperplane_types::ChatJoinRequest>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents a boost added to a chat or changed.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostupdated)
#[must_use]
pub fn chat_boost() -> crate::fake::Event<paperplane_types::ChatBoostUpdated> {
    crate::fake::from_json(
        "{\"boost\":{\"add_date\":1,\"boost_id\":\"sample\",\"expiration_date\":1,\"source\":{\"source\":\"premium\",\"user\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false}}},\"chat\":{\"id\":1,\"type\":\"private\"}}",
        paperplane_types::UpdateKind::ChatBoost
            as fn(Box<paperplane_types::ChatBoostUpdated>) -> paperplane_types::UpdateKind,
    )
}
/// This object represents a boost removed from a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostremoved)
#[must_use]
pub fn removed_chat_boost() -> crate::fake::Event<paperplane_types::ChatBoostRemoved> {
    crate::fake::from_json(
        "{\"boost_id\":\"sample\",\"chat\":{\"id\":1,\"type\":\"private\"},\"remove_date\":1,\"source\":{\"source\":\"premium\",\"user\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false}}}",
        paperplane_types::UpdateKind::RemovedChatBoost
            as fn(Box<paperplane_types::ChatBoostRemoved>) -> paperplane_types::UpdateKind,
    )
}
/// This object contains information about the creation, token update, or owner update of a bot that is managed by the current bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#managedbotupdated)
#[must_use]
pub fn managed_bot() -> crate::fake::Event<paperplane_types::ManagedBotUpdated> {
    crate::fake::from_json(
        "{\"bot\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false},\"user\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false}}",
        paperplane_types::UpdateKind::ManagedBot
            as fn(Box<paperplane_types::ManagedBotUpdated>) -> paperplane_types::UpdateKind,
    )
}
/// This object contains information about changes to a user payment subscription toward the current bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botsubscriptionupdated)
#[must_use]
pub fn subscription() -> crate::fake::Event<paperplane_types::BotSubscriptionUpdated> {
    crate::fake::from_json(
        "{\"invoice_payload\":\"sample\",\"state\":\"canceled\",\"user\":{\"first_name\":\"sample\",\"id\":1,\"is_bot\":false}}",
        paperplane_types::UpdateKind::Subscription
            as fn(Box<paperplane_types::BotSubscriptionUpdated>) -> paperplane_types::UpdateKind,
    )
}
/// This object describes an update about a user stopping message generation.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#messagegenerationstopped)
#[must_use]
pub fn stopped_message_generation() -> crate::fake::Event<paperplane_types::MessageGenerationStopped>
{
    crate::fake::from_json(
        "{\"chat\":{\"id\":1,\"type\":\"private\"},\"draft_id\":1}",
        paperplane_types::UpdateKind::StoppedMessageGeneration
            as fn(Box<paperplane_types::MessageGenerationStopped>) -> paperplane_types::UpdateKind,
    )
}
impl<K> crate::fake::Fake<paperplane_types::BotFullInfo, K> {
    /// Unique identifier for this bot. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn id(mut self, value: impl Into<paperplane_types::UserId>) -> Self {
        self.inner.id = value.into();
        self
    }
    /// Always _True_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn is_bot(mut self, value: impl Into<bool>) -> Self {
        self.inner.is_bot = value.into();
        self
    }
    /// Bot's first name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.inner.first_name = value.into();
        self
    }
    /// _Optional_. Bot's username
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.inner.username = Some(value.into());
        self
    }
    /// _Optional_. If non-empty, the list of all [active usernames](https://telegram.org/blog/topics-in-groups-collectible-usernames#collectible-usernames) of the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn active_usernames(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.inner.active_usernames = value.into_iter().map(Into::into).collect();
        self
    }
    /// _True_, if the bot can be added to groups
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn can_join_groups(mut self, value: impl Into<bool>) -> Self {
        self.inner.can_join_groups = value.into();
        self
    }
    /// _True_, if [privacy mode](https://core.telegram.org/bots/features#privacy-mode) is disabled for the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn can_read_all_group_messages(mut self, value: impl Into<bool>) -> Self {
        self.inner.can_read_all_group_messages = value.into();
        self
    }
    /// _True_, if the bot supports guest queries from chats it is not a member of
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn supports_guest_queries(mut self, value: impl Into<bool>) -> Self {
        self.inner.supports_guest_queries = value.into();
        self
    }
    /// _True_, if the bot supports inline queries
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn supports_inline_queries(mut self, value: impl Into<bool>) -> Self {
        self.inner.supports_inline_queries = value.into();
        self
    }
    /// _Optional_. Placeholder for inline queries, which is shown in the input field after the bot's username; omitted if the default placeholder is used
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn inline_query_placeholder(mut self, value: impl Into<String>) -> Self {
        self.inner.inline_query_placeholder = Some(value.into());
        self
    }
    /// _True_, if the bot requests the location of the user with every inline query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn needs_inline_query_location(mut self, value: impl Into<bool>) -> Self {
        self.inner.needs_inline_query_location = value.into();
        self
    }
    /// _True_, if the bot can be connected to a user account to manage it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn can_connect_to_business(mut self, value: impl Into<bool>) -> Self {
        self.inner.can_connect_to_business = value.into();
        self
    }
    /// _True_, if the bot has a main Web App
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn has_main_web_app(mut self, value: impl Into<bool>) -> Self {
        self.inner.has_main_web_app = value.into();
        self
    }
    /// _True_, if the bot has forum topic mode enabled in private chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn has_topics_enabled(mut self, value: impl Into<bool>) -> Self {
        self.inner.has_topics_enabled = value.into();
        self
    }
    /// _True_, if the bot allows users to create and delete topics in private chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn allows_users_to_create_topics(mut self, value: impl Into<bool>) -> Self {
        self.inner.allows_users_to_create_topics = value.into();
        self
    }
    /// _True_, if topics in private chats with the bot are shown in a sidebar
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn has_topic_sidebar(mut self, value: impl Into<bool>) -> Self {
        self.inner.has_topic_sidebar = value.into();
        self
    }
    /// _True_, if other bots can be created to be controlled by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn can_manage_bots(mut self, value: impl Into<bool>) -> Self {
        self.inner.can_manage_bots = value.into();
        self
    }
    /// _True_, if the bot supports join request queries and can be assigned to process them
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[must_use]
    pub fn supports_join_request_queries(mut self, value: impl Into<bool>) -> Self {
        self.inner.supports_join_request_queries = value.into();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::BotFullInfo, K>>
    for paperplane_types::BotFullInfo
{
    fn from(value: crate::fake::Fake<paperplane_types::BotFullInfo, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::BotFullInfo, K>>
    for Box<paperplane_types::BotFullInfo>
{
    fn from(value: crate::fake::Fake<paperplane_types::BotFullInfo, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::BotSubscriptionUpdated, K> {
    /// User who subscribed for payments toward the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botsubscriptionupdated)
    #[must_use]
    pub fn user(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.user = value.into();
        self
    }
    /// Bot-specified invoice payload
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botsubscriptionupdated)
    #[must_use]
    pub fn invoice_payload(mut self, value: impl Into<String>) -> Self {
        self.inner.invoice_payload = value.into();
        self
    }
    /// The new state of the subscription. Currently, it can be one of “canceled” if the user canceled the subscription, “active” if the user re-enabled a previously canceled subscription, or “failed” if payment for the subscription failed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botsubscriptionupdated)
    #[must_use]
    pub fn state(
        mut self,
        value: impl Into<paperplane_types::BotSubscriptionUpdatedState>,
    ) -> Self {
        self.inner.state = value.into();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::BotSubscriptionUpdated, K>>
    for paperplane_types::BotSubscriptionUpdated
{
    fn from(value: crate::fake::Fake<paperplane_types::BotSubscriptionUpdated, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::BotSubscriptionUpdated, K>>
    for Box<paperplane_types::BotSubscriptionUpdated>
{
    fn from(value: crate::fake::Fake<paperplane_types::BotSubscriptionUpdated, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::BusinessConnection, K> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessconnection)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.inner.id = value.into();
        self
    }
    /// Business account user that created the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessconnection)
    #[must_use]
    pub fn user(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.user = value.into();
        self
    }
    /// Identifier of a private chat with the user who created the business connection. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessconnection)
    #[must_use]
    pub fn user_chat_id(mut self, value: impl Into<paperplane_types::ChatId>) -> Self {
        self.inner.user_chat_id = value.into();
        self
    }
    /// Date the connection was established in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessconnection)
    #[must_use]
    pub fn date(mut self, value: impl Into<paperplane_types::UnixTime>) -> Self {
        self.inner.date = value.into();
        self
    }
    /// _Optional_. Rights of the business bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessconnection)
    #[must_use]
    pub fn rights(mut self, value: impl Into<paperplane_types::BusinessBotRights>) -> Self {
        self.inner.rights = Some(value.into());
        self
    }
    /// _True_, if the connection is active
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessconnection)
    #[must_use]
    pub fn is_enabled(mut self, value: impl Into<bool>) -> Self {
        self.inner.is_enabled = value.into();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::BusinessConnection, K>>
    for paperplane_types::BusinessConnection
{
    fn from(value: crate::fake::Fake<paperplane_types::BusinessConnection, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::BusinessConnection, K>>
    for Box<paperplane_types::BusinessConnection>
{
    fn from(value: crate::fake::Fake<paperplane_types::BusinessConnection, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::BusinessMessagesDeleted, K> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessmessagesdeleted)
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.inner.business_connection_id = value.into();
        self
    }
    /// Information about a chat in the business account. The bot may not have access to the chat or the corresponding user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessmessagesdeleted)
    #[must_use]
    pub fn chat(mut self, value: impl Into<paperplane_types::Chat>) -> Self {
        self.inner.chat = value.into();
        self
    }
    /// The list of identifiers of deleted messages in the chat of the business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessmessagesdeleted)
    #[must_use]
    pub fn message_ids(mut self, value: impl IntoIterator<Item = impl Into<i64>>) -> Self {
        self.inner.message_ids = value.into_iter().map(Into::into).collect();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::BusinessMessagesDeleted, K>>
    for paperplane_types::BusinessMessagesDeleted
{
    fn from(value: crate::fake::Fake<paperplane_types::BusinessMessagesDeleted, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::BusinessMessagesDeleted, K>>
    for Box<paperplane_types::BusinessMessagesDeleted>
{
    fn from(value: crate::fake::Fake<paperplane_types::BusinessMessagesDeleted, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::CallbackQuery, K> {
    /// Unique identifier for this query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.inner.id = value.into();
        self
    }
    /// Sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
    #[must_use]
    pub fn from(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.from = value.into();
        self
    }
    /// _Optional_. Message sent by the bot with the callback button that originated the query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
    #[must_use]
    pub fn message(mut self, value: impl Into<paperplane_types::MaybeInaccessibleMessage>) -> Self {
        self.inner.inline_message_id = None;
        self.inner.message = Some(value.into());
        self
    }
    /// _Optional_. Identifier of the message sent via the bot in inline mode, that originated the query. Can also be present for messages sent by the bot, depending on the parameter _`callback_query_mode`_ of the method [setMySettings](https://core.telegram.org/bots/api#setmysettings).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
    #[must_use]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inner.message = None;
        self.inner.inline_message_id = Some(value.into());
        self
    }
    /// Global identifier, uniquely corresponding to the chat to which the message with the callback button was sent. Useful for high scores in [games](https://core.telegram.org/bots/api#games).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
    #[must_use]
    pub fn chat_instance(mut self, value: impl Into<String>) -> Self {
        self.inner.chat_instance = value.into();
        self
    }
    /// _Optional_. Data associated with the callback button. Be aware that the message that originated the query can contain no callback buttons with this data.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
    #[must_use]
    pub fn data(mut self, value: impl Into<String>) -> Self {
        self.inner.data = Some(value.into());
        self
    }
    /// _Optional_. Short name of a [Game](https://core.telegram.org/bots/api#game) to be returned, serves as the unique identifier for the game
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
    #[must_use]
    pub fn game_short_name(mut self, value: impl Into<String>) -> Self {
        self.inner.game_short_name = Some(value.into());
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::CallbackQuery, K>>
    for paperplane_types::CallbackQuery
{
    fn from(value: crate::fake::Fake<paperplane_types::CallbackQuery, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::CallbackQuery, K>>
    for Box<paperplane_types::CallbackQuery>
{
    fn from(value: crate::fake::Fake<paperplane_types::CallbackQuery, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::Chat, K> {
    /// Unique identifier for this chat. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    #[must_use]
    pub fn id(mut self, value: impl Into<paperplane_types::ChatId>) -> Self {
        self.inner.id = value.into();
        self
    }
    /// Type of the chat, can be either “private”, “group”, “supergroup” or “channel”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    #[must_use]
    pub fn kind(mut self, value: impl Into<paperplane_types::ChatType>) -> Self {
        self.inner.kind = value.into();
        self
    }
    /// _Optional_. Title, for supergroups, channels and group chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.inner.title = Some(value.into());
        self
    }
    /// _Optional_. Username, for private chats, supergroups and channels if available
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    #[must_use]
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.inner.username = Some(value.into());
        self
    }
    /// _Optional_. First name of the other party in a private chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    #[must_use]
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.inner.first_name = Some(value.into());
        self
    }
    /// _Optional_. Last name of the other party in a private chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    #[must_use]
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.inner.last_name = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the supergroup chat is a forum (has [topics](https://telegram.org/blog/topics-in-groups-collectible-usernames#topics-in-groups) enabled)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    #[must_use]
    pub fn is_forum(mut self, value: impl Into<bool>) -> Self {
        self.inner.is_forum = value.into();
        self
    }
    /// _Optional_. _True_, if the chat is the direct messages chat of a channel
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    #[must_use]
    pub fn is_direct_messages(mut self, value: impl Into<bool>) -> Self {
        self.inner.is_direct_messages = value.into();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::Chat, K>> for paperplane_types::Chat {
    fn from(value: crate::fake::Fake<paperplane_types::Chat, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::Chat, K>> for Box<paperplane_types::Chat> {
    fn from(value: crate::fake::Fake<paperplane_types::Chat, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::ChatBoostRemoved, K> {
    /// Chat which was boosted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostremoved)
    #[must_use]
    pub fn chat(mut self, value: impl Into<paperplane_types::Chat>) -> Self {
        self.inner.chat = value.into();
        self
    }
    /// Unique identifier of the boost
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostremoved)
    #[must_use]
    pub fn boost_id(mut self, value: impl Into<String>) -> Self {
        self.inner.boost_id = value.into();
        self
    }
    /// Point in time (Unix timestamp) when the boost was removed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostremoved)
    #[must_use]
    pub fn remove_date(mut self, value: impl Into<paperplane_types::UnixTime>) -> Self {
        self.inner.remove_date = value.into();
        self
    }
    /// Source of the removed boost
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostremoved)
    #[must_use]
    pub fn source(mut self, value: impl Into<paperplane_types::ChatBoostSource>) -> Self {
        self.inner.source = value.into();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::ChatBoostRemoved, K>>
    for paperplane_types::ChatBoostRemoved
{
    fn from(value: crate::fake::Fake<paperplane_types::ChatBoostRemoved, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::ChatBoostRemoved, K>>
    for Box<paperplane_types::ChatBoostRemoved>
{
    fn from(value: crate::fake::Fake<paperplane_types::ChatBoostRemoved, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::ChatBoostUpdated, K> {
    /// Chat which was boosted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostupdated)
    #[must_use]
    pub fn chat(mut self, value: impl Into<paperplane_types::Chat>) -> Self {
        self.inner.chat = value.into();
        self
    }
    /// Information about the chat boost
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostupdated)
    #[must_use]
    pub fn boost(mut self, value: impl Into<paperplane_types::ChatBoost>) -> Self {
        self.inner.boost = value.into();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::ChatBoostUpdated, K>>
    for paperplane_types::ChatBoostUpdated
{
    fn from(value: crate::fake::Fake<paperplane_types::ChatBoostUpdated, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::ChatBoostUpdated, K>>
    for Box<paperplane_types::ChatBoostUpdated>
{
    fn from(value: crate::fake::Fake<paperplane_types::ChatBoostUpdated, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::ChatJoinRequest, K> {
    /// Chat to which the request was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
    #[must_use]
    pub fn chat(mut self, value: impl Into<paperplane_types::Chat>) -> Self {
        self.inner.chat = value.into();
        self
    }
    /// User that sent the join request
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
    #[must_use]
    pub fn from(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.from = value.into();
        self
    }
    /// Identifier of a private chat with the user who sent the join request. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision float type is safe for storing this identifier. The bot can use this identifier for 5 minutes to send messages until the join request is processed, assuming no other administrator contacted the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
    #[must_use]
    pub fn user_chat_id(mut self, value: impl Into<paperplane_types::ChatId>) -> Self {
        self.inner.user_chat_id = value.into();
        self
    }
    /// Date the request was sent in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
    #[must_use]
    pub fn date(mut self, value: impl Into<paperplane_types::UnixTime>) -> Self {
        self.inner.date = value.into();
        self
    }
    /// _Optional_. Bio of the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
    #[must_use]
    pub fn bio(mut self, value: impl Into<String>) -> Self {
        self.inner.bio = Some(value.into());
        self
    }
    /// _Optional_. Chat invite link that was used by the user to send the join request
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
    #[must_use]
    pub fn invite_link(mut self, value: impl Into<paperplane_types::ChatInviteLink>) -> Self {
        self.inner.invite_link = Some(value.into());
        self
    }
    /// _Optional_. Identifier of the join request query; for bots assigned to process join requests only. If present, then the bot must call [sendChatJoinRequestWebApp](https://core.telegram.org/bots/api#sendchatjoinrequestwebapp) or directly call [answerChatJoinRequestQuery](https://core.telegram.org/bots/api#answerchatjoinrequestquery) within 10 seconds.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
    #[must_use]
    pub fn query_id(mut self, value: impl Into<String>) -> Self {
        self.inner.query_id = Some(value.into());
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::ChatJoinRequest, K>>
    for paperplane_types::ChatJoinRequest
{
    fn from(value: crate::fake::Fake<paperplane_types::ChatJoinRequest, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::ChatJoinRequest, K>>
    for Box<paperplane_types::ChatJoinRequest>
{
    fn from(value: crate::fake::Fake<paperplane_types::ChatJoinRequest, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::ChatMemberUpdated, K> {
    /// Chat the user belongs to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    #[must_use]
    pub fn chat(mut self, value: impl Into<paperplane_types::Chat>) -> Self {
        self.inner.chat = value.into();
        self
    }
    /// Performer of the action, which resulted in the change
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    #[must_use]
    pub fn from(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.from = value.into();
        self
    }
    /// Date the change was done in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    #[must_use]
    pub fn date(mut self, value: impl Into<paperplane_types::UnixTime>) -> Self {
        self.inner.date = value.into();
        self
    }
    /// Previous information about the chat member
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    #[must_use]
    pub fn old_chat_member(mut self, value: impl Into<paperplane_types::ChatMember>) -> Self {
        self.inner.old_chat_member = value.into();
        self
    }
    /// New information about the chat member
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    #[must_use]
    pub fn new_chat_member(mut self, value: impl Into<paperplane_types::ChatMember>) -> Self {
        self.inner.new_chat_member = value.into();
        self
    }
    /// _Optional_. Chat invite link, which was used by the user to join the chat; for joining by invite link events only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    #[must_use]
    pub fn invite_link(mut self, value: impl Into<paperplane_types::ChatInviteLink>) -> Self {
        self.inner.invite_link = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user joined the chat after sending a direct join request without using an invite link and being approved by an administrator
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    #[must_use]
    pub fn via_join_request(mut self, value: impl Into<bool>) -> Self {
        self.inner.via_join_request = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user joined the chat via a chat folder invite link
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    #[must_use]
    pub fn via_chat_folder_invite_link(mut self, value: impl Into<bool>) -> Self {
        self.inner.via_chat_folder_invite_link = Some(value.into());
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::ChatMemberUpdated, K>>
    for paperplane_types::ChatMemberUpdated
{
    fn from(value: crate::fake::Fake<paperplane_types::ChatMemberUpdated, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::ChatMemberUpdated, K>>
    for Box<paperplane_types::ChatMemberUpdated>
{
    fn from(value: crate::fake::Fake<paperplane_types::ChatMemberUpdated, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::ChosenInlineResult, K> {
    /// The unique identifier for the result that was chosen
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#choseninlineresult)
    #[must_use]
    pub fn result_id(mut self, value: impl Into<String>) -> Self {
        self.inner.result_id = value.into();
        self
    }
    /// The user that chose the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#choseninlineresult)
    #[must_use]
    pub fn from(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.from = value.into();
        self
    }
    /// _Optional_. Sender location, only for bots that enabled user location requests via [@BotFather](https://t.me/botfather) or using the parameter _`needs_inline_query_location`_ of the method [setMySettings](https://core.telegram.org/bots/api#setmysettings)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#choseninlineresult)
    #[must_use]
    pub fn location(mut self, value: impl Into<paperplane_types::Location>) -> Self {
        self.inner.location = Some(value.into());
        self
    }
    /// _Optional_. Identifier of the sent inline message. Available only if there is an [inline keyboard](https://core.telegram.org/bots/api#inlinekeyboardmarkup) attached to the message. Will also be received in [callback queries](https://core.telegram.org/bots/api#callbackquery) and can be used to [edit](https://core.telegram.org/bots/api#updating-messages) the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#choseninlineresult)
    #[must_use]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inner.inline_message_id = Some(value.into());
        self
    }
    /// The query that was used to obtain the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#choseninlineresult)
    #[must_use]
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.inner.query = value.into();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::ChosenInlineResult, K>>
    for paperplane_types::ChosenInlineResult
{
    fn from(value: crate::fake::Fake<paperplane_types::ChosenInlineResult, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::ChosenInlineResult, K>>
    for Box<paperplane_types::ChosenInlineResult>
{
    fn from(value: crate::fake::Fake<paperplane_types::ChosenInlineResult, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::InlineQuery, K> {
    /// Unique identifier for this query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequery)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.inner.id = value.into();
        self
    }
    /// Sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequery)
    #[must_use]
    pub fn from(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.from = value.into();
        self
    }
    /// Text of the query (up to 256 characters)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequery)
    #[must_use]
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.inner.query = value.into();
        self
    }
    /// Offset of the results to be returned, can be controlled by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequery)
    #[must_use]
    pub fn offset(mut self, value: impl Into<String>) -> Self {
        self.inner.offset = value.into();
        self
    }
    /// _Optional_. Type of the chat from which the inline query was sent. Can be either “sender” for a private chat with the inline query sender, “private”, “group”, “supergroup”, or “channel”. The chat type should always be known for requests sent from official clients and most third-party clients, unless the request was sent from a secret chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequery)
    #[must_use]
    pub fn chat_type(mut self, value: impl Into<paperplane_types::InlineQueryChatType>) -> Self {
        self.inner.chat_type = Some(value.into());
        self
    }
    /// _Optional_. Sender location, only for bots that enabled user location requests via [@BotFather](https://t.me/botfather) or using the parameter _`needs_inline_query_location`_ of the method [setMySettings](https://core.telegram.org/bots/api#setmysettings)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequery)
    #[must_use]
    pub fn location(mut self, value: impl Into<paperplane_types::Location>) -> Self {
        self.inner.location = Some(value.into());
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::InlineQuery, K>>
    for paperplane_types::InlineQuery
{
    fn from(value: crate::fake::Fake<paperplane_types::InlineQuery, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::InlineQuery, K>>
    for Box<paperplane_types::InlineQuery>
{
    fn from(value: crate::fake::Fake<paperplane_types::InlineQuery, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::ManagedBotUpdated, K> {
    /// User that created the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#managedbotupdated)
    #[must_use]
    pub fn user(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.user = value.into();
        self
    }
    /// Information about the bot. The token of the bot can be fetched using the method [getManagedBotToken](https://core.telegram.org/bots/api#getmanagedbottoken).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#managedbotupdated)
    #[must_use]
    pub fn bot(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.bot = value.into();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::ManagedBotUpdated, K>>
    for paperplane_types::ManagedBotUpdated
{
    fn from(value: crate::fake::Fake<paperplane_types::ManagedBotUpdated, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::ManagedBotUpdated, K>>
    for Box<paperplane_types::ManagedBotUpdated>
{
    fn from(value: crate::fake::Fake<paperplane_types::ManagedBotUpdated, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::Message, K> {
    /// Unique message identifier inside this chat; 0 for ephemeral messages. In specific instances (e.g., a message containing a video sent to a big chat), the server might automatically schedule a message instead of sending it immediately. In such cases, this field will be 0 and the relevant message will be unusable until it is actually sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.inner.message_id = value.into();
        self
    }
    /// _Optional_. Unique identifier of a message thread or forum topic to which the message belongs; for supergroups and private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.inner.message_thread_id = Some(value.into());
        self
    }
    /// _Optional_. Information about the direct messages chat topic that contains the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn direct_messages_topic(
        mut self,
        value: impl Into<paperplane_types::DirectMessagesTopic>,
    ) -> Self {
        self.inner.direct_messages_topic = Some(value.into());
        self
    }
    /// _Optional_. Sender of the message; may be empty for messages sent to channels. For backward compatibility, if the message was sent on behalf of a chat, the field contains a fake sender user in non-channel chats.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn from(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.from = Some(value.into());
        self
    }
    /// _Optional_. Sender of the message when sent on behalf of a chat. For example, the supergroup itself for messages sent by its anonymous administrators or a linked channel for messages automatically forwarded to the channel's discussion group. For backward compatibility, if the message was sent on behalf of a chat, the field _from_ contains a fake sender user in non-channel chats.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn sender_chat(mut self, value: impl Into<paperplane_types::Chat>) -> Self {
        self.inner.sender_chat = Some(value.into());
        self
    }
    /// _Optional_. If the sender of the message boosted the chat, the number of boosts added by the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn sender_boost_count(mut self, value: impl Into<i64>) -> Self {
        self.inner.sender_boost_count = Some(value.into());
        self
    }
    /// _Optional_. The bot that actually sent the message on behalf of the business account. Available only for outgoing messages sent on behalf of the connected business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn sender_business_bot(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.sender_business_bot = Some(value.into());
        self
    }
    /// _Optional_. Tag or custom title of the sender of the message; for supergroups only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn sender_tag(mut self, value: impl Into<String>) -> Self {
        self.inner.sender_tag = Some(value.into());
        self
    }
    /// _Optional_. For ephemeral messages, the user who received the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn receiver_user(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.receiver_user = Some(value.into());
        self
    }
    /// _Optional_. For ephemeral messages, identifier of the ephemeral message inside this chat. The identifier may be reused for another ephemeral message after the message is deleted or expires.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn ephemeral_message_id(mut self, value: impl Into<i64>) -> Self {
        self.inner.ephemeral_message_id = Some(value.into());
        self
    }
    /// Date the message was sent in Unix time. It is always a positive number, representing a valid date.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn date(mut self, value: impl Into<paperplane_types::UnixTime>) -> Self {
        self.inner.date = value.into();
        self
    }
    /// _Optional_. The unique identifier for the guest query. Use this identifier with the method [answerGuestQuery](https://core.telegram.org/bots/api#answerguestquery) to send a response message. If non-empty, the message belongs to the chat where the guest bot was summoned, which may not coincide with other existing bot chats sharing the same identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn guest_query_id(mut self, value: impl Into<String>) -> Self {
        self.inner.guest_query_id = Some(value.into());
        self
    }
    /// _Optional_. Unique identifier of the business connection from which the message was received. If non-empty, the message belongs to a chat of the corresponding business account that is independent from any potential bot chat which might share the same identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.inner.business_connection_id = Some(value.into());
        self
    }
    /// Chat the message belongs to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn chat(mut self, value: impl Into<paperplane_types::Chat>) -> Self {
        self.inner.chat = value.into();
        self
    }
    /// _Optional_. Information about the original message for forwarded messages
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn forward_origin(mut self, value: impl Into<paperplane_types::MessageOrigin>) -> Self {
        self.inner.forward_origin = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the message is sent to a topic in a forum supergroup or a private chat with the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn is_topic_message(mut self, value: impl Into<bool>) -> Self {
        self.inner.is_topic_message = value.into();
        self
    }
    /// _Optional_. _True_, if the message is a channel post that was automatically forwarded to the connected discussion group
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn is_automatic_forward(mut self, value: impl Into<bool>) -> Self {
        self.inner.is_automatic_forward = value.into();
        self
    }
    /// _Optional_. For replies in the same chat and message thread, the original message. Note that the [Message](https://core.telegram.org/bots/api#message) object in this field will not contain further _`reply_to_message`_ fields even if it itself is a reply. If the message is a reply to an ephemeral message, then this field may be omitted.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn reply_to_message(mut self, value: impl Into<Box<paperplane_types::Message>>) -> Self {
        self.inner.reply_to_message = Some(value.into());
        self
    }
    /// _Optional_. Information about the message that is being replied to, which may come from another chat or forum topic
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn external_reply(mut self, value: impl Into<paperplane_types::ExternalReplyInfo>) -> Self {
        self.inner.external_reply = Some(value.into());
        self
    }
    /// _Optional_. For replies that quote part of the original message, the quoted part of the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn quote(mut self, value: impl Into<paperplane_types::TextQuote>) -> Self {
        self.inner.quote = Some(value.into());
        self
    }
    /// _Optional_. For replies to a story, the original story
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn reply_to_story(mut self, value: impl Into<paperplane_types::Story>) -> Self {
        self.inner.reply_to_story = Some(value.into());
        self
    }
    /// _Optional_. Identifier of the specific checklist task that is being replied to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn reply_to_checklist_task_id(mut self, value: impl Into<i64>) -> Self {
        self.inner.reply_to_checklist_task_id = Some(value.into());
        self
    }
    /// _Optional_. Persistent identifier of the specific poll option that is being replied to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn reply_to_poll_option_id(mut self, value: impl Into<String>) -> Self {
        self.inner.reply_to_poll_option_id = Some(value.into());
        self
    }
    /// _Optional_. Bot through which the message was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn via_bot(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.via_bot = Some(value.into());
        self
    }
    /// _Optional_. For a message sent by a guest bot, this is the user whose original message triggered the bot's response
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn guest_bot_caller_user(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.guest_bot_caller_user = Some(value.into());
        self
    }
    /// _Optional_. For a message sent by a guest bot, this is the chat whose original message triggered the bot's response
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn guest_bot_caller_chat(mut self, value: impl Into<paperplane_types::Chat>) -> Self {
        self.inner.guest_bot_caller_chat = Some(value.into());
        self
    }
    /// _Optional_. Date the message was last edited in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn edit_date(mut self, value: impl Into<paperplane_types::UnixTime>) -> Self {
        self.inner.edit_date = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the message can't be forwarded
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn has_protected_content(mut self, value: impl Into<bool>) -> Self {
        self.inner.has_protected_content = value.into();
        self
    }
    /// _Optional_. _True_, if the message was sent by an implicit action, for example, as an away or a greeting business message, or as a scheduled message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn is_from_offline(mut self, value: impl Into<bool>) -> Self {
        self.inner.is_from_offline = value.into();
        self
    }
    /// _Optional_. _True_, if the message is a paid post. Note that such posts must not be deleted for 24 hours to receive the payment and can't be edited.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn is_paid_post(mut self, value: impl Into<bool>) -> Self {
        self.inner.is_paid_post = value.into();
        self
    }
    /// _Optional_. The unique identifier inside this chat of a media message group this message belongs to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn media_group_id(mut self, value: impl Into<String>) -> Self {
        self.inner.media_group_id = Some(value.into());
        self
    }
    /// _Optional_. Signature of the post author for messages in channels, or the custom title of an anonymous group administrator
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn author_signature(mut self, value: impl Into<String>) -> Self {
        self.inner.author_signature = Some(value.into());
        self
    }
    /// _Optional_. The number of Telegram Stars that were paid by the sender of the message to send it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn paid_star_count(mut self, value: impl Into<i64>) -> Self {
        self.inner.paid_star_count = Some(value.into());
        self
    }
    /// _Optional_. For text messages, the actual UTF-8 text of the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.inner.text = Some(value.into());
        self
    }
    /// _Optional_. For text messages, special entities like usernames, `URLs`, bot commands, etc. that appear in the text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<paperplane_types::MessageEntity>>,
    ) -> Self {
        self.inner.entities = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Options used for link preview generation for the message, if it is a text message and link preview options were changed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn link_preview_options(
        mut self,
        value: impl Into<paperplane_types::LinkPreviewOptions>,
    ) -> Self {
        self.inner.link_preview_options = Some(value.into());
        self
    }
    /// _Optional_. Information about suggested post parameters if the message is a suggested post in a channel direct messages chat. If the message is an approved or declined suggested post, then it can't be edited.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn suggested_post_info(
        mut self,
        value: impl Into<paperplane_types::SuggestedPostInfo>,
    ) -> Self {
        self.inner.suggested_post_info = Some(value.into());
        self
    }
    /// _Optional_. Unique identifier of the message effect added to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn effect_id(mut self, value: impl Into<String>) -> Self {
        self.inner.effect_id = Some(value.into());
        self
    }
    /// _Optional_. Message is a rich formatted message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn rich_message(mut self, value: impl Into<paperplane_types::RichMessage>) -> Self {
        self.inner.rich_message = Some(value.into());
        self
    }
    /// _Optional_. Message is an animation, information about the animation. For backward compatibility, when this field is set, the _document_ field will also be set.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn animation(mut self, value: impl Into<paperplane_types::Animation>) -> Self {
        self.inner.animation = Some(value.into());
        self
    }
    /// _Optional_. Message is an audio file, information about the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn audio(mut self, value: impl Into<paperplane_types::Audio>) -> Self {
        self.inner.audio = Some(value.into());
        self
    }
    /// _Optional_. Message is a general file, information about the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn document(mut self, value: impl Into<paperplane_types::Document>) -> Self {
        self.inner.document = Some(value.into());
        self
    }
    /// _Optional_. Message is a live photo, information about the live photo. For backward compatibility, when this field is set, the _photo_ field will also be set.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn live_photo(mut self, value: impl Into<paperplane_types::LivePhoto>) -> Self {
        self.inner.live_photo = Some(value.into());
        self
    }
    /// _Optional_. Message contains paid media; information about the paid media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn paid_media(mut self, value: impl Into<paperplane_types::PaidMediaInfo>) -> Self {
        self.inner.paid_media = Some(value.into());
        self
    }
    /// _Optional_. Message is a photo, available sizes of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn photo(
        mut self,
        value: impl IntoIterator<Item = impl Into<paperplane_types::PhotoSize>>,
    ) -> Self {
        self.inner.photo = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Message is a sticker, information about the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn sticker(mut self, value: impl Into<paperplane_types::Sticker>) -> Self {
        self.inner.sticker = Some(value.into());
        self
    }
    /// _Optional_. Message is a forwarded story
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn story(mut self, value: impl Into<paperplane_types::Story>) -> Self {
        self.inner.story = Some(value.into());
        self
    }
    /// _Optional_. Message is a video, information about the video
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn video(mut self, value: impl Into<paperplane_types::Video>) -> Self {
        self.inner.video = Some(value.into());
        self
    }
    /// _Optional_. Message is a [video note](https://telegram.org/blog/video-messages-and-telescope), information about the video message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn video_note(mut self, value: impl Into<paperplane_types::VideoNote>) -> Self {
        self.inner.video_note = Some(value.into());
        self
    }
    /// _Optional_. Message is a voice message, information about the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn voice(mut self, value: impl Into<paperplane_types::Voice>) -> Self {
        self.inner.voice = Some(value.into());
        self
    }
    /// _Optional_. Message is an HTML widget, information about the widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn widget(mut self, value: impl Into<paperplane_types::Widget>) -> Self {
        self.inner.widget = Some(value.into());
        self
    }
    /// _Optional_. Caption for the animation, audio, document, live photo, paid media, photo, video, voice, or widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.inner.caption = Some(value.into());
        self
    }
    /// _Optional_. For messages with a caption, special entities like usernames, `URLs`, bot commands, etc. that appear in the caption
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<paperplane_types::MessageEntity>>,
    ) -> Self {
        self.inner.caption_entities = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. _True_, if the caption must be shown above the message media or the widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.inner.show_caption_above_media = value.into();
        self
    }
    /// _Optional_. _True_, if the message media is covered by a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn has_media_spoiler(mut self, value: impl Into<bool>) -> Self {
        self.inner.has_media_spoiler = value.into();
        self
    }
    /// _Optional_. Message is a checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn checklist(mut self, value: impl Into<paperplane_types::Checklist>) -> Self {
        self.inner.checklist = Some(value.into());
        self
    }
    /// _Optional_. Message is a shared contact, information about the contact
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn contact(mut self, value: impl Into<paperplane_types::Contact>) -> Self {
        self.inner.contact = Some(value.into());
        self
    }
    /// _Optional_. Message is a dice with random value
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn dice(mut self, value: impl Into<paperplane_types::Dice>) -> Self {
        self.inner.dice = Some(value.into());
        self
    }
    /// _Optional_. Message is a game, information about the game. [More about games »](https://core.telegram.org/bots/api#games)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn game(mut self, value: impl Into<paperplane_types::Game>) -> Self {
        self.inner.game = Some(value.into());
        self
    }
    /// _Optional_. Message is a native poll, information about the poll
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn poll(mut self, value: impl Into<paperplane_types::Poll>) -> Self {
        self.inner.poll = Some(value.into());
        self
    }
    /// _Optional_. Message is a venue, information about the venue. For backward compatibility, when this field is set, the _location_ field will also be set.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn venue(mut self, value: impl Into<paperplane_types::Venue>) -> Self {
        self.inner.venue = Some(value.into());
        self
    }
    /// _Optional_. Message is a shared location, information about the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn location(mut self, value: impl Into<paperplane_types::Location>) -> Self {
        self.inner.location = Some(value.into());
        self
    }
    /// _Optional_. New members that were added to the group or supergroup and information about them (the bot itself may be one of these members)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn new_chat_members(
        mut self,
        value: impl IntoIterator<Item = impl Into<paperplane_types::User>>,
    ) -> Self {
        self.inner.new_chat_members = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. A member was removed from the group, information about them (this member may be the bot itself)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn left_chat_member(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.left_chat_member = Some(value.into());
        self
    }
    /// _Optional_. Service message: chat owner has left
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn chat_owner_left(mut self, value: impl Into<paperplane_types::ChatOwnerLeft>) -> Self {
        self.inner.chat_owner_left = Some(value.into());
        self
    }
    /// _Optional_. Service message: chat owner has changed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn chat_owner_changed(
        mut self,
        value: impl Into<paperplane_types::ChatOwnerChanged>,
    ) -> Self {
        self.inner.chat_owner_changed = Some(value.into());
        self
    }
    /// _Optional_. A chat title was changed to this value
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn new_chat_title(mut self, value: impl Into<String>) -> Self {
        self.inner.new_chat_title = Some(value.into());
        self
    }
    /// _Optional_. A chat photo was changed to this value
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn new_chat_photo(
        mut self,
        value: impl IntoIterator<Item = impl Into<paperplane_types::PhotoSize>>,
    ) -> Self {
        self.inner.new_chat_photo = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Service message: the chat photo was deleted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn delete_chat_photo(mut self, value: impl Into<bool>) -> Self {
        self.inner.delete_chat_photo = value.into();
        self
    }
    /// _Optional_. Service message: the group has been created
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn group_chat_created(mut self, value: impl Into<bool>) -> Self {
        self.inner.group_chat_created = value.into();
        self
    }
    /// _Optional_. Service message: the supergroup has been created. This field can't be received in a message coming through updates, because a bot can't be a member of a supergroup when it is created. It can only be found in `reply_to_message` if someone replies to the very first message in a directly created supergroup.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn supergroup_chat_created(mut self, value: impl Into<bool>) -> Self {
        self.inner.supergroup_chat_created = value.into();
        self
    }
    /// _Optional_. Service message: the channel has been created. This field can't be received in a message coming through updates, because a bot can't be a member of a channel when it is created. It can only be found in `reply_to_message` if someone replies to the very first message in a channel.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn channel_chat_created(mut self, value: impl Into<bool>) -> Self {
        self.inner.channel_chat_created = value.into();
        self
    }
    /// _Optional_. Service message: auto-delete timer settings changed in the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn message_auto_delete_timer_changed(
        mut self,
        value: impl Into<paperplane_types::MessageAutoDeleteTimerChanged>,
    ) -> Self {
        self.inner.message_auto_delete_timer_changed = Some(value.into());
        self
    }
    /// _Optional_. The group has been migrated to a supergroup with the specified identifier. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn migrate_to_chat_id(mut self, value: impl Into<paperplane_types::ChatId>) -> Self {
        self.inner.migrate_to_chat_id = Some(value.into());
        self
    }
    /// _Optional_. The supergroup has been migrated from a group with the specified identifier. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn migrate_from_chat_id(mut self, value: impl Into<paperplane_types::ChatId>) -> Self {
        self.inner.migrate_from_chat_id = Some(value.into());
        self
    }
    /// _Optional_. Specified message was pinned. Note that the [Message](https://core.telegram.org/bots/api#message) object in this field will not contain further _`reply_to_message`_ fields even if it itself is a reply.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn pinned_message(
        mut self,
        value: impl Into<Box<paperplane_types::MaybeInaccessibleMessage>>,
    ) -> Self {
        self.inner.pinned_message = Some(value.into());
        self
    }
    /// _Optional_. Message is an invoice for a [payment](https://core.telegram.org/bots/api#payments), information about the invoice. [More about payments »](https://core.telegram.org/bots/api#payments)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn invoice(mut self, value: impl Into<paperplane_types::Invoice>) -> Self {
        self.inner.invoice = Some(value.into());
        self
    }
    /// _Optional_. Message is a service message about a successful payment, information about the payment. [More about payments »](https://core.telegram.org/bots/api#payments)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn successful_payment(
        mut self,
        value: impl Into<paperplane_types::SuccessfulPayment>,
    ) -> Self {
        self.inner.successful_payment = Some(value.into());
        self
    }
    /// _Optional_. Message is a service message about a refunded payment, information about the payment. [More about payments »](https://core.telegram.org/bots/api#payments)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn refunded_payment(mut self, value: impl Into<paperplane_types::RefundedPayment>) -> Self {
        self.inner.refunded_payment = Some(value.into());
        self
    }
    /// _Optional_. Service message: users were shared with the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn users_shared(mut self, value: impl Into<paperplane_types::UsersShared>) -> Self {
        self.inner.users_shared = Some(value.into());
        self
    }
    /// _Optional_. Service message: a chat was shared with the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn chat_shared(mut self, value: impl Into<paperplane_types::ChatShared>) -> Self {
        self.inner.chat_shared = Some(value.into());
        self
    }
    /// _Optional_. Service message: a regular gift was sent or received
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn gift(mut self, value: impl Into<paperplane_types::GiftInfo>) -> Self {
        self.inner.gift = Some(value.into());
        self
    }
    /// _Optional_. Service message: a unique gift was sent or received
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn unique_gift(mut self, value: impl Into<paperplane_types::UniqueGiftInfo>) -> Self {
        self.inner.unique_gift = Some(value.into());
        self
    }
    /// _Optional_. Service message: upgrade of a gift was purchased after the gift was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn gift_upgrade_sent(mut self, value: impl Into<paperplane_types::GiftInfo>) -> Self {
        self.inner.gift_upgrade_sent = Some(value.into());
        self
    }
    /// _Optional_. The domain name of the website on which the user has logged in. [More about Telegram Login »](https://core.telegram.org/widgets/login)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn connected_website(mut self, value: impl Into<String>) -> Self {
        self.inner.connected_website = Some(value.into());
        self
    }
    /// _Optional_. Service message: the user allowed the bot to write messages after adding it to the attachment or side menu, launching a Web App from a link, or accepting an explicit request from a Web App sent by the method [requestWriteAccess](https://core.telegram.org/bots/webapps#initializing-mini-apps), or the user was invited to the private chat with the bot by the owner of the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn write_access_allowed(
        mut self,
        value: impl Into<paperplane_types::WriteAccessAllowed>,
    ) -> Self {
        self.inner.write_access_allowed = Some(value.into());
        self
    }
    /// _Optional_. Telegram Passport data
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn passport_data(mut self, value: impl Into<paperplane_types::PassportData>) -> Self {
        self.inner.passport_data = Some(value.into());
        self
    }
    /// _Optional_. Service message: a user in the chat triggered another user's proximity alert while sharing Live Location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn proximity_alert_triggered(
        mut self,
        value: impl Into<paperplane_types::ProximityAlertTriggered>,
    ) -> Self {
        self.inner.proximity_alert_triggered = Some(value.into());
        self
    }
    /// _Optional_. Service message: user boosted the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn boost_added(mut self, value: impl Into<paperplane_types::ChatBoostAdded>) -> Self {
        self.inner.boost_added = Some(value.into());
        self
    }
    /// _Optional_. Service message: chat background set
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn chat_background_set(
        mut self,
        value: impl Into<paperplane_types::ChatBackground>,
    ) -> Self {
        self.inner.chat_background_set = Some(value.into());
        self
    }
    /// _Optional_. Service message: some tasks in a checklist were marked as done or not done
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn checklist_tasks_done(
        mut self,
        value: impl Into<Box<paperplane_types::ChecklistTasksDone>>,
    ) -> Self {
        self.inner.checklist_tasks_done = Some(value.into());
        self
    }
    /// _Optional_. Service message: tasks were added to a checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn checklist_tasks_added(
        mut self,
        value: impl Into<Box<paperplane_types::ChecklistTasksAdded>>,
    ) -> Self {
        self.inner.checklist_tasks_added = Some(value.into());
        self
    }
    /// _Optional_. Service message: chat or bot added to a [Community](https://core.telegram.org/bots/api#community)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn community_chat_added(
        mut self,
        value: impl Into<paperplane_types::CommunityChatAdded>,
    ) -> Self {
        self.inner.community_chat_added = Some(value.into());
        self
    }
    /// _Optional_. Service message: chat was joined by a user from a [Community](https://core.telegram.org/bots/api#community)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn community_chat_joined(
        mut self,
        value: impl Into<paperplane_types::CommunityChatJoined>,
    ) -> Self {
        self.inner.community_chat_joined = Some(value.into());
        self
    }
    /// _Optional_. Service message: chat or bot removed from a [Community](https://core.telegram.org/bots/api#community)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn community_chat_removed(
        mut self,
        value: impl Into<paperplane_types::CommunityChatRemoved>,
    ) -> Self {
        self.inner.community_chat_removed = Some(value.into());
        self
    }
    /// _Optional_. Service message: the price for paid messages in the corresponding direct messages chat of a channel has changed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn direct_message_price_changed(
        mut self,
        value: impl Into<paperplane_types::DirectMessagePriceChanged>,
    ) -> Self {
        self.inner.direct_message_price_changed = Some(value.into());
        self
    }
    /// _Optional_. Service message: forum topic created
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn forum_topic_created(
        mut self,
        value: impl Into<paperplane_types::ForumTopicCreated>,
    ) -> Self {
        self.inner.forum_topic_created = Some(value.into());
        self
    }
    /// _Optional_. Service message: forum topic edited
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn forum_topic_edited(
        mut self,
        value: impl Into<paperplane_types::ForumTopicEdited>,
    ) -> Self {
        self.inner.forum_topic_edited = Some(value.into());
        self
    }
    /// _Optional_. Service message: forum topic closed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn forum_topic_closed(
        mut self,
        value: impl Into<paperplane_types::ForumTopicClosed>,
    ) -> Self {
        self.inner.forum_topic_closed = Some(value.into());
        self
    }
    /// _Optional_. Service message: forum topic reopened
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn forum_topic_reopened(
        mut self,
        value: impl Into<paperplane_types::ForumTopicReopened>,
    ) -> Self {
        self.inner.forum_topic_reopened = Some(value.into());
        self
    }
    /// _Optional_. Service message: the 'General' forum topic hidden
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn general_forum_topic_hidden(
        mut self,
        value: impl Into<paperplane_types::GeneralForumTopicHidden>,
    ) -> Self {
        self.inner.general_forum_topic_hidden = Some(value.into());
        self
    }
    /// _Optional_. Service message: the 'General' forum topic unhidden
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn general_forum_topic_unhidden(
        mut self,
        value: impl Into<paperplane_types::GeneralForumTopicUnhidden>,
    ) -> Self {
        self.inner.general_forum_topic_unhidden = Some(value.into());
        self
    }
    /// _Optional_. Service message: a scheduled giveaway was created
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn giveaway_created(mut self, value: impl Into<paperplane_types::GiveawayCreated>) -> Self {
        self.inner.giveaway_created = Some(value.into());
        self
    }
    /// _Optional_. The message is a scheduled giveaway message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn giveaway(mut self, value: impl Into<paperplane_types::Giveaway>) -> Self {
        self.inner.giveaway = Some(value.into());
        self
    }
    /// _Optional_. A giveaway with public winners was completed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn giveaway_winners(mut self, value: impl Into<paperplane_types::GiveawayWinners>) -> Self {
        self.inner.giveaway_winners = Some(value.into());
        self
    }
    /// _Optional_. Service message: a giveaway without public winners was completed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn giveaway_completed(
        mut self,
        value: impl Into<Box<paperplane_types::GiveawayCompleted>>,
    ) -> Self {
        self.inner.giveaway_completed = Some(value.into());
        self
    }
    /// _Optional_. Service message: user created a bot that will be managed by the current bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn managed_bot_created(
        mut self,
        value: impl Into<paperplane_types::ManagedBotCreated>,
    ) -> Self {
        self.inner.managed_bot_created = Some(value.into());
        self
    }
    /// _Optional_. Service message: the price for paid messages has changed in the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn paid_message_price_changed(
        mut self,
        value: impl Into<paperplane_types::PaidMessagePriceChanged>,
    ) -> Self {
        self.inner.paid_message_price_changed = Some(value.into());
        self
    }
    /// _Optional_. Service message: the sender of the message used a link of the other user, which allows sending messages to the user without paying Telegram Stars
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn paid_messages_waived(
        mut self,
        value: impl Into<paperplane_types::PaidMessagesWaived>,
    ) -> Self {
        self.inner.paid_messages_waived = Some(value.into());
        self
    }
    /// _Optional_. Service message: answer option was added to a poll
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn poll_option_added(
        mut self,
        value: impl Into<Box<paperplane_types::PollOptionAdded>>,
    ) -> Self {
        self.inner.poll_option_added = Some(value.into());
        self
    }
    /// _Optional_. Service message: answer option was deleted from a poll
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn poll_option_deleted(
        mut self,
        value: impl Into<Box<paperplane_types::PollOptionDeleted>>,
    ) -> Self {
        self.inner.poll_option_deleted = Some(value.into());
        self
    }
    /// _Optional_. Service message: a suggested post was approved
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn suggested_post_approved(
        mut self,
        value: impl Into<Box<paperplane_types::SuggestedPostApproved>>,
    ) -> Self {
        self.inner.suggested_post_approved = Some(value.into());
        self
    }
    /// _Optional_. Service message: approval of a suggested post has failed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn suggested_post_approval_failed(
        mut self,
        value: impl Into<Box<paperplane_types::SuggestedPostApprovalFailed>>,
    ) -> Self {
        self.inner.suggested_post_approval_failed = Some(value.into());
        self
    }
    /// _Optional_. Service message: a suggested post was declined
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn suggested_post_declined(
        mut self,
        value: impl Into<Box<paperplane_types::SuggestedPostDeclined>>,
    ) -> Self {
        self.inner.suggested_post_declined = Some(value.into());
        self
    }
    /// _Optional_. Service message: payment for a suggested post was received
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn suggested_post_paid(
        mut self,
        value: impl Into<Box<paperplane_types::SuggestedPostPaid>>,
    ) -> Self {
        self.inner.suggested_post_paid = Some(value.into());
        self
    }
    /// _Optional_. Service message: payment for a suggested post was refunded
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn suggested_post_refunded(
        mut self,
        value: impl Into<Box<paperplane_types::SuggestedPostRefunded>>,
    ) -> Self {
        self.inner.suggested_post_refunded = Some(value.into());
        self
    }
    /// _Optional_. Service message: a transfer with a TON wallet
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn ton_wallet_transfer(
        mut self,
        value: impl Into<paperplane_types::TonWalletTransfer>,
    ) -> Self {
        self.inner.ton_wallet_transfer = Some(value.into());
        self
    }
    /// _Optional_. Service message: video chat scheduled
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn video_chat_scheduled(
        mut self,
        value: impl Into<paperplane_types::VideoChatScheduled>,
    ) -> Self {
        self.inner.video_chat_scheduled = Some(value.into());
        self
    }
    /// _Optional_. Service message: video chat started
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn video_chat_started(
        mut self,
        value: impl Into<paperplane_types::VideoChatStarted>,
    ) -> Self {
        self.inner.video_chat_started = Some(value.into());
        self
    }
    /// _Optional_. Service message: video chat ended
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn video_chat_ended(mut self, value: impl Into<paperplane_types::VideoChatEnded>) -> Self {
        self.inner.video_chat_ended = Some(value.into());
        self
    }
    /// _Optional_. Service message: new participants invited to a video chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn video_chat_participants_invited(
        mut self,
        value: impl Into<paperplane_types::VideoChatParticipantsInvited>,
    ) -> Self {
        self.inner.video_chat_participants_invited = Some(value.into());
        self
    }
    /// _Optional_. Service message: data sent by a Web App
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn web_app_data(mut self, value: impl Into<paperplane_types::WebAppData>) -> Self {
        self.inner.web_app_data = Some(value.into());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message. `login_url` buttons are represented as ordinary `url` buttons.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn reply_markup(
        mut self,
        value: impl Into<paperplane_types::InlineKeyboardMarkup>,
    ) -> Self {
        self.inner.reply_markup = Some(value.into());
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::Message, K>> for paperplane_types::Message {
    fn from(value: crate::fake::Fake<paperplane_types::Message, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::Message, K>> for Box<paperplane_types::Message> {
    fn from(value: crate::fake::Fake<paperplane_types::Message, K>) -> Self {
        value.boxed()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::Message, K>>
    for paperplane_types::MaybeInaccessibleMessage
{
    fn from(value: crate::fake::Fake<paperplane_types::Message, K>) -> Self {
        Self::Message(value.boxed())
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::Message, K>>
    for Box<paperplane_types::MaybeInaccessibleMessage>
{
    fn from(value: crate::fake::Fake<paperplane_types::Message, K>) -> Self {
        Box::new(paperplane_types::MaybeInaccessibleMessage::from(value))
    }
}
impl<K> crate::fake::Fake<paperplane_types::MessageGenerationStopped, K> {
    /// Chat in which the message is generated
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagegenerationstopped)
    #[must_use]
    pub fn chat(mut self, value: impl Into<paperplane_types::Chat>) -> Self {
        self.inner.chat = value.into();
        self
    }
    /// _Optional_. Unique identifier of the message thread in which the message is generated
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagegenerationstopped)
    #[must_use]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.inner.message_thread_id = Some(value.into());
        self
    }
    /// Unique identifier of the message draft which was stopped
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagegenerationstopped)
    #[must_use]
    pub fn draft_id(mut self, value: impl Into<i64>) -> Self {
        self.inner.draft_id = value.into();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::MessageGenerationStopped, K>>
    for paperplane_types::MessageGenerationStopped
{
    fn from(value: crate::fake::Fake<paperplane_types::MessageGenerationStopped, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::MessageGenerationStopped, K>>
    for Box<paperplane_types::MessageGenerationStopped>
{
    fn from(value: crate::fake::Fake<paperplane_types::MessageGenerationStopped, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::MessageReactionCountUpdated, K> {
    /// The chat containing the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactioncountupdated)
    #[must_use]
    pub fn chat(mut self, value: impl Into<paperplane_types::Chat>) -> Self {
        self.inner.chat = value.into();
        self
    }
    /// Unique message identifier inside the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactioncountupdated)
    #[must_use]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.inner.message_id = value.into();
        self
    }
    /// Date of the change in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactioncountupdated)
    #[must_use]
    pub fn date(mut self, value: impl Into<paperplane_types::UnixTime>) -> Self {
        self.inner.date = value.into();
        self
    }
    /// List of reactions that are present on the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactioncountupdated)
    #[must_use]
    pub fn reactions(
        mut self,
        value: impl IntoIterator<Item = impl Into<paperplane_types::ReactionCount>>,
    ) -> Self {
        self.inner.reactions = value.into_iter().map(Into::into).collect();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::MessageReactionCountUpdated, K>>
    for paperplane_types::MessageReactionCountUpdated
{
    fn from(value: crate::fake::Fake<paperplane_types::MessageReactionCountUpdated, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::MessageReactionCountUpdated, K>>
    for Box<paperplane_types::MessageReactionCountUpdated>
{
    fn from(value: crate::fake::Fake<paperplane_types::MessageReactionCountUpdated, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::MessageReactionUpdated, K> {
    /// The chat containing the message the user reacted to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
    #[must_use]
    pub fn chat(mut self, value: impl Into<paperplane_types::Chat>) -> Self {
        self.inner.chat = value.into();
        self
    }
    /// Unique identifier of the message inside the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
    #[must_use]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.inner.message_id = value.into();
        self
    }
    /// _Optional_. The user that changed the reaction, if the user isn't anonymous
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
    #[must_use]
    pub fn user(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.user = Some(value.into());
        self
    }
    /// _Optional_. The chat on behalf of which the reaction was changed, if the user is anonymous
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
    #[must_use]
    pub fn actor_chat(mut self, value: impl Into<paperplane_types::Chat>) -> Self {
        self.inner.actor_chat = Some(value.into());
        self
    }
    /// Date of the change in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
    #[must_use]
    pub fn date(mut self, value: impl Into<paperplane_types::UnixTime>) -> Self {
        self.inner.date = value.into();
        self
    }
    /// Previous list of reaction types that were set by the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
    #[must_use]
    pub fn old_reaction(
        mut self,
        value: impl IntoIterator<Item = impl Into<paperplane_types::ReactionType>>,
    ) -> Self {
        self.inner.old_reaction = value.into_iter().map(Into::into).collect();
        self
    }
    /// New list of reaction types that have been set by the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
    #[must_use]
    pub fn new_reaction(
        mut self,
        value: impl IntoIterator<Item = impl Into<paperplane_types::ReactionType>>,
    ) -> Self {
        self.inner.new_reaction = value.into_iter().map(Into::into).collect();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::MessageReactionUpdated, K>>
    for paperplane_types::MessageReactionUpdated
{
    fn from(value: crate::fake::Fake<paperplane_types::MessageReactionUpdated, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::MessageReactionUpdated, K>>
    for Box<paperplane_types::MessageReactionUpdated>
{
    fn from(value: crate::fake::Fake<paperplane_types::MessageReactionUpdated, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::PaidMediaPurchased, K> {
    /// User who purchased the media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediapurchased)
    #[must_use]
    pub fn from(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.from = value.into();
        self
    }
    /// Bot-specified paid media payload
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediapurchased)
    #[must_use]
    pub fn paid_media_payload(mut self, value: impl Into<String>) -> Self {
        self.inner.paid_media_payload = value.into();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::PaidMediaPurchased, K>>
    for paperplane_types::PaidMediaPurchased
{
    fn from(value: crate::fake::Fake<paperplane_types::PaidMediaPurchased, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::PaidMediaPurchased, K>>
    for Box<paperplane_types::PaidMediaPurchased>
{
    fn from(value: crate::fake::Fake<paperplane_types::PaidMediaPurchased, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::Poll, K> {
    /// Unique poll identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.inner.id = value.into();
        self
    }
    /// Poll question, 1-300 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn question(mut self, value: impl Into<String>) -> Self {
        self.inner.question = value.into();
        self
    }
    /// _Optional_. Special entities that appear in the _question_. Currently, only custom emoji entities are allowed in poll questions
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn question_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<paperplane_types::MessageEntity>>,
    ) -> Self {
        self.inner.question_entities = value.into_iter().map(Into::into).collect();
        self
    }
    /// List of poll options
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn options(
        mut self,
        value: impl IntoIterator<Item = impl Into<paperplane_types::PollOption>>,
    ) -> Self {
        self.inner.options = value.into_iter().map(Into::into).collect();
        self
    }
    /// Total number of users that voted in the poll
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn total_voter_count(mut self, value: impl Into<i64>) -> Self {
        self.inner.total_voter_count = value.into();
        self
    }
    /// _True_, if the poll is closed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn is_closed(mut self, value: impl Into<bool>) -> Self {
        self.inner.is_closed = value.into();
        self
    }
    /// _True_, if the poll is anonymous
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn is_anonymous(mut self, value: impl Into<bool>) -> Self {
        self.inner.is_anonymous = value.into();
        self
    }
    /// Poll type, currently can be “regular” or “quiz”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn kind(mut self, value: impl Into<paperplane_types::PollType>) -> Self {
        self.inner.kind = value.into();
        self
    }
    /// _True_, if the poll allows multiple answers
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn allows_multiple_answers(mut self, value: impl Into<bool>) -> Self {
        self.inner.allows_multiple_answers = value.into();
        self
    }
    /// _True_, if the poll allows changing the chosen answer options
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn allows_revoting(mut self, value: impl Into<bool>) -> Self {
        self.inner.allows_revoting = value.into();
        self
    }
    /// _True_, if voting is limited to users who have been members of the chat where the poll was originally sent for more than 24 hours
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn members_only(mut self, value: impl Into<bool>) -> Self {
        self.inner.members_only = value.into();
        self
    }
    /// _Optional_. A list of two-letter [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) country codes indicating the countries from which users can vote in the poll. The country code “FT” is used for users with anonymous numbers. If omitted, then users from any country can participate in the poll.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn country_codes(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.inner.country_codes = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Array of 0-based identifiers of the correct answer options. Available only for polls in quiz mode which are closed or were sent (not forwarded) by the bot or to the private chat with the bot.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn correct_option_ids(mut self, value: impl IntoIterator<Item = impl Into<i64>>) -> Self {
        self.inner.correct_option_ids = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Text that is shown when a user chooses an incorrect answer or taps on the lamp icon in a quiz-style poll, 0-200 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.inner.explanation = Some(value.into());
        self
    }
    /// _Optional_. Special entities like usernames, `URLs`, bot commands, etc. that appear in the _explanation_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn explanation_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<paperplane_types::MessageEntity>>,
    ) -> Self {
        self.inner.explanation_entities = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Media added to the quiz explanation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn explanation_media(mut self, value: impl Into<paperplane_types::PollMedia>) -> Self {
        self.inner.explanation_media = Some(value.into());
        self
    }
    /// _Optional_. Amount of time in seconds the poll will be active after creation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn open_period(mut self, value: impl Into<i64>) -> Self {
        self.inner.open_period = Some(value.into());
        self
    }
    /// _Optional_. Point in time (Unix timestamp) when the poll will be automatically closed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn close_date(mut self, value: impl Into<paperplane_types::UnixTime>) -> Self {
        self.inner.close_date = Some(value.into());
        self
    }
    /// _Optional_. Description of the poll; for polls inside the [Message](https://core.telegram.org/bots/api#message) object only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.inner.description = Some(value.into());
        self
    }
    /// _Optional_. Special entities like usernames, `URLs`, bot commands, etc. that appear in the description
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn description_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<paperplane_types::MessageEntity>>,
    ) -> Self {
        self.inner.description_entities = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Media added to the poll description; for polls inside the [Message](https://core.telegram.org/bots/api#message) object only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[must_use]
    pub fn media(mut self, value: impl Into<paperplane_types::PollMedia>) -> Self {
        self.inner.media = Some(value.into());
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::Poll, K>> for paperplane_types::Poll {
    fn from(value: crate::fake::Fake<paperplane_types::Poll, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::Poll, K>> for Box<paperplane_types::Poll> {
    fn from(value: crate::fake::Fake<paperplane_types::Poll, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::PollAnswer, K> {
    /// Unique poll identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollanswer)
    #[must_use]
    pub fn poll_id(mut self, value: impl Into<String>) -> Self {
        self.inner.poll_id = value.into();
        self
    }
    /// _Optional_. The chat that changed the answer to the poll, if the voter is anonymous
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollanswer)
    #[must_use]
    pub fn voter_chat(mut self, value: impl Into<paperplane_types::Chat>) -> Self {
        self.inner.voter_chat = Some(value.into());
        self
    }
    /// _Optional_. The user that changed the answer to the poll, if the voter isn't anonymous
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollanswer)
    #[must_use]
    pub fn user(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.user = Some(value.into());
        self
    }
    /// 0-based identifiers of chosen answer options. May be empty if the vote was retracted.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollanswer)
    #[must_use]
    pub fn option_ids(mut self, value: impl IntoIterator<Item = impl Into<i64>>) -> Self {
        self.inner.option_ids = value.into_iter().map(Into::into).collect();
        self
    }
    /// Persistent identifiers of the chosen answer options. May be empty if the vote was retracted.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollanswer)
    #[must_use]
    pub fn option_persistent_ids(
        mut self,
        value: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.inner.option_persistent_ids = value.into_iter().map(Into::into).collect();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::PollAnswer, K>> for paperplane_types::PollAnswer {
    fn from(value: crate::fake::Fake<paperplane_types::PollAnswer, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::PollAnswer, K>>
    for Box<paperplane_types::PollAnswer>
{
    fn from(value: crate::fake::Fake<paperplane_types::PollAnswer, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::PreCheckoutQuery, K> {
    /// Unique query identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.inner.id = value.into();
        self
    }
    /// User who sent the query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
    #[must_use]
    pub fn from(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.from = value.into();
        self
    }
    /// Three-letter ISO 4217 [currency](https://core.telegram.org/bots/payments#supported-currencies) code, or “XTR” for payments in [Telegram Stars](https://t.me/BotNews/90)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
    #[must_use]
    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.inner.currency = value.into();
        self
    }
    /// Total price in the _smallest units_ of the currency (integer, **not** float/double). For example, for a price of `US$ 1.45`, `total_amount = 145`. See the _exp_ parameter in [currencies.json](https://core.telegram.org/bots/payments/currencies.json); it shows the number of digits past the decimal point for each currency (2 for the majority of currencies).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
    #[must_use]
    pub fn total_amount(mut self, value: impl Into<i64>) -> Self {
        self.inner.total_amount = value.into();
        self
    }
    /// Bot-specified invoice payload
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
    #[must_use]
    pub fn invoice_payload(mut self, value: impl Into<String>) -> Self {
        self.inner.invoice_payload = value.into();
        self
    }
    /// _Optional_. Identifier of the shipping option chosen by the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
    #[must_use]
    pub fn shipping_option_id(mut self, value: impl Into<String>) -> Self {
        self.inner.shipping_option_id = Some(value.into());
        self
    }
    /// _Optional_. Order information provided by the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#precheckoutquery)
    #[must_use]
    pub fn order_info(mut self, value: impl Into<paperplane_types::OrderInfo>) -> Self {
        self.inner.order_info = Some(value.into());
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::PreCheckoutQuery, K>>
    for paperplane_types::PreCheckoutQuery
{
    fn from(value: crate::fake::Fake<paperplane_types::PreCheckoutQuery, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::PreCheckoutQuery, K>>
    for Box<paperplane_types::PreCheckoutQuery>
{
    fn from(value: crate::fake::Fake<paperplane_types::PreCheckoutQuery, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::SharedWidgetQuery, K> {
    /// Unique identifier for this query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sharedwidgetquery)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.inner.id = value.into();
        self
    }
    /// Sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sharedwidgetquery)
    #[must_use]
    pub fn from(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.from = value.into();
        self
    }
    /// Type of the query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sharedwidgetquery)
    #[must_use]
    pub fn kind(mut self, value: impl Into<paperplane_types::WidgetQueryType>) -> Self {
        self.inner.kind = value.into();
        self
    }
    /// Data of the query, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sharedwidgetquery)
    #[must_use]
    pub fn data(mut self, value: impl Into<String>) -> Self {
        self.inner.data = value.into();
        self
    }
    /// Unique identifier of the shared widget, which sent the query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sharedwidgetquery)
    #[must_use]
    pub fn widget_id(mut self, value: impl Into<String>) -> Self {
        self.inner.widget_id = value.into();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::SharedWidgetQuery, K>>
    for paperplane_types::SharedWidgetQuery
{
    fn from(value: crate::fake::Fake<paperplane_types::SharedWidgetQuery, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::SharedWidgetQuery, K>>
    for Box<paperplane_types::SharedWidgetQuery>
{
    fn from(value: crate::fake::Fake<paperplane_types::SharedWidgetQuery, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::ShippingQuery, K> {
    /// Unique query identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingquery)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.inner.id = value.into();
        self
    }
    /// User who sent the query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingquery)
    #[must_use]
    pub fn from(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.from = value.into();
        self
    }
    /// Bot-specified invoice payload
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingquery)
    #[must_use]
    pub fn invoice_payload(mut self, value: impl Into<String>) -> Self {
        self.inner.invoice_payload = value.into();
        self
    }
    /// User-specified shipping address
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shippingquery)
    #[must_use]
    pub fn shipping_address(mut self, value: impl Into<paperplane_types::ShippingAddress>) -> Self {
        self.inner.shipping_address = value.into();
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::ShippingQuery, K>>
    for paperplane_types::ShippingQuery
{
    fn from(value: crate::fake::Fake<paperplane_types::ShippingQuery, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::ShippingQuery, K>>
    for Box<paperplane_types::ShippingQuery>
{
    fn from(value: crate::fake::Fake<paperplane_types::ShippingQuery, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::User, K> {
    /// Unique identifier for this user or bot. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn id(mut self, value: impl Into<paperplane_types::UserId>) -> Self {
        self.inner.id = value.into();
        self
    }
    /// _True_, if this user is a bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn is_bot(mut self, value: impl Into<bool>) -> Self {
        self.inner.is_bot = value.into();
        self
    }
    /// User's or bot's first name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.inner.first_name = value.into();
        self
    }
    /// _Optional_. User's or bot's last name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.inner.last_name = Some(value.into());
        self
    }
    /// _Optional_. User's or bot's username
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.inner.username = Some(value.into());
        self
    }
    /// _Optional_. [IETF language tag](https://en.wikipedia.org/wiki/IETF_language_tag) of the user's language
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.inner.language_code = Some(value.into());
        self
    }
    /// _Optional_. _True_, if this user is a Telegram Premium user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn is_premium(mut self, value: impl Into<bool>) -> Self {
        self.inner.is_premium = value.into();
        self
    }
    /// _Optional_. _True_, if this user added the bot to the attachment menu
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn added_to_attachment_menu(mut self, value: impl Into<bool>) -> Self {
        self.inner.added_to_attachment_menu = value.into();
        self
    }
    /// _Optional_. If non-empty, the list of all [active usernames](https://telegram.org/blog/topics-in-groups-collectible-usernames#collectible-usernames) of the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn active_usernames(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.inner.active_usernames = value.into_iter().map(Into::into).collect();
        self
    }
    /// _True_, if the bot can be added to groups
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn can_join_groups(mut self, value: impl Into<bool>) -> Self {
        self.inner.can_join_groups = Some(value.into());
        self
    }
    /// _True_, if [privacy mode](https://core.telegram.org/bots/features#privacy-mode) is disabled for the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn can_read_all_group_messages(mut self, value: impl Into<bool>) -> Self {
        self.inner.can_read_all_group_messages = Some(value.into());
        self
    }
    /// _True_, if the bot supports guest queries from chats it is not a member of
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn supports_guest_queries(mut self, value: impl Into<bool>) -> Self {
        self.inner.supports_guest_queries = Some(value.into());
        self
    }
    /// _True_, if the bot supports inline queries
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn supports_inline_queries(mut self, value: impl Into<bool>) -> Self {
        self.inner.supports_inline_queries = Some(value.into());
        self
    }
    /// _Optional_. Placeholder for inline queries, which is shown in the input field after the bot's username; omitted if the default placeholder is used
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn inline_query_placeholder(mut self, value: impl Into<String>) -> Self {
        self.inner.inline_query_placeholder = Some(value.into());
        self
    }
    /// _True_, if the bot requests the location of the user with every inline query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn needs_inline_query_location(mut self, value: impl Into<bool>) -> Self {
        self.inner.needs_inline_query_location = Some(value.into());
        self
    }
    /// _True_, if the bot can be connected to a user account to manage it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn can_connect_to_business(mut self, value: impl Into<bool>) -> Self {
        self.inner.can_connect_to_business = Some(value.into());
        self
    }
    /// _True_, if the bot has a main Web App
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn has_main_web_app(mut self, value: impl Into<bool>) -> Self {
        self.inner.has_main_web_app = Some(value.into());
        self
    }
    /// _True_, if the bot has forum topic mode enabled in private chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn has_topics_enabled(mut self, value: impl Into<bool>) -> Self {
        self.inner.has_topics_enabled = Some(value.into());
        self
    }
    /// _True_, if the bot allows users to create and delete topics in private chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn allows_users_to_create_topics(mut self, value: impl Into<bool>) -> Self {
        self.inner.allows_users_to_create_topics = Some(value.into());
        self
    }
    /// _True_, if topics in private chats with the bot are shown in a sidebar
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn has_topic_sidebar(mut self, value: impl Into<bool>) -> Self {
        self.inner.has_topic_sidebar = Some(value.into());
        self
    }
    /// _True_, if other bots can be created to be controlled by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn can_manage_bots(mut self, value: impl Into<bool>) -> Self {
        self.inner.can_manage_bots = Some(value.into());
        self
    }
    /// _True_, if the bot supports join request queries and can be assigned to process them
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn supports_join_request_queries(mut self, value: impl Into<bool>) -> Self {
        self.inner.supports_join_request_queries = Some(value.into());
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::User, K>> for paperplane_types::User {
    fn from(value: crate::fake::Fake<paperplane_types::User, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::User, K>> for Box<paperplane_types::User> {
    fn from(value: crate::fake::Fake<paperplane_types::User, K>) -> Self {
        value.boxed()
    }
}
impl<K> crate::fake::Fake<paperplane_types::WidgetQuery, K> {
    /// Unique identifier for this query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.inner.id = value.into();
        self
    }
    /// Sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[must_use]
    pub fn from(mut self, value: impl Into<paperplane_types::User>) -> Self {
        self.inner.from = value.into();
        self
    }
    /// _Optional_. Chat with the message containing the widget; omitted if the widget is in an inline message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[must_use]
    pub fn chat(mut self, value: impl Into<paperplane_types::Chat>) -> Self {
        self.inner.chat = Some(value.into());
        self
    }
    /// _Optional_. Identifier of the message containing the widget; omitted if the widget is in an inline message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[must_use]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.inner.message_id = Some(value.into());
        self
    }
    /// _Optional_. Identifier of the inline message containing the widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[must_use]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inner.inline_message_id = Some(value.into());
        self
    }
    /// Global identifier, uniquely corresponding to the chat to which the message with the widget was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[must_use]
    pub fn chat_instance(mut self, value: impl Into<String>) -> Self {
        self.inner.chat_instance = value.into();
        self
    }
    /// _Optional_. For widgets in inline messages, type of the chat to which the message was sent. Can be either “sender” for a private chat with the inline query sender, “private”, “group”, “supergroup”, or “channel”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[must_use]
    pub fn chat_type(mut self, value: impl Into<paperplane_types::InlineQueryChatType>) -> Self {
        self.inner.chat_type = Some(value.into());
        self
    }
    /// Type of the query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[must_use]
    pub fn kind(mut self, value: impl Into<paperplane_types::WidgetQueryType>) -> Self {
        self.inner.kind = value.into();
        self
    }
    /// Data of the query, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[must_use]
    pub fn data(mut self, value: impl Into<String>) -> Self {
        self.inner.data = value.into();
        self
    }
    /// _Optional_. Unique identifier of the shared widget, which sent the query; omitted if the widget isn't shared
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[must_use]
    pub fn widget_id(mut self, value: impl Into<String>) -> Self {
        self.inner.widget_id = Some(value.into());
        self
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::WidgetQuery, K>>
    for paperplane_types::WidgetQuery
{
    fn from(value: crate::fake::Fake<paperplane_types::WidgetQuery, K>) -> Self {
        value.build()
    }
}
impl<K> From<crate::fake::Fake<paperplane_types::WidgetQuery, K>>
    for Box<paperplane_types::WidgetQuery>
{
    fn from(value: crate::fake::Fake<paperplane_types::WidgetQuery, K>) -> Self {
        value.boxed()
    }
}
