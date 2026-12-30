use std::fmt;
use std::sync::Arc;

use paperplane_client::ReplyMarkup;
use paperplane_types::{
    CallbackData, CallbackDataError, CallbackGame, CopyTextButton, DisabledButton,
    InlineKeyboardButton, InlineKeyboardButtonStyle, InlineKeyboardMarkup, LoginUrl,
    SwitchInlineQueryChosenChat, WebAppInfo,
};

use super::rows::Rows;

type PackCallbackData = dyn Fn() -> Result<String, CallbackDataError> + Send + Sync;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum KeyboardError {
    #[error("button `{text}` has callback data that cannot be packed")]
    CallbackData {
        text: String,
        #[source]
        source: CallbackDataError,
    },
}

#[derive(Clone)]
pub struct Button {
    button: InlineKeyboardButton,
    callback: Option<Arc<PackCallbackData>>,
}

impl Button {
    #[must_use]
    pub fn callback(text: impl Into<String>, data: impl CallbackData) -> Self {
        Self {
            button: InlineKeyboardButton::new(text),
            callback: Some(Arc::new(move || data.pack())),
        }
    }

    #[must_use]
    pub fn callback_data(text: impl Into<String>, data: impl Into<String>) -> Self {
        Self::callback(text, data.into())
    }

    #[must_use]
    pub fn url(text: impl Into<String>, url: impl Into<String>) -> Self {
        InlineKeyboardButton::new(text).url(url).into()
    }

    #[must_use]
    pub fn web_app(text: impl Into<String>, url: impl Into<String>) -> Self {
        InlineKeyboardButton::new(text)
            .web_app(WebAppInfo::new(url))
            .into()
    }

    #[must_use]
    pub fn login_url(text: impl Into<String>, login_url: impl Into<LoginUrl>) -> Self {
        InlineKeyboardButton::new(text).login_url(login_url).into()
    }

    #[must_use]
    pub fn switch_inline_query(text: impl Into<String>, query: impl Into<String>) -> Self {
        InlineKeyboardButton::new(text)
            .switch_inline_query(query)
            .into()
    }

    #[must_use]
    pub fn switch_inline_query_current_chat(
        text: impl Into<String>,
        query: impl Into<String>,
    ) -> Self {
        InlineKeyboardButton::new(text)
            .switch_inline_query_current_chat(query)
            .into()
    }

    #[must_use]
    pub fn switch_inline_query_chosen_chat(
        text: impl Into<String>,
        chosen_chat: impl Into<SwitchInlineQueryChosenChat>,
    ) -> Self {
        InlineKeyboardButton::new(text)
            .switch_inline_query_chosen_chat(chosen_chat)
            .into()
    }

    #[must_use]
    pub fn copy_text(text: impl Into<String>, copied: impl Into<String>) -> Self {
        InlineKeyboardButton::new(text)
            .copy_text(CopyTextButton::new(copied))
            .into()
    }

    #[must_use]
    pub fn pay(text: impl Into<String>) -> Self {
        InlineKeyboardButton::new(text).pay(true).into()
    }

    #[must_use]
    pub fn callback_game(text: impl Into<String>) -> Self {
        InlineKeyboardButton::new(text)
            .callback_game(CallbackGame::new())
            .into()
    }

    #[must_use]
    pub fn disabled(text: impl Into<String>) -> Self {
        InlineKeyboardButton::new(text)
            .disabled(DisabledButton::new())
            .into()
    }

    #[must_use]
    pub fn style(mut self, style: impl Into<InlineKeyboardButtonStyle>) -> Self {
        self.button = self.button.style(style);
        self
    }

    #[must_use]
    pub fn icon_custom_emoji_id(mut self, icon_custom_emoji_id: impl Into<String>) -> Self {
        self.button = self.button.icon_custom_emoji_id(icon_custom_emoji_id);
        self
    }

    pub fn build(self) -> Result<InlineKeyboardButton, KeyboardError> {
        match pack(self.callback.as_deref()) {
            None => Ok(self.button),
            Some(Ok(data)) => Ok(self.button.callback_data(data)),
            Some(Err(source)) => Err(KeyboardError::CallbackData {
                text: self.button.text,
                source,
            }),
        }
    }
}

fn pack(callback: Option<&PackCallbackData>) -> Option<Result<String, CallbackDataError>> {
    callback.map(|pack| pack())
}

impl fmt::Debug for Button {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Button")
            .field("button", &self.button)
            .field("callback_data", &pack(self.callback.as_deref()))
            .finish()
    }
}

impl From<InlineKeyboardButton> for Button {
    fn from(button: InlineKeyboardButton) -> Self {
        Self {
            button,
            callback: None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct InlineKeyboard {
    rows: Rows<Button>,
}

impl InlineKeyboard {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn row(mut self, buttons: impl IntoIterator<Item = impl Into<Button>>) -> Self {
        self.rows.push_row(buttons);
        self
    }

    #[must_use]
    pub fn button(self, button: impl Into<Button>) -> Self {
        self.buttons([button])
    }

    #[must_use]
    pub fn buttons(mut self, buttons: impl IntoIterator<Item = impl Into<Button>>) -> Self {
        self.rows.push_each(buttons);
        self
    }

    #[must_use]
    pub fn adjust(mut self, sizes: impl IntoIterator<Item = usize>) -> Self {
        self.rows.adjust(sizes);
        self
    }

    pub fn build(self) -> Result<InlineKeyboardMarkup, KeyboardError> {
        let rows = self
            .rows
            .into_rows()
            .into_iter()
            .map(|row| row.into_iter().map(Button::build).collect())
            .collect::<Result<Vec<Vec<InlineKeyboardButton>>, KeyboardError>>()?;
        Ok(InlineKeyboardMarkup::new(rows))
    }
}

impl TryFrom<InlineKeyboard> for InlineKeyboardMarkup {
    type Error = KeyboardError;

    fn try_from(keyboard: InlineKeyboard) -> Result<Self, Self::Error> {
        keyboard.build()
    }
}

impl TryFrom<InlineKeyboard> for ReplyMarkup {
    type Error = KeyboardError;

    fn try_from(keyboard: InlineKeyboard) -> Result<Self, Self::Error> {
        keyboard.build().map(Self::from)
    }
}
