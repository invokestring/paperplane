use paperplane_types::{Message, MessageEntity};

use crate::{html, markdown};

pub trait MessageTextExt {
    fn html_text(&self) -> String;

    fn markdown_text(&self) -> String;
}

impl MessageTextExt for Message {
    fn html_text(&self) -> String {
        let (text, entities) = formatted_content(self);
        html::render_entities(text, entities)
    }

    fn markdown_text(&self) -> String {
        let (text, entities) = formatted_content(self);
        markdown::render_entities(text, entities)
    }
}

fn formatted_content(message: &Message) -> (&str, &[MessageEntity]) {
    match (&message.text, &message.caption) {
        (Some(text), _) => (text, &message.entities),
        (None, Some(caption)) => (caption, &message.caption_entities),
        (None, None) => ("", &[]),
    }
}
