use serde_json::Value;

use super::markup::{INLINE_KEYBOARD, REPLY_KEYBOARD, button_rows, label};
use super::outgoing::Outgoing;

fn labels(markup: &Value, keyboard: &str) -> Vec<String> {
    button_rows(markup, keyboard)
        .flatten()
        .filter_map(label)
        .map(str::to_owned)
        .collect()
}

#[derive(Debug, Clone)]
pub struct ExpectedMessage {
    request: Outgoing,
    last_sent: Option<i64>,
}

impl ExpectedMessage {
    pub(crate) fn new(request: Outgoing, last_sent: Option<i64>) -> Self {
        Self { request, last_sent }
    }

    pub fn method(&self) -> &'static str {
        self.request.method()
    }

    pub fn written(&self) -> Option<&str> {
        self.request
            .text("text")
            .or_else(|| self.request.text("caption"))
    }

    pub fn buttons(&self) -> Vec<String> {
        let Some(markup) = self.request.parameters.get("reply_markup") else {
            return Vec::new();
        };
        let mut buttons = labels(markup, INLINE_KEYBOARD);
        buttons.extend(labels(markup, REPLY_KEYBOARD));
        buttons
    }

    #[track_caller]
    pub fn text(&self, expected: impl AsRef<str>) -> &Self {
        assert_eq!(
            self.written(),
            Some(expected.as_ref()),
            "{} carries a different text",
            self.method()
        );
        self
    }

    #[track_caller]
    pub fn text_contains(&self, part: impl AsRef<str>) -> &Self {
        let written = self.written().unwrap_or_default();
        assert!(
            written.contains(part.as_ref()),
            "{} text {written:?} does not contain {:?}",
            self.method(),
            part.as_ref()
        );
        self
    }

    #[track_caller]
    pub fn replies_to_last(&self) -> &Self {
        let Some(last_sent) = self.last_sent else {
            panic!("nothing was sent in this dialog, so there is no message to reply to");
        };
        let replied = self
            .request
            .parameters
            .get("reply_parameters")
            .and_then(|reply| reply.get("message_id"))
            .and_then(Value::as_i64);
        assert_eq!(
            replied,
            Some(last_sent),
            "{} does not reply to the last message sent in the dialog",
            self.method()
        );
        self
    }

    #[track_caller]
    pub fn button(&self, text: impl AsRef<str>) -> &Self {
        let buttons = self.buttons();
        assert!(
            buttons.iter().any(|button| button == text.as_ref()),
            "{} has no button {:?}; its buttons: {buttons:?}",
            self.method(),
            text.as_ref()
        );
        self
    }
}

#[derive(Debug, Clone)]
pub struct ExpectedCallbackAnswer {
    request: Outgoing,
}

impl ExpectedCallbackAnswer {
    pub(crate) fn new(request: Outgoing) -> Self {
        Self { request }
    }

    pub fn written(&self) -> Option<&str> {
        self.request.text("text")
    }

    #[track_caller]
    pub fn text(&self, expected: impl AsRef<str>) -> &Self {
        assert_eq!(
            self.written(),
            Some(expected.as_ref()),
            "the callback answer carries a different text"
        );
        self
    }

    #[track_caller]
    pub fn without_text(&self) -> &Self {
        assert_eq!(
            self.written(),
            None,
            "the callback answer was expected to be silent"
        );
        self
    }

    #[track_caller]
    pub fn alert(&self) -> &Self {
        assert_eq!(
            self.request.parameters.get("show_alert"),
            Some(&Value::Bool(true)),
            "the callback answer is not shown as an alert"
        );
        self
    }
}
