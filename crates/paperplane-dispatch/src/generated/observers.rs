impl crate::Router {
    /// _Optional_. New incoming message of any kind - text, photo, sticker, etc.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn message<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::Message> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "message",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::Message(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. New version of a message that is known to the bot and was edited. This update may at times be triggered by changes to message fields that are either unavailable or not actively used by your bot.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn edited_message<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::Message> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "edited_message",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::EditedMessage(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. New incoming channel post of any kind - text, photo, sticker, etc.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn channel_post<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::Message> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "channel_post",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::ChannelPost(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. New version of a channel post that is known to the bot and was edited. This update may at times be triggered by changes to message fields that are either unavailable or not actively used by your bot.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn edited_channel_post<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::Message> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "edited_channel_post",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::EditedChannelPost(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. The bot was connected to or disconnected from a business account, or a user edited an existing connection with the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn business_connection<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::BusinessConnection> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "business_connection",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::BusinessConnection(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. New message from a connected business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn business_message<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::Message> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "business_message",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::BusinessMessage(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. New version of a message from a connected business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn edited_business_message<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::Message> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "edited_business_message",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::EditedBusinessMessage(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. Messages were deleted from a connected business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn deleted_business_messages<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::BusinessMessagesDeleted> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "deleted_business_messages",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::DeletedBusinessMessages(event) => {
                    Some(event.as_ref())
                }
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. New guest message. The bot can use the field _Message.`guest_query_id`_ and the method [answerGuestQuery](https://core.telegram.org/bots/api#answerguestquery) to send a message in response.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn guest_message<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::Message> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "guest_message",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::GuestMessage(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. A reaction to a message was changed by a user. The bot must be an administrator in the chat and must explicitly specify `"message_reaction"` in the list of _`allowed_updates`_ to receive these updates. The update isn't received for reactions set by bots.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn message_reaction<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::MessageReactionUpdated> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "message_reaction",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::MessageReaction(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. Reactions to a message with anonymous reactions were changed. The bot must be an administrator in the chat and must explicitly specify `"message_reaction_count"` in the list of _`allowed_updates`_ to receive these updates. The updates are grouped and can be sent with a delay of up to a few minutes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn message_reaction_count<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::MessageReactionCountUpdated> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "message_reaction_count",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::MessageReactionCount(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. New incoming [inline](https://core.telegram.org/bots/api#inline-mode) query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn inline_query<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::InlineQuery> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "inline_query",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::InlineQuery(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. The result of an [inline](https://core.telegram.org/bots/api#inline-mode) query that was chosen by a user and sent to their chat partner. Please see our documentation on the [feedback collecting](https://core.telegram.org/bots/inline#collecting-feedback) for details on how to enable these updates for your bot. The updates can also be enabled using the parameter _`inline_feedback_share_denominator`_ of the method [setMySettings](https://core.telegram.org/bots/api#setmysettings).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn chosen_inline_result<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::ChosenInlineResult> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "chosen_inline_result",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::ChosenInlineResult(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. New incoming callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn callback_query<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::CallbackQuery> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "callback_query",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::CallbackQuery(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. New incoming query from a widget in a message sent by the bot or via the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn widget_query<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::WidgetQuery> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "widget_query",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::WidgetQuery(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. New incoming query from a forwarded message with a shared widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn shared_widget_query<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::SharedWidgetQuery> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "shared_widget_query",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::SharedWidgetQuery(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. New incoming shipping query. Only for invoices with flexible price.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn shipping_query<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::ShippingQuery> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "shipping_query",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::ShippingQuery(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. New incoming pre-checkout query. Contains full information about checkout.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn pre_checkout_query<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::PreCheckoutQuery> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "pre_checkout_query",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::PreCheckoutQuery(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. A user purchased paid media with a non-empty payload sent by the bot in a non-channel chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn purchased_paid_media<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::PaidMediaPurchased> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "purchased_paid_media",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::PurchasedPaidMedia(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. New poll state. Bots receive only updates about manually stopped polls and polls which are sent by the bot.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn poll<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::Poll> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "poll",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::Poll(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. A user changed their answer in a non-anonymous poll. Bots receive new votes only in polls that were sent by the bot itself.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn poll_answer<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::PollAnswer> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "poll_answer",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::PollAnswer(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. The bot's chat member status was updated in a chat. For private chats, this update is received only when the bot is blocked or unblocked by the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn my_chat_member<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::ChatMemberUpdated> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "my_chat_member",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::MyChatMember(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. A chat member's status was updated in a chat. The bot must be an administrator in the chat and must explicitly specify `"chat_member"` in the list of _`allowed_updates`_ to receive these updates.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn chat_member<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::ChatMemberUpdated> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "chat_member",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::ChatMember(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. A request to join the chat has been sent. The bot must have the _`can_invite_users`_ administrator right in the chat to receive these updates.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn chat_join_request<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::ChatJoinRequest> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "chat_join_request",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::ChatJoinRequest(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. A chat boost was added or changed. The bot must be an administrator in the chat to receive these updates.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn chat_boost<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::ChatBoostUpdated> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "chat_boost",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::ChatBoost(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. A boost was removed from a chat. The bot must be an administrator in the chat to receive these updates.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn removed_chat_boost<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::ChatBoostRemoved> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "removed_chat_boost",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::RemovedChatBoost(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. A new bot was created to be managed by the bot, or the token or owner of a managed bot was changed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn managed_bot<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::ManagedBotUpdated> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "managed_bot",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::ManagedBot(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. User payment subscription has changed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn subscription<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::BotSubscriptionUpdated> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "subscription",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::Subscription(event) => Some(event.as_ref()),
                _ => None,
            },
            filter,
            handler,
        )
    }
    /// _Optional_. A user asked the bot to stop the generation of a message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn stopped_message_generation<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: crate::Filter<paperplane_types::MessageGenerationStopped> + 'static,
        H: crate::Handler<Args>,
        Args: 'static,
    {
        self.register(
            "stopped_message_generation",
            |context| match &context.update().kind {
                paperplane_types::UpdateKind::StoppedMessageGeneration(event) => {
                    Some(event.as_ref())
                }
                _ => None,
            },
            filter,
            handler,
        )
    }
}
pub(crate) fn event_kind(context: &crate::Context) -> Option<&'static str> {
    match &context.update().kind {
        paperplane_types::UpdateKind::Message(_) => Some("message"),
        paperplane_types::UpdateKind::EditedMessage(_) => Some("edited_message"),
        paperplane_types::UpdateKind::ChannelPost(_) => Some("channel_post"),
        paperplane_types::UpdateKind::EditedChannelPost(_) => Some("edited_channel_post"),
        paperplane_types::UpdateKind::BusinessConnection(_) => Some("business_connection"),
        paperplane_types::UpdateKind::BusinessMessage(_) => Some("business_message"),
        paperplane_types::UpdateKind::EditedBusinessMessage(_) => Some("edited_business_message"),
        paperplane_types::UpdateKind::DeletedBusinessMessages(_) => {
            Some("deleted_business_messages")
        }
        paperplane_types::UpdateKind::GuestMessage(_) => Some("guest_message"),
        paperplane_types::UpdateKind::MessageReaction(_) => Some("message_reaction"),
        paperplane_types::UpdateKind::MessageReactionCount(_) => Some("message_reaction_count"),
        paperplane_types::UpdateKind::InlineQuery(_) => Some("inline_query"),
        paperplane_types::UpdateKind::ChosenInlineResult(_) => Some("chosen_inline_result"),
        paperplane_types::UpdateKind::CallbackQuery(_) => Some("callback_query"),
        paperplane_types::UpdateKind::WidgetQuery(_) => Some("widget_query"),
        paperplane_types::UpdateKind::SharedWidgetQuery(_) => Some("shared_widget_query"),
        paperplane_types::UpdateKind::ShippingQuery(_) => Some("shipping_query"),
        paperplane_types::UpdateKind::PreCheckoutQuery(_) => Some("pre_checkout_query"),
        paperplane_types::UpdateKind::PurchasedPaidMedia(_) => Some("purchased_paid_media"),
        paperplane_types::UpdateKind::Poll(_) => Some("poll"),
        paperplane_types::UpdateKind::PollAnswer(_) => Some("poll_answer"),
        paperplane_types::UpdateKind::MyChatMember(_) => Some("my_chat_member"),
        paperplane_types::UpdateKind::ChatMember(_) => Some("chat_member"),
        paperplane_types::UpdateKind::ChatJoinRequest(_) => Some("chat_join_request"),
        paperplane_types::UpdateKind::ChatBoost(_) => Some("chat_boost"),
        paperplane_types::UpdateKind::RemovedChatBoost(_) => Some("removed_chat_boost"),
        paperplane_types::UpdateKind::ManagedBot(_) => Some("managed_bot"),
        paperplane_types::UpdateKind::Subscription(_) => Some("subscription"),
        paperplane_types::UpdateKind::StoppedMessageGeneration(_) => {
            Some("stopped_message_generation")
        }
        _ => None,
    }
}
