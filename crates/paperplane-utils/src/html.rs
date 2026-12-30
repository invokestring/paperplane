use paperplane_types::{MessageEntity, MessageEntityType};

use crate::StyledText;
use crate::markup::{Event, events, is_date_time_format};

mod parse;

pub use parse::{HtmlError, parse};

#[must_use]
pub fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    push_escaped(&mut escaped, text);
    escaped
}

#[must_use]
pub fn render(text: &StyledText) -> String {
    render_entities(text.text(), text.entities())
}

pub(crate) fn render_entities(text: &str, entities: &[MessageEntity]) -> String {
    let mut markup = String::with_capacity(text.len());
    for event in events(text, entities) {
        match event {
            Event::Text(text) => push_escaped(&mut markup, text),
            Event::Open(entity) => {
                if let Some((opening, _)) = tags(entity) {
                    markup.push_str(&opening);
                }
            }
            Event::Close(entity) => {
                if let Some((_, closing)) = tags(entity) {
                    markup.push_str(closing);
                }
            }
        }
    }
    markup
}

fn push_escaped(markup: &mut String, text: &str) {
    for character in text.chars() {
        match character {
            '&' => markup.push_str("&amp;"),
            '<' => markup.push_str("&lt;"),
            '>' => markup.push_str("&gt;"),
            '"' => markup.push_str("&quot;"),
            other => markup.push(other),
        }
    }
}

fn tags(entity: &MessageEntity) -> Option<(String, &'static str)> {
    let fixed = |opening: &str, closing| Some((opening.to_owned(), closing));
    match &entity.kind {
        MessageEntityType::Bold => fixed("<b>", "</b>"),
        MessageEntityType::Italic => fixed("<i>", "</i>"),
        MessageEntityType::Underline => fixed("<u>", "</u>"),
        MessageEntityType::Strikethrough => fixed("<s>", "</s>"),
        MessageEntityType::Spoiler => fixed("<tg-spoiler>", "</tg-spoiler>"),
        MessageEntityType::Code => fixed("<code>", "</code>"),
        MessageEntityType::Blockquote => fixed("<blockquote>", "</blockquote>"),
        MessageEntityType::ExpandableBlockquote => {
            fixed("<blockquote expandable>", "</blockquote>")
        }
        MessageEntityType::Pre => Some(match non_empty(entity.language.as_deref()) {
            Some(language) => (
                format!("<pre><code class=\"language-{}\">", escape(language)),
                "</code></pre>",
            ),
            None => ("<pre>".to_owned(), "</pre>"),
        }),
        MessageEntityType::TextLink => entity
            .url
            .as_deref()
            .map(|url| (format!("<a href=\"{}\">", escape(url)), "</a>")),
        MessageEntityType::TextMention => entity
            .user
            .as_ref()
            .map(|user| (format!("<a href=\"tg://user?id={}\">", user.id), "</a>")),
        MessageEntityType::CustomEmoji => entity
            .custom_emoji_id
            .as_deref()
            .filter(|id| id.parse::<i64>().is_ok_and(|id| id != 0))
            .map(|id| {
                (
                    format!("<tg-emoji emoji-id=\"{}\">", escape(id)),
                    "</tg-emoji>",
                )
            }),
        MessageEntityType::DateTime => {
            let time = entity.unix_time.filter(|time| time.0 > 0)?;
            let format = match non_empty(entity.date_time_format.as_deref()) {
                Some(format) if is_date_time_format(format) => {
                    format!(" format=\"{}\"", escape(format))
                }
                Some(_) => return None,
                None => String::new(),
            };
            Some((
                format!("<tg-time unix=\"{}\"{format}>", time.0),
                "</tg-time>",
            ))
        }
        _ => None,
    }
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entities_without_their_required_data_have_no_tag() {
        for kind in [
            "text_link",
            "text_mention",
            "custom_emoji",
            "date_time",
            "mention",
        ] {
            assert_eq!(tags(&MessageEntity::new(kind, 0, 1)), None, "{kind}");
        }
        assert_eq!(
            tags(&MessageEntity::new("pre", 0, 1).language("")),
            Some(("<pre>".to_owned(), "</pre>"))
        );
    }
}
