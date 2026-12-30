use std::collections::VecDeque;
use std::fmt;
use std::sync::{Arc, Mutex};

use paperplane_client::{
    DownloadFuture, DownloadRequest, HttpRequest, HttpResponse, Transport, TransportError,
    TransportFuture,
};
use tokio::io::{AsyncWrite, AsyncWriteExt};

use crate::{Journal, MockResponse, RecordedRequest};

#[derive(Clone)]
pub struct MockTransport {
    state: Arc<Mutex<State>>,
}

#[derive(Debug)]
pub(crate) struct State {
    script: VecDeque<MockResponse>,
    pub(crate) requests: Vec<RecordedRequest>,
    pub(crate) cursor: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum MockError {
    #[error("no scripted response remains for {method}")]
    Exhausted { method: &'static str },
    #[error("expected scripted {expected}, received {actual}")]
    UnexpectedMethod {
        expected: &'static str,
        actual: &'static str,
    },
    #[error("mock transport state lock was poisoned")]
    Poisoned,
    #[error("scripted download failed with HTTP status {status}")]
    HttpStatus { status: u16 },
}

impl State {
    pub(crate) fn new(script: impl IntoIterator<Item = MockResponse>) -> Self {
        Self {
            script: script.into_iter().collect(),
            requests: Vec::new(),
            cursor: 0,
        }
    }

    pub(crate) fn enqueue(&mut self, response: MockResponse) {
        self.script.push_back(response);
    }

    pub(crate) fn take_scripted(
        &mut self,
        method: &str,
    ) -> Option<Result<HttpResponse, TransportError>> {
        let position = self
            .script
            .iter()
            .position(|response| response.method == method)?;
        self.script
            .remove(position)
            .map(|response| response.outcome)
    }
}

pub(crate) async fn write_download(
    response: HttpResponse,
    writer: &mut (dyn AsyncWrite + Unpin + Send),
) -> Result<(), TransportError> {
    if (400..600).contains(&response.status) {
        return Err(TransportError::permanent(MockError::HttpStatus {
            status: response.status,
        }));
    }
    writer
        .write_all(&response.body)
        .await
        .map_err(TransportError::permanent)
}

impl MockTransport {
    #[must_use]
    pub fn new(responses: impl IntoIterator<Item = MockResponse>) -> Self {
        Self {
            state: Arc::new(Mutex::new(State::new(responses))),
        }
    }

    pub fn journal(&self) -> Journal {
        Journal::new(Arc::clone(&self.state))
    }

    pub fn remaining_responses(&self) -> Result<usize, MockError> {
        self.state
            .lock()
            .map(|state| state.script.len())
            .map_err(|_| MockError::Poisoned)
    }

    pub fn assert_finished(&self) {
        let remaining = self
            .remaining_responses()
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(
            remaining, 0,
            "mock script still has {remaining} unused responses"
        );
    }

    fn record(&self, request: RecordedRequest) -> Result<HttpResponse, TransportError> {
        let actual = request.method();
        let mut state = self
            .state
            .lock()
            .map_err(|_| TransportError::permanent(MockError::Poisoned))?;
        state.requests.push(request);
        let Some(response) = state.script.front() else {
            return Err(TransportError::permanent(MockError::Exhausted {
                method: actual,
            }));
        };
        if response.method != actual {
            return Err(TransportError::permanent(MockError::UnexpectedMethod {
                expected: response.method,
                actual,
            }));
        }
        state
            .script
            .pop_front()
            .expect("the checked script front remains present while its lock is held")
            .outcome
    }
}

impl Transport for MockTransport {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        Box::pin(async move {
            self.record(RecordedRequest::Api {
                method: request.method,
                body: request.body,
            })
        })
    }

    fn download<'a>(
        &'a self,
        request: DownloadRequest,
        writer: &'a mut (dyn AsyncWrite + Unpin + Send),
    ) -> DownloadFuture<'a> {
        Box::pin(async move {
            let response = self.record(RecordedRequest::Download(request))?;
            write_download(response, writer).await
        })
    }
}

impl fmt::Debug for MockTransport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = formatter.debug_struct("MockTransport");
        match self.state.lock() {
            Ok(state) => {
                debug
                    .field("remaining_responses", &state.script.len())
                    .field("recorded_requests", &state.requests.len());
            }
            Err(_) => {
                debug.field("poisoned", &true);
            }
        }
        debug.finish_non_exhaustive()
    }
}
