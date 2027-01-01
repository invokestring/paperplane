use std::collections::BTreeSet;
use std::future::Future;
use std::ops::BitOr;
use std::task::Poll;

use paperplane_types::{
    CallbackQuery, ChatId, ChatMember, ChatMemberUpdated, ChatType, ContentType, Message,
    MessageEntityType, UpdateKind, UserId,
};

use super::{Filter, FilterExpr, FilterResult};
use crate::Context;
use crate::generated::{chat_event, user_event};

#[derive(Debug, Clone)]
enum MessagePredicate {
    Text,
    TextEq(String),
    StartsWith(String),
    Contains(String),
    Content(ContentType),
    Forwarded,
    Reply,
    Entity(MessageEntityType),
    SuccessfulPayment,
    Ephemeral,
    Guest,
}

#[derive(Debug, Clone)]
pub struct MessageFilter {
    predicate: MessagePredicate,
}

impl MessageFilter {
    pub(super) fn exact_text(&self) -> Option<&str> {
        match &self.predicate {
            MessagePredicate::TextEq(text) => Some(text),
            _ => None,
        }
    }
}

impl Filter<Message> for MessageFilter {
    fn check(
        &self,
        event: &Message,
        context: &Context,
    ) -> impl Future<Output = FilterResult> + Send {
        std::future::poll_fn(move |_| {
            let matched = match &self.predicate {
                MessagePredicate::Text => event.text.is_some(),
                MessagePredicate::TextEq(expected) => event.text.as_ref() == Some(expected),
                MessagePredicate::StartsWith(prefix) => event
                    .text
                    .as_ref()
                    .is_some_and(|text| text.starts_with(prefix)),
                MessagePredicate::Contains(part) => {
                    event.text.as_ref().is_some_and(|text| text.contains(part))
                }
                MessagePredicate::Content(kind) => event.content_type() == *kind,
                MessagePredicate::Forwarded => {
                    event.forward_origin.is_some() || event.is_automatic_forward
                }
                MessagePredicate::Reply => {
                    event.reply_to_message.is_some()
                        || event.external_reply.is_some()
                        || event.quote.is_some()
                        || event.reply_to_story.is_some()
                        || event.reply_to_checklist_task_id.is_some()
                        || event.reply_to_poll_option_id.is_some()
                }
                MessagePredicate::Entity(kind) => event
                    .entities
                    .iter()
                    .chain(&event.caption_entities)
                    .any(|entity| entity.kind == *kind),
                MessagePredicate::SuccessfulPayment => event.successful_payment.is_some(),
                MessagePredicate::Ephemeral => event.ephemeral_message_id.is_some(),
                MessagePredicate::Guest => {
                    matches!(context.update().kind, UpdateKind::GuestMessage(_))
                        || event
                            .guest_query_id
                            .as_ref()
                            .is_some_and(|id| !id.is_empty())
                }
            };
            Poll::Ready(Ok(matched.into()))
        })
    }
}

pub fn text() -> FilterExpr<MessageFilter> {
    FilterExpr::new(MessageFilter {
        predicate: MessagePredicate::Text,
    })
}

pub fn text_eq(expected: impl Into<String>) -> FilterExpr<MessageFilter> {
    FilterExpr::new(MessageFilter {
        predicate: MessagePredicate::TextEq(expected.into()),
    })
}

pub fn starts_with(prefix: impl Into<String>) -> FilterExpr<MessageFilter> {
    FilterExpr::new(MessageFilter {
        predicate: MessagePredicate::StartsWith(prefix.into()),
    })
}

pub fn contains(part: impl Into<String>) -> FilterExpr<MessageFilter> {
    FilterExpr::new(MessageFilter {
        predicate: MessagePredicate::Contains(part.into()),
    })
}

pub fn content(kind: ContentType) -> FilterExpr<MessageFilter> {
    FilterExpr::new(MessageFilter {
        predicate: MessagePredicate::Content(kind),
    })
}

pub fn forwarded() -> FilterExpr<MessageFilter> {
    FilterExpr::new(MessageFilter {
        predicate: MessagePredicate::Forwarded,
    })
}

pub fn is_reply() -> FilterExpr<MessageFilter> {
    FilterExpr::new(MessageFilter {
        predicate: MessagePredicate::Reply,
    })
}

pub fn has_entity(kind: MessageEntityType) -> FilterExpr<MessageFilter> {
    FilterExpr::new(MessageFilter {
        predicate: MessagePredicate::Entity(kind),
    })
}

pub fn successful_payment() -> FilterExpr<MessageFilter> {
    FilterExpr::new(MessageFilter {
        predicate: MessagePredicate::SuccessfulPayment,
    })
}

pub fn ephemeral() -> FilterExpr<MessageFilter> {
    FilterExpr::new(MessageFilter {
        predicate: MessagePredicate::Ephemeral,
    })
}

pub fn guest() -> FilterExpr<MessageFilter> {
    FilterExpr::new(MessageFilter {
        predicate: MessagePredicate::Guest,
    })
}

#[derive(Debug, Clone)]
enum IdentityPredicate {
    FromUsers(BTreeSet<UserId>),
    InChats(BTreeSet<ChatId>),
    ChatType(ChatType),
}

#[derive(Debug, Clone)]
pub struct IdentityFilter {
    predicate: IdentityPredicate,
}

impl<E: Sync + ?Sized> Filter<E> for IdentityFilter {
    fn check(&self, _event: &E, context: &Context) -> impl Future<Output = FilterResult> + Send {
        std::future::poll_fn(move |_| {
            let matched = match &self.predicate {
                IdentityPredicate::FromUsers(ids) => {
                    user_event(context).is_some_and(|user| ids.contains(&user.id))
                }
                IdentityPredicate::InChats(ids) => {
                    chat_event(context).is_some_and(|chat| ids.contains(&chat.id))
                }
                IdentityPredicate::ChatType(kind) => {
                    chat_event(context).is_some_and(|chat| chat.kind == *kind)
                }
            };
            Poll::Ready(Ok(matched.into()))
        })
    }
}

pub fn from_users(
    users: impl IntoIterator<Item = impl Into<UserId>>,
) -> FilterExpr<IdentityFilter> {
    FilterExpr::new(IdentityFilter {
        predicate: IdentityPredicate::FromUsers(users.into_iter().map(Into::into).collect()),
    })
}

pub fn in_chats(chats: impl IntoIterator<Item = impl Into<ChatId>>) -> FilterExpr<IdentityFilter> {
    FilterExpr::new(IdentityFilter {
        predicate: IdentityPredicate::InChats(chats.into_iter().map(Into::into).collect()),
    })
}

pub fn chat_type(kind: ChatType) -> FilterExpr<IdentityFilter> {
    FilterExpr::new(IdentityFilter {
        predicate: IdentityPredicate::ChatType(kind),
    })
}

#[derive(Debug, Clone)]
enum CallbackPredicate {
    Equals(String),
    Prefix(String),
}

#[derive(Debug, Clone)]
pub struct CallbackFilter {
    predicate: CallbackPredicate,
}

impl CallbackFilter {
    pub(super) fn exact_data(&self) -> Option<&str> {
        match &self.predicate {
            CallbackPredicate::Equals(data) => Some(data),
            CallbackPredicate::Prefix(_) => None,
        }
    }
}

impl Filter<CallbackQuery> for CallbackFilter {
    fn check(
        &self,
        event: &CallbackQuery,
        _context: &Context,
    ) -> impl Future<Output = FilterResult> + Send {
        std::future::poll_fn(move |_| {
            let matched = event
                .data
                .as_ref()
                .is_some_and(|data| match &self.predicate {
                    CallbackPredicate::Equals(expected) => data == expected,
                    CallbackPredicate::Prefix(prefix) => data.starts_with(prefix),
                });
            Poll::Ready(Ok(matched.into()))
        })
    }
}

pub fn callback_data_eq(expected: impl Into<String>) -> FilterExpr<CallbackFilter> {
    FilterExpr::new(CallbackFilter {
        predicate: CallbackPredicate::Equals(expected.into()),
    })
}

pub fn callback_prefix(prefix: impl Into<String>) -> FilterExpr<CallbackFilter> {
    FilterExpr::new(CallbackFilter {
        predicate: CallbackPredicate::Prefix(prefix.into()),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChatMemberTransitions(u8);

impl ChatMemberTransitions {
    pub const JOIN: Self = Self(1);
    pub const LEAVE: Self = Self(2);
    pub const PROMOTED: Self = Self(4);

    fn contains(self, transitions: Self) -> bool {
        self.0 & transitions.0 != 0
    }
}

impl BitOr for ChatMemberTransitions {
    type Output = Self;

    fn bitor(self, right: Self) -> Self {
        Self(self.0 | right.0)
    }
}

pub fn chat_member_transition(
    transitions: ChatMemberTransitions,
) -> FilterExpr<ChatMemberTransitions> {
    FilterExpr::new(transitions)
}

fn membership(member: &ChatMember) -> Option<(bool, u8)> {
    match member {
        ChatMember::Owner(_) => Some((true, 2)),
        ChatMember::Administrator(_) => Some((true, 1)),
        ChatMember::Member(_) => Some((true, 0)),
        ChatMember::Restricted(member) => Some((member.is_member, 0)),
        ChatMember::Left(_) | ChatMember::Banned(_) => Some((false, 0)),
        _ => None,
    }
}

impl Filter<ChatMemberUpdated> for ChatMemberTransitions {
    fn check(
        &self,
        event: &ChatMemberUpdated,
        _context: &Context,
    ) -> impl Future<Output = FilterResult> + Send {
        std::future::poll_fn(move |_| {
            let matched = match (
                membership(&event.old_chat_member),
                membership(&event.new_chat_member),
            ) {
                (Some((was_member, old_rank)), Some((is_member, new_rank))) => {
                    (self.contains(Self::JOIN) && !was_member && is_member)
                        || (self.contains(Self::LEAVE) && was_member && !is_member)
                        || (self.contains(Self::PROMOTED) && new_rank > old_rank)
                }
                _ => false,
            };
            Poll::Ready(Ok(matched.into()))
        })
    }
}
