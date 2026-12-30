use crate::{MessageEntity, ParseMode};

mod composition;
mod nesting;

pub use composition::FormattedTextError;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FormattedText {
    text: String,
    parse_mode: Option<ParseMode>,
    entities: Option<Vec<MessageEntity>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Html<T>(pub T);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MarkdownV2<T>(pub T);

impl FormattedText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            parse_mode: None,
            entities: None,
        }
    }

    #[must_use]
    pub fn with_entities(
        text: impl Into<String>,
        entities: impl IntoIterator<Item = MessageEntity>,
    ) -> Self {
        Self {
            text: text.into(),
            parse_mode: None,
            entities: Some(entities.into_iter().collect()),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn parse_mode(&self) -> Option<&ParseMode> {
        self.parse_mode.as_ref()
    }

    pub fn entities(&self) -> Option<&[MessageEntity]> {
        self.entities.as_deref()
    }

    pub fn into_parts(self) -> (String, Option<ParseMode>, Option<Vec<MessageEntity>>) {
        (self.text, self.parse_mode, self.entities)
    }
}

impl From<String> for FormattedText {
    fn from(text: String) -> Self {
        Self::new(text)
    }
}

impl From<&str> for FormattedText {
    fn from(text: &str) -> Self {
        Self::new(text)
    }
}

impl From<&String> for FormattedText {
    fn from(text: &String) -> Self {
        Self::new(text)
    }
}

impl<T: Into<String>> From<Html<T>> for FormattedText {
    fn from(Html(text): Html<T>) -> Self {
        Self {
            text: text.into(),
            parse_mode: Some(ParseMode::Html),
            entities: None,
        }
    }
}

impl<T: Into<String>> From<MarkdownV2<T>> for FormattedText {
    fn from(MarkdownV2(text): MarkdownV2<T>) -> Self {
        Self {
            text: text.into(),
            parse_mode: Some(ParseMode::MarkdownV2),
            entities: None,
        }
    }
}
