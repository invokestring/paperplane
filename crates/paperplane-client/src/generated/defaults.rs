impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResult {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        match self {
            Self::CachedAudio(value) => value.apply_defaults(defaults),
            Self::CachedDocument(value) => value.apply_defaults(defaults),
            Self::CachedGif(value) => value.apply_defaults(defaults),
            Self::CachedMpeg4Gif(value) => value.apply_defaults(defaults),
            Self::CachedPhoto(value) => value.apply_defaults(defaults),
            Self::CachedSticker(value) => value.apply_defaults(defaults),
            Self::CachedVideo(value) => value.apply_defaults(defaults),
            Self::CachedVoice(value) => value.apply_defaults(defaults),
            Self::Article(value) => value.apply_defaults(defaults),
            Self::Audio(value) => value.apply_defaults(defaults),
            Self::Contact(value) => value.apply_defaults(defaults),
            Self::Document(value) => value.apply_defaults(defaults),
            Self::Gif(value) => value.apply_defaults(defaults),
            Self::Location(value) => value.apply_defaults(defaults),
            Self::Mpeg4Gif(value) => value.apply_defaults(defaults),
            Self::Photo(value) => value.apply_defaults(defaults),
            Self::Venue(value) => value.apply_defaults(defaults),
            Self::Video(value) => value.apply_defaults(defaults),
            Self::Voice(value) => value.apply_defaults(defaults),
            _ => {}
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultArticle {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultAudio {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultCachedAudio {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultCachedDocument {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultCachedGif {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultCachedMpeg4Gif {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultCachedPhoto {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultCachedSticker {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultCachedVideo {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultCachedVoice {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultContact {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultDocument {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultGif {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultLocation {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultMpeg4Gif {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultPhoto {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultVenue {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultVideo {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InlineQueryResultVoice {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.input_message_content, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputChecklist {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.title_entities.is_none() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.tasks, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputChecklistTask {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.text_entities.is_none() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputMedia {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        match self {
            Self::Animation(value) => value.apply_defaults(defaults),
            Self::Audio(value) => value.apply_defaults(defaults),
            Self::Document(value) => value.apply_defaults(defaults),
            Self::LivePhoto(value) => value.apply_defaults(defaults),
            Self::Photo(value) => value.apply_defaults(defaults),
            Self::Video(value) => value.apply_defaults(defaults),
            _ => {}
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputMediaAnimation {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputMediaAudio {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputMediaDocument {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputMediaLivePhoto {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputMediaPhoto {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputMediaVideo {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputMediaVoiceNote {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputMessageContent {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        match self {
            Self::InputTextMessageContent(value) => value.apply_defaults(defaults),
            Self::InputRichMessageContent(value) => value.apply_defaults(defaults),
            Self::InputWidgetMessageContent(value) => value.apply_defaults(defaults),
            Self::InputSharedWidgetMessageContent(value) => value.apply_defaults(defaults),
            _ => {}
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputPollMedia {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        match self {
            Self::InputMediaAnimation(value) => value.apply_defaults(defaults),
            Self::InputMediaAudio(value) => value.apply_defaults(defaults),
            Self::InputMediaDocument(value) => value.apply_defaults(defaults),
            Self::InputMediaLivePhoto(value) => value.apply_defaults(defaults),
            Self::InputMediaPhoto(value) => value.apply_defaults(defaults),
            Self::InputMediaVideo(value) => value.apply_defaults(defaults),
            _ => {}
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputPollOption {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.text_parse_mode.is_none() && self.text_entities.is_none() {
            self.text_parse_mode.clone_from(&defaults.parse_mode);
        }
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.media, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputPollOptionMedia {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        match self {
            Self::InputMediaAnimation(value) => value.apply_defaults(defaults),
            Self::InputMediaLivePhoto(value) => value.apply_defaults(defaults),
            Self::InputMediaPhoto(value) => value.apply_defaults(defaults),
            Self::InputMediaVideo(value) => value.apply_defaults(defaults),
            _ => {}
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichBlock {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        match self {
            Self::List(value) => value.apply_defaults(defaults),
            Self::BlockQuotation(value) => value.apply_defaults(defaults),
            Self::Collage(value) => value.apply_defaults(defaults),
            Self::Slideshow(value) => value.apply_defaults(defaults),
            Self::Details(value) => value.apply_defaults(defaults),
            Self::Animation(value) => value.apply_defaults(defaults),
            Self::Audio(value) => value.apply_defaults(defaults),
            Self::Document(value) => value.apply_defaults(defaults),
            Self::Photo(value) => value.apply_defaults(defaults),
            Self::Video(value) => value.apply_defaults(defaults),
            Self::VoiceNote(value) => value.apply_defaults(defaults),
            Self::ExpandableBlockQuotationWithBlocks(value) => value.apply_defaults(defaults),
            _ => {}
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichBlockAnimation {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.animation, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichBlockAudio {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.audio, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichBlockBlockQuotation {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.blocks, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichBlockCollage {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.blocks, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichBlockDetails {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.blocks, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichBlockDocument {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.document, defaults);
    }
}
impl crate::defaults::ApplyDefaults
    for paperplane_types::InputRichBlockExpandableBlockQuotationWithBlocks
{
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.blocks, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichBlockList {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.items, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichBlockListItem {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.blocks, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichBlockPhoto {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.photo, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichBlockSlideshow {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.blocks, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichBlockVideo {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.video, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichBlockVoiceNote {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.voice_note, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichMessage {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.blocks, defaults);
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.media, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichMessageContent {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.rich_message, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichMessageMedia {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        crate::defaults::ApplyDefaults::apply_defaults(&mut self.media, defaults);
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputRichMessageMediaMedia {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        match self {
            Self::InputMediaAnimation(value) => value.apply_defaults(defaults),
            Self::InputMediaAudio(value) => value.apply_defaults(defaults),
            Self::InputMediaDocument(value) => value.apply_defaults(defaults),
            Self::InputMediaPhoto(value) => value.apply_defaults(defaults),
            Self::InputMediaVideo(value) => value.apply_defaults(defaults),
            Self::InputMediaVoiceNote(value) => value.apply_defaults(defaults),
            _ => {}
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputSharedWidgetMessageContent {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputTextMessageContent {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.entities.is_none() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
        if self.link_preview_options.is_none() {
            self.link_preview_options
                .clone_from(&defaults.link_preview_options);
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::InputWidgetMessageContent {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.parse_mode.is_none() && self.caption_entities.is_none() && self.caption.is_some() {
            self.parse_mode.clone_from(&defaults.parse_mode);
        }
    }
}
impl crate::defaults::ApplyDefaults for paperplane_types::ReplyParameters {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        if self.quote_parse_mode.is_none() && self.quote_entities.is_none() && self.quote.is_some()
        {
            self.quote_parse_mode.clone_from(&defaults.parse_mode);
        }
    }
}
impl crate::defaults::ApplyDefaults for crate::SendMediaGroupMedia {
    fn apply_defaults(&mut self, defaults: &crate::Defaults) {
        match self {
            Self::InputMediaAudio(value) => value.apply_defaults(defaults),
            Self::InputMediaDocument(value) => value.apply_defaults(defaults),
            Self::InputMediaLivePhoto(value) => value.apply_defaults(defaults),
            Self::InputMediaPhoto(value) => value.apply_defaults(defaults),
            Self::InputMediaVideo(value) => value.apply_defaults(defaults),
            _ => {}
        }
    }
}
