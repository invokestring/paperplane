use crate::{MessageEntity, MessageEntityType, ParseMode};

use super::FormattedText;
use super::nesting::{EntityRange, validate_nesting};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum FormattedTextError {
    #[error("parse raw {parse_mode:?} markup before composing entity text")]
    RawMarkup { parse_mode: ParseMode },
    #[error(
        "entity {entity_index} has invalid range {offset}+{length} for {text_length} UTF-16 units"
    )]
    InvalidEntityRange {
        entity_index: usize,
        offset: i64,
        length: i64,
        text_length: usize,
    },
    #[error("entity {entity_index} splits a surrogate pair at UTF-16 offset {offset}")]
    InvalidUtf16Boundary { entity_index: usize, offset: usize },
    #[error("entities {first} and {second} cross instead of nesting")]
    CrossingEntities { first: usize, second: usize },
    #[error("{outer:?} entity cannot contain {inner:?} entity")]
    InvalidEntityNesting {
        outer: MessageEntityType,
        inner: MessageEntityType,
    },
    #[error("composed text exceeds signed 64-bit UTF-16 offsets")]
    TextTooLong,
}

impl FormattedText {
    pub fn validate_entities(&self) -> Result<(), FormattedTextError> {
        validate(&self.text, self.entities.as_deref()).map(|_| ())
    }

    pub fn try_concat(self, other: impl Into<Self>) -> Result<Self, FormattedTextError> {
        Self::try_join([self, other.into()])
    }

    pub fn try_join(parts: impl IntoIterator<Item = Self>) -> Result<Self, FormattedTextError> {
        let mut result = Self::new("");
        let mut offset = 0_i64;
        for mut part in parts {
            if let Some(parse_mode) = &part.parse_mode {
                return Err(FormattedTextError::RawMarkup {
                    parse_mode: parse_mode.clone(),
                });
            }
            let length = validate(&part.text, part.entities.as_deref())?;
            let length = i64::try_from(length).map_err(|_| FormattedTextError::TextTooLong)?;
            let end = offset
                .checked_add(length)
                .ok_or(FormattedTextError::TextTooLong)?;
            if let Some(mut entities) = part.entities.take() {
                for entity in &mut entities {
                    entity.offset += offset;
                }
                result
                    .entities
                    .get_or_insert_with(Vec::new)
                    .extend(entities);
            }
            result.text.push_str(&part.text);
            offset = end;
        }
        Ok(result)
    }
}

fn validate(text: &str, entities: Option<&[MessageEntity]>) -> Result<usize, FormattedTextError> {
    let Some(entities) = entities.filter(|entities| !entities.is_empty()) else {
        return Ok(text.encode_utf16().count());
    };
    let mut text_length = 0;
    let boundaries: Vec<_> = std::iter::once(0)
        .chain(text.chars().map(|character| {
            text_length += character.len_utf16();
            text_length
        }))
        .collect();
    let mut ranges = Vec::with_capacity(entities.len());
    for (entity_index, entity) in entities.iter().enumerate() {
        let (start, end) = range(entity, entity_index, text_length)?;
        for offset in [start, end] {
            if boundaries.binary_search(&offset).is_err() {
                return Err(FormattedTextError::InvalidUtf16Boundary {
                    entity_index,
                    offset,
                });
            }
        }
        ranges.push(EntityRange {
            start,
            end,
            index: entity_index,
        });
    }
    validate_nesting(entities, ranges)?;
    Ok(text_length)
}

fn range(
    entity: &MessageEntity,
    entity_index: usize,
    text_length: usize,
) -> Result<(usize, usize), FormattedTextError> {
    let invalid = || FormattedTextError::InvalidEntityRange {
        entity_index,
        offset: entity.offset,
        length: entity.length,
        text_length,
    };
    let start = usize::try_from(entity.offset).map_err(|_| invalid())?;
    let length = usize::try_from(entity.length).map_err(|_| invalid())?;
    let end = start.checked_add(length).ok_or_else(invalid)?;
    if length == 0 || end > text_length {
        return Err(invalid());
    }
    Ok((start, end))
}
