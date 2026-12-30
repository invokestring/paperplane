use std::fmt;

use paperplane_client::{HttpResponse, Method, TransportError};
use serde::Serialize;

#[non_exhaustive]
pub struct MockResponse {
    pub(crate) method: &'static str,
    pub(crate) outcome: Result<HttpResponse, TransportError>,
}

#[derive(Serialize)]
struct Success<'a, T> {
    ok: bool,
    result: &'a T,
}

#[derive(Serialize)]
struct Failure<'a> {
    ok: bool,
    error_code: u16,
    description: &'a str,
}

fn success_body<T>(result: &T) -> Success<'_, T> {
    Success { ok: true, result }
}

fn failure_body(code: u16, description: &str) -> Failure<'_> {
    Failure {
        ok: false,
        error_code: code,
        description,
    }
}

impl MockResponse {
    #[must_use]
    pub fn new(method: &'static str, outcome: Result<HttpResponse, TransportError>) -> Self {
        Self { method, outcome }
    }

    pub fn json<M: Method>(status: u16, body: &impl Serialize) -> Result<Self, serde_json::Error> {
        Ok(Self::new(
            M::NAME,
            Ok(HttpResponse {
                status,
                body: serde_json::to_vec(body)?,
            }),
        ))
    }

    #[must_use]
    #[track_caller]
    pub fn expect_json<M: Method>(status: u16, body: &impl Serialize) -> Self {
        match Self::json::<M>(status, body) {
            Ok(response) => response,
            Err(error) => panic!(
                "failed to encode the scripted {} response with status {status}: {error}",
                M::NAME
            ),
        }
    }

    pub fn ok<M: Method>(result: &M::Response) -> Result<Self, serde_json::Error>
    where
        M::Response: Serialize,
    {
        Self::json::<M>(200, &success_body(result))
    }

    #[must_use]
    #[track_caller]
    pub fn expect_ok<M: Method>(result: &M::Response) -> Self
    where
        M::Response: Serialize,
    {
        Self::expect_json::<M>(200, &success_body(result))
    }

    pub fn error<M: Method>(code: u16, description: &str) -> Result<Self, serde_json::Error> {
        Self::json::<M>(code, &failure_body(code, description))
    }

    #[must_use]
    #[track_caller]
    pub fn expect_error<M: Method>(code: u16, description: &str) -> Self {
        Self::expect_json::<M>(code, &failure_body(code, description))
    }

    #[must_use]
    pub fn failure<M: Method>(source: TransportError) -> Self {
        Self::new(M::NAME, Err(source))
    }

    #[must_use]
    pub fn download(bytes: impl Into<Vec<u8>>) -> Self {
        Self::new(
            "download",
            Ok(HttpResponse {
                status: 200,
                body: bytes.into(),
            }),
        )
    }
}

impl fmt::Debug for MockResponse {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MockResponse")
            .field("method", &self.method)
            .field(
                "status",
                &self.outcome.as_ref().ok().map(|response| response.status),
            )
            .finish_non_exhaustive()
    }
}
