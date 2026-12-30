use std::future::Future;
use std::sync::Arc;

use paperplane_client::{Bot, Request, SendMediaGroup, SendMediaGroupMedia, SendMessage};
use paperplane_types::{FormattedText, Message};

use crate::{Context, Ctx, Filter, FromContext, Handler, Rejection, Router};

pub(crate) const MEDIA_GROUP_KIND: &str = "media_group";
const MESSAGE_KIND: &str = "message";

#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct MediaGroup {
    pub media_group_id: String,
    pub messages: Arc<[Message]>,
    origin: Ctx<Message>,
}

impl MediaGroup {
    pub(crate) fn collect(bot: &Bot, mut messages: Vec<Message>) -> Option<Self> {
        messages.sort_by_key(|message| message.message_id);
        let first = messages.first()?;
        Some(Self {
            media_group_id: first.media_group_id.clone()?,
            origin: Ctx::new(bot.clone(), first.clone()),
            messages: messages.into(),
        })
    }

    pub fn origin(&self) -> &Ctx<Message> {
        &self.origin
    }
}

impl FromContext for MediaGroup {
    fn from_context(context: &Context) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(context.extensions().get::<Self>().cloned().ok_or(
            Rejection::MissingEvent {
                event: MEDIA_GROUP_KIND,
            },
        ))
    }
}

impl Ctx<MediaGroup> {
    #[must_use = "requests do nothing until awaited"]
    pub fn answer(&self, text: impl Into<FormattedText>) -> Request<SendMessage> {
        self.origin.answer(text)
    }

    #[must_use = "requests do nothing until awaited"]
    pub fn reply(&self, text: impl Into<FormattedText>) -> Request<SendMessage> {
        self.origin.reply(text)
    }

    #[must_use = "requests do nothing until awaited"]
    pub fn answer_media_group(
        &self,
        media: impl IntoIterator<Item = impl Into<SendMediaGroupMedia>>,
    ) -> Request<SendMediaGroup> {
        self.origin.answer_media_group(media)
    }
}

impl Router {
    #[must_use]
    pub fn media_group<F, H, Args>(self, filter: F, handler: H) -> Self
    where
        F: Filter<MediaGroup> + 'static,
        H: Handler<Args>,
        Args: 'static,
    {
        self.register(
            MEDIA_GROUP_KIND,
            |context| context.extensions().get::<MediaGroup>(),
            filter,
            handler,
        )
    }
}

pub(crate) fn route_kind(context: &Context) -> Option<&'static str> {
    if context.extensions().get::<MediaGroup>().is_some() {
        Some(MEDIA_GROUP_KIND)
    } else {
        crate::generated::event_kind(context)
    }
}

pub(crate) fn update_kind(route_kind: &'static str) -> &'static str {
    if route_kind == MEDIA_GROUP_KIND {
        MESSAGE_KIND
    } else {
        route_kind
    }
}
