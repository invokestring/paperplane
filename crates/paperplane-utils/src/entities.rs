use paperplane_types::{MessageEntity, MessageEntityType, UnixTime, User, UserId};

use crate::StyledText;

macro_rules! entity_helpers {
    ($($name:ident => $kind:ident),* $(,)?) => {
        $(
            #[must_use]
            pub fn $name(text: impl Into<StyledText>) -> StyledText {
                entity(text, MessageEntityType::$kind)
            }
        )*
    };
}

entity_helpers! {
    bold => Bold,
    italic => Italic,
    underline => Underline,
    strikethrough => Strikethrough,
    spoiler => Spoiler,
    blockquote => Blockquote,
    expandable_blockquote => ExpandableBlockquote,
    username => Mention,
    hashtag => Hashtag,
    cashtag => Cashtag,
    bot_command => BotCommand,
    url => Url,
    email => Email,
    phone_number => PhoneNumber,
    bank_card_number => BankCardNumber,
    ton_address => TonAddress,
}

pub use blockquote as quote;
pub use expandable_blockquote as expandable_quote;

#[must_use]
pub fn entity(text: impl Into<StyledText>, kind: impl Into<MessageEntityType>) -> StyledText {
    let kind = kind.into();
    text.into()
        .wrap(|length| MessageEntity::new(kind, 0, length))
}

#[must_use]
pub fn code(text: impl Into<String>) -> StyledText {
    StyledText::plain(text).wrap(|length| MessageEntity::new(MessageEntityType::Code, 0, length))
}

#[must_use]
pub fn pre(text: impl Into<String>) -> StyledText {
    StyledText::plain(text).wrap(|length| MessageEntity::new(MessageEntityType::Pre, 0, length))
}

#[must_use]
pub fn pre_with_language(text: impl Into<String>, language: impl Into<String>) -> StyledText {
    StyledText::plain(text)
        .wrap(|length| MessageEntity::new(MessageEntityType::Pre, 0, length).language(language))
}

#[must_use]
pub fn link(text: impl Into<StyledText>, url: impl Into<String>) -> StyledText {
    text.into()
        .wrap(|length| MessageEntity::new(MessageEntityType::TextLink, 0, length).url(url))
}

#[must_use]
pub fn mention(text: impl Into<StyledText>, user_id: impl Into<UserId>) -> StyledText {
    link(text, format!("tg://user?id={}", user_id.into()))
}

#[must_use]
pub fn text_mention(text: impl Into<StyledText>, user: impl Into<User>) -> StyledText {
    text.into()
        .wrap(|length| MessageEntity::new(MessageEntityType::TextMention, 0, length).user(user))
}

#[must_use]
pub fn custom_emoji(
    emoji: impl Into<StyledText>,
    custom_emoji_id: impl Into<String>,
) -> StyledText {
    emoji.into().wrap(|length| {
        MessageEntity::new(MessageEntityType::CustomEmoji, 0, length)
            .custom_emoji_id(custom_emoji_id)
    })
}

#[must_use]
pub fn date_time(text: impl Into<StyledText>, unix_time: impl Into<UnixTime>) -> StyledText {
    text.into().wrap(|length| {
        MessageEntity::new(MessageEntityType::DateTime, 0, length).unix_time(unix_time)
    })
}

#[must_use]
pub fn date_time_with_format(
    text: impl Into<StyledText>,
    unix_time: impl Into<UnixTime>,
    date_time_format: impl Into<String>,
) -> StyledText {
    text.into().wrap(|length| {
        MessageEntity::new(MessageEntityType::DateTime, 0, length)
            .unix_time(unix_time)
            .date_time_format(date_time_format)
    })
}
