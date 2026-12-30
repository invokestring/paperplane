impl crate::Request<crate::GetUpdates> {
    /// Identifier of the first update to be returned. Must be greater by one than the highest among the identifiers of previously received updates. By default, updates starting with the earliest unconfirmed update are returned. An update is considered confirmed as soon as [getUpdates](https://core.telegram.org/bots/api#getupdates) is called with an _offset_ higher than its _`update_id`_. The negative offset can be specified to retrieve updates starting from _-offset_ update from the end of the updates queue. All previous updates will be forgotten.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getupdates)
    #[must_use = "this returns the modified request"]
    pub fn offset(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.offset(value);
        self
    }
    /// Limits the number of updates to be retrieved. Values between 1-100 are accepted. Defaults to 100.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getupdates)
    #[must_use = "this returns the modified request"]
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.limit(value);
        self
    }
    /// Timeout in seconds for long polling. Defaults to 0, i.e. usual short polling. Should be positive; short polling should be used for testing purposes only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getupdates)
    #[must_use = "this returns the modified request"]
    pub fn timeout(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.timeout(value);
        self
    }
    /// A JSON-serialized list of the update types you want your bot to receive. For example, specify `["message", "edited_channel_post", "callback_query"]` to only receive updates of these types. See [Update](https://core.telegram.org/bots/api#update) for a complete list of available update types. Specify an empty list to receive all update types except _`chat_member`_, _`message_reaction`_, and _`message_reaction_count`_ (default). If not specified, the previous setting will be used.
    ///
    /// Please note that this parameter doesn't affect updates created before the call to `getUpdates`, so unwanted updates may be received for a short period of time.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getupdates)
    #[must_use = "this returns the modified request"]
    pub fn allowed_updates(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.payload = self.payload.allowed_updates(value);
        self
    }
}
impl crate::Request<crate::SetWebhook> {
    /// HTTPS URL to send updates to. Use an empty string to remove webhook integration.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setwebhook)
    #[must_use = "this returns the modified request"]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.url(value);
        self
    }
    /// Upload your public key certificate so that the root certificate in use can be checked. See our [self-signed guide](https://core.telegram.org/bots/self-signed) for details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setwebhook)
    #[must_use = "this returns the modified request"]
    pub fn certificate(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.certificate(value);
        self
    }
    /// The fixed IP address which will be used to send webhook requests instead of the IP address resolved through DNS
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setwebhook)
    #[must_use = "this returns the modified request"]
    pub fn ip_address(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.ip_address(value);
        self
    }
    /// The maximum allowed number of simultaneous HTTPS connections to the webhook for update delivery, 1-100. Defaults to _40_. Use lower values to limit the load on your bot's server, and higher values to increase your bot's throughput.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setwebhook)
    #[must_use = "this returns the modified request"]
    pub fn max_connections(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.max_connections(value);
        self
    }
    /// A JSON-serialized list of the update types you want your bot to receive. For example, specify `["message", "edited_channel_post", "callback_query"]` to only receive updates of these types. See [Update](https://core.telegram.org/bots/api#update) for a complete list of available update types. Specify an empty list to receive all update types except _`chat_member`_, _`message_reaction`_, and _`message_reaction_count`_ (default). If not specified, the previous setting will be used.
    /// Please note that this parameter doesn't affect updates created before the call to `setWebhook`, so unwanted updates may be received for a short period of time.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setwebhook)
    #[must_use = "this returns the modified request"]
    pub fn allowed_updates(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.payload = self.payload.allowed_updates(value);
        self
    }
    /// Pass _True_ to drop all pending updates
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setwebhook)
    #[must_use = "this returns the modified request"]
    pub fn drop_pending_updates(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.drop_pending_updates(value);
        self
    }
    /// A secret token to be sent in a header “X-Telegram-Bot-Api-Secret-Token” in every webhook request, 1-256 characters. Only characters `A-Z`, `a-z`, `0-9`, `_` and `-` are allowed. The header is useful to ensure that the request comes from a webhook set by you.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setwebhook)
    #[must_use = "this returns the modified request"]
    pub fn secret_token(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.secret_token(value);
        self
    }
}
impl crate::Request<crate::DeleteWebhook> {
    /// Pass _True_ to drop all pending updates
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletewebhook)
    #[must_use = "this returns the modified request"]
    pub fn drop_pending_updates(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.drop_pending_updates(value);
        self
    }
}
impl crate::Request<crate::GetWebhookInfo> {}
impl crate::Request<crate::GetMe> {}
impl crate::Request<crate::LogOut> {}
impl crate::Request<crate::Close> {}
impl crate::Request<crate::SendMessage> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`; required unless the message is sent as an ephemeral reply to a callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<crate::EphemeralMessageParameters>,
    ) -> Self {
        self.payload = self.payload.ephemeral_message_parameters(value);
        self
    }
    /// Text of the message to be sent, 1-4096 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn text(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.text(value);
        self
    }
    /// Mode for parsing entities in the message text. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in message text, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.entities(value);
        self
    }
    /// Link preview generation options for the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn link_preview_options(mut self, value: impl Into<crate::LinkPreviewOptions>) -> Self {
        self.payload = self.payload.link_preview_options(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendMessageReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::ForwardMessage> {
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessage)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessage)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be forwarded; required if the message is forwarded to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessage)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// Unique identifier for the chat where the original message was sent (or username of the target bot, supergroup, or channel in the format `@username`)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessage)
    #[must_use = "this returns the modified request"]
    pub fn from_chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.from_chat_id(value);
        self
    }
    /// New start timestamp for the forwarded video in the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessage)
    #[must_use = "this returns the modified request"]
    pub fn video_start_timestamp(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.video_start_timestamp(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessage)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the forwarded message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessage)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; only available when forwarding to private chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessage)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessage)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Message identifier in the chat specified in _`from_chat_id`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessage)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
}
impl crate::Request<crate::ForwardMessages> {
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessages)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessages)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the messages will be forwarded; required if the messages are forwarded to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessages)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// Unique identifier for the chat where the original messages were sent (or username of the target bot, supergroup, or channel in the format `@username`)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessages)
    #[must_use = "this returns the modified request"]
    pub fn from_chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.from_chat_id(value);
        self
    }
    /// A JSON-serialized list of 1-100 identifiers of messages in the chat _`from_chat_id`_ to forward. The identifiers must be specified in a strictly increasing order.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessages)
    #[must_use = "this returns the modified request"]
    pub fn message_ids(mut self, value: impl IntoIterator<Item = impl Into<i64>>) -> Self {
        self.payload = self.payload.message_ids(value);
        self
    }
    /// Sends the messages [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessages)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the forwarded messages from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessages)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
}
impl crate::Request<crate::CopyMessage> {
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// Unique identifier for the chat where the original message was sent (or username of the target bot, supergroup, or channel in the format `@username`)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn from_chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.from_chat_id(value);
        self
    }
    /// Message identifier in the chat specified in _`from_chat_id`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// New start timestamp for the copied video in the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn video_start_timestamp(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.video_start_timestamp(value);
        self
    }
    /// New caption for media, 0-1024 characters after entities parsing. If not specified, the original caption is kept.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.caption(value);
        self
    }
    /// Mode for parsing entities in the new caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the new caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.caption_entities(value);
        self
    }
    /// Pass _True_ if the caption must be shown above the message media. Ignored if a new caption isn't specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.show_caption_above_media(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; only available when copying to private chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::CopyMessageReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::CopyMessages> {
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessages)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessages)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the messages will be sent; required if the messages are sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessages)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// Unique identifier for the chat where the original messages were sent (or username of the target bot, supergroup, or channel in the format `@username`)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessages)
    #[must_use = "this returns the modified request"]
    pub fn from_chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.from_chat_id(value);
        self
    }
    /// A JSON-serialized list of 1-100 identifiers of messages in the chat _`from_chat_id`_ to copy. The identifiers must be specified in a strictly increasing order.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessages)
    #[must_use = "this returns the modified request"]
    pub fn message_ids(mut self, value: impl IntoIterator<Item = impl Into<i64>>) -> Self {
        self.payload = self.payload.message_ids(value);
        self
    }
    /// Sends the messages [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessages)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent messages from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessages)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to copy the messages without their captions
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessages)
    #[must_use = "this returns the modified request"]
    pub fn remove_caption(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.remove_caption(value);
        self
    }
}
impl crate::Request<crate::SendPhoto> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`; required unless the message is sent as an ephemeral reply to a callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<crate::EphemeralMessageParameters>,
    ) -> Self {
        self.payload = self.payload.ephemeral_message_parameters(value);
        self
    }
    /// Photo to send. Pass a `file_id` as String to send a photo that exists on the Telegram servers (recommended), pass an HTTP URL as a String for Telegram to get a photo from the Internet, or upload a new photo using multipart/form-data. The photo must be at most 10 MB in size. The photo's width and height must not exceed 10000 in total. Width and height ratio must be at most 20. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn photo(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.photo(value);
        self
    }
    /// Photo caption (may also be used when resending photos by _`file_id`_), 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.caption(value);
        self
    }
    /// Mode for parsing entities in the photo caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.caption_entities(value);
        self
    }
    /// Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.show_caption_above_media(value);
        self
    }
    /// Pass _True_ if the photo needs to be covered with a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn has_spoiler(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.has_spoiler(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendPhotoReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendLivePhoto> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`; required unless the message is sent as an ephemeral reply to a callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<crate::EphemeralMessageParameters>,
    ) -> Self {
        self.payload = self.payload.ephemeral_message_parameters(value);
        self
    }
    /// Live photo video to send. The video must be no longer than 10 seconds and must not exceed 10 MB in size. Pass a `file_id` as String to send a video that exists on the Telegram servers (recommended) or upload a new video using multipart/form-data. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files). Sending live photos by a URL is currently unsupported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn live_photo(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.live_photo(value);
        self
    }
    /// The static photo to send. Pass a `file_id` as String to send a photo that exists on the Telegram servers (recommended) or upload a new photo using multipart/form-data. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files). Sending live photos by a URL is currently unsupported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn photo(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.photo(value);
        self
    }
    /// Live photo caption (may also be used when resending live photos by _`file_id`_), 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.caption(value);
        self
    }
    /// Mode for parsing entities in the live photo caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.caption_entities(value);
        self
    }
    /// Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.show_caption_above_media(value);
        self
    }
    /// Pass _True_ if the live photo needs to be covered with a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn has_spoiler(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.has_spoiler(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendLivePhotoReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendAudio> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`; required unless the message is sent as an ephemeral reply to a callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<crate::EphemeralMessageParameters>,
    ) -> Self {
        self.payload = self.payload.ephemeral_message_parameters(value);
        self
    }
    /// Audio file to send. Pass a `file_id` as String to send an audio file that exists on the Telegram servers (recommended), pass an HTTP URL as a String for Telegram to get an audio file from the Internet, or upload a new one using multipart/form-data. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn audio(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.audio(value);
        self
    }
    /// Audio caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.caption(value);
        self
    }
    /// Mode for parsing entities in the audio caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.caption_entities(value);
        self
    }
    /// Duration of the audio in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn duration(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.duration(value);
        self
    }
    /// Performer
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn performer(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.performer(value);
        self
    }
    /// Track name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.title(value);
        self
    }
    /// Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported server-side. The thumbnail should be in JPEG format and less than 200 `kB` in size. A thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using multipart/form-data. Thumbnails can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the thumbnail was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn thumbnail(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.thumbnail(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendAudioReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendDocument> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`; required unless the message is sent as an ephemeral reply to a callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<crate::EphemeralMessageParameters>,
    ) -> Self {
        self.payload = self.payload.ephemeral_message_parameters(value);
        self
    }
    /// File to send. Pass a `file_id` as String to send a file that exists on the Telegram servers (recommended), pass an HTTP URL as a String for Telegram to get a file from the Internet, or upload a new one using multipart/form-data. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn document(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.document(value);
        self
    }
    /// Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported server-side. The thumbnail should be in JPEG format and less than 200 `kB` in size. A thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using multipart/form-data. Thumbnails can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the thumbnail was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn thumbnail(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.thumbnail(value);
        self
    }
    /// Document caption (may also be used when resending documents by _`file_id`_), 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.caption(value);
        self
    }
    /// Mode for parsing entities in the document caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.caption_entities(value);
        self
    }
    /// Disables automatic server-side content type detection for files uploaded using multipart/form-data
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn disable_content_type_detection(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_content_type_detection(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendDocumentReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendVideo> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`; required unless the message is sent as an ephemeral reply to a callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<crate::EphemeralMessageParameters>,
    ) -> Self {
        self.payload = self.payload.ephemeral_message_parameters(value);
        self
    }
    /// Video to send. Pass a `file_id` as String to send a video that exists on the Telegram servers (recommended), pass an HTTP URL as a String for Telegram to get a video from the Internet, or upload a new video using multipart/form-data. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn video(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.video(value);
        self
    }
    /// Duration of sent video in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn duration(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.duration(value);
        self
    }
    /// Video width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn width(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.width(value);
        self
    }
    /// Video height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn height(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.height(value);
        self
    }
    /// Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported server-side. The thumbnail should be in JPEG format and less than 200 `kB` in size. A thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using multipart/form-data. Thumbnails can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the thumbnail was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn thumbnail(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.thumbnail(value);
        self
    }
    /// Cover for the video in the message. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn cover(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.cover(value);
        self
    }
    /// Start timestamp for the video in the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn start_timestamp(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.start_timestamp(value);
        self
    }
    /// Video caption (may also be used when resending videos by _`file_id`_), 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.caption(value);
        self
    }
    /// Mode for parsing entities in the video caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.caption_entities(value);
        self
    }
    /// Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.show_caption_above_media(value);
        self
    }
    /// Pass _True_ if the video needs to be covered with a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn has_spoiler(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.has_spoiler(value);
        self
    }
    /// Pass _True_ if the uploaded video is suitable for streaming
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn supports_streaming(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.supports_streaming(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendVideoReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendAnimation> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`; required unless the message is sent as an ephemeral reply to a callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<crate::EphemeralMessageParameters>,
    ) -> Self {
        self.payload = self.payload.ephemeral_message_parameters(value);
        self
    }
    /// Animation to send. Pass a `file_id` as String to send an animation that exists on the Telegram servers (recommended), pass an HTTP URL as a String for Telegram to get an animation from the Internet, or upload a new animation using multipart/form-data. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn animation(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.animation(value);
        self
    }
    /// Duration of sent animation in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn duration(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.duration(value);
        self
    }
    /// Animation width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn width(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.width(value);
        self
    }
    /// Animation height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn height(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.height(value);
        self
    }
    /// Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported server-side. The thumbnail should be in JPEG format and less than 200 `kB` in size. A thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using multipart/form-data. Thumbnails can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the thumbnail was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn thumbnail(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.thumbnail(value);
        self
    }
    /// Animation caption (may also be used when resending animations by _`file_id`_), 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.caption(value);
        self
    }
    /// Mode for parsing entities in the animation caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.caption_entities(value);
        self
    }
    /// Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.show_caption_above_media(value);
        self
    }
    /// Pass _True_ if the animation needs to be covered with a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn has_spoiler(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.has_spoiler(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendAnimationReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendVoice> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`; required unless the message is sent as an ephemeral reply to a callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<crate::EphemeralMessageParameters>,
    ) -> Self {
        self.payload = self.payload.ephemeral_message_parameters(value);
        self
    }
    /// Audio file to send. Pass a `file_id` as String to send a file that exists on the Telegram servers (recommended), pass an HTTP URL as a String for Telegram to get a file from the Internet, or upload a new one using multipart/form-data. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn voice(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.voice(value);
        self
    }
    /// Voice message caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.caption(value);
        self
    }
    /// Mode for parsing entities in the voice message caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.caption_entities(value);
        self
    }
    /// Duration of the voice message in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn duration(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.duration(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendVoiceReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendVideoNote> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`; required unless the message is sent as an ephemeral reply to a callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<crate::EphemeralMessageParameters>,
    ) -> Self {
        self.payload = self.payload.ephemeral_message_parameters(value);
        self
    }
    /// Video note to send. Pass a `file_id` as String to send a video note that exists on the Telegram servers (recommended) or upload a new video using multipart/form-data. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files). Sending video notes by a URL is currently unsupported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn video_note(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.video_note(value);
        self
    }
    /// Duration of sent video in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn duration(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.duration(value);
        self
    }
    /// Video width and height, i.e. diameter of the video message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn length(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.length(value);
        self
    }
    /// Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported server-side. The thumbnail should be in JPEG format and less than 200 `kB` in size. A thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using multipart/form-data. Thumbnails can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the thumbnail was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn thumbnail(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.thumbnail(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendVideoNoteReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendWidget> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// HTML code of the widget, 1-32768 bytes. The code must not exceed 4096 bytes when compressed by zlib with the maximum compression level.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn html(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.html(value);
        self
    }
    /// Width of the widget in logical pixels; omit if the widget must occupy the whole width of the message bubble. The width is clamped by the app to the range from 200 to the maximum width of the message bubble.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn width(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.width(value);
        self
    }
    /// Height of the widget in logical pixels; omit if the height of the widget isn't fixed. The height is clamped by the app to the range 50-600.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn height(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.height(value);
        self
    }
    /// Public data of the widget, 0-1024 bytes, which will be available wherever the widget is shown. If the widget is shared, then all messages with it will have the same public data.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn public_data(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.public_data(value);
        self
    }
    /// Data of the widget, which is specific to the message, 0-1024 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn chat_data(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.chat_data(value);
        self
    }
    /// Widget caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.caption(value);
        self
    }
    /// Mode for parsing entities in the widget caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.caption_entities(value);
        self
    }
    /// Pass _True_ if the caption must be shown above the widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.show_caption_above_media(value);
        self
    }
    /// Pass _True_ to allow the widget to send queries to the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn allow_queries(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_queries(value);
        self
    }
    /// Pass _True_ to create a shared widget, which can be sent again using the method [sendSharedWidget](https://core.telegram.org/bots/api#sendsharedwidget)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn is_shared(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.is_shared(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendWidgetReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendSharedWidget> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Unique identifier of the shared widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "this returns the modified request"]
    pub fn widget_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.widget_id(value);
        self
    }
    /// Data of the widget, which is specific to the message, 0-1024 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "this returns the modified request"]
    pub fn chat_data(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.chat_data(value);
        self
    }
    /// Widget caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "this returns the modified request"]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.caption(value);
        self
    }
    /// Mode for parsing entities in the widget caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "this returns the modified request"]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.caption_entities(value);
        self
    }
    /// Pass _True_ if the caption must be shown above the widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "this returns the modified request"]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.show_caption_above_media(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendSharedWidgetReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendPaidMedia> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`. If the chat is a channel, all Telegram Star proceeds from this media will be credited to the chat's balance. Otherwise, they will be credited to the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// The number of Telegram Stars that must be paid to buy access to the media; 1-25000
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn star_count(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.star_count(value);
        self
    }
    /// A JSON-serialized Array describing the media to be sent; up to 10 items
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn media(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::InputPaidMedia>>,
    ) -> Self {
        self.payload = self.payload.media(value);
        self
    }
    /// Bot-defined paid media payload, 0-128 bytes. This will not be displayed to the user; use it for your internal processes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn set_payload(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.payload(value);
        self
    }
    /// Media caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.caption(value);
        self
    }
    /// Mode for parsing entities in the media caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.caption_entities(value);
        self
    }
    /// Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.show_caption_above_media(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendPaidMediaReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendMediaGroup> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmediagroup)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmediagroup)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmediagroup)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the messages will be sent; required if the messages are sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmediagroup)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// A JSON-serialized Array describing messages to be sent, must include 2-10 items
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmediagroup)
    #[must_use = "this returns the modified request"]
    pub fn media(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::SendMediaGroupMedia>>,
    ) -> Self {
        self.payload = self.payload.media(value);
        self
    }
    /// Sends messages [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmediagroup)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent messages from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmediagroup)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmediagroup)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmediagroup)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmediagroup)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
}
impl crate::Request<crate::SendLocation> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`; required unless the message is sent as an ephemeral reply to a callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<crate::EphemeralMessageParameters>,
    ) -> Self {
        self.payload = self.payload.ephemeral_message_parameters(value);
        self
    }
    /// Latitude of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn latitude(mut self, value: impl Into<f64>) -> Self {
        self.payload = self.payload.latitude(value);
        self
    }
    /// Longitude of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn longitude(mut self, value: impl Into<f64>) -> Self {
        self.payload = self.payload.longitude(value);
        self
    }
    /// The radius of uncertainty for the location, measured in meters; 0-1500
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn horizontal_accuracy(mut self, value: impl Into<f64>) -> Self {
        self.payload = self.payload.horizontal_accuracy(value);
        self
    }
    /// Period in seconds during which the location will be updated (see [Live Locations](https://telegram.org/blog/live-locations)), must be between 60 and 86400, or `0x7FFFFFFF` for live locations that can be edited indefinitely. Must be 0 for ephemeral messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn live_period(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.live_period(value);
        self
    }
    /// For live locations, a direction in which the user is moving, in degrees. Must be between 1 and 360 if specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn heading(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.heading(value);
        self
    }
    /// For live locations, a maximum distance for proximity alerts about approaching another chat member, in meters. Must be between 1 and 100000 if specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn proximity_alert_radius(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.proximity_alert_radius(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendLocationReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendVenue> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`; required unless the message is sent as an ephemeral reply to a callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<crate::EphemeralMessageParameters>,
    ) -> Self {
        self.payload = self.payload.ephemeral_message_parameters(value);
        self
    }
    /// Latitude of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn latitude(mut self, value: impl Into<f64>) -> Self {
        self.payload = self.payload.latitude(value);
        self
    }
    /// Longitude of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn longitude(mut self, value: impl Into<f64>) -> Self {
        self.payload = self.payload.longitude(value);
        self
    }
    /// Name of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.title(value);
        self
    }
    /// Address of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.address(value);
        self
    }
    /// Foursquare identifier of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn foursquare_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.foursquare_id(value);
        self
    }
    /// Foursquare type of the venue, if known. (For example, “`arts_entertainment`/default”, “`arts_entertainment`/aquarium” or “food/icecream”.)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn foursquare_type(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.foursquare_type(value);
        self
    }
    /// Google Places identifier of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn google_place_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.google_place_id(value);
        self
    }
    /// Google Places type of the venue. (See [supported types](https://developers.google.com/places/web-service/supported_types).)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn google_place_type(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.google_place_type(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendVenueReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendContact> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`; required unless the message is sent as an ephemeral reply to a callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<crate::EphemeralMessageParameters>,
    ) -> Self {
        self.payload = self.payload.ephemeral_message_parameters(value);
        self
    }
    /// Contact's phone number
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.phone_number(value);
        self
    }
    /// Contact's first name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.first_name(value);
        self
    }
    /// Contact's last name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.last_name(value);
        self
    }
    /// Additional data about the contact in the form of a [vCard](https://en.wikipedia.org/wiki/VCard), 0-2048 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn vcard(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.vcard(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendContactReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendPoll> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`. Polls can't be sent to channel direct messages chats.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Poll question, 1-300 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn question(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.question(value);
        self
    }
    /// Mode for parsing entities in the question. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details. Currently, only custom emoji entities are allowed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn question_parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.question_parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the poll question. It can be specified instead of _`question_parse_mode`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn question_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.question_entities(value);
        self
    }
    /// A JSON-serialized list of 1-12 answer options
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn options(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::InputPollOption>>,
    ) -> Self {
        self.payload = self.payload.options(value);
        self
    }
    /// _True_, if the poll needs to be anonymous, defaults to _True_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn is_anonymous(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.is_anonymous(value);
        self
    }
    /// Poll type, “quiz” or “regular”, defaults to “regular”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.kind(value);
        self
    }
    /// Pass _True_ if the poll allows multiple answers, defaults to _False_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn allows_multiple_answers(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allows_multiple_answers(value);
        self
    }
    /// Pass _True_ if the poll allows changing the chosen answer options, defaults to _False_ for quizzes and to _True_ for regular polls
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn allows_revoting(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allows_revoting(value);
        self
    }
    /// Pass _True_ if the poll options must be shown in random order
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn shuffle_options(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.shuffle_options(value);
        self
    }
    /// Pass _True_ if answer options can be added to the poll after creation; not supported for anonymous polls and quizzes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn allow_adding_options(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_adding_options(value);
        self
    }
    /// Pass _True_ if poll results must be shown only after the poll closes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn hide_results_until_closes(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.hide_results_until_closes(value);
        self
    }
    /// Pass _True_ if voting is limited to users who have been members of the chat where the poll is being sent for more than 24 hours; for channel chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn members_only(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.members_only(value);
        self
    }
    /// A JSON-serialized list of 0-12 two-letter [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) country codes indicating the countries from which users can vote in the poll; for channel chats only. Use “FT” as a country code to allow users with anonymous numbers to vote. If omitted or empty, then users from any country can participate in the poll.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn country_codes(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.payload = self.payload.country_codes(value);
        self
    }
    /// A JSON-serialized list of monotonically increasing 0-based identifiers of the correct answer options, required for polls in quiz mode
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn correct_option_ids(mut self, value: impl IntoIterator<Item = impl Into<i64>>) -> Self {
        self.payload = self.payload.correct_option_ids(value);
        self
    }
    /// Text that is shown when a user chooses an incorrect answer or taps on the lamp icon in a quiz-style poll, 0-200 characters with at most 2 line feeds after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn explanation(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.explanation(value);
        self
    }
    /// Mode for parsing entities in the explanation. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn explanation_parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.explanation_parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the poll explanation. It can be specified instead of _`explanation_parse_mode`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn explanation_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.explanation_entities(value);
        self
    }
    /// Media added to the quiz explanation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn explanation_media(mut self, value: impl Into<crate::InputPollMedia>) -> Self {
        self.payload = self.payload.explanation_media(value);
        self
    }
    /// Amount of time in seconds the poll will be active after creation, 5-2628000. Can't be used together with _`close_date`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn open_period(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.open_period(value);
        self
    }
    /// Point in time (Unix timestamp) when the poll will be automatically closed. Must be at least 5 and no more than 2628000 seconds in the future. Can't be used together with _`open_period`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn close_date(mut self, value: impl Into<crate::UnixTime>) -> Self {
        self.payload = self.payload.close_date(value);
        self
    }
    /// Pass _True_ if the poll needs to be immediately closed. This can be useful for poll preview.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn is_closed(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.is_closed(value);
        self
    }
    /// Description of the poll to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn description(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.description(value);
        self
    }
    /// Mode for parsing entities in the poll description. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn description_parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.description_parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the poll description, which can be specified instead of _`description_parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn description_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.description_entities(value);
        self
    }
    /// Media added to the poll description
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn media(mut self, value: impl Into<crate::InputPollMedia>) -> Self {
        self.payload = self.payload.media(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendPollReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendChecklist> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchecklist)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchecklist)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// A JSON-serialized object for the checklist to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchecklist)
    #[must_use = "this returns the modified request"]
    pub fn checklist(mut self, value: impl Into<crate::InputChecklist>) -> Self {
        self.payload = self.payload.checklist(value);
        self
    }
    /// Sends the message silently. Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchecklist)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchecklist)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchecklist)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object for description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchecklist)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchecklist)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendDice> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// Emoji on which the dice throw animation is based. Currently, must be one of “🎲”, “🎯”, “🏀”, “⚽”, “🎳”, or “🎰”. Dice can have values 1-6 for “🎲”, “🎯” and “🎳”, values 1-5 for “🏀” and “⚽”, and values 1-64 for “🎰”. Defaults to “🎲”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
    #[must_use = "this returns the modified request"]
    pub fn emoji(mut self, value: impl Into<crate::SendDiceEmoji>) -> Self {
        self.payload = self.payload.emoji(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendDiceReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendMessageDraft> {
    /// Unique identifier for the target private chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessagedraft)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::ChatId>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessagedraft)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Unique identifier of the message draft; must be non-zero. Changes to drafts with the same identifier are animated. Otherwise, the draft is replaced without animation.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessagedraft)
    #[must_use = "this returns the modified request"]
    pub fn draft_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.draft_id(value);
        self
    }
    /// Text of the message to be sent, 0-4096 characters after entities parsing. Pass an empty text to show a “Thinking…” placeholder.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessagedraft)
    #[must_use = "this returns the modified request"]
    pub fn text(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.text(value);
        self
    }
    /// Mode for parsing entities in the message text. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessagedraft)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in message text, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessagedraft)
    #[must_use = "this returns the modified request"]
    pub fn entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.entities(value);
        self
    }
    /// Pass _True_ to show the user a button to stop further drafts. The bot will receive an [Update](https://core.telegram.org/bots/api#update) “`stopped_message_generation`” if the user presses the button.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessagedraft)
    #[must_use = "this returns the modified request"]
    pub fn can_stop(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_stop(value);
        self
    }
    /// Pass _True_ to keep the draft in the chat when the button is pressed. The draft will still disappear after a short time or if the bot sends a message. To fully preserve the partial draft, the bot should send it as a new message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessagedraft)
    #[must_use = "this returns the modified request"]
    pub fn keep_on_stop(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.keep_on_stop(value);
        self
    }
}
impl crate::Request<crate::SendChatAction> {
    /// Unique identifier of the business connection on behalf of which the action will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchataction)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot or supergroup in the format `@username`. Channel chats and channel direct messages chats aren't supported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchataction)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread or topic of a forum; for supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchataction)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Type of action to broadcast. Choose one, depending on what the user is about to receive: _typing_ for [text messages](https://core.telegram.org/bots/api#sendmessage), _`upload_photo`_ for [photos](https://core.telegram.org/bots/api#sendphoto), _`record_video`_ or _`upload_video`_ for [videos](https://core.telegram.org/bots/api#sendvideo), _`record_voice`_ or _`upload_voice`_ for [voice notes](https://core.telegram.org/bots/api#sendvoice), _`upload_document`_ for [general files](https://core.telegram.org/bots/api#senddocument), _`choose_sticker`_ for [stickers](https://core.telegram.org/bots/api#sendsticker), _`find_location`_ for [location data](https://core.telegram.org/bots/api#sendlocation), _`record_video_note`_ or _`upload_video_note`_ for [video notes](https://core.telegram.org/bots/api#sendvideonote).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchataction)
    #[must_use = "this returns the modified request"]
    pub fn action(mut self, value: impl Into<crate::ChatAction>) -> Self {
        self.payload = self.payload.action(value);
        self
    }
}
impl crate::Request<crate::SetMessageReaction> {
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmessagereaction)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Identifier of the target message. If the message belongs to a media group, the reaction is set to the first non-deleted message in the group instead.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmessagereaction)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// A JSON-serialized list of reaction types to set on the message. Currently, as non-premium users, bots can set up to one reaction per message. A custom emoji reaction can be used if it is either already present on the message or explicitly allowed by chat administrators. Paid reactions can't be used by bots.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmessagereaction)
    #[must_use = "this returns the modified request"]
    pub fn reaction(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::ReactionType>>,
    ) -> Self {
        self.payload = self.payload.reaction(value);
        self
    }
    /// Pass _True_ to set the reaction with a big animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmessagereaction)
    #[must_use = "this returns the modified request"]
    pub fn is_big(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.is_big(value);
        self
    }
}
impl crate::Request<crate::GetUserProfilePhotos> {
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuserprofilephotos)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Sequential number of the first photo to be returned. By default, all photos are returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuserprofilephotos)
    #[must_use = "this returns the modified request"]
    pub fn offset(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.offset(value);
        self
    }
    /// Limits the number of photos to be retrieved. Values between 1-100 are accepted. Defaults to 100.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuserprofilephotos)
    #[must_use = "this returns the modified request"]
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.limit(value);
        self
    }
}
impl crate::Request<crate::GetUserProfileAudios> {
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuserprofileaudios)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Sequential number of the first audio to be returned. By default, all audios are returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuserprofileaudios)
    #[must_use = "this returns the modified request"]
    pub fn offset(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.offset(value);
        self
    }
    /// Limits the number of audios to be retrieved. Values between 1-100 are accepted. Defaults to 100.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuserprofileaudios)
    #[must_use = "this returns the modified request"]
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.limit(value);
        self
    }
}
impl crate::Request<crate::SetUserEmojiStatus> {
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setuseremojistatus)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Custom emoji identifier of the emoji status to set. Pass an empty string to remove the status.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setuseremojistatus)
    #[must_use = "this returns the modified request"]
    pub fn emoji_status_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.emoji_status_custom_emoji_id(value);
        self
    }
    /// Expiration date of the emoji status, if any
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setuseremojistatus)
    #[must_use = "this returns the modified request"]
    pub fn emoji_status_expiration_date(mut self, value: impl Into<crate::UnixTime>) -> Self {
        self.payload = self.payload.emoji_status_expiration_date(value);
        self
    }
}
impl crate::Request<crate::GetFile> {
    /// File identifier to get information about
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getfile)
    #[must_use = "this returns the modified request"]
    pub fn file_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.file_id(value);
        self
    }
}
impl crate::Request<crate::BanChatMember> {
    /// Unique identifier for the target group or username of the target supergroup or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#banchatmember)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#banchatmember)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Date when the user will be unbanned; Unix time. If the user is banned for more than 366 days or less than 30 seconds from the current time, they are considered to be banned forever. Applied for supergroups and channels only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#banchatmember)
    #[must_use = "this returns the modified request"]
    pub fn until_date(mut self, value: impl Into<crate::UnixTime>) -> Self {
        self.payload = self.payload.until_date(value);
        self
    }
    /// Pass _True_ to delete all messages from the chat for the user that is being removed. If _False_, the user will be able to see messages in the group that were sent before the user was removed. Always _True_ for supergroups and channels.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#banchatmember)
    #[must_use = "this returns the modified request"]
    pub fn revoke_messages(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.revoke_messages(value);
        self
    }
}
impl crate::Request<crate::UnbanChatMember> {
    /// Unique identifier for the target group or username of the target supergroup or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unbanchatmember)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unbanchatmember)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Do nothing if the user is not banned
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unbanchatmember)
    #[must_use = "this returns the modified request"]
    pub fn only_if_banned(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.only_if_banned(value);
        self
    }
}
impl crate::Request<crate::RestrictChatMember> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#restrictchatmember)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#restrictchatmember)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// A JSON-serialized object for new user permissions
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#restrictchatmember)
    #[must_use = "this returns the modified request"]
    pub fn permissions(mut self, value: impl Into<crate::ChatPermissions>) -> Self {
        self.payload = self.payload.permissions(value);
        self
    }
    /// Pass _True_ if chat permissions are set independently. Otherwise, the _`can_send_other_messages`_ and _`can_add_web_page_previews`_ permissions will imply the _`can_send_messages`_, _`can_send_audios`_, _`can_send_documents`_, _`can_send_photos`_, _`can_send_videos`_, _`can_send_video_notes`_, and _`can_send_voice_notes`_ permissions; the _`can_send_polls`_ permission will imply the _`can_send_messages`_ permission.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#restrictchatmember)
    #[must_use = "this returns the modified request"]
    pub fn use_independent_chat_permissions(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.use_independent_chat_permissions(value);
        self
    }
    /// Date when restrictions will be lifted for the user; Unix time. If the user is restricted for more than 366 days or less than 30 seconds from the current time, they are considered to be restricted forever.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#restrictchatmember)
    #[must_use = "this returns the modified request"]
    pub fn until_date(mut self, value: impl Into<crate::UnixTime>) -> Self {
        self.payload = self.payload.until_date(value);
        self
    }
}
impl crate::Request<crate::PromoteChatMember> {
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Pass _True_ if the administrator's presence in the chat is hidden
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn is_anonymous(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.is_anonymous(value);
        self
    }
    /// Pass _True_ if the administrator can access the chat event log, get boost list, see hidden supergroup and channel members, report spam messages, ignore slow mode, and send messages to the chat without paying Telegram Stars. Implied by any other administrator privilege.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_manage_chat(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_manage_chat(value);
        self
    }
    /// Pass _True_ if the administrator can delete messages of other users
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_delete_messages(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_delete_messages(value);
        self
    }
    /// Pass _True_ if the administrator can manage video chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_manage_video_chats(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_manage_video_chats(value);
        self
    }
    /// Pass _True_ if the administrator can restrict, ban or unban chat members, or access supergroup statistics. For backward compatibility, defaults to _True_ for promotions of channel administrators.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_restrict_members(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_restrict_members(value);
        self
    }
    /// Pass _True_ if the administrator can add new administrators with a subset of their own privileges or demote administrators that they have promoted, directly or indirectly (promoted by administrators that were appointed by him)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_promote_members(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_promote_members(value);
        self
    }
    /// Pass _True_ if the administrator can change the chat title, photo and other settings
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_change_info(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_change_info(value);
        self
    }
    /// Pass _True_ if the administrator can invite new users to the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_invite_users(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_invite_users(value);
        self
    }
    /// Pass _True_ if the administrator can post stories to the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_post_stories(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_post_stories(value);
        self
    }
    /// Pass _True_ if the administrator can edit stories posted by other users, post stories to the chat page, pin chat stories, and access the chat's story archive
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_edit_stories(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_edit_stories(value);
        self
    }
    /// Pass _True_ if the administrator can delete stories posted by other users
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_delete_stories(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_delete_stories(value);
        self
    }
    /// Pass _True_ if the administrator can post messages in the channel, approve suggested posts, or access channel statistics; for channels only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_post_messages(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_post_messages(value);
        self
    }
    /// Pass _True_ if the administrator can edit messages of other users and can pin messages; for channels only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_edit_messages(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_edit_messages(value);
        self
    }
    /// Pass _True_ if the administrator can pin messages; for supergroups only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_pin_messages(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_pin_messages(value);
        self
    }
    /// Pass _True_ if the user is allowed to create, rename, close, and reopen forum topics; for supergroups only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_manage_topics(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_manage_topics(value);
        self
    }
    /// Pass _True_ if the administrator can manage direct messages within the channel and decline suggested posts; for channels only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_manage_direct_messages(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_manage_direct_messages(value);
        self
    }
    /// Pass _True_ if the administrator can edit the tags of regular members; for groups and supergroups only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_manage_tags(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_manage_tags(value);
        self
    }
    /// Pass _True_ if the administrator can manage chat welcome messages or directly send them in the case of bots
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "this returns the modified request"]
    pub fn can_send_welcome_messages(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_send_welcome_messages(value);
        self
    }
}
impl crate::Request<crate::SetChatAdministratorCustomTitle> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatadministratorcustomtitle)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatadministratorcustomtitle)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// New custom title for the administrator; 0-16 characters, emoji are not allowed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatadministratorcustomtitle)
    #[must_use = "this returns the modified request"]
    pub fn custom_title(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.custom_title(value);
        self
    }
}
impl crate::Request<crate::SetChatMemberTag> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatmembertag)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatmembertag)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// New tag for the member; 0-16 characters, emoji are not allowed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatmembertag)
    #[must_use = "this returns the modified request"]
    pub fn tag(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.tag(value);
        self
    }
}
impl crate::Request<crate::BanChatSenderChat> {
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#banchatsenderchat)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier of the target sender chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#banchatsenderchat)
    #[must_use = "this returns the modified request"]
    pub fn sender_chat_id(mut self, value: impl Into<crate::ChatId>) -> Self {
        self.payload = self.payload.sender_chat_id(value);
        self
    }
}
impl crate::Request<crate::UnbanChatSenderChat> {
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unbanchatsenderchat)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier of the target sender chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unbanchatsenderchat)
    #[must_use = "this returns the modified request"]
    pub fn sender_chat_id(mut self, value: impl Into<crate::ChatId>) -> Self {
        self.payload = self.payload.sender_chat_id(value);
        self
    }
}
impl crate::Request<crate::SetChatPermissions> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatpermissions)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// A JSON-serialized object for new default chat permissions
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatpermissions)
    #[must_use = "this returns the modified request"]
    pub fn permissions(mut self, value: impl Into<crate::ChatPermissions>) -> Self {
        self.payload = self.payload.permissions(value);
        self
    }
    /// Pass _True_ if chat permissions are set independently. Otherwise, the _`can_send_other_messages`_ and _`can_add_web_page_previews`_ permissions will imply the _`can_send_messages`_, _`can_send_audios`_, _`can_send_documents`_, _`can_send_photos`_, _`can_send_videos`_, _`can_send_video_notes`_, and _`can_send_voice_notes`_ permissions; the _`can_send_polls`_ permission will imply the _`can_send_messages`_ permission.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatpermissions)
    #[must_use = "this returns the modified request"]
    pub fn use_independent_chat_permissions(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.use_independent_chat_permissions(value);
        self
    }
}
impl crate::Request<crate::ExportChatInviteLink> {
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#exportchatinvitelink)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
}
impl crate::Request<crate::CreateChatInviteLink> {
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createchatinvitelink)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Invite link name; 0-32 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createchatinvitelink)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
    /// Point in time (Unix timestamp) when the link will expire
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createchatinvitelink)
    #[must_use = "this returns the modified request"]
    pub fn expire_date(mut self, value: impl Into<crate::UnixTime>) -> Self {
        self.payload = self.payload.expire_date(value);
        self
    }
    /// The maximum number of users that can be members of the chat simultaneously after joining the chat via this invite link; 1-99999
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createchatinvitelink)
    #[must_use = "this returns the modified request"]
    pub fn member_limit(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.member_limit(value);
        self
    }
    /// _True_, if users joining the chat via the link need to be approved by chat administrators. If _True_, _`member_limit`_ can't be specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createchatinvitelink)
    #[must_use = "this returns the modified request"]
    pub fn creates_join_request(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.creates_join_request(value);
        self
    }
}
impl crate::Request<crate::EditChatInviteLink> {
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editchatinvitelink)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// The invite link to edit
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editchatinvitelink)
    #[must_use = "this returns the modified request"]
    pub fn invite_link(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.invite_link(value);
        self
    }
    /// Invite link name; 0-32 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editchatinvitelink)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
    /// Point in time (Unix timestamp) when the link will expire
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editchatinvitelink)
    #[must_use = "this returns the modified request"]
    pub fn expire_date(mut self, value: impl Into<crate::UnixTime>) -> Self {
        self.payload = self.payload.expire_date(value);
        self
    }
    /// The maximum number of users that can be members of the chat simultaneously after joining the chat via this invite link; 1-99999
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editchatinvitelink)
    #[must_use = "this returns the modified request"]
    pub fn member_limit(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.member_limit(value);
        self
    }
    /// _True_, if users joining the chat via the link need to be approved by chat administrators. If _True_, _`member_limit`_ can't be specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editchatinvitelink)
    #[must_use = "this returns the modified request"]
    pub fn creates_join_request(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.creates_join_request(value);
        self
    }
}
impl crate::Request<crate::CreateChatSubscriptionInviteLink> {
    /// Unique identifier for the target channel chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createchatsubscriptioninvitelink)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Invite link name; 0-32 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createchatsubscriptioninvitelink)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
    /// The number of seconds the subscription will be active for before the next payment. Currently, it must always be 2592000 (30 days).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createchatsubscriptioninvitelink)
    #[must_use = "this returns the modified request"]
    pub fn subscription_period(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.subscription_period(value);
        self
    }
    /// The amount of Telegram Stars a user must pay initially and after each subsequent subscription period to be a member of the chat; 1-10000
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createchatsubscriptioninvitelink)
    #[must_use = "this returns the modified request"]
    pub fn subscription_price(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.subscription_price(value);
        self
    }
}
impl crate::Request<crate::EditChatSubscriptionInviteLink> {
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editchatsubscriptioninvitelink)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// The invite link to edit
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editchatsubscriptioninvitelink)
    #[must_use = "this returns the modified request"]
    pub fn invite_link(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.invite_link(value);
        self
    }
    /// Invite link name; 0-32 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editchatsubscriptioninvitelink)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
}
impl crate::Request<crate::RevokeChatInviteLink> {
    /// Unique identifier of the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#revokechatinvitelink)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// The invite link to revoke
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#revokechatinvitelink)
    #[must_use = "this returns the modified request"]
    pub fn invite_link(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.invite_link(value);
        self
    }
}
impl crate::Request<crate::ApproveChatJoinRequest> {
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#approvechatjoinrequest)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#approvechatjoinrequest)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
}
impl crate::Request<crate::DeclineChatJoinRequest> {
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#declinechatjoinrequest)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#declinechatjoinrequest)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
}
impl crate::Request<crate::AnswerChatJoinRequestQuery> {
    /// Unique identifier of the join request query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerchatjoinrequestquery)
    #[must_use = "this returns the modified request"]
    pub fn chat_join_request_query_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.chat_join_request_query_id(value);
        self
    }
    /// Result of the query. Must be either “approve” to allow the user to join the chat, “decline” to disallow the user to join the chat, or “queue” to leave the decision to other administrators.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerchatjoinrequestquery)
    #[must_use = "this returns the modified request"]
    pub fn result(mut self, value: impl Into<crate::AnswerChatJoinRequestQueryResult>) -> Self {
        self.payload = self.payload.result(value);
        self
    }
}
impl crate::Request<crate::SendChatJoinRequestWebApp> {
    /// Unique identifier of the join request query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchatjoinrequestwebapp)
    #[must_use = "this returns the modified request"]
    pub fn chat_join_request_query_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.chat_join_request_query_id(value);
        self
    }
    /// An HTTPS URL of a Web App to be opened with additional data as specified in [Initializing Web Apps](https://core.telegram.org/bots/webapps#initializing-mini-apps)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchatjoinrequestwebapp)
    #[must_use = "this returns the modified request"]
    pub fn web_app_url(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.web_app_url(value);
        self
    }
}
impl crate::Request<crate::SetChatPhoto> {
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatphoto)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// New chat photo, uploaded using multipart/form-data
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatphoto)
    #[must_use = "this returns the modified request"]
    pub fn photo(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.photo(value);
        self
    }
}
impl crate::Request<crate::DeleteChatPhoto> {
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletechatphoto)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
}
impl crate::Request<crate::SetChatTitle> {
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchattitle)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// New chat title, 1-128 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchattitle)
    #[must_use = "this returns the modified request"]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.title(value);
        self
    }
}
impl crate::Request<crate::SetChatDescription> {
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatdescription)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// New chat description, 0-255 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatdescription)
    #[must_use = "this returns the modified request"]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.description(value);
        self
    }
}
impl crate::Request<crate::PinChatMessage> {
    /// Unique identifier of the business connection on behalf of which the message will be pinned
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pinchatmessage)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pinchatmessage)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Identifier of a message to pin
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pinchatmessage)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// Pass _True_ if it is not necessary to send a notification to all chat members about the new pinned message. Notifications are always disabled in channels and private chats.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pinchatmessage)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
}
impl crate::Request<crate::UnpinChatMessage> {
    /// Unique identifier of the business connection on behalf of which the message will be unpinned
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unpinchatmessage)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unpinchatmessage)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Identifier of the message to unpin. Required if _`business_connection_id`_ is specified. If not specified, the most recent pinned message (by sending date) will be unpinned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unpinchatmessage)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
}
impl crate::Request<crate::UnpinAllChatMessages> {
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unpinallchatmessages)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
}
impl crate::Request<crate::LeaveChat> {
    /// Unique identifier for the target chat or username of the target supergroup or channel in the format `@username`. Channel direct messages chats aren't supported; leave the corresponding channel instead.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#leavechat)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
}
impl crate::Request<crate::GetChat> {
    /// Unique identifier for the target chat or username of the target supergroup or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchat)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
}
impl crate::Request<crate::GetChatAdministrators> {
    /// Unique identifier for the target chat or username of the target supergroup or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatadministrators)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Pass _True_ to additionally receive all bots that are administrators of the chat. By default, bots other than the current bot are omitted.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatadministrators)
    #[must_use = "this returns the modified request"]
    pub fn return_bots(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.return_bots(value);
        self
    }
}
impl crate::Request<crate::GetChatMemberCount> {
    /// Unique identifier for the target chat or username of the target supergroup or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatmembercount)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
}
impl crate::Request<crate::GetChatMember> {
    /// Unique identifier for the target chat or username of the target supergroup or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatmember)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatmember)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
}
impl crate::Request<crate::GetChatShareThemeBackdrops> {}
impl crate::Request<crate::GetUserPersonalChatMessages> {
    /// Unique identifier for the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuserpersonalchatmessages)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// The maximum number of messages to return; 1-20
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuserpersonalchatmessages)
    #[must_use = "this returns the modified request"]
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.limit(value);
        self
    }
}
impl crate::Request<crate::SetChatStickerSet> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatstickerset)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Name of the sticker set to be set as the group sticker set
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatstickerset)
    #[must_use = "this returns the modified request"]
    pub fn sticker_set_name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.sticker_set_name(value);
        self
    }
}
impl crate::Request<crate::DeleteChatStickerSet> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletechatstickerset)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
}
impl crate::Request<crate::GetForumTopicIconStickers> {}
impl crate::Request<crate::CreateForumTopic> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Topic name, 1-128 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
    /// Color of the topic icon in RGB format. Currently, must be one of 7322096 (`0x6FB9F0`), 16766590 (`0xFFD67E`), 13338331 (`0xCB86DB`), 9367192 (`0x8EEE98`), 16749490 (`0xFF93B2`), or 16478047 (`0xFB6F5F`).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn icon_color(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.icon_color(value);
        self
    }
    /// Unique identifier of the custom emoji shown as the topic icon. Use [getForumTopicIconStickers](https://core.telegram.org/bots/api#getforumtopiciconstickers) to get all allowed custom emoji identifiers.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn icon_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.icon_custom_emoji_id(value);
        self
    }
}
impl crate::Request<crate::EditForumTopic> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread of the forum topic
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// New topic name, 0-128 characters. If not specified or empty, the current name of the topic will be kept.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
    /// New unique identifier of the custom emoji shown as the topic icon. Use [getForumTopicIconStickers](https://core.telegram.org/bots/api#getforumtopiciconstickers) to get all allowed custom emoji identifiers. Pass an empty string to remove the icon. If not specified, the current icon will be kept.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn icon_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.icon_custom_emoji_id(value);
        self
    }
}
impl crate::Request<crate::CloseForumTopic> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#closeforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread of the forum topic
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#closeforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
}
impl crate::Request<crate::ReopenForumTopic> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reopenforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread of the forum topic
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reopenforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
}
impl crate::Request<crate::DeleteForumTopic> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deleteforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread of the forum topic
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deleteforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
}
impl crate::Request<crate::UnpinAllForumTopicMessages> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unpinallforumtopicmessages)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread of the forum topic
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unpinallforumtopicmessages)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
}
impl crate::Request<crate::EditGeneralForumTopic> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editgeneralforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// New topic name, 1-128 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editgeneralforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
}
impl crate::Request<crate::CloseGeneralForumTopic> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#closegeneralforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
}
impl crate::Request<crate::ReopenGeneralForumTopic> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reopengeneralforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
}
impl crate::Request<crate::HideGeneralForumTopic> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#hidegeneralforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
}
impl crate::Request<crate::UnhideGeneralForumTopic> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unhidegeneralforumtopic)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
}
impl crate::Request<crate::UnpinAllGeneralForumTopicMessages> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unpinallgeneralforumtopicmessages)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
}
impl crate::Request<crate::AnswerCallbackQuery> {
    /// Unique identifier for the query to be answered
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answercallbackquery)
    #[must_use = "this returns the modified request"]
    pub fn callback_query_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.callback_query_id(value);
        self
    }
    /// Text of the notification. If not specified, nothing will be shown to the user, 0-200 characters.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answercallbackquery)
    #[must_use = "this returns the modified request"]
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.text(value);
        self
    }
    /// If _True_, an alert will be shown by the client instead of a notification at the top of the chat screen. Defaults to _False_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answercallbackquery)
    #[must_use = "this returns the modified request"]
    pub fn show_alert(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.show_alert(value);
        self
    }
    /// URL that will be opened by the user's client. If you have created a [Game](https://core.telegram.org/bots/api#game) and accepted the conditions via [@BotFather](https://t.me/botfather), specify the URL that opens your game - note that this will only work if the query comes from a [_callback_game_](https://core.telegram.org/bots/api#inlinekeyboardbutton) button.
    ///
    /// Otherwise, you may use links like `t.me/your_bot?start=XXXX` that open your bot with a parameter.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answercallbackquery)
    #[must_use = "this returns the modified request"]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.url(value);
        self
    }
    /// The maximum amount of time in seconds that the result of the callback query may be cached client-side. Defaults to 0.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answercallbackquery)
    #[must_use = "this returns the modified request"]
    pub fn cache_time(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.cache_time(value);
        self
    }
}
impl crate::Request<crate::AnswerWidgetQuery> {
    /// Unique identifier for the query to be answered
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerwidgetquery)
    #[must_use = "this returns the modified request"]
    pub fn widget_query_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.widget_query_id(value);
        self
    }
    /// Data to be returned to the widget, 0-1024 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerwidgetquery)
    #[must_use = "this returns the modified request"]
    pub fn data(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.data(value);
        self
    }
}
impl crate::Request<crate::AnswerGuestQuery> {
    /// Unique identifier for the query to be answered
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerguestquery)
    #[must_use = "this returns the modified request"]
    pub fn guest_query_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.guest_query_id(value);
        self
    }
    /// A JSON-serialized object describing the message to be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerguestquery)
    #[must_use = "this returns the modified request"]
    pub fn result(mut self, value: impl Into<crate::InlineQueryResult>) -> Self {
        self.payload = self.payload.result(value);
        self
    }
}
impl crate::Request<crate::GetUserChatBoosts> {
    /// Unique identifier for the chat or username of the channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuserchatboosts)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuserchatboosts)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
}
impl crate::Request<crate::GetBusinessConnection> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessconnection)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
}
impl crate::Request<crate::GetManagedBotToken> {
    /// User identifier of the managed bot whose token will be returned
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmanagedbottoken)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
}
impl crate::Request<crate::ReplaceManagedBotToken> {
    /// User identifier of the managed bot whose token will be replaced
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replacemanagedbottoken)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
}
impl crate::Request<crate::GetManagedBotAccessSettings> {
    /// User identifier of the managed bot whose access settings will be returned
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmanagedbotaccesssettings)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
}
impl crate::Request<crate::SetManagedBotAccessSettings> {
    /// User identifier of the managed bot whose access settings will be changed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmanagedbotaccesssettings)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Pass _True_ if only selected users can access the bot. The bot's owner can always access it.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmanagedbotaccesssettings)
    #[must_use = "this returns the modified request"]
    pub fn is_access_restricted(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.is_access_restricted(value);
        self
    }
    /// A JSON-serialized list of up to 10 identifiers of users who will have access to the bot in addition to its owner. Ignored if _`is_access_restricted`_ is _False_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmanagedbotaccesssettings)
    #[must_use = "this returns the modified request"]
    pub fn added_user_ids(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::UserId>>,
    ) -> Self {
        self.payload = self.payload.added_user_ids(value);
        self
    }
}
impl crate::Request<crate::SetMySettings> {
    /// Pass _True_ to enable [inline mode](https://core.telegram.org/bots/api#inline-mode) for the bot or _False_ to disable it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "this returns the modified request"]
    pub fn supports_inline_queries(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.supports_inline_queries(value);
        self
    }
    /// New placeholder for inline queries, which is shown in the input field after the bot's username. Pass an empty string to use the default placeholder.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "this returns the modified request"]
    pub fn inline_query_placeholder(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.inline_query_placeholder(value);
        self
    }
    /// Pass _True_ to request the location of the user with every inline query to the bot or _False_ to stop requesting it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "this returns the modified request"]
    pub fn needs_inline_query_location(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.needs_inline_query_location(value);
        self
    }
    /// Denominator of the share of [chosen inline results](https://core.telegram.org/bots/api#choseninlineresult) received by the bot; the bot receives 1 out of _`inline_feedback_share_denominator`_ chosen results. Must be one of 1, 10, 100, or 1000. Pass 0 to stop receiving chosen inline results.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "this returns the modified request"]
    pub fn inline_feedback_share_denominator(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.inline_feedback_share_denominator(value);
        self
    }
    /// Pass _True_ to allow adding the bot to groups or _False_ to disallow it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "this returns the modified request"]
    pub fn can_join_groups(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_join_groups(value);
        self
    }
    /// Pass _True_ to disable [privacy mode](https://core.telegram.org/bots/features#privacy-mode) for the bot or _False_ to enable it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "this returns the modified request"]
    pub fn can_read_all_group_messages(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_read_all_group_messages(value);
        self
    }
    /// Pass _True_ to allow connecting the bot to user accounts to manage them or _False_ to disallow it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "this returns the modified request"]
    pub fn can_connect_to_business(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_connect_to_business(value);
        self
    }
    /// Pass _True_ to allow creating other bots that will be controlled by the bot or _False_ to disallow it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "this returns the modified request"]
    pub fn can_manage_bots(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_manage_bots(value);
        self
    }
    /// Pass _True_ to allow guest queries to the bot from chats it isn't a member of or _False_ to disallow them
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "this returns the modified request"]
    pub fn supports_guest_queries(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.supports_guest_queries(value);
        self
    }
    /// Pass _True_ to allow assigning the bot to process join request queries or _False_ to disallow it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "this returns the modified request"]
    pub fn supports_join_request_queries(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.supports_join_request_queries(value);
        self
    }
    /// Pass _True_ to enable forum topic mode in private chats with the bot or _False_ to disable it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "this returns the modified request"]
    pub fn has_topics_enabled(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.has_topics_enabled(value);
        self
    }
    /// Pass _True_ to allow users to create and delete topics in private chats with the bot or _False_ to disallow it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "this returns the modified request"]
    pub fn allows_users_to_create_topics(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allows_users_to_create_topics(value);
        self
    }
    /// Pass _True_ to show topics in private chats with the bot in a sidebar or _False_ to stop showing them in a sidebar
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "this returns the modified request"]
    pub fn has_topic_sidebar(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.has_topic_sidebar(value);
        self
    }
    /// Pass _True_ to allow the bot to communicate with other bots in groups, private chats, and through business accounts or _False_ to disallow it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "this returns the modified request"]
    pub fn can_communicate_with_bots(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_communicate_with_bots(value);
        self
    }
    /// Mode in which the bot receives [callback queries](https://core.telegram.org/bots/api#callbackquery) from buttons in messages sent by the bot. Must be one of “default” (the field _message_ is always used and contains an [InaccessibleMessage](https://core.telegram.org/bots/api#inaccessiblemessage) if the message is inaccessible to the bot), “auto” (the field _`inline_message_id`_ is used instead of the field _message_ if the message is inaccessible to the bot; the field _message_ can still contain an inaccessible message if the message has just been deleted), or “inline” (the field _`inline_message_id`_ is always used instead of the field _message_).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "this returns the modified request"]
    pub fn callback_query_mode(mut self, value: impl Into<crate::CallbackQueryMode>) -> Self {
        self.payload = self.payload.callback_query_mode(value);
        self
    }
}
impl crate::Request<crate::SetMyCommands> {
    /// A JSON-serialized list of bot commands to be set as the list of the bot's commands. At most 100 commands can be specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmycommands)
    #[must_use = "this returns the modified request"]
    pub fn commands(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::BotCommand>>,
    ) -> Self {
        self.payload = self.payload.commands(value);
        self
    }
    /// A JSON-serialized object, describing scope of users for which the commands are relevant. Defaults to [BotCommandScopeDefault](https://core.telegram.org/bots/api#botcommandscopedefault).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmycommands)
    #[must_use = "this returns the modified request"]
    pub fn scope(mut self, value: impl Into<crate::BotCommandScope>) -> Self {
        self.payload = self.payload.scope(value);
        self
    }
    /// A two-letter ISO 639-1 language code. If empty, commands will be applied to all users from the given scope, for whose language there are no dedicated commands.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmycommands)
    #[must_use = "this returns the modified request"]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.language_code(value);
        self
    }
}
impl crate::Request<crate::DeleteMyCommands> {
    /// A JSON-serialized object, describing scope of users for which the commands are relevant. Defaults to [BotCommandScopeDefault](https://core.telegram.org/bots/api#botcommandscopedefault).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletemycommands)
    #[must_use = "this returns the modified request"]
    pub fn scope(mut self, value: impl Into<crate::BotCommandScope>) -> Self {
        self.payload = self.payload.scope(value);
        self
    }
    /// A two-letter ISO 639-1 language code. If empty, commands will be applied to all users from the given scope, for whose language there are no dedicated commands.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletemycommands)
    #[must_use = "this returns the modified request"]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.language_code(value);
        self
    }
}
impl crate::Request<crate::GetMyCommands> {
    /// A JSON-serialized object, describing scope of users. Defaults to [BotCommandScopeDefault](https://core.telegram.org/bots/api#botcommandscopedefault).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmycommands)
    #[must_use = "this returns the modified request"]
    pub fn scope(mut self, value: impl Into<crate::BotCommandScope>) -> Self {
        self.payload = self.payload.scope(value);
        self
    }
    /// A two-letter ISO 639-1 language code or an empty string
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmycommands)
    #[must_use = "this returns the modified request"]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.language_code(value);
        self
    }
}
impl crate::Request<crate::SetMyName> {
    /// New bot name; 0-64 characters. Pass an empty string to remove the dedicated name for the given language.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmyname)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
    /// A two-letter ISO 639-1 language code. If empty, the name will be shown to all users for whose language there is no dedicated name.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmyname)
    #[must_use = "this returns the modified request"]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.language_code(value);
        self
    }
}
impl crate::Request<crate::GetMyName> {
    /// A two-letter ISO 639-1 language code or an empty string
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmyname)
    #[must_use = "this returns the modified request"]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.language_code(value);
        self
    }
}
impl crate::Request<crate::SetMyDescription> {
    /// New bot description; 0-512 characters. Pass an empty string to remove the dedicated description for the given language.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmydescription)
    #[must_use = "this returns the modified request"]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.description(value);
        self
    }
    /// A two-letter ISO 639-1 language code. If empty, the description will be applied to all users for whose language there is no dedicated description.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmydescription)
    #[must_use = "this returns the modified request"]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.language_code(value);
        self
    }
}
impl crate::Request<crate::GetMyDescription> {
    /// A two-letter ISO 639-1 language code or an empty string
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmydescription)
    #[must_use = "this returns the modified request"]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.language_code(value);
        self
    }
}
impl crate::Request<crate::SetMyShortDescription> {
    /// New short description for the bot; 0-120 characters. Pass an empty string to remove the dedicated short description for the given language.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmyshortdescription)
    #[must_use = "this returns the modified request"]
    pub fn short_description(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.short_description(value);
        self
    }
    /// A two-letter ISO 639-1 language code. If empty, the short description will be applied to all users for whose language there is no dedicated short description.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmyshortdescription)
    #[must_use = "this returns the modified request"]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.language_code(value);
        self
    }
}
impl crate::Request<crate::GetMyShortDescription> {
    /// A two-letter ISO 639-1 language code or an empty string
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmyshortdescription)
    #[must_use = "this returns the modified request"]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.language_code(value);
        self
    }
}
impl crate::Request<crate::SetMyProfilePhoto> {
    /// The new profile photo to set
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmyprofilephoto)
    #[must_use = "this returns the modified request"]
    pub fn photo(mut self, value: impl Into<crate::InputProfilePhoto>) -> Self {
        self.payload = self.payload.photo(value);
        self
    }
}
impl crate::Request<crate::RemoveMyProfilePhoto> {}
impl crate::Request<crate::SetChatMenuButton> {
    /// Unique identifier for the target private chat. If not specified, the bot's default menu button will be changed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatmenubutton)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::ChatId>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// A JSON-serialized object for the bot's new menu button. Defaults to [MenuButtonDefault](https://core.telegram.org/bots/api#menubuttondefault).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatmenubutton)
    #[must_use = "this returns the modified request"]
    pub fn menu_button(mut self, value: impl Into<crate::MenuButton>) -> Self {
        self.payload = self.payload.menu_button(value);
        self
    }
}
impl crate::Request<crate::GetChatMenuButton> {
    /// Unique identifier for the target private chat. If not specified, the bot's default menu button will be returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatmenubutton)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::ChatId>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
}
impl crate::Request<crate::SetMyDefaultAdministratorRights> {
    /// A JSON-serialized object describing new default administrator rights. If not specified, the default administrator rights will be cleared.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmydefaultadministratorrights)
    #[must_use = "this returns the modified request"]
    pub fn rights(mut self, value: impl Into<crate::ChatAdministratorRights>) -> Self {
        self.payload = self.payload.rights(value);
        self
    }
    /// Pass _True_ to change the default administrator rights of the bot in channels. Otherwise, the default administrator rights of the bot for groups and supergroups will be changed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmydefaultadministratorrights)
    #[must_use = "this returns the modified request"]
    pub fn for_channels(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.for_channels(value);
        self
    }
}
impl crate::Request<crate::GetMyDefaultAdministratorRights> {
    /// Pass _True_ to get the default administrator rights of the bot in channels. Otherwise, the default administrator rights of the bot for groups and supergroups will be returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmydefaultadministratorrights)
    #[must_use = "this returns the modified request"]
    pub fn for_channels(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.for_channels(value);
        self
    }
}
impl crate::Request<crate::GetAvailableGifts> {}
impl crate::Request<crate::SendGift> {
    /// Required if _`chat_id`_ is not specified. Unique identifier of the target user who will receive the gift.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgift)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Required if _`user_id`_ is not specified. Unique identifier for the chat that will receive the gift or username of the channel in the format `@username`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgift)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Identifier of the gift; limited gifts can't be sent to channel chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgift)
    #[must_use = "this returns the modified request"]
    pub fn gift_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.gift_id(value);
        self
    }
    /// Pass _True_ to pay for the gift upgrade from the bot's balance, thereby making the upgrade free for the receiver
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgift)
    #[must_use = "this returns the modified request"]
    pub fn pay_for_upgrade(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.pay_for_upgrade(value);
        self
    }
    /// Text that will be shown along with the gift; 0-128 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgift)
    #[must_use = "this returns the modified request"]
    pub fn text(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.text(value);
        self
    }
    /// Mode for parsing entities in the text. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details. Entities other than “bold”, “italic”, “underline”, “strikethrough”, “spoiler”, “`custom_emoji`”, and “`date_time`” are ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgift)
    #[must_use = "this returns the modified request"]
    pub fn text_parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.text_parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the gift text. It can be specified instead of _`text_parse_mode`_. Entities other than “bold”, “italic”, “underline”, “strikethrough”, “spoiler”, “`custom_emoji`”, and “`date_time`” are ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgift)
    #[must_use = "this returns the modified request"]
    pub fn text_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.text_entities(value);
        self
    }
}
impl crate::Request<crate::GiftPremiumSubscription> {
    /// Unique identifier of the target user who will receive a Telegram Premium subscription
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftpremiumsubscription)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Number of months the Telegram Premium subscription will be active for the user; must be one of 3, 6, or 12
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftpremiumsubscription)
    #[must_use = "this returns the modified request"]
    pub fn month_count(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.month_count(value);
        self
    }
    /// Number of Telegram Stars to pay for the Telegram Premium subscription; must be 1000 for 3 months, 1500 for 6 months, and 2500 for 12 months
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftpremiumsubscription)
    #[must_use = "this returns the modified request"]
    pub fn star_count(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.star_count(value);
        self
    }
    /// Text that will be shown along with the service message about the subscription; 0-128 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftpremiumsubscription)
    #[must_use = "this returns the modified request"]
    pub fn text(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.text(value);
        self
    }
    /// Mode for parsing entities in the text. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details. Entities other than “bold”, “italic”, “underline”, “strikethrough”, “spoiler”, “`custom_emoji`”, and “`date_time`” are ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftpremiumsubscription)
    #[must_use = "this returns the modified request"]
    pub fn text_parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.text_parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the gift text. It can be specified instead of _`text_parse_mode`_. Entities other than “bold”, “italic”, “underline”, “strikethrough”, “spoiler”, “`custom_emoji`”, and “`date_time`” are ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftpremiumsubscription)
    #[must_use = "this returns the modified request"]
    pub fn text_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.text_entities(value);
        self
    }
}
impl crate::Request<crate::VerifyUser> {
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#verifyuser)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Custom description for the verification; 0-70 characters. Must be empty if the organization isn't allowed to provide a custom verification description.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#verifyuser)
    #[must_use = "this returns the modified request"]
    pub fn custom_description(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.custom_description(value);
        self
    }
    /// Mode for parsing entities in the custom description. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details. Only “`text_link`” entities are supported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#verifyuser)
    #[must_use = "this returns the modified request"]
    pub fn custom_description_parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.custom_description_parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the custom description, which can be specified instead of _`custom_description_parse_mode`_. Only “`text_link`” entities are supported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#verifyuser)
    #[must_use = "this returns the modified request"]
    pub fn custom_description_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.custom_description_entities(value);
        self
    }
}
impl crate::Request<crate::VerifyChat> {
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`. Channel direct messages chats can't be verified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#verifychat)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Custom description for the verification; 0-70 characters. Must be empty if the organization isn't allowed to provide a custom verification description.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#verifychat)
    #[must_use = "this returns the modified request"]
    pub fn custom_description(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.custom_description(value);
        self
    }
    /// Mode for parsing entities in the custom description. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details. Only “`text_link`” entities are supported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#verifychat)
    #[must_use = "this returns the modified request"]
    pub fn custom_description_parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.custom_description_parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the custom description, which can be specified instead of _`custom_description_parse_mode`_. Only “`text_link`” entities are supported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#verifychat)
    #[must_use = "this returns the modified request"]
    pub fn custom_description_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.custom_description_entities(value);
        self
    }
}
impl crate::Request<crate::RemoveUserVerification> {
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#removeuserverification)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
}
impl crate::Request<crate::RemoveChatVerification> {
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#removechatverification)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
}
impl crate::Request<crate::ReadBusinessMessage> {
    /// Unique identifier of the business connection on behalf of which to read the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#readbusinessmessage)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier of the chat in which the message was received. The chat must have been active in the last 24 hours.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#readbusinessmessage)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::ChatId>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier of the message to mark as read
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#readbusinessmessage)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
}
impl crate::Request<crate::DeleteBusinessMessages> {
    /// Unique identifier of the business connection on behalf of which to delete the messages
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletebusinessmessages)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// A JSON-serialized list of 1-100 identifiers of messages to delete. All messages must be from the same chat. See [deleteMessage](https://core.telegram.org/bots/api#deletemessage) for limitations on which messages can be deleted.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletebusinessmessages)
    #[must_use = "this returns the modified request"]
    pub fn message_ids(mut self, value: impl IntoIterator<Item = impl Into<i64>>) -> Self {
        self.payload = self.payload.message_ids(value);
        self
    }
}
impl crate::Request<crate::SetBusinessAccountName> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountname)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// The new value of the first name for the business account; 1-64 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountname)
    #[must_use = "this returns the modified request"]
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.first_name(value);
        self
    }
    /// The new value of the last name for the business account; 0-64 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountname)
    #[must_use = "this returns the modified request"]
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.last_name(value);
        self
    }
}
impl crate::Request<crate::SetBusinessAccountUsername> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountusername)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// The new value of the username for the business account; 0-32 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountusername)
    #[must_use = "this returns the modified request"]
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.username(value);
        self
    }
}
impl crate::Request<crate::SetBusinessAccountBio> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountbio)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// The new value of the bio for the business account; 0-140 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountbio)
    #[must_use = "this returns the modified request"]
    pub fn bio(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.bio(value);
        self
    }
}
impl crate::Request<crate::SetBusinessAccountProfilePhoto> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountprofilephoto)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// The new profile photo to set
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountprofilephoto)
    #[must_use = "this returns the modified request"]
    pub fn photo(mut self, value: impl Into<crate::InputProfilePhoto>) -> Self {
        self.payload = self.payload.photo(value);
        self
    }
    /// Pass _True_ to set the public photo, which will be visible even if the main photo is hidden by the business account's privacy settings. An account can have only one public photo.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountprofilephoto)
    #[must_use = "this returns the modified request"]
    pub fn is_public(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.is_public(value);
        self
    }
}
impl crate::Request<crate::RemoveBusinessAccountProfilePhoto> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#removebusinessaccountprofilephoto)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Pass _True_ to remove the public photo, which is visible even if the main photo is hidden by the business account's privacy settings. After the main photo is removed, the previous profile photo (if present) becomes the main photo.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#removebusinessaccountprofilephoto)
    #[must_use = "this returns the modified request"]
    pub fn is_public(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.is_public(value);
        self
    }
}
impl crate::Request<crate::SetBusinessAccountGiftSettings> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountgiftsettings)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Pass _True_ if a button for sending a gift to the user or by the business account must always be shown in the input field
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountgiftsettings)
    #[must_use = "this returns the modified request"]
    pub fn show_gift_button(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.show_gift_button(value);
        self
    }
    /// Types of gifts accepted by the business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountgiftsettings)
    #[must_use = "this returns the modified request"]
    pub fn accepted_gift_types(mut self, value: impl Into<crate::AcceptedGiftTypes>) -> Self {
        self.payload = self.payload.accepted_gift_types(value);
        self
    }
}
impl crate::Request<crate::GetBusinessAccountStarBalance> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessaccountstarbalance)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
}
impl crate::Request<crate::TransferBusinessAccountStars> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transferbusinessaccountstars)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Number of Telegram Stars to transfer; 1-10000
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transferbusinessaccountstars)
    #[must_use = "this returns the modified request"]
    pub fn star_count(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.star_count(value);
        self
    }
}
impl crate::Request<crate::GetBusinessAccountGifts> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessaccountgifts)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Pass _True_ to exclude gifts that aren't saved to the account's profile page
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessaccountgifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_unsaved(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_unsaved(value);
        self
    }
    /// Pass _True_ to exclude gifts that are saved to the account's profile page
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessaccountgifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_saved(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_saved(value);
        self
    }
    /// Pass _True_ to exclude gifts that can be purchased an unlimited number of times
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessaccountgifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_unlimited(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_unlimited(value);
        self
    }
    /// Pass _True_ to exclude gifts that can be purchased a limited number of times and can be upgraded to unique
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessaccountgifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_limited_upgradable(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_limited_upgradable(value);
        self
    }
    /// Pass _True_ to exclude gifts that can be purchased a limited number of times and can't be upgraded to unique
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessaccountgifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_limited_non_upgradable(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_limited_non_upgradable(value);
        self
    }
    /// Pass _True_ to exclude unique gifts
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessaccountgifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_unique(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_unique(value);
        self
    }
    /// Pass _True_ to exclude gifts that were assigned from the TON blockchain and can't be resold or transferred in Telegram
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessaccountgifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_from_blockchain(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_from_blockchain(value);
        self
    }
    /// Pass _True_ to sort results by gift price instead of send date. Sorting is applied before pagination.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessaccountgifts)
    #[must_use = "this returns the modified request"]
    pub fn sort_by_price(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.sort_by_price(value);
        self
    }
    /// Offset of the first entry to return as received from the previous request; use an empty string to get the first chunk of results
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessaccountgifts)
    #[must_use = "this returns the modified request"]
    pub fn offset(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.offset(value);
        self
    }
    /// The maximum number of gifts to be returned; 1-100. Defaults to 100.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessaccountgifts)
    #[must_use = "this returns the modified request"]
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.limit(value);
        self
    }
}
impl crate::Request<crate::GetUserGifts> {
    /// Unique identifier of the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getusergifts)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Pass _True_ to exclude gifts that can be purchased an unlimited number of times
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getusergifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_unlimited(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_unlimited(value);
        self
    }
    /// Pass _True_ to exclude gifts that can be purchased a limited number of times and can be upgraded to unique
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getusergifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_limited_upgradable(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_limited_upgradable(value);
        self
    }
    /// Pass _True_ to exclude gifts that can be purchased a limited number of times and can't be upgraded to unique
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getusergifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_limited_non_upgradable(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_limited_non_upgradable(value);
        self
    }
    /// Pass _True_ to exclude gifts that were assigned from the TON blockchain and can't be resold or transferred in Telegram
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getusergifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_from_blockchain(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_from_blockchain(value);
        self
    }
    /// Pass _True_ to exclude unique gifts
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getusergifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_unique(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_unique(value);
        self
    }
    /// Pass _True_ to sort results by gift price instead of send date. Sorting is applied before pagination.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getusergifts)
    #[must_use = "this returns the modified request"]
    pub fn sort_by_price(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.sort_by_price(value);
        self
    }
    /// Offset of the first entry to return as received from the previous request; use an empty string to get the first chunk of results
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getusergifts)
    #[must_use = "this returns the modified request"]
    pub fn offset(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.offset(value);
        self
    }
    /// The maximum number of gifts to be returned; 1-100. Defaults to 100.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getusergifts)
    #[must_use = "this returns the modified request"]
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.limit(value);
        self
    }
}
impl crate::Request<crate::GetChatGifts> {
    /// Unique identifier for the target chat or username of the target channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatgifts)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Pass _True_ to exclude gifts that aren't saved to the chat's profile page. Always _True_, unless the bot has the _`can_post_messages`_ administrator right in the channel.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatgifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_unsaved(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_unsaved(value);
        self
    }
    /// Pass _True_ to exclude gifts that are saved to the chat's profile page. Always _False_, unless the bot has the _`can_post_messages`_ administrator right in the channel.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatgifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_saved(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_saved(value);
        self
    }
    /// Pass _True_ to exclude gifts that can be purchased an unlimited number of times
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatgifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_unlimited(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_unlimited(value);
        self
    }
    /// Pass _True_ to exclude gifts that can be purchased a limited number of times and can be upgraded to unique
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatgifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_limited_upgradable(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_limited_upgradable(value);
        self
    }
    /// Pass _True_ to exclude gifts that can be purchased a limited number of times and can't be upgraded to unique
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatgifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_limited_non_upgradable(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_limited_non_upgradable(value);
        self
    }
    /// Pass _True_ to exclude gifts that were assigned from the TON blockchain and can't be resold or transferred in Telegram
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatgifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_from_blockchain(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_from_blockchain(value);
        self
    }
    /// Pass _True_ to exclude unique gifts
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatgifts)
    #[must_use = "this returns the modified request"]
    pub fn exclude_unique(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.exclude_unique(value);
        self
    }
    /// Pass _True_ to sort results by gift price instead of send date. Sorting is applied before pagination.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatgifts)
    #[must_use = "this returns the modified request"]
    pub fn sort_by_price(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.sort_by_price(value);
        self
    }
    /// Offset of the first entry to return as received from the previous request; use an empty string to get the first chunk of results
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatgifts)
    #[must_use = "this returns the modified request"]
    pub fn offset(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.offset(value);
        self
    }
    /// The maximum number of gifts to be returned; 1-100. Defaults to 100.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatgifts)
    #[must_use = "this returns the modified request"]
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.limit(value);
        self
    }
}
impl crate::Request<crate::GetUniqueGift> {
    /// Unique name of the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuniquegift)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
}
impl crate::Request<crate::ConvertGiftToStars> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#convertgifttostars)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier of the regular gift that should be converted to Telegram Stars
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#convertgifttostars)
    #[must_use = "this returns the modified request"]
    pub fn owned_gift_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.owned_gift_id(value);
        self
    }
}
impl crate::Request<crate::UpgradeGift> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#upgradegift)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier of the regular gift that should be upgraded to a unique one
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#upgradegift)
    #[must_use = "this returns the modified request"]
    pub fn owned_gift_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.owned_gift_id(value);
        self
    }
    /// Pass _True_ to keep the original gift text, sender and receiver in the upgraded gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#upgradegift)
    #[must_use = "this returns the modified request"]
    pub fn keep_original_details(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.keep_original_details(value);
        self
    }
    /// The amount of Telegram Stars that will be paid for the upgrade from the business account balance. If `gift.prepaid_upgrade_star_count > 0`, then pass 0; otherwise, the _`can_transfer_stars`_ business bot right is required and `gift.upgrade_star_count` must be passed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#upgradegift)
    #[must_use = "this returns the modified request"]
    pub fn star_count(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.star_count(value);
        self
    }
}
impl crate::Request<crate::TransferGift> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transfergift)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier of the unique gift that should be transferred
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transfergift)
    #[must_use = "this returns the modified request"]
    pub fn owned_gift_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.owned_gift_id(value);
        self
    }
    /// Unique identifier of the chat which will own the gift. The chat must have been active in the last 24 hours.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transfergift)
    #[must_use = "this returns the modified request"]
    pub fn new_owner_chat_id(mut self, value: impl Into<crate::ChatId>) -> Self {
        self.payload = self.payload.new_owner_chat_id(value);
        self
    }
    /// The amount of Telegram Stars that will be paid for the transfer from the business account balance. If positive, then the _`can_transfer_stars`_ business bot right is required.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transfergift)
    #[must_use = "this returns the modified request"]
    pub fn star_count(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.star_count(value);
        self
    }
}
impl crate::Request<crate::DeleteBusinessAccountGift> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletebusinessaccountgift)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier of the regular gift that should be deleted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletebusinessaccountgift)
    #[must_use = "this returns the modified request"]
    pub fn owned_gift_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.owned_gift_id(value);
        self
    }
}
impl crate::Request<crate::PostStory> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poststory)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Content of the story
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poststory)
    #[must_use = "this returns the modified request"]
    pub fn content(mut self, value: impl Into<crate::InputStoryContent>) -> Self {
        self.payload = self.payload.content(value);
        self
    }
    /// Period after which the story is moved to the archive, in seconds; must be one of `6 * 3600`, `12 * 3600`, `86400`, or `2 * 86400`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poststory)
    #[must_use = "this returns the modified request"]
    pub fn active_period(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.active_period(value);
        self
    }
    /// Caption of the story, 0-2048 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poststory)
    #[must_use = "this returns the modified request"]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.caption(value);
        self
    }
    /// Mode for parsing entities in the story caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poststory)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poststory)
    #[must_use = "this returns the modified request"]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.caption_entities(value);
        self
    }
    /// A JSON-serialized list of clickable areas to be shown on the story
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poststory)
    #[must_use = "this returns the modified request"]
    pub fn areas(mut self, value: impl IntoIterator<Item = impl Into<crate::StoryArea>>) -> Self {
        self.payload = self.payload.areas(value);
        self
    }
    /// Pass _True_ to keep the story accessible after it expires
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poststory)
    #[must_use = "this returns the modified request"]
    pub fn post_to_chat_page(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.post_to_chat_page(value);
        self
    }
    /// Pass _True_ if the content of the story must be protected from forwarding and screenshotting
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poststory)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
}
impl crate::Request<crate::RepostStory> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#repoststory)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier of the chat which posted the story that should be reposted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#repoststory)
    #[must_use = "this returns the modified request"]
    pub fn from_chat_id(mut self, value: impl Into<crate::ChatId>) -> Self {
        self.payload = self.payload.from_chat_id(value);
        self
    }
    /// Unique identifier of the story that should be reposted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#repoststory)
    #[must_use = "this returns the modified request"]
    pub fn from_story_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.from_story_id(value);
        self
    }
    /// Period after which the story is moved to the archive, in seconds; must be one of `6 * 3600`, `12 * 3600`, `86400`, or `2 * 86400`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#repoststory)
    #[must_use = "this returns the modified request"]
    pub fn active_period(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.active_period(value);
        self
    }
    /// Pass _True_ to keep the story accessible after it expires
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#repoststory)
    #[must_use = "this returns the modified request"]
    pub fn post_to_chat_page(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.post_to_chat_page(value);
        self
    }
    /// Pass _True_ if the content of the story must be protected from forwarding and screenshotting
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#repoststory)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
}
impl crate::Request<crate::EditStory> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editstory)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier of the story to edit
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editstory)
    #[must_use = "this returns the modified request"]
    pub fn story_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.story_id(value);
        self
    }
    /// Content of the story
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editstory)
    #[must_use = "this returns the modified request"]
    pub fn content(mut self, value: impl Into<crate::InputStoryContent>) -> Self {
        self.payload = self.payload.content(value);
        self
    }
    /// Caption of the story, 0-2048 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editstory)
    #[must_use = "this returns the modified request"]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.caption(value);
        self
    }
    /// Mode for parsing entities in the story caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editstory)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editstory)
    #[must_use = "this returns the modified request"]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.caption_entities(value);
        self
    }
    /// A JSON-serialized list of clickable areas to be shown on the story
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editstory)
    #[must_use = "this returns the modified request"]
    pub fn areas(mut self, value: impl IntoIterator<Item = impl Into<crate::StoryArea>>) -> Self {
        self.payload = self.payload.areas(value);
        self
    }
}
impl crate::Request<crate::DeleteStory> {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletestory)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier of the story to delete
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletestory)
    #[must_use = "this returns the modified request"]
    pub fn story_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.story_id(value);
        self
    }
}
impl crate::Request<crate::AnswerWebAppQuery> {
    /// Unique identifier for the query to be answered
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerwebappquery)
    #[must_use = "this returns the modified request"]
    pub fn web_app_query_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.web_app_query_id(value);
        self
    }
    /// A JSON-serialized object describing the message to be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerwebappquery)
    #[must_use = "this returns the modified request"]
    pub fn result(mut self, value: impl Into<crate::InlineQueryResult>) -> Self {
        self.payload = self.payload.result(value);
        self
    }
}
impl crate::Request<crate::SavePreparedInlineMessage> {
    /// Unique identifier of the target user that can use the prepared message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#savepreparedinlinemessage)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// A JSON-serialized object describing the message to be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#savepreparedinlinemessage)
    #[must_use = "this returns the modified request"]
    pub fn result(mut self, value: impl Into<crate::InlineQueryResult>) -> Self {
        self.payload = self.payload.result(value);
        self
    }
    /// Pass _True_ if the message can be sent to private chats with users
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#savepreparedinlinemessage)
    #[must_use = "this returns the modified request"]
    pub fn allow_user_chats(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_user_chats(value);
        self
    }
    /// Pass _True_ if the message can be sent to private chats with bots
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#savepreparedinlinemessage)
    #[must_use = "this returns the modified request"]
    pub fn allow_bot_chats(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_bot_chats(value);
        self
    }
    /// Pass _True_ if the message can be sent to group and supergroup chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#savepreparedinlinemessage)
    #[must_use = "this returns the modified request"]
    pub fn allow_group_chats(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_group_chats(value);
        self
    }
    /// Pass _True_ if the message can be sent to channel chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#savepreparedinlinemessage)
    #[must_use = "this returns the modified request"]
    pub fn allow_channel_chats(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_channel_chats(value);
        self
    }
}
impl crate::Request<crate::SavePreparedKeyboardButton> {
    /// Unique identifier of the target user that can use the button
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#savepreparedkeyboardbutton)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// A JSON-serialized object describing the button to be saved. The button must be of the type _`request_users`_, _`request_chat`_, or _`request_managed_bot`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#savepreparedkeyboardbutton)
    #[must_use = "this returns the modified request"]
    pub fn button(mut self, value: impl Into<crate::KeyboardButton>) -> Self {
        self.payload = self.payload.button(value);
        self
    }
}
impl crate::Request<crate::EditMessageText> {
    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Identifier of the message to edit.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// Required if _`chat_id`_ and _`message_id`_ are not specified. Identifier of the inline message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.inline_message_id(value);
        self
    }
    /// New text of the message, 1-4096 characters after entity parsing; required if _`rich_message`_ isn't specified
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn text(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.text(value);
        self
    }
    /// Mode for parsing entities in the message text. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in message text, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.entities(value);
        self
    }
    /// Link preview generation options for the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn link_preview_options(mut self, value: impl Into<crate::LinkPreviewOptions>) -> Self {
        self.payload = self.payload.link_preview_options(value);
        self
    }
    /// New rich content of the message; required if _text_ isn't specified. Direct upload of new files and explicit upload of files by a URL aren't supported when an inline message is edited.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn rich_message(mut self, value: impl Into<crate::InputRichMessage>) -> Self {
        self.payload = self.payload.rich_message(value);
        self
    }
    /// A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::EditMessageCaption> {
    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Identifier of the message to edit.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// Required if _`chat_id`_ and _`message_id`_ are not specified. Identifier of the inline message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.inline_message_id(value);
        self
    }
    /// New caption of the message, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.caption(value);
        self
    }
    /// Mode for parsing entities in the message caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.caption_entities(value);
        self
    }
    /// Pass _True_ if the caption must be shown above the message media. Supported only for animation, live photo, paid media, photo, video and widget messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.show_caption_above_media(value);
        self
    }
    /// A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::EditMessageMedia> {
    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagemedia)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagemedia)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Identifier of the message to edit.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagemedia)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// Required if _`chat_id`_ and _`message_id`_ are not specified. Identifier of the inline message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagemedia)
    #[must_use = "this returns the modified request"]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.inline_message_id(value);
        self
    }
    /// A JSON-serialized object for the new media content of the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagemedia)
    #[must_use = "this returns the modified request"]
    pub fn media(mut self, value: impl Into<crate::InputMedia>) -> Self {
        self.payload = self.payload.media(value);
        self
    }
    /// A JSON-serialized object for a new [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagemedia)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::EditMessageLiveLocation> {
    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Identifier of the message to edit.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// Required if _`chat_id`_ and _`message_id`_ are not specified. Identifier of the inline message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.inline_message_id(value);
        self
    }
    /// Latitude of new location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn latitude(mut self, value: impl Into<f64>) -> Self {
        self.payload = self.payload.latitude(value);
        self
    }
    /// Longitude of new location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn longitude(mut self, value: impl Into<f64>) -> Self {
        self.payload = self.payload.longitude(value);
        self
    }
    /// New period in seconds during which the location can be updated, starting from the message send date. If `0x7FFFFFFF` is specified, then the location can be updated forever. Otherwise, the new value must not exceed the current _`live_period`_ by more than a day, and the live location expiration date must remain within the next 90 days. If not specified, then _`live_period`_ remains unchanged.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn live_period(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.live_period(value);
        self
    }
    /// The radius of uncertainty for the location, measured in meters; 0-1500
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn horizontal_accuracy(mut self, value: impl Into<f64>) -> Self {
        self.payload = self.payload.horizontal_accuracy(value);
        self
    }
    /// Direction in which the user is moving, in degrees. Must be between 1 and 360 if specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn heading(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.heading(value);
        self
    }
    /// The maximum distance for proximity alerts about approaching another chat member, in meters. Must be between 1 and 100000 if specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn proximity_alert_radius(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.proximity_alert_radius(value);
        self
    }
    /// A JSON-serialized object for a new [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::StopMessageLiveLocation> {
    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stopmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stopmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Identifier of the message with live location to stop.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stopmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// Required if _`chat_id`_ and _`message_id`_ are not specified. Identifier of the inline message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stopmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.inline_message_id(value);
        self
    }
    /// A JSON-serialized object for a new [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stopmessagelivelocation)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::EditMessageChecklist> {
    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagechecklist)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagechecklist)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagechecklist)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// A JSON-serialized object for the new checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagechecklist)
    #[must_use = "this returns the modified request"]
    pub fn checklist(mut self, value: impl Into<crate::InputChecklist>) -> Self {
        self.payload = self.payload.checklist(value);
        self
    }
    /// A JSON-serialized object for the new [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) for the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagechecklist)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::EditMessageWidgetData> {
    /// Required if _`inline_message_id`_ is not specified. Unique identifier for the target chat or username of the target supergroup in the format `@username`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagewidgetdata)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Identifier of the message with the widget.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagewidgetdata)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// Required if _`chat_id`_ and _`message_id`_ are not specified. Identifier of the inline message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagewidgetdata)
    #[must_use = "this returns the modified request"]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.inline_message_id(value);
        self
    }
    /// New public data of the widget, 0-1024 bytes; pass an empty string to remove the public data. If omitted, then the public data isn't changed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagewidgetdata)
    #[must_use = "this returns the modified request"]
    pub fn public_data(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.public_data(value);
        self
    }
    /// New data of the widget, which is specific to the message, 0-1024 bytes; pass an empty string to remove the data. If omitted, then the data isn't changed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagewidgetdata)
    #[must_use = "this returns the modified request"]
    pub fn chat_data(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.chat_data(value);
        self
    }
}
impl crate::Request<crate::EditSharedWidgetData> {
    /// Unique identifier of the shared widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editsharedwidgetdata)
    #[must_use = "this returns the modified request"]
    pub fn widget_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.widget_id(value);
        self
    }
    /// New public data of the widget, 0-1024 bytes; pass an empty string to remove the public data
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editsharedwidgetdata)
    #[must_use = "this returns the modified request"]
    pub fn public_data(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.public_data(value);
        self
    }
    /// The maximum amount of time in seconds that the public data of the widget may be cached client-side; 5-3600. If omitted, then the current value is kept, which is 30 by default.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editsharedwidgetdata)
    #[must_use = "this returns the modified request"]
    pub fn cache_time(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.cache_time(value);
        self
    }
}
impl crate::Request<crate::EditMessageReplyMarkup> {
    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagereplymarkup)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagereplymarkup)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Identifier of the message to edit.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagereplymarkup)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// Required if _`chat_id`_ and _`message_id`_ are not specified. Identifier of the inline message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagereplymarkup)
    #[must_use = "this returns the modified request"]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.inline_message_id(value);
        self
    }
    /// A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagereplymarkup)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::StopPoll> {
    /// Unique identifier of the business connection on behalf of which the message to be edited was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stoppoll)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stoppoll)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Identifier of the original message with the poll
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stoppoll)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// A JSON-serialized object for a new message [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stoppoll)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::EditEphemeralMessageText> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Identifier of the user who received the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn receiver_user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.receiver_user_id(value);
        self
    }
    /// Identifier of the ephemeral message to edit
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.ephemeral_message_id(value);
        self
    }
    /// New text of the message, 1-4096 characters after entity parsing; required if _`rich_message`_ isn't specified
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn text(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.text(value);
        self
    }
    /// Mode for parsing entities in the message text. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in message text, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.entities(value);
        self
    }
    /// New rich content of the message; required if _text_ isn't specified
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn rich_message(mut self, value: impl Into<crate::InputRichMessage>) -> Self {
        self.payload = self.payload.rich_message(value);
        self
    }
    /// Link preview generation options for the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn link_preview_options(mut self, value: impl Into<crate::LinkPreviewOptions>) -> Self {
        self.payload = self.payload.link_preview_options(value);
        self
    }
    /// A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagetext)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::EditEphemeralMessageMedia> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagemedia)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Identifier of the user who received the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagemedia)
    #[must_use = "this returns the modified request"]
    pub fn receiver_user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.receiver_user_id(value);
        self
    }
    /// Identifier of the ephemeral message to edit
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagemedia)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.ephemeral_message_id(value);
        self
    }
    /// A JSON-serialized object for the new media content of the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagemedia)
    #[must_use = "this returns the modified request"]
    pub fn media(mut self, value: impl Into<crate::InputMedia>) -> Self {
        self.payload = self.payload.media(value);
        self
    }
    /// A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagemedia)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::EditEphemeralMessageCaption> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Identifier of the user who received the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn receiver_user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.receiver_user_id(value);
        self
    }
    /// Identifier of the ephemeral message to edit
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.ephemeral_message_id(value);
        self
    }
    /// New caption of the message, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        self.payload = self.payload.caption(value);
        self
    }
    /// Mode for parsing entities in the message caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.payload = self.payload.parse_mode(value);
        self
    }
    /// A JSON-serialized list of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.payload = self.payload.caption_entities(value);
        self
    }
    /// Pass _True_ if the caption must be shown above the message media. Supported only for animation, live photo, photo and video messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.show_caption_above_media(value);
        self
    }
    /// A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagecaption)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::EditEphemeralMessageReplyMarkup> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagereplymarkup)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Identifier of the user who received the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagereplymarkup)
    #[must_use = "this returns the modified request"]
    pub fn receiver_user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.receiver_user_id(value);
        self
    }
    /// Identifier of the ephemeral message to edit
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagereplymarkup)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.ephemeral_message_id(value);
        self
    }
    /// A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagereplymarkup)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::ApproveSuggestedPost> {
    /// Unique identifier for the target direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#approvesuggestedpost)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::ChatId>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Identifier of a suggested post message to approve
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#approvesuggestedpost)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// Point in time (Unix timestamp) when the post is expected to be published; omit if the date has already been specified when the suggested post was created. If specified, then the date must not be more than 2678400 seconds (30 days) in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#approvesuggestedpost)
    #[must_use = "this returns the modified request"]
    pub fn send_date(mut self, value: impl Into<crate::UnixTime>) -> Self {
        self.payload = self.payload.send_date(value);
        self
    }
}
impl crate::Request<crate::DeclineSuggestedPost> {
    /// Unique identifier for the target direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#declinesuggestedpost)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::ChatId>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Identifier of a suggested post message to decline
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#declinesuggestedpost)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// Comment for the creator of the suggested post; 0-128 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#declinesuggestedpost)
    #[must_use = "this returns the modified request"]
    pub fn comment(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.comment(value);
        self
    }
}
impl crate::Request<crate::DeleteMessage> {
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletemessage)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Identifier of the message to delete
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletemessage)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
}
impl crate::Request<crate::DeleteMessages> {
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletemessages)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// A JSON-serialized list of 1-100 identifiers of messages to delete. See [deleteMessage](https://core.telegram.org/bots/api#deletemessage) for limitations on which messages can be deleted.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletemessages)
    #[must_use = "this returns the modified request"]
    pub fn message_ids(mut self, value: impl IntoIterator<Item = impl Into<i64>>) -> Self {
        self.payload = self.payload.message_ids(value);
        self
    }
}
impl crate::Request<crate::DeleteEphemeralMessage> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deleteephemeralmessage)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Identifier of the user who received the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deleteephemeralmessage)
    #[must_use = "this returns the modified request"]
    pub fn receiver_user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.receiver_user_id(value);
        self
    }
    /// Identifier of the ephemeral message to delete
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deleteephemeralmessage)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.ephemeral_message_id(value);
        self
    }
}
impl crate::Request<crate::DeleteMessageReaction> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletemessagereaction)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Identifier of the target message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletemessagereaction)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// Identifier of the user whose reaction will be removed, if the reaction was added by a user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletemessagereaction)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Identifier of the chat whose reaction will be removed, if the reaction was added by a chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletemessagereaction)
    #[must_use = "this returns the modified request"]
    pub fn actor_chat_id(mut self, value: impl Into<crate::ChatId>) -> Self {
        self.payload = self.payload.actor_chat_id(value);
        self
    }
}
impl crate::Request<crate::DeleteAllMessageReactions> {
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deleteallmessagereactions)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Identifier of the user whose reactions will be removed, if the reactions were added by a user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deleteallmessagereactions)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Identifier of the chat whose reactions will be removed, if the reactions were added by a chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deleteallmessagereactions)
    #[must_use = "this returns the modified request"]
    pub fn actor_chat_id(mut self, value: impl Into<crate::ChatId>) -> Self {
        self.payload = self.payload.actor_chat_id(value);
        self
    }
}
impl crate::Request<crate::SendSticker> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`; required unless the message is sent as an ephemeral reply to a callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<crate::EphemeralMessageParameters>,
    ) -> Self {
        self.payload = self.payload.ephemeral_message_parameters(value);
        self
    }
    /// Sticker to send. Pass a `file_id` as String to send a file that exists on the Telegram servers (recommended), pass an HTTP URL as a String for Telegram to get a .WEBP sticker from the Internet, or upload a new .WEBP, .TGS, or .WEBM sticker using multipart/form-data. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files). Video and animated stickers can't be sent via an HTTP URL.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "this returns the modified request"]
    pub fn sticker(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.sticker(value);
        self
    }
    /// Emoji associated with the sticker; only for just uploaded stickers
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "this returns the modified request"]
    pub fn emoji(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.emoji(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendStickerReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::GetStickerSet> {
    /// Name of the sticker set
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getstickerset)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
}
impl crate::Request<crate::GetCustomEmojiStickers> {
    /// A JSON-serialized list of custom emoji identifiers. At most 200 custom emoji identifiers can be specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getcustomemojistickers)
    #[must_use = "this returns the modified request"]
    pub fn custom_emoji_ids(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.payload = self.payload.custom_emoji_ids(value);
        self
    }
}
impl crate::Request<crate::UploadStickerFile> {
    /// User identifier of sticker file owner
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uploadstickerfile)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// A file with the sticker in .WEBP, .PNG, .TGS, or .WEBM format. See [https://core.telegram.org/stickers](https://core.telegram.org/stickers) for technical requirements. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uploadstickerfile)
    #[must_use = "this returns the modified request"]
    pub fn sticker(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.sticker(value);
        self
    }
    /// Format of the sticker, must be one of “static”, “animated”, “video”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uploadstickerfile)
    #[must_use = "this returns the modified request"]
    pub fn sticker_format(mut self, value: impl Into<crate::InputStickerFormat>) -> Self {
        self.payload = self.payload.sticker_format(value);
        self
    }
}
impl crate::Request<crate::CreateNewStickerSet> {
    /// User identifier of created sticker set owner
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createnewstickerset)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Short name of sticker set, to be used in `t.me/addstickers/` `URLs` (e.g., _animals_). Can contain only English letters, digits and underscores. Must begin with a letter, can't contain consecutive underscores and must end in `"_by_<bot_username>"`. `<bot_username>` is case insensitive. 1-64 characters.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createnewstickerset)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
    /// Sticker set title, 1-64 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createnewstickerset)
    #[must_use = "this returns the modified request"]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.title(value);
        self
    }
    /// A JSON-serialized list of 1-50 initial stickers to be added to the sticker set
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createnewstickerset)
    #[must_use = "this returns the modified request"]
    pub fn stickers(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::InputSticker>>,
    ) -> Self {
        self.payload = self.payload.stickers(value);
        self
    }
    /// Type of stickers in the set, pass “regular”, “mask”, or “`custom_emoji`”. By default, a regular sticker set is created.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createnewstickerset)
    #[must_use = "this returns the modified request"]
    pub fn sticker_type(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.sticker_type(value);
        self
    }
    /// Pass _True_ if stickers in the sticker set must be repainted to the color of text when used in messages, the accent color if used as emoji status, white on chat photos, or another appropriate color based on context; for custom emoji sticker sets only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createnewstickerset)
    #[must_use = "this returns the modified request"]
    pub fn needs_repainting(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.needs_repainting(value);
        self
    }
}
impl crate::Request<crate::AddStickerToSet> {
    /// User identifier of sticker set owner
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#addstickertoset)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Sticker set name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#addstickertoset)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
    /// A JSON-serialized object with information about the added sticker. If exactly the same sticker had already been added to the set, then the set isn't changed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#addstickertoset)
    #[must_use = "this returns the modified request"]
    pub fn sticker(mut self, value: impl Into<crate::InputSticker>) -> Self {
        self.payload = self.payload.sticker(value);
        self
    }
}
impl crate::Request<crate::SetStickerPositionInSet> {
    /// File identifier of the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickerpositioninset)
    #[must_use = "this returns the modified request"]
    pub fn sticker(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.sticker(value);
        self
    }
    /// New sticker position in the set, zero-based
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickerpositioninset)
    #[must_use = "this returns the modified request"]
    pub fn position(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.position(value);
        self
    }
}
impl crate::Request<crate::DeleteStickerFromSet> {
    /// File identifier of the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletestickerfromset)
    #[must_use = "this returns the modified request"]
    pub fn sticker(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.sticker(value);
        self
    }
}
impl crate::Request<crate::ReplaceStickerInSet> {
    /// User identifier of the sticker set owner
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replacestickerinset)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Sticker set name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replacestickerinset)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
    /// File identifier of the replaced sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replacestickerinset)
    #[must_use = "this returns the modified request"]
    pub fn old_sticker(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.old_sticker(value);
        self
    }
    /// A JSON-serialized object with information about the added sticker. If exactly the same sticker had already been added to the set, then the set remains unchanged.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replacestickerinset)
    #[must_use = "this returns the modified request"]
    pub fn sticker(mut self, value: impl Into<crate::InputSticker>) -> Self {
        self.payload = self.payload.sticker(value);
        self
    }
}
impl crate::Request<crate::SetStickerEmojiList> {
    /// File identifier of the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickeremojilist)
    #[must_use = "this returns the modified request"]
    pub fn sticker(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.sticker(value);
        self
    }
    /// A JSON-serialized list of 1-20 emoji associated with the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickeremojilist)
    #[must_use = "this returns the modified request"]
    pub fn emoji_list(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.payload = self.payload.emoji_list(value);
        self
    }
}
impl crate::Request<crate::SetStickerKeywords> {
    /// File identifier of the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickerkeywords)
    #[must_use = "this returns the modified request"]
    pub fn sticker(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.sticker(value);
        self
    }
    /// A JSON-serialized list of 0-20 search keywords for the sticker with a total length of up to 64 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickerkeywords)
    #[must_use = "this returns the modified request"]
    pub fn keywords(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.payload = self.payload.keywords(value);
        self
    }
}
impl crate::Request<crate::SetStickerMaskPosition> {
    /// File identifier of the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickermaskposition)
    #[must_use = "this returns the modified request"]
    pub fn sticker(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.sticker(value);
        self
    }
    /// A JSON-serialized object with the position where the mask should be placed on faces. Omit the parameter to remove the mask position.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickermaskposition)
    #[must_use = "this returns the modified request"]
    pub fn mask_position(mut self, value: impl Into<crate::MaskPosition>) -> Self {
        self.payload = self.payload.mask_position(value);
        self
    }
}
impl crate::Request<crate::SetStickerSetTitle> {
    /// Sticker set name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickersettitle)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
    /// Sticker set title, 1-64 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickersettitle)
    #[must_use = "this returns the modified request"]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.title(value);
        self
    }
}
impl crate::Request<crate::SetStickerSetThumbnail> {
    /// Sticker set name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickersetthumbnail)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
    /// User identifier of the sticker set owner
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickersetthumbnail)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// A **.WEBP** or **.PNG** image with the thumbnail, must be up to 128 kilobytes in size and have a width and height of exactly 100px, or a **.TGS** animation with a thumbnail up to 32 kilobytes in size (see [https://core.telegram.org/stickers#animation-requirements](https://core.telegram.org/stickers#animation-requirements) for animated sticker technical requirements), or a **.WEBM** video with the thumbnail up to 32 kilobytes in size; see [https://core.telegram.org/stickers#video-requirements](https://core.telegram.org/stickers#video-requirements) for video sticker technical requirements. Pass a _`file_id`_ as a String to send a file that already exists on the Telegram servers, pass an HTTP URL as a String for Telegram to get a file from the Internet, or upload a new one using multipart/form-data. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files). Animated and video sticker set thumbnails can't be uploaded via HTTP URL. If omitted, then the thumbnail is dropped and the first sticker is used as the thumbnail.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickersetthumbnail)
    #[must_use = "this returns the modified request"]
    pub fn thumbnail(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.payload = self.payload.thumbnail(value);
        self
    }
    /// Format of the thumbnail, must be one of “static” for a **.WEBP** or **.PNG** image, “animated” for a **.TGS** animation, or “video” for a **.WEBM** video
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickersetthumbnail)
    #[must_use = "this returns the modified request"]
    pub fn format(mut self, value: impl Into<crate::InputStickerFormat>) -> Self {
        self.payload = self.payload.format(value);
        self
    }
}
impl crate::Request<crate::SetCustomEmojiStickerSetThumbnail> {
    /// Sticker set name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setcustomemojistickersetthumbnail)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
    /// Custom emoji identifier of a sticker from the sticker set; pass an empty string to drop the thumbnail and use the first sticker as the thumbnail
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setcustomemojistickersetthumbnail)
    #[must_use = "this returns the modified request"]
    pub fn custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.custom_emoji_id(value);
        self
    }
}
impl crate::Request<crate::DeleteStickerSet> {
    /// Sticker set name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletestickerset)
    #[must_use = "this returns the modified request"]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.name(value);
        self
    }
}
impl crate::Request<crate::SendRichMessage> {
    /// Unique identifier of the business connection on behalf of which the message will be sent. The bot can send rich messages on behalf of a business account only if the corresponding user can send rich messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`; required unless the message is sent as an ephemeral reply to a callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the ephemeral message to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "this returns the modified request"]
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<crate::EphemeralMessageParameters>,
    ) -> Self {
        self.payload = self.payload.ephemeral_message_parameters(value);
        self
    }
    /// The message to be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "this returns the modified request"]
    pub fn rich_message(mut self, value: impl Into<crate::InputRichMessage>) -> Self {
        self.payload = self.payload.rich_message(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// Additional interface options. A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards), [custom reply keyboard](https://core.telegram.org/bots/features#keyboards), instructions to remove a reply keyboard or to force a reply from the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::SendRichMessageReplyMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SendRichMessageDraft> {
    /// Unique identifier for the target private chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessagedraft)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::ChatId>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessagedraft)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Unique identifier of the message draft; must be non-zero. Changes to drafts with the same identifier are animated. Otherwise, the draft is replaced without animation.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessagedraft)
    #[must_use = "this returns the modified request"]
    pub fn draft_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.draft_id(value);
        self
    }
    /// The partial message to be streamed. Direct upload of new files and explicit upload of files by a URL aren't supported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessagedraft)
    #[must_use = "this returns the modified request"]
    pub fn rich_message(mut self, value: impl Into<crate::InputRichMessage>) -> Self {
        self.payload = self.payload.rich_message(value);
        self
    }
    /// Pass _True_ to show the user a button to stop further drafts. The bot will receive an [Update](https://core.telegram.org/bots/api#update) “`stopped_message_generation`” if the user presses the button.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessagedraft)
    #[must_use = "this returns the modified request"]
    pub fn can_stop(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.can_stop(value);
        self
    }
    /// Pass _True_ to keep the draft in the chat when the button is pressed. The draft will still disappear after a short time or if the bot sends a message. To fully preserve the partial draft, the bot should send it as a new message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessagedraft)
    #[must_use = "this returns the modified request"]
    pub fn keep_on_stop(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.keep_on_stop(value);
        self
    }
}
impl crate::Request<crate::AnswerInlineQuery> {
    /// Unique identifier for the answered query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerinlinequery)
    #[must_use = "this returns the modified request"]
    pub fn inline_query_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.inline_query_id(value);
        self
    }
    /// A JSON-serialized Array of results for the inline query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerinlinequery)
    #[must_use = "this returns the modified request"]
    pub fn results(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::InlineQueryResult>>,
    ) -> Self {
        self.payload = self.payload.results(value);
        self
    }
    /// The maximum amount of time in seconds that the result of the inline query may be cached on the server. Defaults to 300.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerinlinequery)
    #[must_use = "this returns the modified request"]
    pub fn cache_time(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.cache_time(value);
        self
    }
    /// Pass _True_ if results may be cached on the server side only for the user that sent the query. By default, results may be returned to any user who sends the same query.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerinlinequery)
    #[must_use = "this returns the modified request"]
    pub fn is_personal(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.is_personal(value);
        self
    }
    /// Pass the offset that a client should send in the next query with the same text to receive more results. Pass an empty string if there are no more results or if you don't support pagination. Offset length can't exceed 64 bytes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerinlinequery)
    #[must_use = "this returns the modified request"]
    pub fn next_offset(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.next_offset(value);
        self
    }
    /// A JSON-serialized object describing a button to be shown above inline query results
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerinlinequery)
    #[must_use = "this returns the modified request"]
    pub fn button(mut self, value: impl Into<crate::InlineQueryResultsButton>) -> Self {
        self.payload = self.payload.button(value);
        self
    }
}
impl crate::Request<crate::SendInvoice> {
    /// Unique identifier for the target chat or username of the target bot, supergroup, or channel in the format `@username`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Identifier of the direct messages topic to which the message will be sent; required if the message is sent to a direct messages chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn direct_messages_topic_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.direct_messages_topic_id(value);
        self
    }
    /// Product name, 1-32 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.title(value);
        self
    }
    /// Product description, 1-255 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.description(value);
        self
    }
    /// Bot-defined invoice payload, 1-128 bytes. This will not be displayed to the user; use it for your internal processes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn set_payload(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.payload(value);
        self
    }
    /// Payment provider token, obtained via [@BotFather](https://t.me/botfather). Pass an empty string for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn provider_token(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.provider_token(value);
        self
    }
    /// Three-letter ISO 4217 currency code, see [more on currencies](https://core.telegram.org/bots/payments#supported-currencies). Pass “XTR” for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.currency(value);
        self
    }
    /// Price breakdown, a JSON-serialized list of components (e.g. product price, tax, discount, delivery cost, delivery tax, bonus, etc.). Must contain exactly one item for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn prices(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::LabeledPrice>>,
    ) -> Self {
        self.payload = self.payload.prices(value);
        self
    }
    /// The maximum accepted amount for tips in the _smallest units_ of the currency (integer, **not** float/double). For example, for a maximum tip of `US$ 1.45` pass `max_tip_amount = 145`. See the _exp_ parameter in [currencies.json](https://core.telegram.org/bots/payments/currencies.json); it shows the number of digits past the decimal point for each currency (2 for the majority of currencies). Defaults to 0. Not supported for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn max_tip_amount(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.max_tip_amount(value);
        self
    }
    /// A JSON-serialized Array of suggested amounts of tips in the _smallest units_ of the currency (integer, **not** float/double). At most 4 suggested tip amounts can be specified. The suggested tip amounts must be positive, passed in a strictly increasing order and must not exceed _`max_tip_amount`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn suggested_tip_amounts(
        mut self,
        value: impl IntoIterator<Item = impl Into<i64>>,
    ) -> Self {
        self.payload = self.payload.suggested_tip_amounts(value);
        self
    }
    /// Unique deep-linking parameter. If left empty, **forwarded copies** of the sent message will have a _Pay_ button, allowing multiple users to pay directly from the forwarded message, using the same invoice. If non-empty, forwarded copies of the sent message will have a _URL_ button with a deep link to the bot (instead of a _Pay_ button), with the value used as the start parameter.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn start_parameter(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.start_parameter(value);
        self
    }
    /// JSON-serialized data about the invoice, which will be shared with the payment provider. A detailed description of the required fields should be provided by the payment provider.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn provider_data(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.provider_data(value);
        self
    }
    /// URL of the product photo for the invoice. Can be a photo of the goods or a marketing image for a service. People like it better when they see what they are paying for.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn photo_url(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.photo_url(value);
        self
    }
    /// Photo size in bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn photo_size(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.photo_size(value);
        self
    }
    /// Photo width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn photo_width(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.photo_width(value);
        self
    }
    /// Photo height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn photo_height(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.photo_height(value);
        self
    }
    /// Pass _True_ if you require the user's full name to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn need_name(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.need_name(value);
        self
    }
    /// Pass _True_ if you require the user's phone number to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn need_phone_number(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.need_phone_number(value);
        self
    }
    /// Pass _True_ if you require the user's email address to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn need_email(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.need_email(value);
        self
    }
    /// Pass _True_ if you require the user's shipping address to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn need_shipping_address(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.need_shipping_address(value);
        self
    }
    /// Pass _True_ if the user's phone number should be sent to the provider. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn send_phone_number_to_provider(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.send_phone_number_to_provider(value);
        self
    }
    /// Pass _True_ if the user's email address should be sent to the provider. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn send_email_to_provider(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.send_email_to_provider(value);
        self
    }
    /// Pass _True_ if the final price depends on the shipping method. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn is_flexible(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.is_flexible(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// A JSON-serialized object containing the parameters of the suggested post to send; for direct messages chats only. If the message is sent as a reply to another suggested post, then that suggested post is automatically declined.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn suggested_post_parameters(
        mut self,
        value: impl Into<crate::SuggestedPostParameters>,
    ) -> Self {
        self.payload = self.payload.suggested_post_parameters(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards). If empty, one 'Pay `total price`' button will be shown. If not empty, the first button must be a Pay button.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::CreateInvoiceLink> {
    /// Unique identifier of the business connection on behalf of which the link will be created. For payments in [Telegram Stars](https://t.me/BotNews/90) only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Product name, 1-32 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.title(value);
        self
    }
    /// Product description, 1-255 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.description(value);
        self
    }
    /// Bot-defined invoice payload, 1-128 bytes. This will not be displayed to the user; use it for your internal processes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn set_payload(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.payload(value);
        self
    }
    /// Payment provider token, obtained via [@BotFather](https://t.me/botfather). Pass an empty string for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn provider_token(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.provider_token(value);
        self
    }
    /// Three-letter ISO 4217 currency code, see [more on currencies](https://core.telegram.org/bots/payments#supported-currencies). Pass “XTR” for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.currency(value);
        self
    }
    /// Price breakdown, a JSON-serialized list of components (e.g. product price, tax, discount, delivery cost, delivery tax, bonus, etc.). Must contain exactly one item for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn prices(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::LabeledPrice>>,
    ) -> Self {
        self.payload = self.payload.prices(value);
        self
    }
    /// The number of seconds the subscription will be active for before the next payment. The currency must be set to “XTR” (Telegram Stars) if the parameter is used. Currently, it must always be 2592000 (30 days) if specified. Any number of subscriptions can be active for a given bot at the same time, including multiple concurrent subscriptions from the same user. Subscription price must not exceed 10000 Telegram Stars.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn subscription_period(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.subscription_period(value);
        self
    }
    /// The maximum accepted amount for tips in the _smallest units_ of the currency (integer, **not** float/double). For example, for a maximum tip of `US$ 1.45` pass `max_tip_amount = 145`. See the _exp_ parameter in [currencies.json](https://core.telegram.org/bots/payments/currencies.json); it shows the number of digits past the decimal point for each currency (2 for the majority of currencies). Defaults to 0. Not supported for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn max_tip_amount(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.max_tip_amount(value);
        self
    }
    /// A JSON-serialized Array of suggested amounts of tips in the _smallest units_ of the currency (integer, **not** float/double). At most 4 suggested tip amounts can be specified. The suggested tip amounts must be positive, passed in a strictly increasing order and must not exceed _`max_tip_amount`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn suggested_tip_amounts(
        mut self,
        value: impl IntoIterator<Item = impl Into<i64>>,
    ) -> Self {
        self.payload = self.payload.suggested_tip_amounts(value);
        self
    }
    /// JSON-serialized data about the invoice, which will be shared with the payment provider. A detailed description of the required fields should be provided by the payment provider.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn provider_data(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.provider_data(value);
        self
    }
    /// URL of the product photo for the invoice. Can be a photo of the goods or a marketing image for a service.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn photo_url(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.photo_url(value);
        self
    }
    /// Photo size in bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn photo_size(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.photo_size(value);
        self
    }
    /// Photo width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn photo_width(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.photo_width(value);
        self
    }
    /// Photo height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn photo_height(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.photo_height(value);
        self
    }
    /// Pass _True_ if you require the user's full name to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn need_name(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.need_name(value);
        self
    }
    /// Pass _True_ if you require the user's phone number to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn need_phone_number(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.need_phone_number(value);
        self
    }
    /// Pass _True_ if you require the user's email address to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn need_email(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.need_email(value);
        self
    }
    /// Pass _True_ if you require the user's shipping address to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn need_shipping_address(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.need_shipping_address(value);
        self
    }
    /// Pass _True_ if the user's phone number should be sent to the provider. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn send_phone_number_to_provider(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.send_phone_number_to_provider(value);
        self
    }
    /// Pass _True_ if the user's email address should be sent to the provider. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn send_email_to_provider(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.send_email_to_provider(value);
        self
    }
    /// Pass _True_ if the final price depends on the shipping method. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "this returns the modified request"]
    pub fn is_flexible(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.is_flexible(value);
        self
    }
}
impl crate::Request<crate::AnswerShippingQuery> {
    /// Unique identifier for the query to be answered
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answershippingquery)
    #[must_use = "this returns the modified request"]
    pub fn shipping_query_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.shipping_query_id(value);
        self
    }
    /// Pass _True_ if delivery to the specified address is possible and _False_ if there are any problems (for example, if delivery to the specified address is not possible)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answershippingquery)
    #[must_use = "this returns the modified request"]
    pub fn ok(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.ok(value);
        self
    }
    /// Required if _ok_ is _True_. A JSON-serialized Array of available shipping options.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answershippingquery)
    #[must_use = "this returns the modified request"]
    pub fn shipping_options(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::ShippingOption>>,
    ) -> Self {
        self.payload = self.payload.shipping_options(value);
        self
    }
    /// Required if _ok_ is _False_. Error message in human-readable form that explains why it is impossible to complete the order (e.g. “Sorry, delivery to your desired address is unavailable”). Telegram will display this message to the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answershippingquery)
    #[must_use = "this returns the modified request"]
    pub fn error_message(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.error_message(value);
        self
    }
}
impl crate::Request<crate::AnswerPreCheckoutQuery> {
    /// Unique identifier for the query to be answered
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerprecheckoutquery)
    #[must_use = "this returns the modified request"]
    pub fn pre_checkout_query_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.pre_checkout_query_id(value);
        self
    }
    /// Specify _True_ if everything is alright (goods are available, etc.) and the bot is ready to proceed with the order. Use _False_ if there are any problems.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerprecheckoutquery)
    #[must_use = "this returns the modified request"]
    pub fn ok(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.ok(value);
        self
    }
    /// Required if _ok_ is _False_. Error message in human-readable form that explains the reason for failure to proceed with the checkout (e.g. "Sorry, somebody just bought the last of our amazing black T-shirts while you were busy filling out your payment details. Please choose a different color or garment!"). Telegram will display this message to the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerprecheckoutquery)
    #[must_use = "this returns the modified request"]
    pub fn error_message(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.error_message(value);
        self
    }
}
impl crate::Request<crate::GetMyStarBalance> {}
impl crate::Request<crate::GetStarTransactions> {
    /// Number of transactions to skip in the response
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getstartransactions)
    #[must_use = "this returns the modified request"]
    pub fn offset(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.offset(value);
        self
    }
    /// The maximum number of transactions to be retrieved. Values between 1-100 are accepted. Defaults to 100.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getstartransactions)
    #[must_use = "this returns the modified request"]
    pub fn limit(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.limit(value);
        self
    }
}
impl crate::Request<crate::RefundStarPayment> {
    /// Identifier of the user whose payment will be refunded
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#refundstarpayment)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Telegram payment identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#refundstarpayment)
    #[must_use = "this returns the modified request"]
    pub fn telegram_payment_charge_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.telegram_payment_charge_id(value);
        self
    }
}
impl crate::Request<crate::EditUserStarSubscription> {
    /// Identifier of the user whose subscription will be edited
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#edituserstarsubscription)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Telegram payment identifier for the subscription
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#edituserstarsubscription)
    #[must_use = "this returns the modified request"]
    pub fn telegram_payment_charge_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.telegram_payment_charge_id(value);
        self
    }
    /// Pass _True_ to cancel extension of the user subscription; the subscription must be active up to the end of the current subscription period. Pass _False_ to allow the user to re-enable a subscription that was previously canceled by the bot.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#edituserstarsubscription)
    #[must_use = "this returns the modified request"]
    pub fn is_canceled(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.is_canceled(value);
        self
    }
}
impl crate::Request<crate::SetPassportDataErrors> {
    /// User identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setpassportdataerrors)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// A JSON-serialized Array describing the errors
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setpassportdataerrors)
    #[must_use = "this returns the modified request"]
    pub fn errors(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::PassportElementError>>,
    ) -> Self {
        self.payload = self.payload.errors(value);
        self
    }
}
impl crate::Request<crate::SendGame> {
    /// Unique identifier of the business connection on behalf of which the message will be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgame)
    #[must_use = "this returns the modified request"]
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.business_connection_id(value);
        self
    }
    /// Unique identifier for the target chat or username of the target bot in the format `@username`. Games can't be sent to channel direct messages chats and channel chats.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgame)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Unique identifier for the target message thread (topic) of a forum; for forum supergroups and private chats of bots with forum topic mode enabled only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgame)
    #[must_use = "this returns the modified request"]
    pub fn message_thread_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_thread_id(value);
        self
    }
    /// Short name of the game, serves as the unique identifier for the game. Set up your games via [@BotFather](https://t.me/botfather).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgame)
    #[must_use = "this returns the modified request"]
    pub fn game_short_name(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.game_short_name(value);
        self
    }
    /// Sends the message [silently](https://telegram.org/blog/channels-2-0#silent-messages). Users will receive a notification with no sound.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgame)
    #[must_use = "this returns the modified request"]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_notification(value);
        self
    }
    /// Protects the contents of the sent message from forwarding and saving
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgame)
    #[must_use = "this returns the modified request"]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.protect_content(value);
        self
    }
    /// Pass _True_ to allow up to 1000 messages per second, ignoring [broadcasting limits](https://core.telegram.org/bots/faq#how-can-i-message-all-of-my-bot-39s-subscribers-at-once) for a fee of 0.1 Telegram Stars per message. The relevant Stars will be withdrawn from the bot's balance.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgame)
    #[must_use = "this returns the modified request"]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.allow_paid_broadcast(value);
        self
    }
    /// Unique identifier of the message effect to be added to the message; for private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgame)
    #[must_use = "this returns the modified request"]
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.message_effect_id(value);
        self
    }
    /// Description of the message to reply to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgame)
    #[must_use = "this returns the modified request"]
    pub fn reply_parameters(mut self, value: impl Into<crate::ReplyParameters>) -> Self {
        self.payload = self.payload.reply_parameters(value);
        self
    }
    /// A JSON-serialized object for an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards). If empty, one 'Play `game_title`' button will be shown. If not empty, the first button must launch the game.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgame)
    #[must_use = "this returns the modified request"]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.payload = self.payload.reply_markup(value);
        self
    }
}
impl crate::Request<crate::SetGameScore> {
    /// User identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setgamescore)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// New score, must be non-negative
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setgamescore)
    #[must_use = "this returns the modified request"]
    pub fn score(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.score(value);
        self
    }
    /// Pass _True_ if the high score is allowed to decrease. This can be useful when fixing mistakes or banning cheaters.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setgamescore)
    #[must_use = "this returns the modified request"]
    pub fn force(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.force(value);
        self
    }
    /// Pass _True_ if the game message should not be automatically edited to include the current scoreboard
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setgamescore)
    #[must_use = "this returns the modified request"]
    pub fn disable_edit_message(mut self, value: impl Into<bool>) -> Self {
        self.payload = self.payload.disable_edit_message(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Unique identifier for the target chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setgamescore)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::ChatId>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Identifier of the sent message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setgamescore)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// Required if _`chat_id`_ and _`message_id`_ are not specified. Identifier of the inline message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setgamescore)
    #[must_use = "this returns the modified request"]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.inline_message_id(value);
        self
    }
}
impl crate::Request<crate::GetGameHighScores> {
    /// Target user id
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getgamehighscores)
    #[must_use = "this returns the modified request"]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.payload = self.payload.user_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Unique identifier for the target chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getgamehighscores)
    #[must_use = "this returns the modified request"]
    pub fn chat_id(mut self, value: impl Into<crate::ChatId>) -> Self {
        self.payload = self.payload.chat_id(value);
        self
    }
    /// Required if _`inline_message_id`_ is not specified. Identifier of the sent message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getgamehighscores)
    #[must_use = "this returns the modified request"]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.payload = self.payload.message_id(value);
        self
    }
    /// Required if _`chat_id`_ and _`message_id`_ are not specified. Identifier of the inline message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getgamehighscores)
    #[must_use = "this returns the modified request"]
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.payload = self.payload.inline_message_id(value);
        self
    }
}
impl crate::Request<crate::GetMeFull> {}
