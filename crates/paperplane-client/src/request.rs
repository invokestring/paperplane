use std::future::{Future, IntoFuture};
use std::pin::Pin;
use std::time::Duration;

use crate::{Bot, Error, Method};

#[derive(Debug, Clone)]
#[must_use = "requests do nothing until awaited"]
pub struct Request<M> {
    bot: Bot,
    payload: M,
    timeout: Option<Duration>,
}

impl<M: Method> Request<M> {
    pub fn new(bot: Bot, payload: M) -> Self {
        Self {
            bot,
            payload,
            timeout: None,
        }
    }

    #[must_use = "requests do nothing until awaited"]
    pub fn request_timeout(mut self, timeout: impl Into<Duration>) -> Self {
        self.timeout = Some(timeout.into());
        self
    }

    pub fn payload(&self) -> &M {
        &self.payload
    }

    pub fn into_payload(self) -> M {
        self.payload
    }

    pub fn webhook_reply(&self) -> Result<Option<Vec<u8>>, Error> {
        self.bot.webhook_reply(&self.payload)
    }
}

impl<M: Method> IntoFuture for Request<M> {
    type Output = Result<M::Response, Error>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.bot.execute_with_timeout(&self.payload, self.timeout))
    }
}

include!("generated/requests.rs");
