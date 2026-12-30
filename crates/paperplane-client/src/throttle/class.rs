use serde_json::{Map, Value};

use crate::HttpBody;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum ChatKey {
    Id(i64),
    Username(String),
}

impl ChatKey {
    pub(super) fn is_group(&self) -> bool {
        match self {
            Self::Id(id) => *id < 0,
            Self::Username(_) => true,
        }
    }

    fn of(value: Value) -> Option<Self> {
        match value {
            Value::Number(id) => id.as_i64().map(Self::Id),
            Value::String(username) => Some(Self::Username(username)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Demand {
    Priority,
    Paid { weight: usize },
    Chat { chat: ChatKey, weight: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Class(Option<Demand>);

impl Class {
    pub(crate) fn of(method: &str, body: &HttpBody) -> Self {
        if method.starts_with("answer") {
            return Self(Some(Demand::Priority));
        }
        if !sends_messages(method) {
            return Self(None);
        }
        Self(Fields::of(body).and_then(|fields| fields.demand(method)))
    }

    pub(super) fn demand(&self) -> Option<Demand> {
        self.0.clone()
    }
}

fn sends_messages(method: &str) -> bool {
    let forwards = matches!(
        method,
        "forwardMessage" | "forwardMessages" | "copyMessage" | "copyMessages"
    );
    let sends =
        method.starts_with("send") && method != "sendChatAction" && !method.ends_with("Draft");
    forwards || sends
}

enum Fields<'a> {
    Json(Map<String, Value>),
    Form(&'a [(String, String)]),
}

impl<'a> Fields<'a> {
    fn of(body: &'a HttpBody) -> Option<Self> {
        match body {
            HttpBody::Json(bytes) => serde_json::from_slice(bytes).ok().map(Self::Json),
            HttpBody::Multipart(form) => Some(Self::Form(&form.fields)),
        }
    }

    fn get(&self, name: &str) -> Option<Value> {
        match self {
            Self::Json(fields) => fields.get(name).cloned(),
            Self::Form(fields) => {
                fields
                    .iter()
                    .find(|(field, _)| field == name)
                    .map(|(_, text)| {
                        serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.clone()))
                    })
            }
        }
    }

    fn weight(&self, method: &str) -> usize {
        let listed = match method {
            "sendMediaGroup" => self.get("media"),
            "forwardMessages" | "copyMessages" => self.get("message_ids"),
            _ => None,
        };
        listed
            .as_ref()
            .and_then(Value::as_array)
            .map_or(1, |items| items.len().max(1))
    }

    fn demand(&self, method: &str) -> Option<Demand> {
        let weight = self.weight(method);
        if self.get("allow_paid_broadcast") == Some(Value::Bool(true)) {
            return Some(Demand::Paid { weight });
        }
        let chat = ChatKey::of(self.get("chat_id")?)?;
        Some(Demand::Chat { chat, weight })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::Multipart;

    fn json_body(value: &Value) -> HttpBody {
        HttpBody::Json(serde_json::to_vec(value).unwrap())
    }

    fn form(fields: &[(&str, &str)]) -> HttpBody {
        let fields = fields
            .iter()
            .map(|(name, text)| ((*name).to_owned(), (*text).to_owned()));
        HttpBody::Multipart(Multipart::new(fields, []))
    }

    fn chat(chat: ChatKey, weight: usize) -> Class {
        Class(Some(Demand::Chat { chat, weight }))
    }

    #[test]
    fn sending_methods_are_keyed_by_their_chat() {
        let private = json_body(&json!({"chat_id": 7, "text": "hi"}));
        assert_eq!(Class::of("sendMessage", &private), chat(ChatKey::Id(7), 1));
        assert_eq!(Class::of("copyMessage", &private), chat(ChatKey::Id(7), 1));
        let channel = json_body(&json!({"chat_id": "@news", "text": "hi"}));
        assert_eq!(
            Class::of("sendPhoto", &channel),
            chat(ChatKey::Username("@news".to_owned()), 1)
        );
        assert!(ChatKey::Username("@news".to_owned()).is_group());
        assert!(ChatKey::Id(-100_123).is_group());
        assert!(!ChatKey::Id(7).is_group());
    }

    #[test]
    fn uploads_are_classified_from_their_form_fields() {
        let upload = form(&[("chat_id", "-100123"), ("caption", "cat")]);
        assert_eq!(
            Class::of("sendPhoto", &upload),
            chat(ChatKey::Id(-100_123), 1)
        );
        let channel = form(&[("chat_id", "@news")]);
        assert_eq!(
            Class::of("sendDocument", &channel),
            chat(ChatKey::Username("@news".to_owned()), 1)
        );
        let album = form(&[
            ("chat_id", "7"),
            (
                "media",
                r#"[{"type":"photo"},{"type":"photo"},{"type":"photo"}]"#,
            ),
        ]);
        assert_eq!(Class::of("sendMediaGroup", &album), chat(ChatKey::Id(7), 3));
        let paid = form(&[("chat_id", "7"), ("allow_paid_broadcast", "true")]);
        assert_eq!(
            Class::of("sendPhoto", &paid),
            Class(Some(Demand::Paid { weight: 1 }))
        );
    }

    #[test]
    fn albums_and_batches_weigh_as_many_messages_as_they_carry() {
        let album = json_body(&json!({"chat_id": 7, "media": [{}, {}, {}, {}]}));
        assert_eq!(Class::of("sendMediaGroup", &album), chat(ChatKey::Id(7), 4));
        assert_eq!(Class::of("sendPaidMedia", &album), chat(ChatKey::Id(7), 1));
        let batch = json_body(&json!({"chat_id": 7, "from_chat_id": 8, "message_ids": [1, 2]}));
        assert_eq!(
            Class::of("forwardMessages", &batch),
            chat(ChatKey::Id(7), 2)
        );
        assert_eq!(Class::of("copyMessages", &batch), chat(ChatKey::Id(7), 2));
        let paid =
            json_body(&json!({"chat_id": 7, "media": [{}, {}], "allow_paid_broadcast": true}));
        assert_eq!(
            Class::of("sendMediaGroup", &paid),
            Class(Some(Demand::Paid { weight: 2 }))
        );
    }

    #[test]
    fn answers_take_priority_and_everything_else_is_left_alone() {
        let query = json_body(&json!({"callback_query_id": "1"}));
        for method in [
            "answerCallbackQuery",
            "answerInlineQuery",
            "answerPreCheckoutQuery",
        ] {
            assert_eq!(Class::of(method, &query), Class(Some(Demand::Priority)));
        }
        let chat = json_body(&json!({"chat_id": 7, "text": "hi", "message_id": 1}));
        for method in [
            "sendChatAction",
            "sendMessageDraft",
            "sendRichMessageDraft",
            "editMessageText",
            "deleteMessage",
            "getChat",
        ] {
            assert_eq!(Class::of(method, &chat), Class(None), "{method}");
        }
        let no_chat = json_body(&json!({"user_id": 7, "gift_id": "g"}));
        assert_eq!(Class::of("sendGift", &no_chat), Class(None));
        assert_eq!(
            Class::of("sendMessage", &HttpBody::Json(b"not json".to_vec())),
            Class(None)
        );
    }
}
