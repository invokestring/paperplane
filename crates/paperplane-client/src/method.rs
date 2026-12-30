use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{Defaults, HttpBody};

pub trait Method: Serialize {
    const NAME: &'static str;
    const IDEMPOTENT: bool = false;

    type Response: DeserializeOwned;

    fn callback_answer_id(&self) -> Option<&str> {
        None
    }

    fn confirms_callback_answer(_response: &Self::Response) -> bool {
        false
    }

    fn timeout_hint(&self) -> Option<std::time::Duration> {
        None
    }

    fn prepare_body(&self) -> Result<HttpBody, serde_json::Error> {
        serde_json::to_vec(self).map(HttpBody::Json)
    }

    fn prepare_with_defaults(&self, _defaults: &Defaults) -> Result<HttpBody, serde_json::Error> {
        self.prepare_body()
    }
}
