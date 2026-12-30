use serde::{Deserialize, Serialize};

use crate::ChatId;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ResponseParameters {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migrate_to_chat_id: Option<ChatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_after: Option<i64>,
}

impl ResponseParameters {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn migrate_to_chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.migrate_to_chat_id = Some(value.into());
        self
    }

    #[must_use]
    pub fn retry_after(mut self, value: impl Into<i64>) -> Self {
        self.retry_after = Some(value.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_unknown_fields() {
        let parsed: ResponseParameters =
            serde_json::from_str(r#"{"retry_after":3,"brand_new_field":true}"#).unwrap();
        assert_eq!(parsed.retry_after, Some(3));
        assert_eq!(parsed.migrate_to_chat_id, None);
    }

    #[test]
    fn omits_absent_fields() {
        assert_eq!(
            serde_json::to_string(&ResponseParameters::default()).unwrap(),
            "{}"
        );
    }

    #[test]
    fn builds_the_same_value_as_the_wire_format() {
        let built = ResponseParameters::new()
            .retry_after(5_i32)
            .migrate_to_chat_id(ChatId(-1009));
        let parsed: ResponseParameters =
            serde_json::from_str(r#"{"retry_after":5,"migrate_to_chat_id":-1009}"#).unwrap();
        assert_eq!(built, parsed);
        assert_eq!(built.retry_after, Some(5));
        assert_eq!(built.migrate_to_chat_id, Some(ChatId(-1009)));
    }

    #[test]
    fn an_empty_builder_matches_the_default_value() {
        assert_eq!(ResponseParameters::new(), ResponseParameters::default());
    }
}
