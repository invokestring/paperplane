use paperplane_client::SendMediaGroupMedia;
use paperplane_types::{
    FormattedText, InputFile, InputMediaAudio, InputMediaDocument, InputMediaPhoto, InputMediaVideo,
};

#[derive(Debug, Clone, Default)]
pub struct MediaGroupBuilder {
    media: Vec<SendMediaGroupMedia>,
    caption: Option<FormattedText>,
}

impl MediaGroupBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn photo(self, media: impl Into<InputFile>) -> Self {
        self.media(InputMediaPhoto::new(media))
    }

    #[must_use]
    pub fn video(self, media: impl Into<InputFile>) -> Self {
        self.media(InputMediaVideo::new(media))
    }

    #[must_use]
    pub fn document(self, media: impl Into<InputFile>) -> Self {
        self.media(InputMediaDocument::new(media))
    }

    #[must_use]
    pub fn audio(self, media: impl Into<InputFile>) -> Self {
        self.media(InputMediaAudio::new(media))
    }

    #[must_use]
    pub fn media(mut self, media: impl Into<SendMediaGroupMedia>) -> Self {
        self.media.push(media.into());
        self
    }

    #[must_use]
    pub fn caption(mut self, caption: impl Into<FormattedText>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    pub fn len(&self) -> usize {
        self.media.len()
    }

    pub fn is_empty(&self) -> bool {
        self.media.is_empty()
    }
}

impl IntoIterator for MediaGroupBuilder {
    type Item = SendMediaGroupMedia;
    type IntoIter = std::vec::IntoIter<SendMediaGroupMedia>;

    fn into_iter(self) -> Self::IntoIter {
        let mut media = self.media.into_iter();
        let first = media.next().map(|first| match self.caption {
            Some(caption) => with_caption(first, caption),
            None => first,
        });
        first
            .into_iter()
            .chain(media)
            .collect::<Vec<_>>()
            .into_iter()
    }
}

fn with_caption(media: SendMediaGroupMedia, caption: FormattedText) -> SendMediaGroupMedia {
    match media {
        SendMediaGroupMedia::InputMediaAudio(media) => media.caption(caption).into(),
        SendMediaGroupMedia::InputMediaDocument(media) => media.caption(caption).into(),
        SendMediaGroupMedia::InputMediaLivePhoto(media) => media.caption(caption).into(),
        SendMediaGroupMedia::InputMediaPhoto(media) => media.caption(caption).into(),
        SendMediaGroupMedia::InputMediaVideo(media) => media.caption(caption).into(),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use paperplane_types::InputMediaLivePhoto;

    use super::*;

    #[test]
    fn live_photos_take_the_caption_and_unknown_items_are_left_untouched() {
        let live = SendMediaGroupMedia::from(InputMediaLivePhoto::new(
            InputFile::file_id("video"),
            InputFile::file_id("photo"),
        ));
        let captioned = serde_json::to_value(with_caption(live, FormattedText::new("x"))).unwrap();
        assert_eq!(captioned["caption"], "x");
        let raw = SendMediaGroupMedia::Unknown(serde_json::json!({"type": "future"}));
        assert_eq!(with_caption(raw.clone(), FormattedText::new("x")), raw);
    }
}
