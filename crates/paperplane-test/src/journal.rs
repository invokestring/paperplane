use std::fmt;
use std::sync::{Arc, Mutex};

use paperplane_client::{DownloadRequest, HttpBody, Method};
use serde::de::DeserializeOwned;

use crate::transport::State;

#[derive(Clone)]
pub struct Journal {
    state: Arc<Mutex<State>>,
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecordedRequest {
    Api {
        method: &'static str,
        body: HttpBody,
    },
    Download(DownloadRequest),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum JournalError {
    #[error("no journal request remains; expected {expected}")]
    Exhausted { expected: &'static str },
    #[error("expected journal {expected}, found {actual}")]
    UnexpectedMethod {
        expected: &'static str,
        actual: &'static str,
    },
    #[error("failed to decode recorded {method} payload: {source}")]
    Decode {
        method: &'static str,
        #[source]
        source: serde_json::Error,
    },
    #[error("recorded {method} has an unsupported body")]
    UnsupportedBody { method: &'static str },
    #[error("request journal state lock was poisoned")]
    Poisoned,
}

impl Journal {
    pub(crate) fn new(state: Arc<Mutex<State>>) -> Self {
        Self { state }
    }

    pub fn expect<M: Method + DeserializeOwned>(&self) -> M {
        self.try_expect::<M>()
            .unwrap_or_else(|error| panic!("{error}"))
    }

    pub fn try_expect<M: Method + DeserializeOwned>(&self) -> Result<M, JournalError> {
        let mut state = self.state.lock().map_err(|_| JournalError::Poisoned)?;
        let request = state
            .requests
            .get(state.cursor)
            .ok_or(JournalError::Exhausted { expected: M::NAME })?;
        if request.method() != M::NAME {
            return Err(JournalError::UnexpectedMethod {
                expected: M::NAME,
                actual: request.method(),
            });
        }
        let payload = request.payload::<M>()?;
        state.cursor += 1;
        Ok(payload)
    }

    pub fn expect_download(&self) -> DownloadRequest {
        self.try_expect_download()
            .unwrap_or_else(|error| panic!("{error}"))
    }

    pub fn try_expect_download(&self) -> Result<DownloadRequest, JournalError> {
        let mut state = self.state.lock().map_err(|_| JournalError::Poisoned)?;
        let request = state
            .requests
            .get(state.cursor)
            .ok_or(JournalError::Exhausted {
                expected: "download",
            })?;
        let RecordedRequest::Download(request) = request else {
            return Err(JournalError::UnexpectedMethod {
                expected: "download",
                actual: request.method(),
            });
        };
        let request = request.clone();
        state.cursor += 1;
        Ok(request)
    }

    pub fn snapshot(&self) -> Result<Vec<RecordedRequest>, JournalError> {
        self.state
            .lock()
            .map(|state| state.requests.clone())
            .map_err(|_| JournalError::Poisoned)
    }

    pub fn remaining_requests(&self) -> Result<usize, JournalError> {
        self.state
            .lock()
            .map(|state| state.requests.len() - state.cursor)
            .map_err(|_| JournalError::Poisoned)
    }

    pub fn clear(&self) -> Result<(), JournalError> {
        let mut state = self.state.lock().map_err(|_| JournalError::Poisoned)?;
        state.requests.clear();
        state.cursor = 0;
        Ok(())
    }
}

impl RecordedRequest {
    pub fn method(&self) -> &'static str {
        match self {
            Self::Api { method, .. } => method,
            Self::Download(_) => "download",
        }
    }

    pub fn payload<M: Method + DeserializeOwned>(&self) -> Result<M, JournalError> {
        match self {
            Self::Api {
                body: HttpBody::Json(bytes),
                ..
            } => serde_json::from_slice(bytes),
            Self::Api {
                body: HttpBody::Multipart(form),
                ..
            } => crate::multipart::decode(&form.fields),
            _ => return Err(JournalError::UnsupportedBody { method: M::NAME }),
        }
        .map_err(|source| JournalError::Decode {
            method: M::NAME,
            source,
        })
    }
}

impl fmt::Debug for RecordedRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = formatter.debug_struct("RecordedRequest");
        debug.field("method", &self.method());
        match self {
            Self::Api {
                body: HttpBody::Json(bytes),
                ..
            } => {
                debug.field("body_len", &bytes.len());
            }
            Self::Api {
                body: HttpBody::Multipart(form),
                ..
            } => {
                debug
                    .field("form_fields", &form.fields.len())
                    .field("files", &form.files.len());
            }
            Self::Api { .. } => {
                debug.field("body", &"unsupported");
            }
            Self::Download(_) => {
                debug.field("body", &"download");
            }
        }
        debug.finish_non_exhaustive()
    }
}

impl fmt::Debug for Journal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = formatter.debug_struct("Journal");
        match self.state.lock() {
            Ok(state) => {
                debug
                    .field("recorded_requests", &state.requests.len())
                    .field("remaining_requests", &(state.requests.len() - state.cursor));
            }
            Err(_) => {
                debug.field("poisoned", &true);
            }
        }
        debug.finish_non_exhaustive()
    }
}
