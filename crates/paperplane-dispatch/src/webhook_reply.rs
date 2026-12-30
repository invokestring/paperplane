use std::future::Future;
use std::sync::{Arc, OnceLock};

use paperplane_client::{Error, Method, Request};

use crate::{Context, FromContext, Rejection};

#[derive(Debug, Clone, Default)]
pub struct WebhookReply {
    slot: Option<Arc<OnceLock<Vec<u8>>>>,
}

impl WebhookReply {
    #[cfg(feature = "webhook")]
    pub(crate) fn open() -> Self {
        Self {
            slot: Some(Arc::default()),
        }
    }

    #[cfg(feature = "webhook")]
    pub(crate) fn body(&self) -> Option<Vec<u8>> {
        self.slot.as_ref()?.get().cloned()
    }

    pub async fn send<M: Method>(&self, request: Request<M>) -> Result<(), Error> {
        if let Some(slot) = self.slot.as_ref().filter(|slot| slot.get().is_none())
            && let Some(body) = request.webhook_reply()?
            && slot.set(body).is_ok()
        {
            return Ok(());
        }
        request.await.map(|_| ())
    }
}

impl FromContext for WebhookReply {
    fn from_context(context: &Context) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(Ok(context
            .extensions()
            .get::<Self>()
            .cloned()
            .unwrap_or_default()))
    }
}
