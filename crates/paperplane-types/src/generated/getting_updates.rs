/// This [object](https://core.telegram.org/bots/api#available-types) represents an incoming update.
/// At most **one** of the optional fields can be present in any given update.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#update)
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Update {
    /// The update's unique identifier. Update identifiers start from a certain positive number and increase sequentially. This identifier becomes especially handy if you're using [webhooks](https://core.telegram.org/bots/api#setwebhook), since it allows you to ignore repeated updates or to restore the correct update sequence, should they get out of order. If there are no new updates for at least a week, then the identifier of the next update will be chosen randomly instead of sequentially.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    pub update_id: i64,
    pub kind: crate::UpdateKind,
}
impl Update {
    /// This [object](https://core.telegram.org/bots/api#available-types) represents an incoming update.
    /// At most **one** of the optional fields can be present in any given update.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[must_use]
    pub fn new(update_id: impl Into<i64>, kind: impl Into<crate::UpdateKind>) -> Self {
        Self {
            update_id: update_id.into(),
            kind: kind.into(),
        }
    }
}
impl serde::Serialize for Update {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut value = serde_json::to_value(&self.kind).map_err(serde::ser::Error::custom)?;
        let object = value.as_object_mut().ok_or_else(|| {
            serde::ser::Error::custom("UpdateKind must serialize to a JSON object")
        })?;
        object.insert("update_id".into(), serde_json::Value::from(self.update_id));
        serde::Serialize::serialize(&value, serializer)
    }
}
impl<'de> serde::Deserialize<'de> for Update {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(serde::Deserialize)]
        #[serde(transparent)]
        struct Key<'a>(#[serde(borrow)] std::borrow::Cow<'a, str>);
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = Update;
            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a Telegram update")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<Update, A::Error> {
                let mut id = None;
                let mut first = None;
                let mut extra = serde_json::Map::new();
                while let Some(Key(key)) = map.next_key::<Key<'de>>()? {
                    let value = map.next_value::<serde_json::Value>()?;
                    if key == "update_id" {
                        id = value.as_i64();
                    } else if first.as_ref().is_none_or(|(name, _)| name == &key) {
                        first = Some((key, value));
                    } else {
                        extra.insert(key.into_owned(), value);
                    }
                }
                let update_id = id.ok_or_else(|| {
                    serde::de::Error::custom("Update.update_id must be an i64 integer")
                })?;
                if let Some((key, value)) = first {
                    if extra.is_empty() && crate::UpdateKind::is_known_key(&key) {
                        let kind = crate::UpdateKind::decode(&key, value)
                            .map_err(serde::de::Error::custom)?;
                        return Ok(Update { update_id, kind });
                    }
                    extra.insert(key.into_owned(), value);
                }
                extra.insert("update_id".into(), update_id.into());
                let kind = crate::UpdateKind::from_value(serde_json::Value::Object(extra))
                    .map_err(serde::de::Error::custom)?;
                Ok(Update { update_id, kind })
            }
        }
        deserializer.deserialize_map(Visitor)
    }
}
/// This [object](https://core.telegram.org/bots/api#available-types) represents an incoming update.
/// At most **one** of the optional fields can be present in any given update.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#update)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[non_exhaustive]
pub enum UpdateKind {
    /// _Optional_. New incoming message of any kind - text, photo, sticker, etc.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "message")]
    Message(Box<crate::Message>),
    /// _Optional_. New version of a message that is known to the bot and was edited. This update may at times be triggered by changes to message fields that are either unavailable or not actively used by your bot.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "edited_message")]
    EditedMessage(Box<crate::Message>),
    /// _Optional_. New incoming channel post of any kind - text, photo, sticker, etc.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "channel_post")]
    ChannelPost(Box<crate::Message>),
    /// _Optional_. New version of a channel post that is known to the bot and was edited. This update may at times be triggered by changes to message fields that are either unavailable or not actively used by your bot.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "edited_channel_post")]
    EditedChannelPost(Box<crate::Message>),
    /// _Optional_. The bot was connected to or disconnected from a business account, or a user edited an existing connection with the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "business_connection")]
    BusinessConnection(Box<crate::BusinessConnection>),
    /// _Optional_. New message from a connected business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "business_message")]
    BusinessMessage(Box<crate::Message>),
    /// _Optional_. New version of a message from a connected business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "edited_business_message")]
    EditedBusinessMessage(Box<crate::Message>),
    /// _Optional_. Messages were deleted from a connected business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "deleted_business_messages")]
    DeletedBusinessMessages(Box<crate::BusinessMessagesDeleted>),
    /// _Optional_. New guest message. The bot can use the field _Message.`guest_query_id`_ and the method [answerGuestQuery](https://core.telegram.org/bots/api#answerguestquery) to send a message in response.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "guest_message")]
    GuestMessage(Box<crate::Message>),
    /// _Optional_. A reaction to a message was changed by a user. The bot must be an administrator in the chat and must explicitly specify `"message_reaction"` in the list of _`allowed_updates`_ to receive these updates. The update isn't received for reactions set by bots.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "message_reaction")]
    MessageReaction(Box<crate::MessageReactionUpdated>),
    /// _Optional_. Reactions to a message with anonymous reactions were changed. The bot must be an administrator in the chat and must explicitly specify `"message_reaction_count"` in the list of _`allowed_updates`_ to receive these updates. The updates are grouped and can be sent with a delay of up to a few minutes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "message_reaction_count")]
    MessageReactionCount(Box<crate::MessageReactionCountUpdated>),
    /// _Optional_. New incoming [inline](https://core.telegram.org/bots/api#inline-mode) query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "inline_query")]
    InlineQuery(Box<crate::InlineQuery>),
    /// _Optional_. The result of an [inline](https://core.telegram.org/bots/api#inline-mode) query that was chosen by a user and sent to their chat partner. Please see our documentation on the [feedback collecting](https://core.telegram.org/bots/inline#collecting-feedback) for details on how to enable these updates for your bot. The updates can also be enabled using the parameter _`inline_feedback_share_denominator`_ of the method [setMySettings](https://core.telegram.org/bots/api#setmysettings).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "chosen_inline_result")]
    ChosenInlineResult(Box<crate::ChosenInlineResult>),
    /// _Optional_. New incoming callback query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "callback_query")]
    CallbackQuery(Box<crate::CallbackQuery>),
    /// _Optional_. New incoming query from a widget in a message sent by the bot or via the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "widget_query")]
    WidgetQuery(Box<crate::WidgetQuery>),
    /// _Optional_. New incoming query from a forwarded message with a shared widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "shared_widget_query")]
    SharedWidgetQuery(Box<crate::SharedWidgetQuery>),
    /// _Optional_. New incoming shipping query. Only for invoices with flexible price.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "shipping_query")]
    ShippingQuery(Box<crate::ShippingQuery>),
    /// _Optional_. New incoming pre-checkout query. Contains full information about checkout.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "pre_checkout_query")]
    PreCheckoutQuery(Box<crate::PreCheckoutQuery>),
    /// _Optional_. A user purchased paid media with a non-empty payload sent by the bot in a non-channel chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "purchased_paid_media")]
    PurchasedPaidMedia(Box<crate::PaidMediaPurchased>),
    /// _Optional_. New poll state. Bots receive only updates about manually stopped polls and polls which are sent by the bot.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "poll")]
    Poll(Box<crate::Poll>),
    /// _Optional_. A user changed their answer in a non-anonymous poll. Bots receive new votes only in polls that were sent by the bot itself.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "poll_answer")]
    PollAnswer(Box<crate::PollAnswer>),
    /// _Optional_. The bot's chat member status was updated in a chat. For private chats, this update is received only when the bot is blocked or unblocked by the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "my_chat_member")]
    MyChatMember(Box<crate::ChatMemberUpdated>),
    /// _Optional_. A chat member's status was updated in a chat. The bot must be an administrator in the chat and must explicitly specify `"chat_member"` in the list of _`allowed_updates`_ to receive these updates.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "chat_member")]
    ChatMember(Box<crate::ChatMemberUpdated>),
    /// _Optional_. A request to join the chat has been sent. The bot must have the _`can_invite_users`_ administrator right in the chat to receive these updates.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "chat_join_request")]
    ChatJoinRequest(Box<crate::ChatJoinRequest>),
    /// _Optional_. A chat boost was added or changed. The bot must be an administrator in the chat to receive these updates.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "chat_boost")]
    ChatBoost(Box<crate::ChatBoostUpdated>),
    /// _Optional_. A boost was removed from a chat. The bot must be an administrator in the chat to receive these updates.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "removed_chat_boost")]
    RemovedChatBoost(Box<crate::ChatBoostRemoved>),
    /// _Optional_. A new bot was created to be managed by the bot, or the token or owner of a managed bot was changed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "managed_bot")]
    ManagedBot(Box<crate::ManagedBotUpdated>),
    /// _Optional_. User payment subscription has changed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "subscription")]
    Subscription(Box<crate::BotSubscriptionUpdated>),
    /// _Optional_. A user asked the bot to stop the generation of a message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#update)
    #[serde(rename = "stopped_message_generation")]
    StoppedMessageGeneration(Box<crate::MessageGenerationStopped>),
    #[serde(untagged)]
    Unknown(serde_json::Value),
}
impl UpdateKind {
    fn is_known_key(key: &str) -> bool {
        matches!(
            key,
            "message"
                | "edited_message"
                | "channel_post"
                | "edited_channel_post"
                | "business_connection"
                | "business_message"
                | "edited_business_message"
                | "deleted_business_messages"
                | "guest_message"
                | "message_reaction"
                | "message_reaction_count"
                | "inline_query"
                | "chosen_inline_result"
                | "callback_query"
                | "widget_query"
                | "shared_widget_query"
                | "shipping_query"
                | "pre_checkout_query"
                | "purchased_paid_media"
                | "poll"
                | "poll_answer"
                | "my_chat_member"
                | "chat_member"
                | "chat_join_request"
                | "chat_boost"
                | "removed_chat_boost"
                | "managed_bot"
                | "subscription"
                | "stopped_message_generation"
        )
    }
    fn from_value(mut value: serde_json::Value) -> Result<Self, serde_json::Error> {
        let Some(object) = value.as_object_mut() else {
            return Ok(Self::Unknown(value));
        };
        let mut matching = object.iter_mut().filter(|(key, _)| Self::is_known_key(key));
        let Some((key, payload)) = matching.next() else {
            return Ok(Self::Unknown(value));
        };
        if matching.next().is_some() {
            return Ok(Self::Unknown(value));
        }
        Self::decode(key, payload.take())
    }
    fn decode(key: &str, payload: serde_json::Value) -> Result<Self, serde_json::Error> {
        match key {
            "message" => crate::Message::deserialize_boxed(payload).map(Self::Message),
            "edited_message" => crate::Message::deserialize_boxed(payload).map(Self::EditedMessage),
            "channel_post" => crate::Message::deserialize_boxed(payload).map(Self::ChannelPost),
            "edited_channel_post" => {
                crate::Message::deserialize_boxed(payload).map(Self::EditedChannelPost)
            }
            "business_connection" => serde_json::from_value(payload).map(Self::BusinessConnection),
            "business_message" => {
                crate::Message::deserialize_boxed(payload).map(Self::BusinessMessage)
            }
            "edited_business_message" => {
                crate::Message::deserialize_boxed(payload).map(Self::EditedBusinessMessage)
            }
            "deleted_business_messages" => {
                serde_json::from_value(payload).map(Self::DeletedBusinessMessages)
            }
            "guest_message" => crate::Message::deserialize_boxed(payload).map(Self::GuestMessage),
            "message_reaction" => serde_json::from_value(payload).map(Self::MessageReaction),
            "message_reaction_count" => {
                serde_json::from_value(payload).map(Self::MessageReactionCount)
            }
            "inline_query" => serde_json::from_value(payload).map(Self::InlineQuery),
            "chosen_inline_result" => serde_json::from_value(payload).map(Self::ChosenInlineResult),
            "callback_query" => serde_json::from_value(payload).map(Self::CallbackQuery),
            "widget_query" => serde_json::from_value(payload).map(Self::WidgetQuery),
            "shared_widget_query" => serde_json::from_value(payload).map(Self::SharedWidgetQuery),
            "shipping_query" => serde_json::from_value(payload).map(Self::ShippingQuery),
            "pre_checkout_query" => serde_json::from_value(payload).map(Self::PreCheckoutQuery),
            "purchased_paid_media" => serde_json::from_value(payload).map(Self::PurchasedPaidMedia),
            "poll" => serde_json::from_value(payload).map(Self::Poll),
            "poll_answer" => serde_json::from_value(payload).map(Self::PollAnswer),
            "my_chat_member" => serde_json::from_value(payload).map(Self::MyChatMember),
            "chat_member" => serde_json::from_value(payload).map(Self::ChatMember),
            "chat_join_request" => serde_json::from_value(payload).map(Self::ChatJoinRequest),
            "chat_boost" => serde_json::from_value(payload).map(Self::ChatBoost),
            "removed_chat_boost" => serde_json::from_value(payload).map(Self::RemovedChatBoost),
            "managed_bot" => serde_json::from_value(payload).map(Self::ManagedBot),
            "subscription" => serde_json::from_value(payload).map(Self::Subscription),
            "stopped_message_generation" => {
                serde_json::from_value(payload).map(Self::StoppedMessageGeneration)
            }
            _ => unreachable!("only known update keys are decoded"),
        }
    }
}
impl<'de> serde::Deserialize<'de> for UpdateKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
/// Describes the current status of a webhook.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#webhookinfo)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct WebhookInfo {
    /// Webhook URL, may be empty if webhook is not set up
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#webhookinfo)
    pub url: String,
    /// _True_, if a custom certificate was provided for webhook certificate checks
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#webhookinfo)
    pub has_custom_certificate: bool,
    /// Number of updates awaiting delivery
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#webhookinfo)
    pub pending_update_count: i64,
    /// _Optional_. Currently used webhook IP address
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#webhookinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// _Optional_. Unix time for the most recent error that happened when trying to deliver an update via webhook
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#webhookinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error_date: Option<crate::UnixTime>,
    /// _Optional_. Error message in human-readable format for the most recent error that happened when trying to deliver an update via webhook
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#webhookinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error_message: Option<String>,
    /// _Optional_. Unix time of the most recent error that happened when trying to synchronize available updates with Telegram datacenters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#webhookinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_synchronization_error_date: Option<crate::UnixTime>,
    /// _Optional_. The maximum allowed number of simultaneous HTTPS connections to the webhook for update delivery
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#webhookinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_connections: Option<i64>,
    /// _Optional_. A list of update types the bot is subscribed to. Defaults to all update types except _`chat_member`_, _`message_reaction`_, and _`message_reaction_count`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#webhookinfo)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_updates: Vec<String>,
}
