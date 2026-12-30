use paperplane_client::ReplyMarkup;
use paperplane_types::{
    InlineKeyboardButtonStyle, KeyboardButton, KeyboardButtonPollType, KeyboardButtonRequestChat,
    KeyboardButtonRequestManagedBot, KeyboardButtonRequestUsers, ReplyKeyboardMarkup, WebAppInfo,
};

use super::rows::Rows;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReplyButton(KeyboardButton);

impl ReplyButton {
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self(KeyboardButton::new(text))
    }

    #[must_use]
    pub fn request_users(
        text: impl Into<String>,
        request_users: impl Into<KeyboardButtonRequestUsers>,
    ) -> Self {
        Self(KeyboardButton::new(text).request_users(request_users))
    }

    #[must_use]
    pub fn request_chat(
        text: impl Into<String>,
        request_chat: impl Into<KeyboardButtonRequestChat>,
    ) -> Self {
        Self(KeyboardButton::new(text).request_chat(request_chat))
    }

    #[must_use]
    pub fn request_managed_bot(
        text: impl Into<String>,
        request_managed_bot: impl Into<KeyboardButtonRequestManagedBot>,
    ) -> Self {
        Self(KeyboardButton::new(text).request_managed_bot(request_managed_bot))
    }

    #[must_use]
    pub fn request_contact(text: impl Into<String>) -> Self {
        Self(KeyboardButton::new(text).request_contact(true))
    }

    #[must_use]
    pub fn request_location(text: impl Into<String>) -> Self {
        Self(KeyboardButton::new(text).request_location(true))
    }

    #[must_use]
    pub fn request_poll(
        text: impl Into<String>,
        request_poll: impl Into<KeyboardButtonPollType>,
    ) -> Self {
        Self(KeyboardButton::new(text).request_poll(request_poll))
    }

    #[must_use]
    pub fn web_app(text: impl Into<String>, url: impl Into<String>) -> Self {
        Self(KeyboardButton::new(text).web_app(WebAppInfo::new(url)))
    }

    #[must_use]
    pub fn style(self, style: impl Into<InlineKeyboardButtonStyle>) -> Self {
        Self(self.0.style(style))
    }

    #[must_use]
    pub fn icon_custom_emoji_id(self, icon_custom_emoji_id: impl Into<String>) -> Self {
        Self(self.0.icon_custom_emoji_id(icon_custom_emoji_id))
    }
}

impl From<&str> for ReplyButton {
    fn from(text: &str) -> Self {
        Self::text(text)
    }
}

impl From<String> for ReplyButton {
    fn from(text: String) -> Self {
        Self::text(text)
    }
}

impl From<&String> for ReplyButton {
    fn from(text: &String) -> Self {
        Self::text(text)
    }
}

impl From<KeyboardButton> for ReplyButton {
    fn from(button: KeyboardButton) -> Self {
        Self(button)
    }
}

impl From<ReplyButton> for KeyboardButton {
    fn from(button: ReplyButton) -> Self {
        button.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReplyKeyboard {
    rows: Rows<ReplyButton>,
    options: ReplyKeyboardMarkup,
}

impl Default for ReplyKeyboard {
    fn default() -> Self {
        Self {
            rows: Rows::default(),
            options: ReplyKeyboardMarkup::new(Vec::<Vec<KeyboardButton>>::new()),
        }
    }
}

impl ReplyKeyboard {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn row(mut self, buttons: impl IntoIterator<Item = impl Into<ReplyButton>>) -> Self {
        self.rows.push_row(buttons);
        self
    }

    #[must_use]
    pub fn button(self, button: impl Into<ReplyButton>) -> Self {
        self.buttons([button])
    }

    #[must_use]
    pub fn buttons(mut self, buttons: impl IntoIterator<Item = impl Into<ReplyButton>>) -> Self {
        self.rows.push_each(buttons);
        self
    }

    #[must_use]
    pub fn adjust(mut self, sizes: impl IntoIterator<Item = usize>) -> Self {
        self.rows.adjust(sizes);
        self
    }

    #[must_use]
    pub fn is_persistent(mut self, is_persistent: impl Into<bool>) -> Self {
        self.options = self.options.is_persistent(is_persistent);
        self
    }

    #[must_use]
    pub fn resize_keyboard(mut self, resize_keyboard: impl Into<bool>) -> Self {
        self.options = self.options.resize_keyboard(resize_keyboard);
        self
    }

    #[must_use]
    pub fn one_time_keyboard(mut self, one_time_keyboard: impl Into<bool>) -> Self {
        self.options = self.options.one_time_keyboard(one_time_keyboard);
        self
    }

    #[must_use]
    pub fn input_field_placeholder(mut self, input_field_placeholder: impl Into<String>) -> Self {
        self.options = self
            .options
            .input_field_placeholder(input_field_placeholder);
        self
    }

    #[must_use]
    pub fn selective(mut self, selective: impl Into<bool>) -> Self {
        self.options = self.options.selective(selective);
        self
    }
}

impl From<ReplyKeyboard> for ReplyKeyboardMarkup {
    fn from(keyboard: ReplyKeyboard) -> Self {
        keyboard.options.keyboard(keyboard.rows.into_rows())
    }
}

impl From<ReplyKeyboard> for ReplyMarkup {
    fn from(keyboard: ReplyKeyboard) -> Self {
        ReplyKeyboardMarkup::from(keyboard).into()
    }
}
