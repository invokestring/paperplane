pub mod deep_link;
mod entities;
pub mod extensions;
pub mod guest;
pub mod html;
pub mod keyboard;
pub mod login_widget;
pub mod markdown;
mod markup;
mod media_group;
mod message_text;
pub mod payments;
pub mod rich;
mod signing;
mod split;
mod styled_text;
pub mod web_app;

pub use entities::*;
pub use extensions::{ChatExt, CommunityEvent, MessageCommunityExt, MessageLinkExt, UserExt};
pub use keyboard::{Button, InlineKeyboard, KeyboardError, Pagination, ReplyButton, ReplyKeyboard};
pub use media_group::MediaGroupBuilder;
pub use message_text::MessageTextExt;
pub use rich::RichMessage;
pub use signing::ValidationError;
pub use split::{CAPTION_LIMIT, MESSAGE_TEXT_LIMIT, split_text};
pub use styled_text::StyledText;

pub mod formatting {
    pub use crate::entities::*;
    pub use crate::html;
    pub use crate::markdown;
    pub use crate::message_text::MessageTextExt;
    pub use crate::split::{CAPTION_LIMIT, MESSAGE_TEXT_LIMIT, split_text};
    pub use crate::styled_text::StyledText;
    pub use crate::text;
}

#[macro_export]
macro_rules! text {
    ($($part:expr),* $(,)?) => {
        $crate::StyledText::concat([$($crate::StyledText::from($part)),*])
    };
}
