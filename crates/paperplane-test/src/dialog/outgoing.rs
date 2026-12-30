use serde_json::Value;

use crate::RecordedRequest;
use crate::telegram::{Answer, Parameters, answer, parameters};

#[derive(Debug, Clone)]
pub(crate) struct Outgoing {
    pub(crate) index: usize,
    pub(crate) request: RecordedRequest,
    pub(crate) parameters: Parameters,
}

impl Outgoing {
    pub(crate) fn new(index: usize, request: RecordedRequest) -> Self {
        let parameters = match &request {
            RecordedRequest::Api { body, .. } => parameters(body),
            RecordedRequest::Download(_) => Parameters::new(),
        };
        Self {
            index,
            request,
            parameters,
        }
    }

    pub(crate) fn method(&self) -> &'static str {
        self.request.method()
    }

    pub(crate) fn creates_message(&self) -> bool {
        let creates = matches!(
            answer(self.method()),
            Some(Answer::Message | Answer::Messages | Answer::MessageId | Answer::MessageIds)
        );
        creates && !self.edits_message()
    }

    pub(crate) fn edits_message(&self) -> bool {
        self.method().starts_with("editMessage")
    }

    pub(crate) fn text(&self, name: &str) -> Option<&str> {
        self.parameters.get(name).and_then(Value::as_str)
    }
}
