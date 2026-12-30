impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResult {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        match self {
            Self::CachedAudio(value) => value.collect_files(files),
            Self::CachedDocument(value) => value.collect_files(files),
            Self::CachedGif(value) => value.collect_files(files),
            Self::CachedMpeg4Gif(value) => value.collect_files(files),
            Self::CachedPhoto(value) => value.collect_files(files),
            Self::CachedSticker(value) => value.collect_files(files),
            Self::CachedVideo(value) => value.collect_files(files),
            Self::CachedVoice(value) => value.collect_files(files),
            Self::Article(value) => value.collect_files(files),
            Self::Audio(value) => value.collect_files(files),
            Self::Contact(value) => value.collect_files(files),
            Self::Document(value) => value.collect_files(files),
            Self::Gif(value) => value.collect_files(files),
            Self::Location(value) => value.collect_files(files),
            Self::Mpeg4Gif(value) => value.collect_files(files),
            Self::Photo(value) => value.collect_files(files),
            Self::Venue(value) => value.collect_files(files),
            Self::Video(value) => value.collect_files(files),
            Self::Voice(value) => value.collect_files(files),
            _ => {}
        }
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultArticle {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultAudio {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultCachedAudio {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultCachedDocument {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultCachedGif {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultCachedMpeg4Gif {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultCachedPhoto {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultCachedSticker {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultCachedVideo {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultCachedVoice {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultContact {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultDocument {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultGif {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultLocation {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultMpeg4Gif {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultPhoto {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultVenue {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultVideo {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InlineQueryResultVoice {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.input_message_content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputMedia {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        match self {
            Self::Animation(value) => value.collect_files(files),
            Self::Audio(value) => value.collect_files(files),
            Self::Document(value) => value.collect_files(files),
            Self::LivePhoto(value) => value.collect_files(files),
            Self::Photo(value) => value.collect_files(files),
            Self::Video(value) => value.collect_files(files),
            _ => {}
        }
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputMediaAnimation {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
        self.thumbnail.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputMediaAudio {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
        self.thumbnail.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputMediaDocument {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
        self.thumbnail.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputMediaLivePhoto {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
        self.photo.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputMediaPhoto {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputMediaSticker {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputMediaVideo {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
        self.thumbnail.collect_files(files);
        self.cover.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputMediaVoiceNote {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputMessageContent {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        if let Self::InputRichMessageContent(value) = self {
            value.collect_files(files);
        }
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputPaidMedia {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        match self {
            Self::LivePhoto(value) => value.collect_files(files),
            Self::Photo(value) => value.collect_files(files),
            Self::Video(value) => value.collect_files(files),
            _ => {}
        }
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputPaidMediaLivePhoto {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
        self.photo.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputPaidMediaPhoto {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputPaidMediaVideo {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
        self.thumbnail.collect_files(files);
        self.cover.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputPollMedia {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        match self {
            Self::InputMediaAnimation(value) => value.collect_files(files),
            Self::InputMediaAudio(value) => value.collect_files(files),
            Self::InputMediaDocument(value) => value.collect_files(files),
            Self::InputMediaLivePhoto(value) => value.collect_files(files),
            Self::InputMediaPhoto(value) => value.collect_files(files),
            Self::InputMediaVideo(value) => value.collect_files(files),
            _ => {}
        }
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputPollOption {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputPollOptionMedia {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        match self {
            Self::InputMediaAnimation(value) => value.collect_files(files),
            Self::InputMediaLivePhoto(value) => value.collect_files(files),
            Self::InputMediaPhoto(value) => value.collect_files(files),
            Self::InputMediaSticker(value) => value.collect_files(files),
            Self::InputMediaVideo(value) => value.collect_files(files),
            _ => {}
        }
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputProfilePhoto {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        match self {
            Self::Static(value) => value.collect_files(files),
            Self::Animated(value) => value.collect_files(files),
            _ => {}
        }
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputProfilePhotoAnimated {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.animation.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputProfilePhotoStatic {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.photo.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichBlock {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        match self {
            Self::List(value) => value.collect_files(files),
            Self::BlockQuotation(value) => value.collect_files(files),
            Self::Collage(value) => value.collect_files(files),
            Self::Slideshow(value) => value.collect_files(files),
            Self::Details(value) => value.collect_files(files),
            Self::Animation(value) => value.collect_files(files),
            Self::Audio(value) => value.collect_files(files),
            Self::Document(value) => value.collect_files(files),
            Self::Photo(value) => value.collect_files(files),
            Self::Video(value) => value.collect_files(files),
            Self::VoiceNote(value) => value.collect_files(files),
            Self::ExpandableBlockQuotationWithBlocks(value) => value.collect_files(files),
            _ => {}
        }
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichBlockAnimation {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.animation.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichBlockAudio {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.audio.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichBlockBlockQuotation {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.blocks.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichBlockCollage {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.blocks.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichBlockDetails {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.blocks.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichBlockDocument {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.document.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles
    for paperplane_types::InputRichBlockExpandableBlockQuotationWithBlocks
{
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.blocks.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichBlockList {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.items.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichBlockListItem {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.blocks.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichBlockPhoto {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.photo.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichBlockSlideshow {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.blocks.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichBlockVideo {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.video.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichBlockVoiceNote {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.voice_note.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichMessage {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.blocks.collect_files(files);
        self.media.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichMessageContent {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.rich_message.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichMessageMedia {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputRichMessageMediaMedia {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        match self {
            Self::InputMediaAnimation(value) => value.collect_files(files),
            Self::InputMediaAudio(value) => value.collect_files(files),
            Self::InputMediaDocument(value) => value.collect_files(files),
            Self::InputMediaPhoto(value) => value.collect_files(files),
            Self::InputMediaVideo(value) => value.collect_files(files),
            Self::InputMediaVoiceNote(value) => value.collect_files(files),
            _ => {}
        }
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputSticker {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.sticker.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputStoryContent {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        match self {
            Self::Photo(value) => value.collect_files(files),
            Self::Video(value) => value.collect_files(files),
            _ => {}
        }
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputStoryContentPhoto {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.photo.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for paperplane_types::InputStoryContentVideo {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.video.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SendMediaGroupMedia {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        match self {
            Self::InputMediaAudio(value) => value.collect_files(files),
            Self::InputMediaDocument(value) => value.collect_files(files),
            Self::InputMediaLivePhoto(value) => value.collect_files(files),
            Self::InputMediaPhoto(value) => value.collect_files(files),
            Self::InputMediaVideo(value) => value.collect_files(files),
            _ => {}
        }
    }
}
impl crate::multipart::PrepareFiles for crate::SetWebhook {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.certificate.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SendPhoto {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.photo.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SendLivePhoto {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.live_photo.collect_files(files);
        self.photo.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SendAudio {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.audio.collect_files(files);
        self.thumbnail.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SendDocument {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.document.collect_files(files);
        self.thumbnail.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SendVideo {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.video.collect_files(files);
        self.thumbnail.collect_files(files);
        self.cover.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SendAnimation {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.animation.collect_files(files);
        self.thumbnail.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SendVoice {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.voice.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SendVideoNote {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.video_note.collect_files(files);
        self.thumbnail.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SendPaidMedia {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SendMediaGroup {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SendPoll {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.options.collect_files(files);
        self.explanation_media.collect_files(files);
        self.media.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SetChatPhoto {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.photo.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::AnswerGuestQuery {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.result.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SetMyProfilePhoto {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.photo.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SetBusinessAccountProfilePhoto {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.photo.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::PostStory {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::EditStory {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.content.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::AnswerWebAppQuery {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.result.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SavePreparedInlineMessage {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.result.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::EditMessageText {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.rich_message.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::EditMessageMedia {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::EditEphemeralMessageText {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.rich_message.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::EditEphemeralMessageMedia {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.media.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SendSticker {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.sticker.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::UploadStickerFile {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.sticker.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::CreateNewStickerSet {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.stickers.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::AddStickerToSet {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.sticker.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::ReplaceStickerInSet {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.sticker.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SetStickerSetThumbnail {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.thumbnail.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SendRichMessage {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.rich_message.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::SendRichMessageDraft {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.rich_message.collect_files(files);
    }
}
impl crate::multipart::PrepareFiles for crate::AnswerInlineQuery {
    fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
        self.results.collect_files(files);
    }
}
