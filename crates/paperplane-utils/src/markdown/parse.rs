use paperplane_types::{MessageEntityType, UnixTime};

use crate::markup::is_date_time_format;
use crate::{StyledText, custom_emoji, date_time, date_time_with_format, entity, link};

const RESERVED: &[u8] = b"_*[]()~`>#+-=|{}.!\n";

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum MarkdownError {
    #[error(
        "character `{character}` at byte offset {offset} is reserved and must be escaped with `\\`"
    )]
    ReservedCharacter { character: char, offset: usize },
    #[error("can't find the end of the {} entity starting at byte offset {offset}", kind.as_ref())]
    UnclosedEntity {
        kind: MessageEntityType,
        offset: usize,
    },
    #[error("can't find the end of the URL starting at byte offset {offset}")]
    UnclosedUrl { offset: usize },
    #[error("entity at byte offset {offset} must be followed by a tg://emoji or tg://time URL")]
    MissingMediaUrl { offset: usize },
    #[error("`{url}` is not a valid tg://emoji or tg://time URL")]
    InvalidMediaUrl { url: String },
}

pub fn parse(markup: &str) -> Result<StyledText, MarkdownError> {
    let mut parser = Parser {
        markup,
        position: 0,
        open: Vec::new(),
        root: StyledText::default(),
        in_quote: false,
        line_start: true,
    };
    while parser.position < markup.len() {
        let byte = parser.at(0);
        if let Some(escaped) = parser.escaped() {
            parser.target().push(escaped);
            if escaped != '\r' {
                parser.line_start = escaped == '\n';
            }
            parser.position += 2;
        } else if !parser.is_reserved(byte) {
            parser.plain_text();
        } else if parser.ends_entity(byte) {
            parser.end_entity(byte)?;
        } else {
            parser.begin_entity(byte)?;
        }
    }
    parser.finish()
}

#[derive(Debug)]
enum Kind {
    Bold,
    Italic,
    Underline,
    Strikethrough,
    Spoiler,
    Code,
    Pre { language: Option<String> },
    Link,
    Media,
    Quote,
}

impl Kind {
    fn entity_type(&self) -> MessageEntityType {
        match self {
            Self::Bold => MessageEntityType::Bold,
            Self::Italic => MessageEntityType::Italic,
            Self::Underline => MessageEntityType::Underline,
            Self::Strikethrough => MessageEntityType::Strikethrough,
            Self::Spoiler => MessageEntityType::Spoiler,
            Self::Code => MessageEntityType::Code,
            Self::Pre { .. } => MessageEntityType::Pre,
            Self::Link => MessageEntityType::TextLink,
            Self::Media => MessageEntityType::CustomEmoji,
            Self::Quote => MessageEntityType::Blockquote,
        }
    }
}

#[derive(Debug)]
struct Frame {
    kind: Kind,
    offset: usize,
    content: StyledText,
}

impl Frame {
    fn unclosed(&self) -> MarkdownError {
        MarkdownError::UnclosedEntity {
            kind: self.kind.entity_type(),
            offset: self.offset,
        }
    }
}

struct Parser<'a> {
    markup: &'a str,
    position: usize,
    open: Vec<Frame>,
    root: StyledText,
    in_quote: bool,
    line_start: bool,
}

impl Parser<'_> {
    fn at(&self, distance: usize) -> u8 {
        self.markup
            .as_bytes()
            .get(self.position + distance)
            .copied()
            .unwrap_or_default()
    }

    fn escaped(&self) -> Option<char> {
        (self.at(0) == b'\\' && (1..=126).contains(&self.at(1))).then(|| char::from(self.at(1)))
    }

    fn target(&mut self) -> &mut StyledText {
        match self.open.last_mut() {
            Some(frame) => &mut frame.content,
            None => &mut self.root,
        }
    }

    fn in_code(&self) -> bool {
        matches!(
            self.open.last(),
            Some(Frame {
                kind: Kind::Code | Kind::Pre { .. },
                ..
            })
        )
    }

    fn is_reserved(&self, byte: u8) -> bool {
        if self.in_code() {
            byte == b'`'
        } else {
            RESERVED.contains(&byte)
        }
    }

    fn plain_text(&mut self) {
        let start = self.position;
        self.position += 1;
        while self.position < self.markup.len()
            && self.escaped().is_none()
            && !self.is_reserved(self.at(0))
        {
            self.position += 1;
        }
        let text = &self.markup[start..self.position];
        if text.chars().any(|character| character != '\r') {
            self.line_start = false;
        }
        let text = text.to_owned();
        self.target().push(text);
    }

    fn ends_entity(&self, byte: u8) -> bool {
        let Some(frame) = self.open.last() else {
            return false;
        };
        if self.in_quote && byte == b'\n' && self.at(1) != b'>' {
            return true;
        }
        match frame.kind {
            Kind::Bold => byte == b'*',
            Kind::Italic => byte == b'_' && self.at(1) != b'_',
            Kind::Underline => byte == b'_' && self.at(1) == b'_',
            Kind::Strikethrough => byte == b'~',
            Kind::Spoiler => byte == b'|' && self.at(1) == b'|',
            Kind::Code => byte == b'`',
            Kind::Pre { .. } => byte == b'`' && self.at(1) == b'`' && self.at(2) == b'`',
            Kind::Link | Kind::Media => byte == b']',
            Kind::Quote => false,
        }
    }

    fn begin_entity(&mut self, byte: u8) -> Result<(), MarkdownError> {
        let offset = self.position;
        let (kind, length) = match byte {
            b'_' if self.at(1) == b'_' => (Kind::Underline, 2),
            b'_' => (Kind::Italic, 1),
            b'*' => (Kind::Bold, 1),
            b'~' => (Kind::Strikethrough, 1),
            b'|' if self.at(1) == b'|' => (Kind::Spoiler, 2),
            b'[' => (Kind::Link, 1),
            b'!' if self.at(1) == b'[' => (Kind::Media, 2),
            b'`' if self.at(1) == b'`' && self.at(2) == b'`' => {
                self.position += 3;
                let language = self.pre_language();
                self.skip_line_break();
                (Kind::Pre { language }, 0)
            }
            b'`' => (Kind::Code, 1),
            b'\n' => {
                self.position += 1;
                self.target().push('\n');
                self.line_start = true;
                return Ok(());
            }
            b'>' if self.line_start && self.in_quote => {
                self.position += 1;
                return Ok(());
            }
            b'>' if self.line_start => {
                self.in_quote = true;
                (Kind::Quote, 1)
            }
            _ => {
                return Err(MarkdownError::ReservedCharacter {
                    character: char::from(byte),
                    offset,
                });
            }
        };
        self.position += length;
        self.open.push(Frame {
            kind,
            offset,
            content: StyledText::default(),
        });
        Ok(())
    }

    fn pre_language(&mut self) -> Option<String> {
        let start = self.position;
        let length = self.markup.as_bytes()[start..]
            .iter()
            .take_while(|byte| !is_space(**byte) && **byte != b'`')
            .count();
        let end = start + length;
        if length == 0 || end == self.markup.len() || self.markup.as_bytes()[end] == b'`' {
            return None;
        }
        self.position = end;
        Some(self.markup[start..end].to_owned())
    }

    fn skip_line_break(&mut self) {
        let is_break = |byte| matches!(byte, b'\n' | b'\r');
        if is_break(self.at(0)) {
            let paired = is_break(self.at(1)) && self.at(0) != self.at(1);
            self.position += if paired { 2 } else { 1 };
        }
    }

    fn end_entity(&mut self, byte: u8) -> Result<(), MarkdownError> {
        let expandable = byte == b'\n' && self.drop_expandability_mark()?;
        let Some(frame) = self.open.pop() else {
            return Ok(());
        };
        let content = frame.content;
        let closed = match frame.kind {
            Kind::Bold | Kind::Italic | Kind::Strikethrough | Kind::Code => {
                self.position += 1;
                entity(content, frame.kind.entity_type())
            }
            Kind::Underline | Kind::Spoiler => {
                self.position += 2;
                entity(content, frame.kind.entity_type())
            }
            Kind::Pre { language: None } => {
                self.position += 3;
                entity(content, MessageEntityType::Pre)
            }
            Kind::Pre {
                language: Some(language),
            } => {
                self.position += 3;
                with_language(entity(content, MessageEntityType::Pre), language)
            }
            Kind::Link => {
                self.position += 1;
                let url = if self.at(0) == b'(' {
                    self.url()?
                } else {
                    content.text().to_owned()
                };
                if content.is_empty() || url.is_empty() {
                    content
                } else {
                    link(content, url)
                }
            }
            Kind::Media => {
                self.position += 1;
                if self.at(0) != b'(' {
                    return Err(MarkdownError::MissingMediaUrl {
                        offset: frame.offset,
                    });
                }
                let url = self.url()?;
                media(content, &url).ok_or(MarkdownError::InvalidMediaUrl { url })?
            }
            Kind::Quote => {
                self.position += 1;
                self.in_quote = false;
                self.line_start = true;
                let mut content = content;
                content.push('\n');
                quote(content, expandable)
            }
        };
        self.target().push(closed);
        Ok(())
    }

    fn drop_expandability_mark(&mut self) -> Result<bool, MarkdownError> {
        match self.open.pop() {
            Some(frame) if matches!(frame.kind, Kind::Quote) => {
                self.open.push(frame);
                Ok(false)
            }
            Some(frame) => {
                let distance = self.position - frame.offset;
                let is_mark = matches!(frame.kind, Kind::Spoiler)
                    && (distance == 2 || (distance == 3 && frame.content.text() == "\r"));
                match self.open.last() {
                    Some(parent) if is_mark && matches!(parent.kind, Kind::Quote) => {
                        self.target().push(frame.content);
                        Ok(true)
                    }
                    Some(parent) if is_mark => Err(parent.unclosed()),
                    _ => Err(frame.unclosed()),
                }
            }
            None => Ok(false),
        }
    }

    fn url(&mut self) -> Result<String, MarkdownError> {
        self.position += 1;
        let offset = self.position;
        let mut url = String::new();
        loop {
            if let Some(escaped) = self.escaped() {
                url.push(escaped);
                self.position += 2;
                continue;
            }
            match self.markup[self.position..].chars().next() {
                None => return Err(MarkdownError::UnclosedUrl { offset }),
                Some(')') => {
                    self.position += 1;
                    return Ok(url);
                }
                Some(character) => {
                    url.push(character);
                    self.position += character.len_utf8();
                }
            }
        }
    }

    fn finish(mut self) -> Result<StyledText, MarkdownError> {
        if self.in_quote {
            let marked = self.open.last().is_some_and(|frame| {
                matches!(frame.kind, Kind::Spoiler) && frame.offset + 2 == self.markup.len()
            });
            if marked {
                self.open.pop();
            }
            if let Some(frame) = self.open.pop_if(|frame| matches!(frame.kind, Kind::Quote)) {
                let closed = quote(frame.content, marked);
                self.target().push(closed);
            }
        }
        match self.open.last() {
            Some(frame) => Err(frame.unclosed()),
            None => Ok(self.root),
        }
    }
}

fn with_language(content: StyledText, language: String) -> StyledText {
    let (text, mut entities) = content.into_parts();
    if let Some(pre) = entities.first_mut() {
        pre.language = Some(language);
    }
    StyledText::from_nested_parts(text, entities)
}

fn quote(content: StyledText, expandable: bool) -> StyledText {
    let kind = if expandable {
        MessageEntityType::ExpandableBlockquote
    } else {
        MessageEntityType::Blockquote
    };
    entity(content, kind)
}

fn media(content: StyledText, url: &str) -> Option<StyledText> {
    let parameter = |host: &str, name: &str| {
        let (address, query) = url.split_once('?')?;
        address
            .eq_ignore_ascii_case(&format!("tg://{host}"))
            .then(|| {
                query
                    .split('&')
                    .filter_map(|pair| pair.split_once('='))
                    .find_map(|(key, value)| (key == name).then_some(value))
            })
    };
    if let Some(id) = parameter("emoji", "id") {
        let id = id.filter(|id| id.parse::<i64>().is_ok_and(|id| id != 0))?;
        return Some(custom_emoji(content, id));
    }
    let unix = parameter("time", "unix")??
        .parse::<i64>()
        .ok()
        .filter(|unix| *unix > 0)?;
    let format = parameter("time", "format")?.unwrap_or_default();
    if !is_date_time_format(format) {
        return None;
    }
    Some(if format.is_empty() {
        date_time(content, UnixTime(unix))
    } else {
        date_time_with_format(content, UnixTime(unix), format)
    })
}

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n' | 0x0b | 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_urls_select_custom_emoji_or_date_time_by_host() {
        let content = || StyledText::plain("x");
        assert_eq!(
            media(content(), "TG://EMOJI?x=1&id=5"),
            Some(custom_emoji("x", "5"))
        );
        assert_eq!(
            media(content(), "tg://time?format=wD&unix=7"),
            Some(date_time_with_format("x", UnixTime(7), "wD"))
        );
        assert_eq!(
            media(content(), "tg://time?unix=7"),
            Some(date_time("x", UnixTime(7)))
        );
        for invalid in [
            "tg://emoji",
            "tg://emoji?id=",
            "tg://emoji?id=x",
            "tg://time?unix=-1",
            "tg://time?format=t",
            "tg://user?id=5",
            "https://example.com/?id=5",
        ] {
            assert_eq!(media(content(), invalid), None, "{invalid}");
        }
    }

    #[test]
    fn a_language_needs_text_after_it_and_one_line_break_is_skipped() {
        let language = |markup: &'static str| {
            let mut parser = Parser {
                markup,
                position: 0,
                open: Vec::new(),
                root: StyledText::default(),
                in_quote: false,
                line_start: true,
            };
            let language = parser.pre_language();
            parser.skip_line_break();
            (language, parser.position)
        };
        assert_eq!(language("rust\nx"), (Some("rust".to_owned()), 5));
        assert_eq!(language("rust\r\nx"), (Some("rust".to_owned()), 6));
        assert_eq!(language("rust\n\nx"), (Some("rust".to_owned()), 5));
        assert_eq!(language("rust"), (None, 0));
        assert_eq!(language("rust`"), (None, 0));
        assert_eq!(language("\nrust"), (None, 1));
    }
}
