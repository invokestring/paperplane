pub(crate) fn message_event(context: &crate::Context) -> Option<&paperplane_types::Message> {
    match &context.update().kind {
        paperplane_types::UpdateKind::Message(event)
        | paperplane_types::UpdateKind::EditedMessage(event)
        | paperplane_types::UpdateKind::ChannelPost(event)
        | paperplane_types::UpdateKind::EditedChannelPost(event)
        | paperplane_types::UpdateKind::BusinessMessage(event)
        | paperplane_types::UpdateKind::EditedBusinessMessage(event)
        | paperplane_types::UpdateKind::GuestMessage(event) => Some(event.as_ref()),
        _ => None,
    }
}
impl crate::FromContext for Vec<paperplane_types::PhotoSize> {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| {
                    (!message.photo.is_empty())
                        .then_some(&message.photo)
                        .or((!message.new_chat_photo.is_empty()).then_some(&message.new_chat_photo))
                }))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.photo or Message.new_chat_photo",
                }),
            )
        })
    }
}
impl crate::FromContext for Vec<paperplane_types::User> {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| {
                    (!message.new_chat_members.is_empty()).then_some(&message.new_chat_members)
                }))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.new_chat_members",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Animation {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.animation.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.animation",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Audio {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.audio.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.audio",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::BotSubscriptionUpdated {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::Subscription(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "BotSubscriptionUpdated",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::BusinessConnection {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::BusinessConnection(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "BusinessConnection",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::BusinessMessagesDeleted {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::DeletedBusinessMessages(event) => {
                        Some(event.as_ref())
                    }
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "BusinessMessagesDeleted",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::CallbackQuery {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::CallbackQuery(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "CallbackQuery",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ChatBackground {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.chat_background_set.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.chat_background_set",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ChatBoostAdded {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.boost_added.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.boost_added",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ChatBoostRemoved {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::RemovedChatBoost(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "ChatBoostRemoved",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ChatBoostUpdated {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::ChatBoost(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "ChatBoostUpdated",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ChatJoinRequest {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::ChatJoinRequest(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "ChatJoinRequest",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ChatMemberUpdated {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::MyChatMember(event)
                    | paperplane_types::UpdateKind::ChatMember(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "ChatMemberUpdated",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ChatOwnerChanged {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.chat_owner_changed.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.chat_owner_changed",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ChatOwnerLeft {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.chat_owner_left.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.chat_owner_left",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ChatShared {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.chat_shared.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.chat_shared",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Checklist {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.checklist.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.checklist",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ChecklistTasksAdded {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context)
                    .and_then(|message| message.checklist_tasks_added.as_deref()))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.checklist_tasks_added",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ChecklistTasksDone {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context)
                    .and_then(|message| message.checklist_tasks_done.as_deref()))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.checklist_tasks_done",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ChosenInlineResult {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::ChosenInlineResult(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "ChosenInlineResult",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::CommunityChatAdded {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.community_chat_added.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.community_chat_added",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::CommunityChatJoined {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.community_chat_joined.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.community_chat_joined",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::CommunityChatRemoved {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context)
                    .and_then(|message| message.community_chat_removed.as_ref()))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.community_chat_removed",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Contact {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.contact.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.contact",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Dice {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.dice.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.dice",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::DirectMessagePriceChanged {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context)
                    .and_then(|message| message.direct_message_price_changed.as_ref()))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.direct_message_price_changed",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Document {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.document.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.document",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ForumTopicClosed {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.forum_topic_closed.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.forum_topic_closed",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ForumTopicCreated {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.forum_topic_created.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.forum_topic_created",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ForumTopicEdited {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.forum_topic_edited.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.forum_topic_edited",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ForumTopicReopened {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.forum_topic_reopened.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.forum_topic_reopened",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Game {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.game.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.game",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::GeneralForumTopicHidden {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context)
                    .and_then(|message| message.general_forum_topic_hidden.as_ref()))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.general_forum_topic_hidden",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::GeneralForumTopicUnhidden {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context)
                    .and_then(|message| message.general_forum_topic_unhidden.as_ref()))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.general_forum_topic_unhidden",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::GiftInfo {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| {
                    message.gift.as_ref().or(message.gift_upgrade_sent.as_ref())
                }))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.gift or Message.gift_upgrade_sent",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Giveaway {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.giveaway.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.giveaway",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::GiveawayCompleted {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.giveaway_completed.as_deref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.giveaway_completed",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::GiveawayCreated {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.giveaway_created.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.giveaway_created",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::GiveawayWinners {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.giveaway_winners.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.giveaway_winners",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::InlineQuery {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::InlineQuery(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "InlineQuery",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Invoice {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.invoice.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.invoice",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::LivePhoto {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.live_photo.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.live_photo",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Location {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.location.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.location",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ManagedBotCreated {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.managed_bot_created.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.managed_bot_created",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ManagedBotUpdated {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::ManagedBot(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "ManagedBotUpdated",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::MaybeInaccessibleMessage {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.pinned_message.as_deref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.pinned_message",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Message {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context))
                    .cloned()
                    .ok_or(crate::Rejection::MissingEvent { event: "Message" }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::MessageAutoDeleteTimerChanged {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context)
                    .and_then(|message| message.message_auto_delete_timer_changed.as_ref()))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.message_auto_delete_timer_changed",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::MessageGenerationStopped {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::StoppedMessageGeneration(event) => {
                        Some(event.as_ref())
                    }
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "MessageGenerationStopped",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::MessageReactionCountUpdated {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::MessageReactionCount(event) => {
                        Some(event.as_ref())
                    }
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "MessageReactionCountUpdated",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::MessageReactionUpdated {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::MessageReaction(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "MessageReactionUpdated",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::PaidMediaInfo {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.paid_media.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.paid_media",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::PaidMediaPurchased {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::PurchasedPaidMedia(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "PaidMediaPurchased",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::PaidMessagePriceChanged {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context)
                    .and_then(|message| message.paid_message_price_changed.as_ref()))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.paid_message_price_changed",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::PaidMessagesWaived {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.paid_messages_waived.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.paid_messages_waived",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::PassportData {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.passport_data.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.passport_data",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Poll {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                ((match &context.update().kind {
                    paperplane_types::UpdateKind::Poll(event) => Some(event.as_ref()),
                    _ => None,
                })
                .or_else(|| message_event(context).and_then(|message| message.poll.as_ref())))
                .cloned()
                .ok_or(crate::Rejection::MissingEvent { event: "Poll" }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::PollAnswer {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::PollAnswer(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "PollAnswer",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::PollOptionAdded {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.poll_option_added.as_deref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.poll_option_added",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::PollOptionDeleted {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.poll_option_deleted.as_deref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.poll_option_deleted",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::PreCheckoutQuery {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::PreCheckoutQuery(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "PreCheckoutQuery",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ProximityAlertTriggered {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context)
                    .and_then(|message| message.proximity_alert_triggered.as_ref()))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.proximity_alert_triggered",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::RefundedPayment {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.refunded_payment.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.refunded_payment",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::RichMessage {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.rich_message.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.rich_message",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::SharedWidgetQuery {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::SharedWidgetQuery(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "SharedWidgetQuery",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::ShippingQuery {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::ShippingQuery(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "ShippingQuery",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Sticker {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.sticker.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.sticker",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Story {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.story.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.story",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::SuccessfulPayment {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.successful_payment.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.successful_payment",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::SuggestedPostApprovalFailed {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context)
                    .and_then(|message| message.suggested_post_approval_failed.as_deref()))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.suggested_post_approval_failed",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::SuggestedPostApproved {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context)
                    .and_then(|message| message.suggested_post_approved.as_deref()))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.suggested_post_approved",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::SuggestedPostDeclined {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context)
                    .and_then(|message| message.suggested_post_declined.as_deref()))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.suggested_post_declined",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::SuggestedPostPaid {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.suggested_post_paid.as_deref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.suggested_post_paid",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::SuggestedPostRefunded {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context)
                    .and_then(|message| message.suggested_post_refunded.as_deref()))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.suggested_post_refunded",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::TonWalletTransfer {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.ton_wallet_transfer.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.ton_wallet_transfer",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::UniqueGiftInfo {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.unique_gift.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.unique_gift",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::UsersShared {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.users_shared.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.users_shared",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Venue {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.venue.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.venue",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Video {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.video.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.video",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::VideoChatEnded {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.video_chat_ended.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.video_chat_ended",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::VideoChatParticipantsInvited {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context)
                    .and_then(|message| message.video_chat_participants_invited.as_ref()))
                .cloned()
                .ok_or(crate::Rejection::MissingField {
                    field: "Message.video_chat_participants_invited",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::VideoChatScheduled {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.video_chat_scheduled.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.video_chat_scheduled",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::VideoChatStarted {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.video_chat_started.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.video_chat_started",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::VideoNote {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.video_note.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.video_note",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Voice {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.voice.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.voice",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::WebAppData {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.web_app_data.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.web_app_data",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::Widget {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.widget.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.widget",
                    }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::WidgetQuery {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (match &context.update().kind {
                    paperplane_types::UpdateKind::WidgetQuery(event) => Some(event.as_ref()),
                    _ => None,
                })
                .cloned()
                .ok_or(crate::Rejection::MissingEvent {
                    event: "WidgetQuery",
                }),
            )
        })
    }
}
impl crate::FromContext for paperplane_types::WriteAccessAllowed {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                (message_event(context).and_then(|message| message.write_access_allowed.as_ref()))
                    .cloned()
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.write_access_allowed",
                    }),
            )
        })
    }
}
fn boost_source_user(value: &paperplane_types::ChatBoostSource) -> Option<&paperplane_types::User> {
    match value {
        paperplane_types::ChatBoostSource::Premium(value) => Some(&value.user),
        paperplane_types::ChatBoostSource::GiftCode(value) => Some(&value.user),
        paperplane_types::ChatBoostSource::Giveaway(value) => value.user.as_ref(),
        _ => None,
    }
}
fn message_chat(
    value: &paperplane_types::MaybeInaccessibleMessage,
) -> Option<&paperplane_types::Chat> {
    match value {
        paperplane_types::MaybeInaccessibleMessage::Message(value) => Some(&value.chat),
        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => Some(&value.chat),
        _ => None,
    }
}
pub(crate) fn user_event(context: &crate::Context) -> Option<&paperplane_types::User> {
    match &context.update().kind {
        paperplane_types::UpdateKind::Subscription(event) => Some(&event.user),
        paperplane_types::UpdateKind::BusinessConnection(event) => Some(&event.user),
        paperplane_types::UpdateKind::CallbackQuery(event) => Some(&event.from),
        paperplane_types::UpdateKind::RemovedChatBoost(event) => boost_source_user(&event.source),
        paperplane_types::UpdateKind::ChatBoost(event) => boost_source_user(&event.boost.source),
        paperplane_types::UpdateKind::ChatJoinRequest(event) => Some(&event.from),
        paperplane_types::UpdateKind::MyChatMember(event)
        | paperplane_types::UpdateKind::ChatMember(event) => Some(&event.from),
        paperplane_types::UpdateKind::ChosenInlineResult(event) => Some(&event.from),
        paperplane_types::UpdateKind::InlineQuery(event) => Some(&event.from),
        paperplane_types::UpdateKind::ManagedBot(event) => Some(&event.user),
        paperplane_types::UpdateKind::Message(event)
        | paperplane_types::UpdateKind::EditedMessage(event)
        | paperplane_types::UpdateKind::ChannelPost(event)
        | paperplane_types::UpdateKind::EditedChannelPost(event)
        | paperplane_types::UpdateKind::BusinessMessage(event)
        | paperplane_types::UpdateKind::EditedBusinessMessage(event)
        | paperplane_types::UpdateKind::GuestMessage(event) => event.from.as_ref(),
        paperplane_types::UpdateKind::MessageReaction(event) => event.user.as_ref(),
        paperplane_types::UpdateKind::PurchasedPaidMedia(event) => Some(&event.from),
        paperplane_types::UpdateKind::PollAnswer(event) => event.user.as_ref(),
        paperplane_types::UpdateKind::PreCheckoutQuery(event) => Some(&event.from),
        paperplane_types::UpdateKind::SharedWidgetQuery(event) => Some(&event.from),
        paperplane_types::UpdateKind::ShippingQuery(event) => Some(&event.from),
        paperplane_types::UpdateKind::WidgetQuery(event) => Some(&event.from),
        _ => None,
    }
}
impl crate::FromContext for paperplane_types::User {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                user_event(context)
                    .cloned()
                    .ok_or(crate::Rejection::MissingField { field: "sender" }),
            )
        })
    }
}
pub(crate) fn chat_event(context: &crate::Context) -> Option<&paperplane_types::Chat> {
    match &context.update().kind {
        paperplane_types::UpdateKind::DeletedBusinessMessages(event) => Some(&event.chat),
        paperplane_types::UpdateKind::CallbackQuery(event) => {
            event.message.as_ref().and_then(message_chat)
        }
        paperplane_types::UpdateKind::RemovedChatBoost(event) => Some(&event.chat),
        paperplane_types::UpdateKind::ChatBoost(event) => Some(&event.chat),
        paperplane_types::UpdateKind::ChatJoinRequest(event) => Some(&event.chat),
        paperplane_types::UpdateKind::MyChatMember(event)
        | paperplane_types::UpdateKind::ChatMember(event) => Some(&event.chat),
        paperplane_types::UpdateKind::Message(event)
        | paperplane_types::UpdateKind::EditedMessage(event)
        | paperplane_types::UpdateKind::ChannelPost(event)
        | paperplane_types::UpdateKind::EditedChannelPost(event)
        | paperplane_types::UpdateKind::BusinessMessage(event)
        | paperplane_types::UpdateKind::EditedBusinessMessage(event)
        | paperplane_types::UpdateKind::GuestMessage(event) => Some(&event.chat),
        paperplane_types::UpdateKind::StoppedMessageGeneration(event) => Some(&event.chat),
        paperplane_types::UpdateKind::MessageReactionCount(event) => Some(&event.chat),
        paperplane_types::UpdateKind::MessageReaction(event) => Some(&event.chat),
        paperplane_types::UpdateKind::WidgetQuery(event) => event.chat.as_ref(),
        _ => None,
    }
}
impl crate::FromContext for paperplane_types::Chat {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                chat_event(context)
                    .cloned()
                    .ok_or(crate::Rejection::MissingField { field: "chat" }),
            )
        })
    }
}
impl crate::FromContext for crate::Text {
    fn from_context(
        context: &crate::Context,
    ) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
        std::future::poll_fn(move |_| {
            std::task::Poll::Ready(
                message_event(context)
                    .and_then(|message| message.text.as_ref())
                    .cloned()
                    .map(Self)
                    .ok_or(crate::Rejection::MissingField {
                        field: "Message.text",
                    }),
            )
        })
    }
}
