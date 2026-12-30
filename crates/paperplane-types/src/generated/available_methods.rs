/// Result of the query. Must be either “approve” to allow the user to join the chat, “decline” to disallow the user to join the chat, or “queue” to leave the decision to other administrators.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#answerchatjoinrequestquery)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AnswerChatJoinRequestQueryResult {
    Approve,
    Decline,
    Queue,
    Unknown(String),
}
impl AsRef<str> for AnswerChatJoinRequestQueryResult {
    fn as_ref(&self) -> &str {
        match self {
            Self::Approve => "approve",
            Self::Decline => "decline",
            Self::Queue => "queue",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for AnswerChatJoinRequestQueryResult {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for AnswerChatJoinRequestQueryResult {
    fn from(value: &str) -> Self {
        match value {
            "approve" => Self::Approve,
            "decline" => Self::Decline,
            "queue" => Self::Queue,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for AnswerChatJoinRequestQueryResult {
    fn from(value: String) -> Self {
        match value.as_str() {
            "approve" => Self::Approve,
            "decline" => Self::Decline,
            "queue" => Self::Queue,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for AnswerChatJoinRequestQueryResult {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for AnswerChatJoinRequestQueryResult {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for AnswerChatJoinRequestQueryResult {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// Mode in which the bot receives [callback queries](https://core.telegram.org/bots/api#callbackquery) from buttons in messages sent by the bot. Must be one of “default” (the field _message_ is always used and contains an [InaccessibleMessage](https://core.telegram.org/bots/api#inaccessiblemessage) if the message is inaccessible to the bot), “auto” (the field _`inline_message_id`_ is used instead of the field _message_ if the message is inaccessible to the bot; the field _message_ can still contain an inaccessible message if the message has just been deleted), or “inline” (the field _`inline_message_id`_ is always used instead of the field _message_).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CallbackQueryMode {
    Auto,
    Default,
    Inline,
    Unknown(String),
}
impl AsRef<str> for CallbackQueryMode {
    fn as_ref(&self) -> &str {
        match self {
            Self::Auto => "auto",
            Self::Default => "default",
            Self::Inline => "inline",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for CallbackQueryMode {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for CallbackQueryMode {
    fn from(value: &str) -> Self {
        match value {
            "auto" => Self::Auto,
            "default" => Self::Default,
            "inline" => Self::Inline,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for CallbackQueryMode {
    fn from(value: String) -> Self {
        match value.as_str() {
            "auto" => Self::Auto,
            "default" => Self::Default,
            "inline" => Self::Inline,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for CallbackQueryMode {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for CallbackQueryMode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for CallbackQueryMode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// Type of action to broadcast. Choose one, depending on what the user is about to receive: _typing_ for [text messages](https://core.telegram.org/bots/api#sendmessage), _`upload_photo`_ for [photos](https://core.telegram.org/bots/api#sendphoto), _`record_video`_ or _`upload_video`_ for [videos](https://core.telegram.org/bots/api#sendvideo), _`record_voice`_ or _`upload_voice`_ for [voice notes](https://core.telegram.org/bots/api#sendvoice), _`upload_document`_ for [general files](https://core.telegram.org/bots/api#senddocument), _`choose_sticker`_ for [stickers](https://core.telegram.org/bots/api#sendsticker), _`find_location`_ for [location data](https://core.telegram.org/bots/api#sendlocation), _`record_video_note`_ or _`upload_video_note`_ for [video notes](https://core.telegram.org/bots/api#sendvideonote).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#sendchataction)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ChatAction {
    ChooseSticker,
    FindLocation,
    RecordVideo,
    RecordVideoNote,
    RecordVoice,
    Typing,
    UploadDocument,
    UploadPhoto,
    UploadVideo,
    UploadVideoNote,
    UploadVoice,
    Unknown(String),
}
impl AsRef<str> for ChatAction {
    fn as_ref(&self) -> &str {
        match self {
            Self::ChooseSticker => "choose_sticker",
            Self::FindLocation => "find_location",
            Self::RecordVideo => "record_video",
            Self::RecordVideoNote => "record_video_note",
            Self::RecordVoice => "record_voice",
            Self::Typing => "typing",
            Self::UploadDocument => "upload_document",
            Self::UploadPhoto => "upload_photo",
            Self::UploadVideo => "upload_video",
            Self::UploadVideoNote => "upload_video_note",
            Self::UploadVoice => "upload_voice",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for ChatAction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for ChatAction {
    fn from(value: &str) -> Self {
        match value {
            "choose_sticker" => Self::ChooseSticker,
            "find_location" => Self::FindLocation,
            "record_video" => Self::RecordVideo,
            "record_video_note" => Self::RecordVideoNote,
            "record_voice" => Self::RecordVoice,
            "typing" => Self::Typing,
            "upload_document" => Self::UploadDocument,
            "upload_photo" => Self::UploadPhoto,
            "upload_video" => Self::UploadVideo,
            "upload_video_note" => Self::UploadVideoNote,
            "upload_voice" => Self::UploadVoice,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for ChatAction {
    fn from(value: String) -> Self {
        match value.as_str() {
            "choose_sticker" => Self::ChooseSticker,
            "find_location" => Self::FindLocation,
            "record_video" => Self::RecordVideo,
            "record_video_note" => Self::RecordVideoNote,
            "record_voice" => Self::RecordVoice,
            "typing" => Self::Typing,
            "upload_document" => Self::UploadDocument,
            "upload_photo" => Self::UploadPhoto,
            "upload_video" => Self::UploadVideo,
            "upload_video_note" => Self::UploadVideoNote,
            "upload_voice" => Self::UploadVoice,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for ChatAction {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for ChatAction {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for ChatAction {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// Emoji on which the dice throw animation is based. Currently, must be one of “🎲”, “🎯”, “🏀”, “⚽”, “🎳”, or “🎰”. Dice can have values 1-6 for “🎲”, “🎯” and “🎳”, values 1-5 for “🏀” and “⚽”, and values 1-64 for “🎰”. Defaults to “🎲”.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SendDiceEmoji {
    ValueU26BD,
    ValueU1F3AF,
    ValueU1F3B0,
    ValueU1F3B2,
    ValueU1F3B3,
    ValueU1F3C0,
    Unknown(String),
}
impl AsRef<str> for SendDiceEmoji {
    fn as_ref(&self) -> &str {
        match self {
            Self::ValueU26BD => "⚽",
            Self::ValueU1F3AF => "🎯",
            Self::ValueU1F3B0 => "🎰",
            Self::ValueU1F3B2 => "🎲",
            Self::ValueU1F3B3 => "🎳",
            Self::ValueU1F3C0 => "🏀",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for SendDiceEmoji {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for SendDiceEmoji {
    fn from(value: &str) -> Self {
        match value {
            "⚽" => Self::ValueU26BD,
            "🎯" => Self::ValueU1F3AF,
            "🎰" => Self::ValueU1F3B0,
            "🎲" => Self::ValueU1F3B2,
            "🎳" => Self::ValueU1F3B3,
            "🏀" => Self::ValueU1F3C0,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for SendDiceEmoji {
    fn from(value: String) -> Self {
        match value.as_str() {
            "⚽" => Self::ValueU26BD,
            "🎯" => Self::ValueU1F3AF,
            "🎰" => Self::ValueU1F3B0,
            "🎲" => Self::ValueU1F3B2,
            "🎳" => Self::ValueU1F3B3,
            "🏀" => Self::ValueU1F3C0,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for SendDiceEmoji {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for SendDiceEmoji {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for SendDiceEmoji {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
