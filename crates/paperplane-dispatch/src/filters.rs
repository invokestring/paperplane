use std::borrow::Cow;
use std::fmt;
use std::future::Future;
use std::ops::{BitAnd, BitOr, Not as NotOp};
use std::task::Poll;

use crate::{Context, Extensions, HandlerError};

mod builtins;
mod callback;
mod commands;
mod errors;
mod pattern;

pub use builtins::{
    CallbackFilter, ChatMemberTransitions, IdentityFilter, MessageFilter, callback_data_eq,
    callback_prefix, chat_member_transition, chat_type, contains, content, ephemeral, forwarded,
    from_users, guest, has_entity, in_chats, is_reply, starts_with, successful_payment, text,
    text_eq,
};
pub use callback::{TypedCallback, callback};
#[cfg(feature = "webhook")]
pub(crate) use commands::BotUserCache;
pub use commands::{
    BotCommands, BotUser, CommandFilter, CommandMatch, DeepLink, DeepLinkFilter, DeepLinkKind,
    TypedCommands, command, commands, deep_link,
};
pub use errors::api_error;
pub use paperplane_types::ContentType;
pub use pattern::{Captures, RegexFilter, regex};

#[deprecated(since = "0.2.0", note = "используйте ChatMemberTransitions::JOIN")]
pub const JOIN: ChatMemberTransitions = ChatMemberTransitions::JOIN;

#[deprecated(since = "0.2.0", note = "используйте ChatMemberTransitions::LEAVE")]
pub const LEAVE: ChatMemberTransitions = ChatMemberTransitions::LEAVE;

#[deprecated(since = "0.2.0", note = "используйте ChatMemberTransitions::PROMOTED")]
pub const PROMOTED: ChatMemberTransitions = ChatMemberTransitions::PROMOTED;

#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum FilterOutcome {
    Matched(Extensions),
    Rejected,
}

impl From<bool> for FilterOutcome {
    fn from(matched: bool) -> Self {
        if matched {
            Self::Matched(Extensions::default())
        } else {
            Self::Rejected
        }
    }
}

pub type FilterResult = Result<FilterOutcome, HandlerError>;

pub(crate) enum RouteKey<'a> {
    Exact(&'a str),
    Command(&'a str),
}

pub(crate) fn route_key(filter: &dyn std::any::Any) -> Option<RouteKey<'_>> {
    if let Some(expr) = filter.downcast_ref::<FilterExpr<MessageFilter>>() {
        return expr.filter.exact_text().map(RouteKey::Exact);
    }
    if let Some(expr) = filter.downcast_ref::<FilterExpr<CallbackFilter>>() {
        return expr.filter.exact_data().map(RouteKey::Exact);
    }
    filter
        .downcast_ref::<FilterExpr<CommandFilter>>()?
        .filter
        .exact_name()
        .map(RouteKey::Command)
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot filter `{E}`",
    note = "implement Filter for this event type or use a closure Fn(&E) -> bool"
)]
pub trait Filter<E: Sync + ?Sized>: Send + Sync {
    fn check(&self, event: &E, context: &Context) -> impl Future<Output = FilterResult> + Send;
}

impl<E: Sync + ?Sized, F> Filter<E> for F
where
    F: Fn(&E) -> bool + Send + Sync,
{
    fn check(&self, event: &E, _context: &Context) -> impl Future<Output = FilterResult> + Send {
        std::future::poll_fn(move |_| Poll::Ready(Ok(self(event).into())))
    }
}

#[derive(Clone, Copy)]
#[must_use]
pub struct FilterExpr<F> {
    filter: F,
}

impl<F> FilterExpr<F> {
    pub fn new(filter: F) -> Self {
        Self { filter }
    }
}

impl<F> fmt::Debug for FilterExpr<F> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FilterExpr")
            .field("filter", &std::any::type_name::<F>())
            .finish_non_exhaustive()
    }
}

impl<E: Sync + ?Sized, F: Filter<E>> Filter<E> for FilterExpr<F> {
    fn check(&self, event: &E, context: &Context) -> impl Future<Output = FilterResult> + Send {
        self.filter.check(event, context)
    }
}

pub fn filter_fn<F>(filter: F) -> FilterExpr<F> {
    FilterExpr::new(filter)
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Any;

pub fn any() -> FilterExpr<Any> {
    FilterExpr::new(Any)
}

impl<E: Sync + ?Sized> Filter<E> for Any {
    fn check(&self, _event: &E, _context: &Context) -> impl Future<Output = FilterResult> + Send {
        std::future::ready(Ok(true.into()))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct And<L, R> {
    left: L,
    right: R,
}

impl<E: Sync + ?Sized, L: Filter<E>, R: Filter<E>> Filter<E> for And<L, R> {
    async fn check(&self, event: &E, context: &Context) -> FilterResult {
        let FilterOutcome::Matched(mut data) = self.left.check(event, context).await? else {
            return Ok(FilterOutcome::Rejected);
        };
        let staged = if data.is_empty() {
            Cow::Borrowed(context)
        } else {
            let mut staged = context.clone();
            staged.extensions_mut().extend(data.clone());
            Cow::Owned(staged)
        };
        match self.right.check(event, staged.as_ref()).await? {
            FilterOutcome::Matched(right) => {
                data.extend(right);
                Ok(FilterOutcome::Matched(data))
            }
            FilterOutcome::Rejected => Ok(FilterOutcome::Rejected),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Or<L, R> {
    left: L,
    right: R,
}

impl<E: Sync + ?Sized, L: Filter<E>, R: Filter<E>> Filter<E> for Or<L, R> {
    async fn check(&self, event: &E, context: &Context) -> FilterResult {
        match self.left.check(event, context).await? {
            outcome @ FilterOutcome::Matched(_) => Ok(outcome),
            FilterOutcome::Rejected => self.right.check(event, context).await,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Not<F> {
    filter: F,
}

impl<E: Sync + ?Sized, F: Filter<E>> Filter<E> for Not<F> {
    async fn check(&self, event: &E, context: &Context) -> FilterResult {
        Ok(matches!(
            self.filter.check(event, context).await?,
            FilterOutcome::Rejected
        )
        .into())
    }
}

impl<F, R> BitAnd<R> for FilterExpr<F> {
    type Output = FilterExpr<And<F, R>>;

    fn bitand(self, right: R) -> Self::Output {
        FilterExpr::new(And {
            left: self.filter,
            right,
        })
    }
}

impl<F, R> BitOr<R> for FilterExpr<F> {
    type Output = FilterExpr<Or<F, R>>;

    fn bitor(self, right: R) -> Self::Output {
        FilterExpr::new(Or {
            left: self.filter,
            right,
        })
    }
}

impl<F> NotOp for FilterExpr<F> {
    type Output = FilterExpr<Not<F>>;

    fn not(self) -> Self::Output {
        FilterExpr::new(Not {
            filter: self.filter,
        })
    }
}
