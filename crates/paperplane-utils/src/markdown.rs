use paperplane_types::{MessageEntity, MessageEntityType};

use crate::StyledText;
use crate::markup::{Event, events, is_date_time_format};

mod parse;

pub use parse::{MarkdownError, parse};

const RESERVED: &str = "_*[]()~`>#+-=|{}.!\\";

#[must_use]
pub fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        push_escaped(&mut escaped, character, RESERVED);
    }
    escaped
}

#[must_use]
pub fn render(text: &StyledText) -> String {
    render_entities(text.text(), text.entities())
}

pub(crate) fn render_entities(text: &str, entities: &[MessageEntity]) -> String {
    let events = events(text, entities);
    let quote_ends = quote_ends(&events);
    let mut writer = Writer {
        markup: String::with_capacity(text.len()),
        open: Vec::new(),
        line_start: true,
        previous: Previous::Other,
    };
    for (index, event) in events.iter().enumerate() {
        match event {
            Event::Text(text) => writer.text(text, events.get(index + 1)),
            Event::Open(entity) => writer.open(entity, quote_ends[index]),
            Event::Close(_) => writer.close(),
        }
    }
    writer.markup
}

fn push_escaped(markup: &mut String, character: char, reserved: &str) {
    if reserved.contains(character) {
        markup.push('\\');
    }
    markup.push(character);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QuoteEnd {
    Inside,
    After,
}

fn quote_ends(events: &[Event<'_>]) -> Vec<Option<QuoteEnd>> {
    let mut ends = vec![None; events.len()];
    let mut open = Vec::new();
    for (index, event) in events.iter().enumerate() {
        match event {
            Event::Text(_) => {}
            Event::Open(_) => open.push(index),
            Event::Close(_) => {
                if let Some(opened) = open.pop() {
                    ends[opened] = quote_end(events, index);
                }
            }
        }
    }
    ends
}

fn quote_end(events: &[Event<'_>], close: usize) -> Option<QuoteEnd> {
    let before = close.checked_sub(1).and_then(|index| events.get(index));
    if matches!(before, Some(Event::Text(text)) if text.ends_with('\n')) {
        return Some(QuoteEnd::Inside);
    }
    match events.get(close + 1) {
        None => Some(QuoteEnd::After),
        Some(Event::Text(text)) if text.starts_with('\n') => Some(QuoteEnd::After),
        Some(_) => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Syntax {
    Bold,
    Italic,
    Underline,
    Strikethrough,
    Spoiler,
    Code,
    Pre,
    Link { closing: String },
    Quote { expandable: bool, end: QuoteEnd },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Previous {
    Other,
    ItalicDelimiter,
    PreOpening,
    ClosedQuote,
    QuoteLineBreak,
}

struct Writer {
    markup: String,
    open: Vec<Option<Syntax>>,
    line_start: bool,
    previous: Previous,
}

impl Writer {
    fn top(&self) -> Option<&Syntax> {
        self.open.iter().rev().find_map(Option::as_ref)
    }

    fn in_code(&self) -> bool {
        matches!(self.top(), Some(Syntax::Code | Syntax::Pre))
    }

    fn in_quote(&self) -> bool {
        self.open
            .iter()
            .any(|syntax| matches!(syntax, Some(Syntax::Quote { .. })))
    }

    fn delimiter(&mut self, delimiter: &str, italic: bool) {
        if self.previous == Previous::ItalicDelimiter && delimiter.starts_with('_') {
            self.separator();
        }
        self.markup.push_str(delimiter);
        self.previous = if italic {
            Previous::ItalicDelimiter
        } else {
            Previous::Other
        };
    }

    fn separator(&mut self) {
        let separator = if self.top() == Some(&Syntax::Bold) {
            "~~"
        } else {
            "**"
        };
        self.markup.push_str(separator);
    }

    fn open(&mut self, entity: &MessageEntity, quote_end: Option<QuoteEnd>) {
        let syntax = self.syntax(entity, quote_end);
        match &syntax {
            None => {}
            Some(Syntax::Bold) => self.delimiter("*", false),
            Some(Syntax::Italic) => self.delimiter("_", true),
            Some(Syntax::Underline) => self.delimiter("__", false),
            Some(Syntax::Strikethrough) => self.delimiter("~", false),
            Some(Syntax::Spoiler) => self.delimiter("||", false),
            Some(Syntax::Code) => self.delimiter("`", false),
            Some(Syntax::Pre) => {
                self.delimiter("```", false);
                self.markup
                    .push_str(pre_language(entity).unwrap_or_default());
                self.markup.push('\n');
                self.previous = Previous::PreOpening;
            }
            Some(Syntax::Link { .. }) => {
                let opening = if is_media(entity) { "![" } else { "[" };
                self.delimiter(opening, false);
            }
            Some(Syntax::Quote { .. }) => {
                if self.previous == Previous::QuoteLineBreak {
                    self.separator();
                }
                self.delimiter(">", false);
            }
        }
        self.open.push(syntax);
    }

    fn syntax(&self, entity: &MessageEntity, quote_end: Option<QuoteEnd>) -> Option<Syntax> {
        if self.in_code() {
            return None;
        }
        let syntax = match &entity.kind {
            MessageEntityType::Bold => Syntax::Bold,
            MessageEntityType::Italic => Syntax::Italic,
            MessageEntityType::Underline => Syntax::Underline,
            MessageEntityType::Strikethrough => Syntax::Strikethrough,
            MessageEntityType::Spoiler => Syntax::Spoiler,
            MessageEntityType::Code => Syntax::Code,
            MessageEntityType::Pre => Syntax::Pre,
            MessageEntityType::Blockquote | MessageEntityType::ExpandableBlockquote => {
                if self.in_quote() || !self.line_start {
                    return None;
                }
                Syntax::Quote {
                    expandable: entity.kind == MessageEntityType::ExpandableBlockquote,
                    end: quote_end?,
                }
            }
            _ => Syntax::Link {
                closing: format!("]({})", link_target(entity)?),
            },
        };
        let repeats_top = matches!(
            syntax,
            Syntax::Bold
                | Syntax::Italic
                | Syntax::Underline
                | Syntax::Strikethrough
                | Syntax::Spoiler
        ) && self.top() == Some(&syntax);
        (!repeats_top).then_some(syntax)
    }

    fn close(&mut self) {
        match self.open.pop().flatten() {
            None
            | Some(Syntax::Quote {
                end: QuoteEnd::Inside,
                ..
            }) => {}
            Some(Syntax::Bold) => self.delimiter("*", false),
            Some(Syntax::Italic) => self.delimiter("_", true),
            Some(Syntax::Underline) => self.delimiter("__", false),
            Some(Syntax::Strikethrough) => self.delimiter("~", false),
            Some(Syntax::Spoiler) => self.delimiter("||", false),
            Some(Syntax::Code) => self.delimiter("`", false),
            Some(Syntax::Pre) => self.delimiter("```", false),
            Some(Syntax::Link { closing }) => self.delimiter(&closing, false),
            Some(Syntax::Quote {
                expandable,
                end: QuoteEnd::After,
            }) => {
                if expandable {
                    self.delimiter("||", false);
                }
                self.previous = Previous::ClosedQuote;
            }
        }
    }

    fn text(&mut self, text: &str, next: Option<&Event<'_>>) {
        let terminated_quote = match (next, self.open.last()) {
            (
                Some(Event::Close(_)),
                Some(Some(Syntax::Quote {
                    expandable,
                    end: QuoteEnd::Inside,
                })),
            ) => Some(*expandable),
            _ => None,
        };
        let in_code = self.in_code();
        let in_quote = self.in_quote();
        let last_character = text.len().saturating_sub(1);
        for (position, character) in text.char_indices() {
            let previous = std::mem::replace(&mut self.previous, Previous::Other);
            if in_code {
                if previous == Previous::PreOpening && character == '\r' {
                    self.markup.push('\\');
                }
                push_escaped(&mut self.markup, character, "`\\");
            } else if character == '\n' {
                let terminates = terminated_quote.filter(|_| position == last_character);
                if terminates == Some(true) {
                    self.markup.push_str("||");
                }
                self.markup.push('\n');
                if terminates.is_none() && in_quote {
                    self.markup.push('>');
                }
                if terminates.is_some() || previous == Previous::ClosedQuote {
                    self.previous = Previous::QuoteLineBreak;
                }
            } else {
                push_escaped(&mut self.markup, character, RESERVED);
            }
            if character != '\r' {
                self.line_start = character == '\n' && !in_code;
            }
        }
    }
}

fn is_media(entity: &MessageEntity) -> bool {
    matches!(
        entity.kind,
        MessageEntityType::CustomEmoji | MessageEntityType::DateTime
    )
}

fn pre_language(entity: &MessageEntity) -> Option<&str> {
    entity.language.as_deref().filter(|language| {
        !language.is_empty()
            && !language.chars().any(|character| {
                matches!(character, ' ' | '\t' | '\r' | '\n' | '\0' | '\x0b' | '`')
            })
    })
}

fn link_target(entity: &MessageEntity) -> Option<String> {
    let target = match &entity.kind {
        MessageEntityType::TextLink => entity.url.clone().filter(|url| !url.is_empty())?,
        MessageEntityType::TextMention => format!("tg://user?id={}", entity.user.as_ref()?.id),
        MessageEntityType::CustomEmoji => {
            let id = entity.custom_emoji_id.as_deref()?;
            id.parse::<i64>().ok().filter(|id| *id != 0)?;
            format!("tg://emoji?id={id}")
        }
        MessageEntityType::DateTime => {
            let unix = entity.unix_time.filter(|time| time.0 > 0)?.0;
            match entity.date_time_format.as_deref().unwrap_or_default() {
                "" => format!("tg://time?unix={unix}"),
                format if is_date_time_format(format) => {
                    format!("tg://time?unix={unix}&format={format}")
                }
                _ => return None,
            }
        }
        _ => return None,
    };
    let mut escaped = String::with_capacity(target.len());
    for character in target.chars() {
        push_escaped(&mut escaped, character, ")\\");
    }
    Some(escaped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quote_is_closed_by_its_own_last_line_break_or_by_the_one_right_after_it() {
        let quote = MessageEntity::new("blockquote", 0, 2);
        let bold = MessageEntity::new("bold", 0, 2);
        let inside = [
            Event::Open(&quote),
            Event::Text("a\n"),
            Event::Close(&quote),
        ];
        assert_eq!(quote_ends(&inside), [Some(QuoteEnd::Inside), None, None]);
        let after = [
            Event::Open(&quote),
            Event::Text("ab"),
            Event::Close(&quote),
            Event::Text("\nc"),
        ];
        assert_eq!(quote_ends(&after)[0], Some(QuoteEnd::After));
        assert_eq!(quote_ends(&after[..3])[0], Some(QuoteEnd::After));
        let unterminated = [
            Event::Open(&bold),
            Event::Open(&quote),
            Event::Text("ab"),
            Event::Close(&quote),
            Event::Close(&bold),
        ];
        assert_eq!(quote_ends(&unterminated)[1], None);
    }

    #[test]
    fn only_languages_the_parser_can_read_back_are_written() {
        let pre = |language: &str| MessageEntity::new("pre", 0, 1).language(language);
        assert_eq!(pre_language(&pre("c++")), Some("c++"));
        for unreadable in ["", "two words", "a`b", "line\nbreak"] {
            assert_eq!(pre_language(&pre(unreadable)), None, "{unreadable:?}");
        }
    }
}
