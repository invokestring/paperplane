use paperplane_types::{MessageEntity, MessageEntityType, UnixTime};

use crate::markup::is_date_time_format;
use crate::{StyledText, custom_emoji, date_time, date_time_with_format, entity, link};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum HtmlError {
    #[error("unclosed start tag at byte offset {offset}")]
    UnclosedStartTag { offset: usize },
    #[error("unsupported start tag `{tag}` at byte offset {offset}")]
    UnsupportedTag { tag: String, offset: usize },
    #[error("empty attribute name in the tag `{tag}` at byte offset {offset}")]
    EmptyAttributeName { tag: String, offset: usize },
    #[error("unquoted attribute value at byte offset {offset} must be followed by a space or `>`")]
    InvalidAttributeValue { offset: usize },
    #[error("tag `span` at byte offset {offset} must have class `tg-spoiler`")]
    SpanWithoutSpoilerClass { offset: usize },
    #[error("unexpected end tag at byte offset {offset}")]
    UnexpectedEndTag { offset: usize },
    #[error("unclosed end tag at byte offset {offset}")]
    UnclosedEndTag { offset: usize },
    #[error(
        "unmatched end tag at byte offset {offset}: expected `</{expected}>`, found `</{found}>`"
    )]
    UnmatchedEndTag {
        offset: usize,
        expected: String,
        found: String,
    },
    #[error("start tag `{tag}` at byte offset {offset} has no end tag")]
    MissingEndTag { tag: String, offset: usize },
    #[error("custom emoji identifier `{value}` is not a nonzero integer")]
    InvalidCustomEmojiId { value: String },
    #[error("date-time format `{format}` does not match r|w?[dD]?[tT]?")]
    InvalidDateTimeFormat { format: String },
    #[error("character reference at byte offset {offset} is a surrogate code point")]
    SurrogateCharacterReference { offset: usize },
}

pub fn parse(markup: &str) -> Result<StyledText, HtmlError> {
    let mut parser = Parser {
        markup,
        position: 0,
        open: Vec::new(),
        root: StyledText::default(),
    };
    while let Some(byte) = parser.peek() {
        match byte {
            b'<' if parser.peek_after(1) == Some(b'/') => parser.end_tag()?,
            b'<' => parser.start_tag()?,
            b'&' => {
                let character = parser.character_reference()?;
                parser.target().push(character);
            }
            _ => parser.literal_text(),
        }
    }
    match parser.open.pop() {
        Some(frame) => Err(HtmlError::MissingEndTag {
            tag: frame.name,
            offset: frame.offset,
        }),
        None => Ok(without_code_languages(parser.root)),
    }
}

#[derive(Debug)]
enum Element {
    Entity(MessageEntityType),
    Span,
    Blockquote,
    Link,
    CustomEmoji,
    DateTime,
    Pre,
    Code,
}

impl Element {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "b" | "strong" => Self::Entity(MessageEntityType::Bold),
            "i" | "em" => Self::Entity(MessageEntityType::Italic),
            "u" | "ins" => Self::Entity(MessageEntityType::Underline),
            "s" | "strike" | "del" => Self::Entity(MessageEntityType::Strikethrough),
            "tg-spoiler" => Self::Entity(MessageEntityType::Spoiler),
            "span" => Self::Span,
            "blockquote" => Self::Blockquote,
            "a" => Self::Link,
            "tg-emoji" => Self::CustomEmoji,
            "tg-time" => Self::DateTime,
            "pre" => Self::Pre,
            "code" => Self::Code,
            _ => return None,
        })
    }
}

#[derive(Debug)]
enum Tag {
    Entity(MessageEntityType),
    Link { href: String },
    CustomEmoji { id: String },
    DateTime { unix: i64, format: String },
    Pre,
    Code { language: String },
}

#[derive(Debug)]
struct Frame {
    name: String,
    offset: usize,
    tag: Tag,
    content: StyledText,
}

#[derive(Debug)]
struct Attribute {
    name: String,
    value: Option<String>,
}

struct Parser<'a> {
    markup: &'a str,
    position: usize,
    open: Vec<Frame>,
    root: StyledText,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.peek_after(0)
    }

    fn peek_after(&self, distance: usize) -> Option<u8> {
        self.markup
            .as_bytes()
            .get(self.position + distance)
            .copied()
    }

    fn skip_while(&mut self, accept: impl Fn(u8) -> bool) {
        while self.peek().is_some_and(&accept) {
            self.position += 1;
        }
    }

    fn take_while(&mut self, accept: impl Fn(u8) -> bool) -> &str {
        let start = self.position;
        self.skip_while(accept);
        &self.markup[start..self.position]
    }

    fn take_text_until(&mut self, stops: impl Fn(u8) -> bool) -> &str {
        let start = self.position;
        self.position += 1;
        self.skip_while(|byte| !stops(byte));
        &self.markup[start..self.position]
    }

    fn skip_spaces(&mut self) {
        self.skip_while(is_space);
    }

    fn target(&mut self) -> &mut StyledText {
        match self.open.last_mut() {
            Some(frame) => &mut frame.content,
            None => &mut self.root,
        }
    }

    fn literal_text(&mut self) {
        let text = self
            .take_text_until(|byte| matches!(byte, b'<' | b'&'))
            .to_owned();
        self.target().push(text);
    }

    fn character_reference(&mut self) -> Result<char, HtmlError> {
        let (character, next) =
            decode_reference(self.markup, self.position)?.unwrap_or(('&', self.position + 1));
        self.position = next;
        Ok(character)
    }

    fn start_tag(&mut self) -> Result<(), HtmlError> {
        let offset = self.position;
        self.position += 1;
        let name = self
            .take_while(|byte| !is_space(byte) && byte != b'>')
            .to_ascii_lowercase();
        if self.peek().is_none() {
            return Err(HtmlError::UnclosedStartTag { offset });
        }
        let Some(element) = Element::named(&name) else {
            return Err(HtmlError::UnsupportedTag { tag: name, offset });
        };
        let attributes = self.attributes(&name, offset)?;
        let tag = Tag::new(element, &attributes, offset)?;
        self.open.push(Frame {
            name,
            offset,
            tag,
            content: StyledText::default(),
        });
        Ok(())
    }

    fn attributes(&mut self, tag: &str, offset: usize) -> Result<Vec<Attribute>, HtmlError> {
        let mut attributes = Vec::new();
        loop {
            self.skip_spaces();
            match self.peek() {
                None => return Err(HtmlError::UnclosedStartTag { offset }),
                Some(b'>') => {
                    self.position += 1;
                    return Ok(attributes);
                }
                Some(_) => attributes.push(self.attribute(tag, offset)?),
            }
        }
    }

    fn attribute(&mut self, tag: &str, offset: usize) -> Result<Attribute, HtmlError> {
        let name = self
            .take_while(|byte| {
                !is_space(byte) && !matches!(byte, b'=' | b'>' | b'/' | b'"' | b'\'')
            })
            .to_owned();
        if name.is_empty() {
            return Err(HtmlError::EmptyAttributeName {
                tag: tag.to_owned(),
                offset,
            });
        }
        self.skip_spaces();
        if self.peek() != Some(b'=') {
            return Ok(Attribute { name, value: None });
        }
        self.position += 1;
        self.skip_spaces();
        let value = match self.peek() {
            None => return Err(HtmlError::UnclosedStartTag { offset }),
            Some(quote @ (b'"' | b'\'')) => self.quoted_value(quote, offset)?,
            Some(_) => self.name_token()?,
        };
        Ok(Attribute {
            name,
            value: Some(value),
        })
    }

    fn quoted_value(&mut self, quote: u8, offset: usize) -> Result<String, HtmlError> {
        self.position += 1;
        let mut value = String::new();
        loop {
            match self.peek() {
                None => return Err(HtmlError::UnclosedStartTag { offset }),
                Some(byte) if byte == quote => {
                    self.position += 1;
                    return Ok(value);
                }
                Some(b'&') => value.push(self.character_reference()?),
                Some(_) => {
                    value.push_str(self.take_text_until(|byte| byte == quote || byte == b'&'));
                }
            }
        }
    }

    fn name_token(&mut self) -> Result<String, HtmlError> {
        let offset = self.position;
        let token = self
            .take_while(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
            .to_ascii_lowercase();
        match self.peek() {
            Some(byte) if !is_space(byte) && byte != b'>' => {
                Err(HtmlError::InvalidAttributeValue { offset })
            }
            _ => Ok(token),
        }
    }

    fn end_tag(&mut self) -> Result<(), HtmlError> {
        let offset = self.position;
        let Some(frame) = self.open.pop() else {
            return Err(HtmlError::UnexpectedEndTag { offset });
        };
        self.position += 2;
        let name = self
            .take_while(|byte| !is_space(byte) && byte != b'>')
            .to_ascii_lowercase();
        self.skip_spaces();
        if self.peek() != Some(b'>') {
            return Err(HtmlError::UnclosedEndTag { offset });
        }
        self.position += 1;
        if !name.is_empty() && name != frame.name {
            return Err(HtmlError::UnmatchedEndTag {
                offset,
                expected: frame.name,
                found: name,
            });
        }
        let closed = frame.close()?;
        self.target().push(closed);
        Ok(())
    }
}

impl Tag {
    fn new(element: Element, attributes: &[Attribute], offset: usize) -> Result<Self, HtmlError> {
        let last_value = |name: &str, prefix: &str| {
            attributes
                .iter()
                .rev()
                .filter(|attribute| attribute.name == name)
                .find_map(|attribute| attribute.value.as_deref()?.strip_prefix(prefix))
                .unwrap_or_default()
                .to_owned()
        };
        Ok(match element {
            Element::Entity(kind) => Self::Entity(kind),
            Element::Span if last_value("class", "tg-") == "spoiler" => {
                Self::Entity(MessageEntityType::Spoiler)
            }
            Element::Span => return Err(HtmlError::SpanWithoutSpoilerClass { offset }),
            Element::Blockquote
                if attributes
                    .iter()
                    .any(|attribute| attribute.name == "expandable") =>
            {
                Self::Entity(MessageEntityType::ExpandableBlockquote)
            }
            Element::Blockquote => Self::Entity(MessageEntityType::Blockquote),
            Element::Link => Self::Link {
                href: last_value("href", ""),
            },
            Element::CustomEmoji => Self::CustomEmoji {
                id: last_value("emoji-id", ""),
            },
            Element::DateTime => Self::DateTime {
                unix: last_value("unix", "").parse().unwrap_or_default(),
                format: last_value("format", ""),
            },
            Element::Pre => Self::Pre,
            Element::Code => Self::Code {
                language: last_value("class", "language-"),
            },
        })
    }
}

impl Frame {
    fn close(self) -> Result<StyledText, HtmlError> {
        let content = self.content;
        if content.is_empty() {
            return Ok(content);
        }
        Ok(match self.tag {
            Tag::Entity(kind) => entity(content, kind),
            Tag::Link { href } if href.is_empty() => {
                let url = content.text().to_owned();
                link(content, url)
            }
            Tag::Link { href } => link(content, href),
            Tag::CustomEmoji { id } => {
                if !id.parse::<i64>().is_ok_and(|id| id != 0) {
                    return Err(HtmlError::InvalidCustomEmojiId { value: id });
                }
                custom_emoji(content, id)
            }
            Tag::DateTime { format, .. } if !is_date_time_format(&format) => {
                return Err(HtmlError::InvalidDateTimeFormat { format });
            }
            Tag::DateTime { unix, .. } if unix <= 0 => content,
            Tag::DateTime { unix, format } if format.is_empty() => {
                date_time(content, UnixTime(unix))
            }
            Tag::DateTime { unix, format } => {
                date_time_with_format(content, UnixTime(unix), format)
            }
            Tag::Pre => match spanning_entity(&content) {
                Some(code) if code.kind == MessageEntityType::Code && code.language.is_some() => {
                    map_spanning_entity(content, |code| code.kind = MessageEntityType::Pre)
                }
                _ => entity(content, MessageEntityType::Pre),
            },
            Tag::Code { language } if language.is_empty() => {
                entity(content, MessageEntityType::Code)
            }
            Tag::Code { language } => match spanning_entity(&content) {
                Some(pre) if pre.kind == MessageEntityType::Pre && pre.language.is_none() => {
                    map_spanning_entity(content, |pre| pre.language = Some(language))
                }
                _ => map_spanning_entity(entity(content, MessageEntityType::Code), |code| {
                    code.language = Some(language);
                }),
            },
        })
    }
}

fn spanning_entity(content: &StyledText) -> Option<&MessageEntity> {
    content
        .entities()
        .first()
        .filter(|entity| entity.offset == 0 && entity.length == content.utf16_len())
}

fn map_spanning_entity(content: StyledText, change: impl FnOnce(&mut MessageEntity)) -> StyledText {
    let (text, mut entities) = content.into_parts();
    if let Some(entity) = entities.first_mut() {
        change(entity);
    }
    StyledText::from_nested_parts(text, entities)
}

fn without_code_languages(text: StyledText) -> StyledText {
    let (text, mut entities) = text.into_parts();
    for entity in &mut entities {
        if entity.kind == MessageEntityType::Code {
            entity.language = None;
        }
    }
    StyledText::from_nested_parts(text, entities)
}

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n' | 0x0b | 0)
}

fn decode_reference(markup: &str, position: usize) -> Result<Option<(char, usize)>, HtmlError> {
    let bytes = markup.as_bytes();
    let digits = |start: usize, radix: u32| {
        bytes[start..]
            .iter()
            .take_while(|byte| char::from(**byte).is_digit(radix))
            .count()
    };
    let (code, end) = if bytes.get(position + 1) == Some(&b'#') {
        let (start, radix) = match bytes.get(position + 2) {
            Some(b'x' | b'X') => (position + 3, 16),
            _ => (position + 2, 10),
        };
        let end = start + digits(start, radix);
        if end - position >= 10 {
            return Ok(None);
        }
        let code = u32::from_str_radix(&markup[start..end], radix).unwrap_or_default();
        if code == 0 || code >= 0x0010_ffff {
            return Ok(None);
        }
        (code, end)
    } else {
        let start = position + 1;
        let end = start
            + bytes[start..]
                .iter()
                .take_while(|byte| byte.is_ascii_alphabetic())
                .count();
        let code = match &markup[start..end] {
            "lt" => '<',
            "gt" => '>',
            "amp" => '&',
            "quot" => '"',
            _ => return Ok(None),
        };
        (u32::from(code), end)
    };
    let character =
        char::from_u32(code).ok_or(HtmlError::SurrogateCharacterReference { offset: position })?;
    let next = if bytes.get(end) == Some(&b';') {
        end + 1
    } else {
        end
    };
    Ok(Some((character, next)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_decode_only_supported_names_and_bounded_numbers() {
        assert_eq!(decode_reference("&amp;x", 0), Ok(Some(('&', 5))));
        assert_eq!(decode_reference("a&lt b", 1), Ok(Some(('<', 4))));
        assert_eq!(decode_reference("a&ltb", 1), Ok(None));
        assert_eq!(decode_reference("&#x41;", 0), Ok(Some(('A', 6))));
        assert_eq!(
            decode_reference("&#1114110;", 0),
            Ok(Some(('\u{10FFFE}', 10)))
        );
        for literal in [
            "&",
            "&#",
            "&#x",
            "&#0;",
            "&#1114111;",
            "&#000000065;",
            "&AMP;",
            "&nbsp;",
        ] {
            assert_eq!(decode_reference(literal, 0), Ok(None), "{literal}");
        }
        assert_eq!(
            decode_reference("&#xDFFF;", 0),
            Err(HtmlError::SurrogateCharacterReference { offset: 0 })
        );
    }

    #[test]
    fn the_last_matching_attribute_decides_the_tag() {
        let attribute = |name: &str, value: Option<&str>| Attribute {
            name: name.to_owned(),
            value: value.map(str::to_owned),
        };
        let link = Tag::new(
            Element::Link,
            &[
                attribute("href", Some("first")),
                attribute("href", Some("second")),
                attribute("href", None),
            ],
            0,
        )
        .unwrap();
        assert!(matches!(link, Tag::Link { href } if href == "second"));
        let code = Tag::new(
            Element::Code,
            &[
                attribute("class", Some("language-rust")),
                attribute("class", Some("other")),
            ],
            0,
        )
        .unwrap();
        assert!(matches!(code, Tag::Code { language } if language == "rust"));
    }
}
