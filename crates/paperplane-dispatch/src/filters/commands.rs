use std::any::type_name;
use std::collections::BTreeSet;
use std::fmt;
use std::future::Future;
use std::marker::PhantomData;
use std::task::Poll;

use paperplane_client::Bot;
use paperplane_types::{BotCommand, ChatType, Message, User};
use tokio::sync::OnceCell;

use super::{Filter, FilterExpr, FilterOutcome, FilterResult};
use crate::{
    CommandSet, Context, DispatcherError, Extensions, FromContext, HandlerError, Rejection,
};

#[derive(Debug, Clone)]
pub struct BotUser(pub User);

impl BotUser {
    pub(crate) async fn fetch(bot: &Bot) -> Result<Self, DispatcherError> {
        let expected = bot.id();
        let user = bot
            .get_me()
            .await
            .map_err(|source| DispatcherError::Metadata {
                bot_id: expected,
                source,
            })?;
        if user.id != expected || !user.is_bot {
            return Err(DispatcherError::UnexpectedBotUser {
                expected,
                actual: user.id,
                is_bot: user.is_bot,
            });
        }
        Ok(Self(user))
    }
}

#[derive(Debug, Default)]
pub(crate) struct BotUserCache(OnceCell<BotUser>);

async fn bot_user(context: &Context) -> Result<&BotUser, HandlerError> {
    if let Some(user) = context
        .extensions()
        .get::<BotUser>()
        .filter(|user| user.0.id == context.bot().id())
    {
        return Ok(user);
    }
    let cache = context
        .extensions()
        .get::<BotUserCache>()
        .ok_or(Rejection::MissingData {
            data_type: type_name::<BotUser>(),
        })?;
    Ok(cache
        .0
        .get_or_try_init(|| BotUser::fetch(context.bot()))
        .await?)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandMatch {
    pub prefix: char,
    pub name: String,
    pub mention: Option<String>,
    pub args: String,
}

impl CommandMatch {
    #[must_use]
    pub fn new(prefix: char, name: impl Into<String>) -> Self {
        Self {
            prefix,
            name: name.into(),
            mention: None,
            args: String::new(),
        }
    }

    #[must_use]
    pub fn mention(mut self, mention: impl Into<String>) -> Self {
        self.mention = Some(mention.into());
        self
    }

    #[must_use]
    pub fn args(mut self, args: impl Into<String>) -> Self {
        self.args = args.into();
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DeepLinkKind {
    Start,
    StartGroup,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DeepLink {
    pub kind: DeepLinkKind,
    pub payload: String,
}

impl DeepLink {
    #[must_use]
    pub fn new(kind: DeepLinkKind, payload: impl Into<String>) -> Self {
        Self {
            kind,
            payload: payload.into(),
        }
    }
}

macro_rules! command_extractor {
    ($ty:ty, $field:literal) => {
        impl FromContext for $ty {
            fn from_context(
                context: &Context,
            ) -> impl Future<Output = Result<Self, Rejection>> + Send {
                std::future::poll_fn(move |_| {
                    Poll::Ready(
                        context
                            .extensions()
                            .get::<Self>()
                            .cloned()
                            .ok_or(Rejection::MissingField { field: $field }),
                    )
                })
            }
        }
    };
}

command_extractor!(CommandMatch, "command");
command_extractor!(DeepLink, "deep link");

#[diagnostic::on_unimplemented(
    message = "`{Self}` does not implement BotCommands",
    note = "implement BotCommands for the command type"
)]
pub trait BotCommands: Sized + Send + Sync + 'static {
    fn parse(command: &CommandMatch, ignore_case: bool) -> Result<Option<Self>, HandlerError>;

    fn commands() -> Vec<BotCommand>;

    fn command_sets() -> Vec<CommandSet> {
        vec![CommandSet::new(Self::commands())]
    }

    fn help_text() -> String {
        CommandSet::new(Self::commands()).help_text()
    }
}

#[derive(Debug, Clone)]
struct CommandOptions {
    prefixes: BTreeSet<char>,
    ignore_case: bool,
    ignore_mention: bool,
    bot_username: Option<String>,
}

impl Default for CommandOptions {
    fn default() -> Self {
        Self {
            prefixes: BTreeSet::from(['/']),
            ignore_case: false,
            ignore_mention: false,
            bot_username: None,
        }
    }
}

impl CommandOptions {
    fn parse(&self, message: &Message) -> Option<CommandMatch> {
        let text = message.text.as_deref()?;
        let prefix = text.chars().next()?;
        if !self.prefixes.contains(&prefix) {
            return None;
        }
        let rest = &text[prefix.len_utf8()..];
        let boundary = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let (token, args) = rest.split_at(boundary);
        let (name, mention) = token
            .split_once('@')
            .map_or((token, None), |(name, mention)| (name, Some(mention)));
        if name.len() > 32
            || !identifier(name)
            || mention.is_some_and(|mention| !identifier(mention))
        {
            return None;
        }
        Some(CommandMatch {
            prefix,
            name: name.into(),
            mention: mention.map(str::to_owned),
            args: args.trim_start_matches(char::is_whitespace).into(),
        })
    }

    fn name_matches(&self, actual: &str, expected: &str) -> bool {
        if self.ignore_case {
            actual.eq_ignore_ascii_case(expected)
        } else {
            actual == expected
        }
    }

    async fn mention_matches(
        &self,
        command: &CommandMatch,
        context: &Context,
    ) -> Result<bool, HandlerError> {
        let Some(mention) = command.mention.as_deref().filter(|_| !self.ignore_mention) else {
            return Ok(true);
        };
        if let Some(username) = &self.bot_username {
            return Ok(mention.eq_ignore_ascii_case(username));
        }
        let user = &bot_user(context).await?.0;
        Ok(user
            .username
            .iter()
            .chain(&user.active_usernames)
            .any(|username| mention.eq_ignore_ascii_case(username)))
    }
}

fn identifier(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

#[derive(Debug, Clone)]
pub struct CommandFilter {
    name: String,
    options: CommandOptions,
}

pub fn command(name: impl Into<String>) -> FilterExpr<CommandFilter> {
    FilterExpr::new(CommandFilter {
        name: name.into(),
        options: CommandOptions::default(),
    })
}

impl CommandFilter {
    pub(super) fn exact_name(&self) -> Option<&str> {
        (!self.options.ignore_case).then_some(&self.name)
    }
}

impl Filter<Message> for CommandFilter {
    async fn check(&self, event: &Message, context: &Context) -> FilterResult {
        let Some(command) = self
            .options
            .parse(event)
            .filter(|command| self.options.name_matches(&command.name, &self.name))
        else {
            return Ok(FilterOutcome::Rejected);
        };
        if !self.options.mention_matches(&command, context).await? {
            return Ok(FilterOutcome::Rejected);
        }
        let mut data = Extensions::default();
        data.insert(command);
        Ok(FilterOutcome::Matched(data))
    }
}

pub struct TypedCommands<T> {
    options: CommandOptions,
    marker: PhantomData<fn() -> T>,
}

impl<T> fmt::Debug for TypedCommands<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TypedCommands")
            .field("command_type", &type_name::<T>())
            .field("options", &self.options)
            .finish()
    }
}

impl<T> Clone for TypedCommands<T> {
    fn clone(&self) -> Self {
        Self {
            options: self.options.clone(),
            marker: PhantomData,
        }
    }
}

pub fn commands<T: BotCommands>() -> FilterExpr<TypedCommands<T>> {
    FilterExpr::new(TypedCommands {
        options: CommandOptions::default(),
        marker: PhantomData,
    })
}

impl<T: BotCommands> Filter<Message> for TypedCommands<T> {
    async fn check(&self, event: &Message, context: &Context) -> FilterResult {
        let Some(command) = self.options.parse(event) else {
            return Ok(FilterOutcome::Rejected);
        };
        if !self.options.mention_matches(&command, context).await? {
            return Ok(FilterOutcome::Rejected);
        }
        let Some(parsed) = T::parse(&command, self.options.ignore_case)? else {
            return Ok(FilterOutcome::Rejected);
        };
        let mut data = Extensions::default();
        data.insert(command);
        data.insert(parsed);
        Ok(FilterOutcome::Matched(data))
    }
}

#[derive(Debug, Clone, Default)]
pub struct DeepLinkFilter {
    options: CommandOptions,
}

pub fn deep_link() -> FilterExpr<DeepLinkFilter> {
    FilterExpr::new(DeepLinkFilter::default())
}

impl Filter<Message> for DeepLinkFilter {
    async fn check(&self, event: &Message, context: &Context) -> FilterResult {
        let Some(command) = self.options.parse(event) else {
            return Ok(FilterOutcome::Rejected);
        };
        if !self.options.name_matches(&command.name, "start") {
            return Ok(FilterOutcome::Rejected);
        }
        let kind = match event.chat.kind {
            ChatType::Private => DeepLinkKind::Start,
            ChatType::Group | ChatType::Supergroup => DeepLinkKind::StartGroup,
            _ => return Ok(FilterOutcome::Rejected),
        };
        if command.args.is_empty()
            || command.args.len() > 64
            || !command
                .args
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
            || !self.options.mention_matches(&command, context).await?
        {
            return Ok(FilterOutcome::Rejected);
        }
        let mut data = Extensions::default();
        data.insert(DeepLink::new(kind, command.args.clone()));
        data.insert(command);
        Ok(FilterOutcome::Matched(data))
    }
}

macro_rules! command_options {
    ([$($generic:tt)*] $filter:ty) => {
        impl $($generic)* FilterExpr<$filter> {
            #[must_use = "use the returned filter to apply this configuration"]
            pub fn prefixes(mut self, prefixes: impl IntoIterator<Item = char>) -> Self {
                self.filter.options.prefixes = prefixes.into_iter().collect();
                self
            }

            #[must_use = "use the returned filter to apply this configuration"]
            pub fn ignore_case(mut self, ignore: bool) -> Self {
                self.filter.options.ignore_case = ignore;
                self
            }

            #[must_use = "use the returned filter to apply this configuration"]
            pub fn ignore_mention(mut self, ignore: bool) -> Self {
                self.filter.options.ignore_mention = ignore;
                self
            }

            #[must_use = "use the returned filter to apply this configuration"]
            pub fn bot_username(mut self, username: impl Into<String>) -> Self {
                self.filter.options.bot_username = Some(username.into());
                self
            }
        }
    };
}

command_options!([] CommandFilter);
command_options!([<T>] TypedCommands<T>);
command_options!([] DeepLinkFilter);
