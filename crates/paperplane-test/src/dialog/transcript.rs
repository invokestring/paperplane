use serde_json::Value;

use super::markup::{INLINE_KEYBOARD, REPLY_KEYBOARD, button_rows, inline_buttons, label};
use super::outgoing::Outgoing;
use crate::telegram::{Parameters, attachment_fields};

const RENDERED_PARAMETERS: [&str; 8] = [
    "chat_id",
    "message_id",
    "parse_mode",
    "show_alert",
    "text",
    "caption",
    "reply_markup",
    "callback_query_id",
];

#[derive(Debug)]
pub(crate) struct Incoming {
    pub(crate) before: usize,
    pub(crate) update: Value,
}

pub(crate) fn render(incoming: &[Incoming], requests: &[Outgoing]) -> String {
    let mut transcript = Transcript::default();
    let mut incoming = incoming.iter().peekable();
    for request in requests {
        while let Some(event) = incoming.next_if(|event| event.before <= request.index) {
            transcript.received(&event.update);
        }
        transcript.requested(request);
    }
    for event in incoming {
        transcript.received(&event.update);
    }
    transcript.lines.join("\n")
}

fn present(value: &Value) -> bool {
    value.as_array().is_none_or(|items| !items.is_empty())
}

fn multiline(text: &str) -> String {
    text.replace('\n', "\n  | ")
}

fn sender(user: &Value, chat: &Value) -> String {
    match (user["first_name"].as_str(), chat["title"].as_str()) {
        (Some(name), Some(title)) => format!("{name} ({title})"),
        (Some(name), None) => name.to_owned(),
        (None, Some(title)) => title.to_owned(),
        (None, None) => format!("chat {}", chat["id"]),
    }
}

fn content(message: &Value) -> String {
    let mut parts: Vec<String> = attachment_fields()
        .filter(|field| message.get(field).is_some_and(present))
        .map(|field| format!("[{field}]"))
        .collect();
    if message.get("media_group_id").is_some() {
        parts.push("(album)".to_owned());
    }
    let written = message["text"].as_str().or(message["caption"].as_str());
    parts.extend(written.map(multiline));
    parts.join(" ")
}

fn clicked(query: &Value) -> &str {
    inline_buttons(&query["message"])
        .find(|button| button["callback_data"] == query["data"])
        .and_then(label)
        .or(query["data"].as_str())
        .unwrap_or_default()
}

fn target(chat_id: &Value) -> String {
    match chat_id {
        Value::String(username) => format!(" @{}", username.trim_start_matches('@')),
        other => format!(" @{other}"),
    }
}

fn keyboard_rows(markup: &Value) -> Vec<String> {
    let row = |buttons: &Vec<Value>| -> String {
        buttons
            .iter()
            .filter_map(label)
            .map(|label| format!("[{label}]"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let inline = button_rows(markup, INLINE_KEYBOARD).map(|buttons| format!("  {}", row(buttons)));
    let reply = button_rows(markup, REPLY_KEYBOARD).map(|buttons| format!("  ⌨ {}", row(buttons)));
    let mut rows: Vec<String> = inline.chain(reply).collect();
    if markup["remove_keyboard"] == true {
        rows.push("  ⌨ removed".to_owned());
    }
    if rows.is_empty() {
        rows.push(format!("  {markup}"));
    }
    rows
}

fn plain_reply(parameters: &Parameters) -> Option<i64> {
    let reply = parameters.get("reply_parameters")?.as_object()?;
    let message_id = reply.get("message_id")?.as_i64()?;
    (reply.len() == 1).then_some(message_id)
}

fn unrendered(parameters: &Parameters) -> Option<Value> {
    let replied = plain_reply(parameters).is_some();
    let rest: Parameters = parameters
        .iter()
        .filter(|(name, _)| !RENDERED_PARAMETERS.contains(&name.as_str()))
        .filter(|(name, _)| !(replied && *name == "reply_parameters"))
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    (!rest.is_empty()).then_some(Value::Object(rest))
}

#[derive(Debug, Default)]
struct Transcript {
    lines: Vec<String>,
    chat: Value,
}

impl Transcript {
    fn received(&mut self, update: &Value) {
        let event = update
            .as_object()
            .and_then(|fields| fields.iter().find(|(name, _)| *name != "update_id"));
        let Some((kind, event)) = event else {
            self.lines.push("→ [update]".to_owned());
            return;
        };
        let line = if kind == "callback_query" {
            let message = &event["message"];
            self.chat = message["chat"]["id"].clone();
            let sender = sender(&event["from"], &message["chat"]);
            format!("→ {sender}: [click] {}", clicked(event))
        } else if event.get("message_id").is_some() && event.get("chat").is_some() {
            self.chat = event["chat"]["id"].clone();
            let sender = sender(&event["from"], &event["chat"]);
            let label = match kind.as_str() {
                "message" | "channel_post" => String::new(),
                other => format!(" [{other}]"),
            };
            format!("→ {sender}{label}: {}", content(event))
        } else {
            format!("→ [{kind}]")
        };
        self.lines.push(line);
    }

    fn requested(&mut self, request: &Outgoing) {
        let rest = unrendered(&request.parameters).map(|rest| format!(" {rest}"));
        let written = request
            .text("text")
            .or_else(|| request.text("caption"))
            .map(|written| format!(": {}", multiline(written)));
        self.lines.push(format!(
            "← {}{}{}{}",
            request.method(),
            self.marks(request).concat(),
            rest.unwrap_or_default(),
            written.unwrap_or_default()
        ));
        if let Some(markup) = request.parameters.get("reply_markup") {
            self.lines.extend(keyboard_rows(markup));
        }
    }

    fn marks(&self, request: &Outgoing) -> Vec<String> {
        let parameters = &request.parameters;
        let chat = parameters
            .get("chat_id")
            .filter(|chat_id| **chat_id != self.chat)
            .map(target);
        let message = parameters
            .get("message_id")
            .map(|message_id| format!(" #{message_id}"));
        let reply = plain_reply(parameters).map(|message_id| format!(" ↩ #{message_id}"));
        let mode = request.text("parse_mode").map(|mode| format!(" ({mode})"));
        let alert = (parameters.get("show_alert") == Some(&Value::Bool(true)))
            .then(|| " (alert)".to_owned());
        [chat, message, reply, mode, alert]
            .into_iter()
            .flatten()
            .collect()
    }
}
