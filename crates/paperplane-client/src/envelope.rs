use std::fmt;

use paperplane_types::ResponseParameters;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::{ApiError, Error, HttpResponse, Token};

const METHODS_ANSWERING_WITH_A_TOKEN: [&str; 2] = ["getManagedBotToken", "replaceManagedBotToken"];
const REDACTED: &str = "<redacted>";

#[derive(thiserror::Error)]
#[error("invalid JSON response at line {} column {}", .inner.line(), .inner.column())]
struct RedactedJsonError {
    inner: serde_json::Error,
}

impl fmt::Debug for RedactedJsonError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RedactedJsonError")
            .field("category", &self.inner.classify())
            .field("line", &self.inner.line())
            .field("column", &self.inner.column())
            .finish()
    }
}

#[derive(Deserialize)]
struct Envelope<T> {
    ok: bool,
    result: Option<T>,
    description: Option<String>,
    error_code: Option<i32>,
    parameters: Option<ResponseParameters>,
}

pub(crate) fn decode<T: DeserializeOwned>(
    method: &'static str,
    response: &HttpResponse,
    token: &Token,
) -> Result<T, Error> {
    let token = token.expose_secret();
    let envelope: Envelope<T> = serde_json::from_slice(&response.body).map_err(|source| {
        let redact = METHODS_ANSWERING_WITH_A_TOKEN.contains(&method)
            || contains_token(&response.body, token)
            || source.to_string().contains(token);
        Error::Decode {
            method,
            status: response.status,
            body: reportable_text(redact, &response.body),
            source: reportable_source(redact, source),
        }
    })?;
    envelope.into_result(method, response.status, token)
}

fn contains_token(body: &[u8], token: &str) -> bool {
    let mut decoded = Vec::with_capacity(body.len());
    let mut remaining = body;
    while let Some((&byte, rest)) = remaining.split_first() {
        let escaped = remaining
            .strip_prefix(br"\u")
            .and_then(|suffix| suffix.split_at_checked(4))
            .filter(|(digits, _)| digits.iter().all(u8::is_ascii_hexdigit))
            .and_then(|(digits, rest)| {
                let digits = std::str::from_utf8(digits).ok()?;
                let ascii = u8::from_str_radix(digits, 16).ok()?;
                ascii.is_ascii().then_some((ascii, rest))
            });
        if let Some((ascii, rest)) = escaped {
            decoded.push(ascii);
            remaining = rest;
        } else {
            decoded.push(byte);
            remaining = rest;
        }
    }
    decoded
        .windows(token.len())
        .any(|window| window == token.as_bytes())
}

fn reportable_text(redact: bool, body: &[u8]) -> String {
    if redact {
        REDACTED.to_owned()
    } else {
        String::from_utf8_lossy(body).into_owned()
    }
}

fn reportable_source(
    redact: bool,
    source: serde_json::Error,
) -> Box<dyn std::error::Error + Send + Sync> {
    if redact {
        Box::new(RedactedJsonError { inner: source })
    } else {
        Box::new(source)
    }
}

impl<T> Envelope<T> {
    fn into_result(self, method: &'static str, status: u16, token: &str) -> Result<T, Error> {
        if !self.ok {
            let description = self.description.unwrap_or_default();
            let redact =
                METHODS_ANSWERING_WITH_A_TOKEN.contains(&method) || description.contains(token);
            return Err(Error::Api {
                method,
                source: ApiError {
                    code: self.error_code.unwrap_or_else(|| i32::from(status)),
                    description: reportable_text(redact, description.as_bytes()),
                    parameters: self.parameters.unwrap_or_default(),
                },
            });
        }
        self.result.ok_or(Error::MissingResult { method })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use paperplane_types::ChatId;

    use super::*;

    fn decode<T: DeserializeOwned>(
        method: &'static str,
        response: &HttpResponse,
    ) -> Result<T, Error> {
        super::decode(method, response, &"42:json-test-secret".parse().unwrap())
    }

    fn response(status: u16, body: &str) -> HttpResponse {
        HttpResponse {
            status,
            body: body.as_bytes().to_vec(),
        }
    }

    #[test]
    fn returns_result_of_successful_response() {
        let value: bool =
            decode("setMyName", &response(200, r#"{"ok":true,"result":true}"#)).unwrap();
        assert!(value);
    }

    #[test]
    fn exposes_flood_wait_from_error_response() {
        let body = r#"{"ok":false,"error_code":429,"description":"Too Many Requests: retry after 5","parameters":{"retry_after":5}}"#;
        let error = decode::<bool>("sendMessage", &response(429, body)).unwrap_err();
        let api = error.as_api().unwrap();
        assert_eq!(api.code, 429);
        assert_eq!(api.retry_after(), Some(Duration::from_secs(5)));
        assert_eq!(error.method(), "sendMessage");
    }

    #[test]
    fn exposes_group_migration_from_error_response() {
        let body = r#"{"ok":false,"error_code":400,"description":"Bad Request: group chat was upgraded to a supergroup chat","parameters":{"migrate_to_chat_id":-1009}}"#;
        let error = decode::<bool>("sendMessage", &response(400, body)).unwrap_err();
        assert_eq!(
            error.as_api().unwrap().migrate_to_chat_id(),
            Some(ChatId(-1009))
        );
    }

    #[test]
    fn falls_back_to_http_status_without_error_code() {
        let error = decode::<bool>("getMe", &response(401, r#"{"ok":false}"#)).unwrap_err();
        assert_eq!(error.as_api().unwrap().code, 401);
    }

    #[test]
    fn reports_success_without_result() {
        let error = decode::<bool>("getMe", &response(200, r#"{"ok":true}"#)).unwrap_err();
        assert!(matches!(error, Error::MissingResult { method: "getMe" }));
    }

    #[test]
    fn keeps_raw_body_of_unparsable_response() {
        let error =
            decode::<bool>("getMe", &response(502, "<html>Bad Gateway</html>")).unwrap_err();
        match error {
            Error::Decode { status, body, .. } => {
                assert_eq!(status, 502);
                assert_eq!(body, "<html>Bad Gateway</html>");
            }
            other => panic!("expected a decode error, got {other:?}"),
        }
    }

    #[test]
    fn an_unparsable_token_response_is_reported_without_its_body() {
        let secret = "77:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw";
        for method in ["getManagedBotToken", "replaceManagedBotToken"] {
            let body = format!(r#"{{"ok":true,"result":"{secret}"#);
            let error = decode::<String>(method, &response(200, &body)).unwrap_err();
            match &error {
                Error::Decode { body, .. } => assert_eq!(body, "<redacted>"),
                other => panic!("expected a decode error, got {other:?}"),
            }
            let printed = format!("{error} {error:?}");
            assert!(!printed.contains(secret), "{printed}");
        }
    }

    #[test]
    fn an_escaped_request_token_in_unknown_fields_is_redacted() {
        let token = "42:secret".parse().unwrap();
        for body in [
            r#"{"ok":"invalid","unknown":"42\u003asecret"}"#,
            r#"{"ok":"invalid","unknown":"42\u003asecret","tail":"#,
        ] {
            let error = super::decode::<bool>("getMe", &response(200, body), &token).unwrap_err();
            match &error {
                Error::Decode { body, .. } => assert_eq!(body, "<redacted>"),
                other => panic!("expected a decode error, got {other:?}"),
            }
            let mut current = Some(&error as &dyn std::error::Error);
            while let Some(source) = current {
                let printed = format!("{source} {source:?}");
                assert!(!printed.contains("secret"), "{printed}");
                current = source.source();
            }
        }
    }

    #[test]
    fn token_response_decode_errors_never_echo_values_from_invalid_metadata() {
        let secret = "77:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw";
        for method in METHODS_ANSWERING_WITH_A_TOKEN {
            for body in [
                serde_json::json!({"ok":secret,"result":secret}),
                serde_json::json!({"ok":true,"result":secret,"error_code":secret}),
                serde_json::json!({"ok":true,"result":secret,"parameters":{"retry_after":secret}}),
                serde_json::json!(secret),
                serde_json::json!([secret]),
            ] {
                let error =
                    decode::<String>(method, &response(200, &body.to_string())).unwrap_err();
                let mut current = Some(&error as &dyn std::error::Error);
                while let Some(source) = current {
                    let printed = format!("{source} {source:?}");
                    assert!(!printed.contains(secret), "{printed}");
                    current = source.source();
                }
            }
        }
    }

    #[test]
    fn token_response_api_errors_keep_retry_parameters_without_exposing_descriptions() {
        let secret = "77:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw";
        for method in METHODS_ANSWERING_WITH_A_TOKEN {
            let body = serde_json::json!({
                "ok":false,"error_code":429,"description":secret,"parameters":{"retry_after":5}
            });
            let error = decode::<String>(method, &response(429, &body.to_string())).unwrap_err();
            let api = error.as_api().unwrap();
            assert_eq!(api.code, 429);
            assert_eq!(api.retry_after(), Some(Duration::from_secs(5)));
            let printed = format!("{error} {error:?} {api} {api:?}");
            assert!(!printed.contains(secret), "{printed}");
        }
    }

    #[test]
    fn ordinary_decode_errors_keep_their_original_json_source_and_position() {
        let error = decode::<bool>("getMe", &response(200, r#"{"ok":"invalid","result":true}"#))
            .unwrap_err();
        let source = std::error::Error::source(&error)
            .unwrap()
            .downcast_ref::<serde_json::Error>()
            .unwrap();
        assert!(source.is_data());
        assert_eq!(source.line(), 1);
        assert!(source.column() > 0);
        assert!(source.to_string().contains("invalid"));
    }

    #[test]
    fn redacted_sources_retain_the_original_error_without_disclosing_it_in_the_chain() {
        let error = decode::<String>(
            "getManagedBotToken",
            &response(200, r#"{"ok":"secret","result":"token"}"#),
        )
        .unwrap_err();
        let source = std::error::Error::source(&error)
            .unwrap()
            .downcast_ref::<RedactedJsonError>()
            .unwrap();
        assert!(source.inner.is_data());
        assert_eq!(source.inner.line(), 1);
        assert!(source.inner.column() > 0);
        assert!(std::error::Error::source(source).is_none());
    }

    #[test]
    fn api_parameters_keep_the_signed_64_bit_retry_after_range() {
        for seconds in [i64::MIN, -1, 0, i64::from(u32::MAX) + 1, i64::MAX] {
            let body = serde_json::json!({
                "ok":false,"error_code":429,"description":"Too Many Requests",
                "parameters":{"retry_after":seconds}
            })
            .to_string();
            let error = decode::<bool>("getMe", &response(429, &body)).unwrap_err();
            let api = error
                .as_api()
                .expect("valid API envelope must remain an API error");
            assert_eq!(api.parameters.retry_after, Some(seconds));
            let expected = u64::try_from(seconds).ok().map(Duration::from_secs);
            assert_eq!(api.retry_after(), expected);
        }
    }
}
