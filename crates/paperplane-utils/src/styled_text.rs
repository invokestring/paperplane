use std::borrow::Cow;

use paperplane_types::{FormattedText, FormattedTextError, MessageEntity};

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct StyledText {
    text: String,
    entities: Vec<MessageEntity>,
    utf16_length: i64,
}

impl StyledText {
    #[must_use]
    pub fn plain(text: impl Into<String>) -> Self {
        let text = text.into();
        let utf16_length = utf16_length(&text);
        Self {
            text,
            entities: Vec::new(),
            utf16_length,
        }
    }

    #[must_use]
    pub fn concat<const N: usize>(parts: [Self; N]) -> Self {
        parts.into_iter().collect()
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn entities(&self) -> &[MessageEntity] {
        &self.entities
    }

    pub fn utf16_len(&self) -> i64 {
        self.utf16_length
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn push(&mut self, part: impl Into<Self>) {
        let part = part.into();
        let offset = self.utf16_length;
        self.entities
            .extend(part.entities.into_iter().map(|mut entity| {
                entity.offset += offset;
                entity
            }));
        self.text.push_str(&part.text);
        self.utf16_length += part.utf16_length;
    }

    pub fn validate(&self) -> Result<(), FormattedTextError> {
        FormattedText::from(self.clone()).validate_entities()
    }

    #[must_use]
    pub fn into_parts(self) -> (String, Vec<MessageEntity>) {
        (self.text, self.entities)
    }

    pub(crate) fn from_nested_parts(text: String, entities: Vec<MessageEntity>) -> Self {
        let utf16_length = utf16_length(&text);
        Self {
            text,
            entities,
            utf16_length,
        }
    }

    pub(crate) fn wrap(mut self, entity: impl FnOnce(i64) -> MessageEntity) -> Self {
        if self.utf16_length != 0 {
            self.entities.insert(0, entity(self.utf16_length));
        }
        self
    }
}

fn utf16_length(text: &str) -> i64 {
    i64::try_from(text.encode_utf16().count())
        .expect("a String holds at most isize::MAX bytes and never more UTF-16 units than bytes")
}

impl<T: Into<Self>> FromIterator<T> for StyledText {
    fn from_iter<I: IntoIterator<Item = T>>(parts: I) -> Self {
        let mut text = Self::default();
        text.extend(parts);
        text
    }
}

impl<T: Into<Self>> Extend<T> for StyledText {
    fn extend<I: IntoIterator<Item = T>>(&mut self, parts: I) {
        for part in parts {
            self.push(part);
        }
    }
}

impl From<String> for StyledText {
    fn from(text: String) -> Self {
        Self::plain(text)
    }
}

impl From<&str> for StyledText {
    fn from(text: &str) -> Self {
        Self::plain(text)
    }
}

impl From<&String> for StyledText {
    fn from(text: &String) -> Self {
        Self::plain(text.as_str())
    }
}

impl From<Cow<'_, str>> for StyledText {
    fn from(text: Cow<'_, str>) -> Self {
        Self::plain(text)
    }
}

impl From<char> for StyledText {
    fn from(character: char) -> Self {
        Self::plain(character)
    }
}

impl From<&StyledText> for StyledText {
    fn from(text: &StyledText) -> Self {
        text.clone()
    }
}

impl From<StyledText> for FormattedText {
    fn from(text: StyledText) -> Self {
        FormattedText::with_entities(text.text, text.entities)
    }
}

impl TryFrom<FormattedText> for StyledText {
    type Error = FormattedTextError;

    fn try_from(formatted: FormattedText) -> Result<Self, Self::Error> {
        if let Some(parse_mode) = formatted.parse_mode() {
            return Err(FormattedTextError::RawMarkup {
                parse_mode: parse_mode.clone(),
            });
        }
        formatted.validate_entities()?;
        let (text, _, entities) = formatted.into_parts();
        let utf16_length = utf16_length(&text);
        Ok(Self {
            text,
            entities: entities.unwrap_or_default(),
            utf16_length,
        })
    }
}

#[cfg(test)]
mod tests {
    use paperplane_types::MessageEntityType;

    use super::*;

    #[test]
    fn wrapping_inserts_the_outer_entity_first_and_skips_empty_text() {
        let inner = StyledText::plain("🙂x")
            .wrap(|length| MessageEntity::new(MessageEntityType::Italic, 0, length));
        let outer = inner.wrap(|length| MessageEntity::new(MessageEntityType::Bold, 0, length));
        assert_eq!(
            outer.entities(),
            [
                MessageEntity::new("bold", 0, 3),
                MessageEntity::new("italic", 0, 3)
            ]
        );
        let empty = StyledText::default()
            .wrap(|length| MessageEntity::new(MessageEntityType::Bold, 0, length));
        assert_eq!(empty.entities(), []);
    }

    #[test]
    fn pushing_tracks_the_cumulative_utf16_length() {
        let mut text = StyledText::plain("👩‍💻");
        text.push('a');
        text.push(String::from("😀"));
        assert_eq!(text.utf16_len(), 8);
        assert_eq!(utf16_length(text.text()), text.utf16_len());
    }
}
