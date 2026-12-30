/// Represents a [result](https://core.telegram.org/bots/api#inlinequeryresult) of an inline query that was chosen by the user and sent to their chat partner.
///
/// **Note:** It is necessary to enable [inline feedback](https://core.telegram.org/bots/inline#collecting-feedback) via [@BotFather](https://t.me/botfather) or using the parameter _`inline_feedback_share_denominator`_ of the method [setMySettings](https://core.telegram.org/bots/api#setmysettings) in order to receive these objects in updates.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#choseninlineresult)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChosenInlineResult {
    /// The unique identifier for the result that was chosen
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#choseninlineresult)
    pub result_id: String,
    /// The user that chose the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#choseninlineresult)
    pub from: crate::User,
    /// _Optional_. Sender location, only for bots that enabled user location requests via [@BotFather](https://t.me/botfather) or using the parameter _`needs_inline_query_location`_ of the method [setMySettings](https://core.telegram.org/bots/api#setmysettings)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#choseninlineresult)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<crate::Location>,
    /// _Optional_. Identifier of the sent inline message. Available only if there is an [inline keyboard](https://core.telegram.org/bots/api#inlinekeyboardmarkup) attached to the message. Will also be received in [callback queries](https://core.telegram.org/bots/api#callbackquery) and can be used to [edit](https://core.telegram.org/bots/api#updating-messages) the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#choseninlineresult)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// The query that was used to obtain the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#choseninlineresult)
    pub query: String,
}
/// This object represents an incoming inline query. When the user sends an empty query, your bot could return some default or trending results.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequery)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQuery {
    /// Unique identifier for this query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequery)
    pub id: String,
    /// Sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequery)
    pub from: crate::User,
    /// Text of the query (up to 256 characters)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequery)
    pub query: String,
    /// Offset of the results to be returned, can be controlled by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequery)
    pub offset: String,
    /// _Optional_. Type of the chat from which the inline query was sent. Can be either “sender” for a private chat with the inline query sender, “private”, “group”, “supergroup”, or “channel”. The chat type should always be known for requests sent from official clients and most third-party clients, unless the request was sent from a secret chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequery)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_type: Option<crate::InlineQueryChatType>,
    /// _Optional_. Sender location, only for bots that enabled user location requests via [@BotFather](https://t.me/botfather) or using the parameter _`needs_inline_query_location`_ of the method [setMySettings](https://core.telegram.org/bots/api#setmysettings)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequery)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<crate::Location>,
}
/// _Optional_. Type of the chat from which the inline query was sent. Can be either “sender” for a private chat with the inline query sender, “private”, “group”, “supergroup”, or “channel”. The chat type should always be known for requests sent from official clients and most third-party clients, unless the request was sent from a secret chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequery)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InlineQueryChatType {
    Channel,
    Group,
    Private,
    Sender,
    Supergroup,
    Unknown(String),
}
impl AsRef<str> for InlineQueryChatType {
    fn as_ref(&self) -> &str {
        match self {
            Self::Channel => "channel",
            Self::Group => "group",
            Self::Private => "private",
            Self::Sender => "sender",
            Self::Supergroup => "supergroup",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for InlineQueryChatType {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for InlineQueryChatType {
    fn from(value: &str) -> Self {
        match value {
            "channel" => Self::Channel,
            "group" => Self::Group,
            "private" => Self::Private,
            "sender" => Self::Sender,
            "supergroup" => Self::Supergroup,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for InlineQueryChatType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "channel" => Self::Channel,
            "group" => Self::Group,
            "private" => Self::Private,
            "sender" => Self::Sender,
            "supergroup" => Self::Supergroup,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for InlineQueryChatType {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for InlineQueryChatType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for InlineQueryChatType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// This object represents one result of an inline query. Telegram clients currently support results of the following 20 types:
///
/// - [InlineQueryResultCachedAudio](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
///  - [InlineQueryResultCachedDocument](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
///  - [InlineQueryResultCachedGif](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
///  - [InlineQueryResultCachedMpeg4Gif](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
///  - [InlineQueryResultCachedPhoto](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
///  - [InlineQueryResultCachedSticker](https://core.telegram.org/bots/api#inlinequeryresultcachedsticker)
///  - [InlineQueryResultCachedVideo](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
///  - [InlineQueryResultCachedVoice](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
///  - [InlineQueryResultArticle](https://core.telegram.org/bots/api#inlinequeryresultarticle)
///  - [InlineQueryResultAudio](https://core.telegram.org/bots/api#inlinequeryresultaudio)
///  - [InlineQueryResultContact](https://core.telegram.org/bots/api#inlinequeryresultcontact)
///  - [InlineQueryResultGame](https://core.telegram.org/bots/api#inlinequeryresultgame)
///  - [InlineQueryResultDocument](https://core.telegram.org/bots/api#inlinequeryresultdocument)
///  - [InlineQueryResultGif](https://core.telegram.org/bots/api#inlinequeryresultgif)
///  - [InlineQueryResultLocation](https://core.telegram.org/bots/api#inlinequeryresultlocation)
///  - [InlineQueryResultMpeg4Gif](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
///  - [InlineQueryResultPhoto](https://core.telegram.org/bots/api#inlinequeryresultphoto)
///  - [InlineQueryResultVenue](https://core.telegram.org/bots/api#inlinequeryresultvenue)
///  - [InlineQueryResultVideo](https://core.telegram.org/bots/api#inlinequeryresultvideo)
///  - [InlineQueryResultVoice](https://core.telegram.org/bots/api#inlinequeryresultvoice)
///
/// **Note:** All `URLs` passed in inline query results will be available to end users and therefore must be assumed to be **public**.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresult)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum InlineQueryResult {
    /// Represents a link to an MP3 audio file stored on the Telegram servers. By default, this audio file will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the audio.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    CachedAudio(Box<crate::InlineQueryResultCachedAudio>),
    /// Represents a link to a file stored on the Telegram servers. By default, this file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    CachedDocument(Box<crate::InlineQueryResultCachedDocument>),
    /// Represents a link to an animated GIF file stored on the Telegram servers. By default, this animated GIF file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the animation.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    CachedGif(Box<crate::InlineQueryResultCachedGif>),
    /// Represents a link to a video animation (H.264/MPEG-4 AVC video without sound) stored on the Telegram servers. By default, this animated MPEG-4 file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the animation.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    CachedMpeg4Gif(Box<crate::InlineQueryResultCachedMpeg4Gif>),
    /// Represents a link to a photo stored on the Telegram servers. By default, this photo will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the photo.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    CachedPhoto(Box<crate::InlineQueryResultCachedPhoto>),
    /// Represents a link to a sticker stored on the Telegram servers. By default, this sticker will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the sticker.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedsticker)
    CachedSticker(Box<crate::InlineQueryResultCachedSticker>),
    /// Represents a link to a video file stored on the Telegram servers. By default, this video file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the video.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    CachedVideo(Box<crate::InlineQueryResultCachedVideo>),
    /// Represents a link to a voice message stored on the Telegram servers. By default, this voice message will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the voice message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    CachedVoice(Box<crate::InlineQueryResultCachedVoice>),
    /// Represents a link to an article or web page.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    Article(Box<crate::InlineQueryResultArticle>),
    /// Represents a link to an MP3 audio file. By default, this audio file will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the audio.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    Audio(Box<crate::InlineQueryResultAudio>),
    /// Represents a contact with a phone number. By default, this contact will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the contact.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    Contact(Box<crate::InlineQueryResultContact>),
    /// Represents a [Game](https://core.telegram.org/bots/api#game).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgame)
    Game(Box<crate::InlineQueryResultGame>),
    /// Represents a link to a file. By default, this file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the file. Currently, only **.PDF** and **.ZIP** files can be sent using this method.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    Document(Box<crate::InlineQueryResultDocument>),
    /// Represents a link to an animated GIF file. By default, this animated GIF file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the animation.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    Gif(Box<crate::InlineQueryResultGif>),
    /// Represents a location on a map. By default, the location will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the location.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    Location(Box<crate::InlineQueryResultLocation>),
    /// Represents a link to a video animation (H.264/MPEG-4 AVC video without sound). By default, this animated MPEG-4 file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the animation.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    Mpeg4Gif(Box<crate::InlineQueryResultMpeg4Gif>),
    /// Represents a link to a photo. By default, this photo will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the photo.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    Photo(Box<crate::InlineQueryResultPhoto>),
    /// Represents a venue. By default, the venue will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the venue.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    Venue(Box<crate::InlineQueryResultVenue>),
    /// Represents a link to a page containing an embedded video player or a video file. By default, this video file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the video.
    ///
    /// > If an `InlineQueryResultVideo` message contains an embedded video (e.g., `YouTube`), you **must** replace its content using _`input_message_content`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    Video(Box<crate::InlineQueryResultVideo>),
    /// Represents a link to a voice recording in an .OGG container encoded with OPUS. By default, this voice recording will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the voice message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    Voice(Box<crate::InlineQueryResultVoice>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for InlineQueryResult {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl InlineQueryResult {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("article") => serde_json::from_value(value).map(Self::Article),
            Some("audio") => Self::from_tag_1(value),
            Some("contact") => serde_json::from_value(value).map(Self::Contact),
            Some("document") => Self::from_tag_3(value),
            Some("game") => serde_json::from_value(value).map(Self::Game),
            Some("gif") => Self::from_tag_5(value),
            Some("location") => serde_json::from_value(value).map(Self::Location),
            Some("mpeg4_gif") => Self::from_tag_7(value),
            Some("photo") => Self::from_tag_8(value),
            Some("sticker") => serde_json::from_value(value).map(Self::CachedSticker),
            Some("venue") => serde_json::from_value(value).map(Self::Venue),
            Some("video") => Self::from_tag_11(value),
            Some("voice") => Self::from_tag_12(value),
            _ => Ok(Self::Unknown(value)),
        }
    }
    fn from_tag_1(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        let signatures = [
            value.get("type").is_some()
                && value.get("id").is_some()
                && value.get("audio_file_id").is_some(),
            value.get("type").is_some()
                && value.get("id").is_some()
                && value.get("audio_url").is_some()
                && value.get("title").is_some(),
        ];
        let mut matching = signatures
            .iter()
            .enumerate()
            .filter(|(_, matches)| **matches);
        let Some((index, _)) = matching.next() else {
            return Ok(Self::Unknown(value));
        };
        if matching.next().is_some() {
            return Ok(Self::Unknown(value));
        }
        match index {
            0usize => serde_json::from_value(value).map(Self::CachedAudio),
            1usize => serde_json::from_value(value).map(Self::Audio),
            _ => Ok(Self::Unknown(value)),
        }
    }
    fn from_tag_3(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        let signatures = [
            value.get("type").is_some()
                && value.get("id").is_some()
                && value.get("title").is_some()
                && value.get("document_file_id").is_some(),
            value.get("type").is_some()
                && value.get("id").is_some()
                && value.get("title").is_some()
                && value.get("document_url").is_some()
                && value.get("mime_type").is_some(),
        ];
        let mut matching = signatures
            .iter()
            .enumerate()
            .filter(|(_, matches)| **matches);
        let Some((index, _)) = matching.next() else {
            return Ok(Self::Unknown(value));
        };
        if matching.next().is_some() {
            return Ok(Self::Unknown(value));
        }
        match index {
            0usize => serde_json::from_value(value).map(Self::CachedDocument),
            1usize => serde_json::from_value(value).map(Self::Document),
            _ => Ok(Self::Unknown(value)),
        }
    }
    fn from_tag_5(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        let signatures = [
            value.get("type").is_some()
                && value.get("id").is_some()
                && value.get("gif_file_id").is_some(),
            value.get("type").is_some()
                && value.get("id").is_some()
                && value.get("gif_url").is_some()
                && value.get("thumbnail_url").is_some(),
        ];
        let mut matching = signatures
            .iter()
            .enumerate()
            .filter(|(_, matches)| **matches);
        let Some((index, _)) = matching.next() else {
            return Ok(Self::Unknown(value));
        };
        if matching.next().is_some() {
            return Ok(Self::Unknown(value));
        }
        match index {
            0usize => serde_json::from_value(value).map(Self::CachedGif),
            1usize => serde_json::from_value(value).map(Self::Gif),
            _ => Ok(Self::Unknown(value)),
        }
    }
    fn from_tag_7(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        let signatures = [
            value.get("type").is_some()
                && value.get("id").is_some()
                && value.get("mpeg4_file_id").is_some(),
            value.get("type").is_some()
                && value.get("id").is_some()
                && value.get("mpeg4_url").is_some()
                && value.get("thumbnail_url").is_some(),
        ];
        let mut matching = signatures
            .iter()
            .enumerate()
            .filter(|(_, matches)| **matches);
        let Some((index, _)) = matching.next() else {
            return Ok(Self::Unknown(value));
        };
        if matching.next().is_some() {
            return Ok(Self::Unknown(value));
        }
        match index {
            0usize => serde_json::from_value(value).map(Self::CachedMpeg4Gif),
            1usize => serde_json::from_value(value).map(Self::Mpeg4Gif),
            _ => Ok(Self::Unknown(value)),
        }
    }
    fn from_tag_8(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        let signatures = [
            value.get("type").is_some()
                && value.get("id").is_some()
                && value.get("photo_file_id").is_some(),
            value.get("type").is_some()
                && value.get("id").is_some()
                && value.get("photo_url").is_some()
                && value.get("thumbnail_url").is_some(),
        ];
        let mut matching = signatures
            .iter()
            .enumerate()
            .filter(|(_, matches)| **matches);
        let Some((index, _)) = matching.next() else {
            return Ok(Self::Unknown(value));
        };
        if matching.next().is_some() {
            return Ok(Self::Unknown(value));
        }
        match index {
            0usize => serde_json::from_value(value).map(Self::CachedPhoto),
            1usize => serde_json::from_value(value).map(Self::Photo),
            _ => Ok(Self::Unknown(value)),
        }
    }
    fn from_tag_11(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        let signatures = [
            value.get("type").is_some()
                && value.get("id").is_some()
                && value.get("video_file_id").is_some()
                && value.get("title").is_some(),
            value.get("type").is_some()
                && value.get("id").is_some()
                && value.get("video_url").is_some()
                && value.get("mime_type").is_some()
                && value.get("thumbnail_url").is_some()
                && value.get("title").is_some(),
        ];
        let mut matching = signatures
            .iter()
            .enumerate()
            .filter(|(_, matches)| **matches);
        let Some((index, _)) = matching.next() else {
            return Ok(Self::Unknown(value));
        };
        if matching.next().is_some() {
            return Ok(Self::Unknown(value));
        }
        match index {
            0usize => serde_json::from_value(value).map(Self::CachedVideo),
            1usize => serde_json::from_value(value).map(Self::Video),
            _ => Ok(Self::Unknown(value)),
        }
    }
    fn from_tag_12(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        let signatures = [
            value.get("type").is_some()
                && value.get("id").is_some()
                && value.get("voice_file_id").is_some()
                && value.get("title").is_some(),
            value.get("type").is_some()
                && value.get("id").is_some()
                && value.get("voice_url").is_some()
                && value.get("title").is_some(),
        ];
        let mut matching = signatures
            .iter()
            .enumerate()
            .filter(|(_, matches)| **matches);
        let Some((index, _)) = matching.next() else {
            return Ok(Self::Unknown(value));
        };
        if matching.next().is_some() {
            return Ok(Self::Unknown(value));
        }
        match index {
            0usize => serde_json::from_value(value).map(Self::CachedVoice),
            1usize => serde_json::from_value(value).map(Self::Voice),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::InlineQueryResultCachedAudio> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultCachedAudio) -> Self {
        Self::CachedAudio(Box::new(value))
    }
}
impl From<crate::InlineQueryResultCachedDocument> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultCachedDocument) -> Self {
        Self::CachedDocument(Box::new(value))
    }
}
impl From<crate::InlineQueryResultCachedGif> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultCachedGif) -> Self {
        Self::CachedGif(Box::new(value))
    }
}
impl From<crate::InlineQueryResultCachedMpeg4Gif> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultCachedMpeg4Gif) -> Self {
        Self::CachedMpeg4Gif(Box::new(value))
    }
}
impl From<crate::InlineQueryResultCachedPhoto> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultCachedPhoto) -> Self {
        Self::CachedPhoto(Box::new(value))
    }
}
impl From<crate::InlineQueryResultCachedSticker> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultCachedSticker) -> Self {
        Self::CachedSticker(Box::new(value))
    }
}
impl From<crate::InlineQueryResultCachedVideo> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultCachedVideo) -> Self {
        Self::CachedVideo(Box::new(value))
    }
}
impl From<crate::InlineQueryResultCachedVoice> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultCachedVoice) -> Self {
        Self::CachedVoice(Box::new(value))
    }
}
impl From<crate::InlineQueryResultArticle> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultArticle) -> Self {
        Self::Article(Box::new(value))
    }
}
impl From<crate::InlineQueryResultAudio> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultAudio) -> Self {
        Self::Audio(Box::new(value))
    }
}
impl From<crate::InlineQueryResultContact> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultContact) -> Self {
        Self::Contact(Box::new(value))
    }
}
impl From<crate::InlineQueryResultGame> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultGame) -> Self {
        Self::Game(Box::new(value))
    }
}
impl From<crate::InlineQueryResultDocument> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultDocument) -> Self {
        Self::Document(Box::new(value))
    }
}
impl From<crate::InlineQueryResultGif> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultGif) -> Self {
        Self::Gif(Box::new(value))
    }
}
impl From<crate::InlineQueryResultLocation> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultLocation) -> Self {
        Self::Location(Box::new(value))
    }
}
impl From<crate::InlineQueryResultMpeg4Gif> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultMpeg4Gif) -> Self {
        Self::Mpeg4Gif(Box::new(value))
    }
}
impl From<crate::InlineQueryResultPhoto> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultPhoto) -> Self {
        Self::Photo(Box::new(value))
    }
}
impl From<crate::InlineQueryResultVenue> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultVenue) -> Self {
        Self::Venue(Box::new(value))
    }
}
impl From<crate::InlineQueryResultVideo> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultVideo) -> Self {
        Self::Video(Box::new(value))
    }
}
impl From<crate::InlineQueryResultVoice> for InlineQueryResult {
    fn from(value: crate::InlineQueryResultVoice) -> Self {
        Self::Voice(Box::new(value))
    }
}
/// Represents a link to an article or web page.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultArticle {
    /// Type of the result, must be _article_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 Bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    pub id: String,
    /// Title of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    pub title: String,
    /// Content of the message to be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    pub input_message_content: crate::InputMessageContent,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. URL of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// _Optional_. Short description of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// _Optional_. Url of the thumbnail for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// _Optional_. Thumbnail width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_width: Option<i64>,
    /// _Optional_. Thumbnail height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_height: Option<i64>,
}
impl InlineQueryResultArticle {
    /// Represents a link to an article or web page.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        input_message_content: impl Into<crate::InputMessageContent>,
    ) -> Self {
        Self {
            kind: ("article").into(),
            id: id.into(),
            title: title.into(),
            input_message_content: input_message_content.into(),
            reply_markup: None,
            url: None,
            description: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
        }
    }
    /// Unique identifier for this result, 1-64 Bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// Title of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = value.into();
        self
    }
    /// Content of the message to be sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = value.into();
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. URL of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }
    /// _Optional_. Short description of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }
    /// _Optional_. Url of the thumbnail for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[must_use]
    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = Some(value.into());
        self
    }
    /// _Optional_. Thumbnail width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[must_use]
    pub fn thumbnail_width(mut self, value: impl Into<i64>) -> Self {
        self.thumbnail_width = Some(value.into());
        self
    }
    /// _Optional_. Thumbnail height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultarticle)
    #[must_use]
    pub fn thumbnail_height(mut self, value: impl Into<i64>) -> Self {
        self.thumbnail_height = Some(value.into());
        self
    }
}
/// Represents a link to an MP3 audio file. By default, this audio file will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the audio.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultAudio {
    /// Type of the result, must be _audio_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    pub id: String,
    /// A valid URL for the audio file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    pub audio_url: String,
    /// Title
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    pub title: String,
    /// _Optional_. Caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the audio caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Performer
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performer: Option<String>,
    /// _Optional_. Audio duration in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_duration: Option<i64>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the audio
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
}
impl InlineQueryResultAudio {
    /// Represents a link to an MP3 audio file. By default, this audio file will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the audio.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        audio_url: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            kind: ("audio").into(),
            id: id.into(),
            audio_url: audio_url.into(),
            title: title.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            performer: None,
            audio_duration: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// A valid URL for the audio file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[must_use]
    pub fn audio_url(mut self, value: impl Into<String>) -> Self {
        self.audio_url = value.into();
        self
    }
    /// Title
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = value.into();
        self
    }
    /// _Optional_. Caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the audio caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Performer
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[must_use]
    pub fn performer(mut self, value: impl Into<String>) -> Self {
        self.performer = Some(value.into());
        self
    }
    /// _Optional_. Audio duration in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[must_use]
    pub fn audio_duration(mut self, value: impl Into<i64>) -> Self {
        self.audio_duration = Some(value.into());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the audio
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
}
/// Represents a link to an MP3 audio file stored on the Telegram servers. By default, this audio file will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the audio.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultCachedAudio {
    /// Type of the result, must be _audio_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    pub id: String,
    /// A valid file identifier for the audio file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    pub audio_file_id: String,
    /// _Optional_. Caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the audio caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the audio
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
}
impl InlineQueryResultCachedAudio {
    /// Represents a link to an MP3 audio file stored on the Telegram servers. By default, this audio file will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the audio.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    #[must_use]
    pub fn new(id: impl Into<String>, audio_file_id: impl Into<String>) -> Self {
        Self {
            kind: ("audio").into(),
            id: id.into(),
            audio_file_id: audio_file_id.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// A valid file identifier for the audio file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    #[must_use]
    pub fn audio_file_id(mut self, value: impl Into<String>) -> Self {
        self.audio_file_id = value.into();
        self
    }
    /// _Optional_. Caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the audio caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the audio
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
}
/// Represents a link to a file stored on the Telegram servers. By default, this file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the file.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultCachedDocument {
    /// Type of the result, must be _document_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    pub id: String,
    /// Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    pub title: String,
    /// A valid file identifier for the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    pub document_file_id: String,
    /// _Optional_. Short description of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// _Optional_. Caption of the document to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the document caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
}
impl InlineQueryResultCachedDocument {
    /// Represents a link to a file stored on the Telegram servers. By default, this file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        document_file_id: impl Into<String>,
    ) -> Self {
        Self {
            kind: ("document").into(),
            id: id.into(),
            title: title.into(),
            document_file_id: document_file_id.into(),
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = value.into();
        self
    }
    /// A valid file identifier for the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[must_use]
    pub fn document_file_id(mut self, value: impl Into<String>) -> Self {
        self.document_file_id = value.into();
        self
    }
    /// _Optional_. Short description of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }
    /// _Optional_. Caption of the document to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the document caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
}
/// Represents a link to an animated GIF file stored on the Telegram servers. By default, this animated GIF file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the animation.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultCachedGif {
    /// Type of the result, must be _gif_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    pub id: String,
    /// A valid file identifier for the GIF file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    pub gif_file_id: String,
    /// _Optional_. Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// _Optional_. Caption of the GIF file to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the GIF animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
}
impl InlineQueryResultCachedGif {
    /// Represents a link to an animated GIF file stored on the Telegram servers. By default, this animated GIF file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the animation.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[must_use]
    pub fn new(id: impl Into<String>, gif_file_id: impl Into<String>) -> Self {
        Self {
            kind: ("gif").into(),
            id: id.into(),
            gif_file_id: gif_file_id.into(),
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// A valid file identifier for the GIF file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[must_use]
    pub fn gif_file_id(mut self, value: impl Into<String>) -> Self {
        self.gif_file_id = value.into();
        self
    }
    /// _Optional_. Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }
    /// _Optional_. Caption of the GIF file to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[must_use]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.show_caption_above_media = Some(value.into());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the GIF animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedgif)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
}
/// Represents a link to a video animation (H.264/MPEG-4 AVC video without sound) stored on the Telegram servers. By default, this animated MPEG-4 file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the animation.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultCachedMpeg4Gif {
    /// Type of the result, must be _`mpeg4_gif`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    pub id: String,
    /// A valid file identifier for the MPEG4 file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    pub mpeg4_file_id: String,
    /// _Optional_. Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// _Optional_. Caption of the MPEG-4 file to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the video animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
}
impl InlineQueryResultCachedMpeg4Gif {
    /// Represents a link to a video animation (H.264/MPEG-4 AVC video without sound) stored on the Telegram servers. By default, this animated MPEG-4 file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the animation.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[must_use]
    pub fn new(id: impl Into<String>, mpeg4_file_id: impl Into<String>) -> Self {
        Self {
            kind: ("mpeg4_gif").into(),
            id: id.into(),
            mpeg4_file_id: mpeg4_file_id.into(),
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// A valid file identifier for the MPEG4 file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[must_use]
    pub fn mpeg4_file_id(mut self, value: impl Into<String>) -> Self {
        self.mpeg4_file_id = value.into();
        self
    }
    /// _Optional_. Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }
    /// _Optional_. Caption of the MPEG-4 file to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[must_use]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.show_caption_above_media = Some(value.into());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the video animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
}
/// Represents a link to a photo stored on the Telegram servers. By default, this photo will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the photo.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultCachedPhoto {
    /// Type of the result, must be _photo_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    pub id: String,
    /// A valid file identifier of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    pub photo_file_id: String,
    /// _Optional_. Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// _Optional_. Short description of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// _Optional_. Caption of the photo to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the photo caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
}
impl InlineQueryResultCachedPhoto {
    /// Represents a link to a photo stored on the Telegram servers. By default, this photo will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the photo.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[must_use]
    pub fn new(id: impl Into<String>, photo_file_id: impl Into<String>) -> Self {
        Self {
            kind: ("photo").into(),
            id: id.into(),
            photo_file_id: photo_file_id.into(),
            title: None,
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// A valid file identifier of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[must_use]
    pub fn photo_file_id(mut self, value: impl Into<String>) -> Self {
        self.photo_file_id = value.into();
        self
    }
    /// _Optional_. Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }
    /// _Optional_. Short description of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }
    /// _Optional_. Caption of the photo to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the photo caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[must_use]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.show_caption_above_media = Some(value.into());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
}
/// Represents a link to a sticker stored on the Telegram servers. By default, this sticker will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the sticker.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedsticker)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultCachedSticker {
    /// Type of the result, must be _sticker_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedsticker)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedsticker)
    pub id: String,
    /// A valid file identifier of the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedsticker)
    pub sticker_file_id: String,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedsticker)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedsticker)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
}
impl InlineQueryResultCachedSticker {
    /// Represents a link to a sticker stored on the Telegram servers. By default, this sticker will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the sticker.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedsticker)
    #[must_use]
    pub fn new(id: impl Into<String>, sticker_file_id: impl Into<String>) -> Self {
        Self {
            kind: ("sticker").into(),
            id: id.into(),
            sticker_file_id: sticker_file_id.into(),
            reply_markup: None,
            input_message_content: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedsticker)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// A valid file identifier of the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedsticker)
    #[must_use]
    pub fn sticker_file_id(mut self, value: impl Into<String>) -> Self {
        self.sticker_file_id = value.into();
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedsticker)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedsticker)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
}
/// Represents a link to a video file stored on the Telegram servers. By default, this video file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the video.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultCachedVideo {
    /// Type of the result, must be _video_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    pub id: String,
    /// A valid file identifier for the video file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    pub video_file_id: String,
    /// Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    pub title: String,
    /// _Optional_. Short description of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// _Optional_. Caption of the video to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the video caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the video
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
}
impl InlineQueryResultCachedVideo {
    /// Represents a link to a video file stored on the Telegram servers. By default, this video file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the video.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        video_file_id: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            kind: ("video").into(),
            id: id.into(),
            video_file_id: video_file_id.into(),
            title: title.into(),
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// A valid file identifier for the video file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[must_use]
    pub fn video_file_id(mut self, value: impl Into<String>) -> Self {
        self.video_file_id = value.into();
        self
    }
    /// Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = value.into();
        self
    }
    /// _Optional_. Short description of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }
    /// _Optional_. Caption of the video to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the video caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[must_use]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.show_caption_above_media = Some(value.into());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the video
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
}
/// Represents a link to a voice message stored on the Telegram servers. By default, this voice message will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the voice message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultCachedVoice {
    /// Type of the result, must be _voice_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    pub id: String,
    /// A valid file identifier for the voice message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    pub voice_file_id: String,
    /// Voice message title
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    pub title: String,
    /// _Optional_. Caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the voice message caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the voice message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
}
impl InlineQueryResultCachedVoice {
    /// Represents a link to a voice message stored on the Telegram servers. By default, this voice message will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the voice message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        voice_file_id: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            kind: ("voice").into(),
            id: id.into(),
            voice_file_id: voice_file_id.into(),
            title: title.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// A valid file identifier for the voice message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    #[must_use]
    pub fn voice_file_id(mut self, value: impl Into<String>) -> Self {
        self.voice_file_id = value.into();
        self
    }
    /// Voice message title
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = value.into();
        self
    }
    /// _Optional_. Caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the voice message caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the voice message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
}
/// Represents a contact with a phone number. By default, this contact will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the contact.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultContact {
    /// Type of the result, must be _contact_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 Bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    pub id: String,
    /// Contact's phone number
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    pub phone_number: String,
    /// Contact's first name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    pub first_name: String,
    /// _Optional_. Contact's last name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// _Optional_. Additional data about the contact in the form of a [vCard](https://en.wikipedia.org/wiki/VCard), 0-2048 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vcard: Option<String>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the contact
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
    /// _Optional_. Url of the thumbnail for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// _Optional_. Thumbnail width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_width: Option<i64>,
    /// _Optional_. Thumbnail height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_height: Option<i64>,
}
impl InlineQueryResultContact {
    /// Represents a contact with a phone number. By default, this contact will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the contact.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        phone_number: impl Into<String>,
        first_name: impl Into<String>,
    ) -> Self {
        Self {
            kind: ("contact").into(),
            id: id.into(),
            phone_number: phone_number.into(),
            first_name: first_name.into(),
            last_name: None,
            vcard: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
        }
    }
    /// Unique identifier for this result, 1-64 Bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// Contact's phone number
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[must_use]
    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = value.into();
        self
    }
    /// Contact's first name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[must_use]
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = value.into();
        self
    }
    /// _Optional_. Contact's last name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[must_use]
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }
    /// _Optional_. Additional data about the contact in the form of a [vCard](https://en.wikipedia.org/wiki/VCard), 0-2048 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[must_use]
    pub fn vcard(mut self, value: impl Into<String>) -> Self {
        self.vcard = Some(value.into());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the contact
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
    /// _Optional_. Url of the thumbnail for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[must_use]
    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = Some(value.into());
        self
    }
    /// _Optional_. Thumbnail width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[must_use]
    pub fn thumbnail_width(mut self, value: impl Into<i64>) -> Self {
        self.thumbnail_width = Some(value.into());
        self
    }
    /// _Optional_. Thumbnail height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultcontact)
    #[must_use]
    pub fn thumbnail_height(mut self, value: impl Into<i64>) -> Self {
        self.thumbnail_height = Some(value.into());
        self
    }
}
/// Represents a link to a file. By default, this file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the file. Currently, only **.PDF** and **.ZIP** files can be sent using this method.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultDocument {
    /// Type of the result, must be _document_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    pub id: String,
    /// Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    pub title: String,
    /// _Optional_. Caption of the document to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the document caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// A valid URL for the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    pub document_url: String,
    /// MIME type of the content of the file, either “application/pdf” or “application/zip”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    pub mime_type: crate::InlineQueryResultDocumentMimeType,
    /// _Optional_. Short description of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
    /// _Optional_. URL of the thumbnail (JPEG only) for the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// _Optional_. Thumbnail width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_width: Option<i64>,
    /// _Optional_. Thumbnail height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_height: Option<i64>,
}
impl InlineQueryResultDocument {
    /// Represents a link to a file. By default, this file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the file. Currently, only **.PDF** and **.ZIP** files can be sent using this method.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        document_url: impl Into<String>,
        mime_type: impl Into<crate::InlineQueryResultDocumentMimeType>,
    ) -> Self {
        Self {
            kind: ("document").into(),
            id: id.into(),
            title: title.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            document_url: document_url.into(),
            mime_type: mime_type.into(),
            description: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = value.into();
        self
    }
    /// _Optional_. Caption of the document to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the document caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// A valid URL for the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[must_use]
    pub fn document_url(mut self, value: impl Into<String>) -> Self {
        self.document_url = value.into();
        self
    }
    /// MIME type of the content of the file, either “application/pdf” or “application/zip”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[must_use]
    pub fn mime_type(mut self, value: impl Into<crate::InlineQueryResultDocumentMimeType>) -> Self {
        self.mime_type = value.into();
        self
    }
    /// _Optional_. Short description of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
    /// _Optional_. URL of the thumbnail (JPEG only) for the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[must_use]
    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = Some(value.into());
        self
    }
    /// _Optional_. Thumbnail width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[must_use]
    pub fn thumbnail_width(mut self, value: impl Into<i64>) -> Self {
        self.thumbnail_width = Some(value.into());
        self
    }
    /// _Optional_. Thumbnail height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
    #[must_use]
    pub fn thumbnail_height(mut self, value: impl Into<i64>) -> Self {
        self.thumbnail_height = Some(value.into());
        self
    }
}
/// MIME type of the content of the file, either “application/pdf” or “application/zip”
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultdocument)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InlineQueryResultDocumentMimeType {
    ApplicationPdf,
    ApplicationZip,
    Unknown(String),
}
impl AsRef<str> for InlineQueryResultDocumentMimeType {
    fn as_ref(&self) -> &str {
        match self {
            Self::ApplicationPdf => "application/pdf",
            Self::ApplicationZip => "application/zip",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for InlineQueryResultDocumentMimeType {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for InlineQueryResultDocumentMimeType {
    fn from(value: &str) -> Self {
        match value {
            "application/pdf" => Self::ApplicationPdf,
            "application/zip" => Self::ApplicationZip,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for InlineQueryResultDocumentMimeType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "application/pdf" => Self::ApplicationPdf,
            "application/zip" => Self::ApplicationZip,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for InlineQueryResultDocumentMimeType {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for InlineQueryResultDocumentMimeType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for InlineQueryResultDocumentMimeType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// Represents a [Game](https://core.telegram.org/bots/api#game).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgame)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultGame {
    /// Type of the result, must be _game_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgame)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgame)
    pub id: String,
    /// Short name of the game
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgame)
    pub game_short_name: String,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgame)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
}
impl InlineQueryResultGame {
    /// Represents a [Game](https://core.telegram.org/bots/api#game).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgame)
    #[must_use]
    pub fn new(id: impl Into<String>, game_short_name: impl Into<String>) -> Self {
        Self {
            kind: ("game").into(),
            id: id.into(),
            game_short_name: game_short_name.into(),
            reply_markup: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgame)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// Short name of the game
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgame)
    #[must_use]
    pub fn game_short_name(mut self, value: impl Into<String>) -> Self {
        self.game_short_name = value.into();
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgame)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
}
/// Represents a link to an animated GIF file. By default, this animated GIF file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the animation.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultGif {
    /// Type of the result, must be _gif_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    pub id: String,
    /// A valid URL for the GIF file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    pub gif_url: String,
    /// _Optional_. Width of the GIF
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gif_width: Option<i64>,
    /// _Optional_. Height of the GIF
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gif_height: Option<i64>,
    /// _Optional_. Duration of the GIF in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gif_duration: Option<i64>,
    /// URL of the static (JPEG or GIF) or animated (MPEG4) thumbnail for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    pub thumbnail_url: String,
    /// _Optional_. MIME type of the thumbnail, must be one of “image/jpeg”, “image/gif”, or “video/mp4”. Defaults to “image/jpeg”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_mime_type: Option<crate::InlineQueryResultGifThumbnailMimeType>,
    /// _Optional_. Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// _Optional_. Caption of the GIF file to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the GIF animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
}
impl InlineQueryResultGif {
    /// Represents a link to an animated GIF file. By default, this animated GIF file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the animation.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        gif_url: impl Into<String>,
        thumbnail_url: impl Into<String>,
    ) -> Self {
        Self {
            kind: ("gif").into(),
            id: id.into(),
            gif_url: gif_url.into(),
            gif_width: None,
            gif_height: None,
            gif_duration: None,
            thumbnail_url: thumbnail_url.into(),
            thumbnail_mime_type: None,
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// A valid URL for the GIF file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[must_use]
    pub fn gif_url(mut self, value: impl Into<String>) -> Self {
        self.gif_url = value.into();
        self
    }
    /// _Optional_. Width of the GIF
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[must_use]
    pub fn gif_width(mut self, value: impl Into<i64>) -> Self {
        self.gif_width = Some(value.into());
        self
    }
    /// _Optional_. Height of the GIF
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[must_use]
    pub fn gif_height(mut self, value: impl Into<i64>) -> Self {
        self.gif_height = Some(value.into());
        self
    }
    /// _Optional_. Duration of the GIF in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[must_use]
    pub fn gif_duration(mut self, value: impl Into<i64>) -> Self {
        self.gif_duration = Some(value.into());
        self
    }
    /// URL of the static (JPEG or GIF) or animated (MPEG4) thumbnail for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[must_use]
    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = value.into();
        self
    }
    /// _Optional_. MIME type of the thumbnail, must be one of “image/jpeg”, “image/gif”, or “video/mp4”. Defaults to “image/jpeg”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[must_use]
    pub fn thumbnail_mime_type(
        mut self,
        value: impl Into<crate::InlineQueryResultGifThumbnailMimeType>,
    ) -> Self {
        self.thumbnail_mime_type = Some(value.into());
        self
    }
    /// _Optional_. Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }
    /// _Optional_. Caption of the GIF file to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[must_use]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.show_caption_above_media = Some(value.into());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the GIF animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
}
/// _Optional_. MIME type of the thumbnail, must be one of “image/jpeg”, “image/gif”, or “video/mp4”. Defaults to “image/jpeg”.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultgif)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InlineQueryResultGifThumbnailMimeType {
    ImageGif,
    ImageJpeg,
    VideoMp4,
    Unknown(String),
}
impl AsRef<str> for InlineQueryResultGifThumbnailMimeType {
    fn as_ref(&self) -> &str {
        match self {
            Self::ImageGif => "image/gif",
            Self::ImageJpeg => "image/jpeg",
            Self::VideoMp4 => "video/mp4",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for InlineQueryResultGifThumbnailMimeType {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for InlineQueryResultGifThumbnailMimeType {
    fn from(value: &str) -> Self {
        match value {
            "image/gif" => Self::ImageGif,
            "image/jpeg" => Self::ImageJpeg,
            "video/mp4" => Self::VideoMp4,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for InlineQueryResultGifThumbnailMimeType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "image/gif" => Self::ImageGif,
            "image/jpeg" => Self::ImageJpeg,
            "video/mp4" => Self::VideoMp4,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for InlineQueryResultGifThumbnailMimeType {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for InlineQueryResultGifThumbnailMimeType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for InlineQueryResultGifThumbnailMimeType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// Represents a location on a map. By default, the location will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the location.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultLocation {
    /// Type of the result, must be _location_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 Bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    pub id: String,
    /// Location latitude in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    pub latitude: f64,
    /// Location longitude in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    pub longitude: f64,
    /// Location title
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    pub title: String,
    /// _Optional_. The radius of uncertainty for the location, measured in meters; 0-1500
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_accuracy: Option<f64>,
    /// _Optional_. Period in seconds during which the location can be updated, must be between 60 and 86400, or `0x7FFFFFFF` for live locations that can be edited indefinitely
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_period: Option<i64>,
    /// _Optional_. For live locations, a direction in which the user is moving, in degrees. Must be between 1 and 360 if specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<i64>,
    /// _Optional_. For live locations, a maximum distance for proximity alerts about approaching another chat member, in meters. Must be between 1 and 100000 if specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proximity_alert_radius: Option<i64>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
    /// _Optional_. Url of the thumbnail for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// _Optional_. Thumbnail width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_width: Option<i64>,
    /// _Optional_. Thumbnail height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_height: Option<i64>,
}
impl InlineQueryResultLocation {
    /// Represents a location on a map. By default, the location will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the location.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            kind: ("location").into(),
            id: id.into(),
            latitude: latitude.into(),
            longitude: longitude.into(),
            title: title.into(),
            horizontal_accuracy: None,
            live_period: None,
            heading: None,
            proximity_alert_radius: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
        }
    }
    /// Unique identifier for this result, 1-64 Bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// Location latitude in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[must_use]
    pub fn latitude(mut self, value: impl Into<f64>) -> Self {
        self.latitude = value.into();
        self
    }
    /// Location longitude in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[must_use]
    pub fn longitude(mut self, value: impl Into<f64>) -> Self {
        self.longitude = value.into();
        self
    }
    /// Location title
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = value.into();
        self
    }
    /// _Optional_. The radius of uncertainty for the location, measured in meters; 0-1500
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[must_use]
    pub fn horizontal_accuracy(mut self, value: impl Into<f64>) -> Self {
        self.horizontal_accuracy = Some(value.into());
        self
    }
    /// _Optional_. Period in seconds during which the location can be updated, must be between 60 and 86400, or `0x7FFFFFFF` for live locations that can be edited indefinitely
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[must_use]
    pub fn live_period(mut self, value: impl Into<i64>) -> Self {
        self.live_period = Some(value.into());
        self
    }
    /// _Optional_. For live locations, a direction in which the user is moving, in degrees. Must be between 1 and 360 if specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[must_use]
    pub fn heading(mut self, value: impl Into<i64>) -> Self {
        self.heading = Some(value.into());
        self
    }
    /// _Optional_. For live locations, a maximum distance for proximity alerts about approaching another chat member, in meters. Must be between 1 and 100000 if specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[must_use]
    pub fn proximity_alert_radius(mut self, value: impl Into<i64>) -> Self {
        self.proximity_alert_radius = Some(value.into());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
    /// _Optional_. Url of the thumbnail for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[must_use]
    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = Some(value.into());
        self
    }
    /// _Optional_. Thumbnail width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[must_use]
    pub fn thumbnail_width(mut self, value: impl Into<i64>) -> Self {
        self.thumbnail_width = Some(value.into());
        self
    }
    /// _Optional_. Thumbnail height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultlocation)
    #[must_use]
    pub fn thumbnail_height(mut self, value: impl Into<i64>) -> Self {
        self.thumbnail_height = Some(value.into());
        self
    }
}
/// Represents a link to a video animation (H.264/MPEG-4 AVC video without sound). By default, this animated MPEG-4 file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the animation.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultMpeg4Gif {
    /// Type of the result, must be _`mpeg4_gif`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    pub id: String,
    /// A valid URL for the MPEG4 file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    pub mpeg4_url: String,
    /// _Optional_. Video width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mpeg4_width: Option<i64>,
    /// _Optional_. Video height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mpeg4_height: Option<i64>,
    /// _Optional_. Video duration in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mpeg4_duration: Option<i64>,
    /// URL of the static (JPEG or GIF) or animated (MPEG4) thumbnail for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    pub thumbnail_url: String,
    /// _Optional_. MIME type of the thumbnail, must be one of “image/jpeg”, “image/gif”, or “video/mp4”. Defaults to “image/jpeg”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_mime_type: Option<crate::InlineQueryResultGifThumbnailMimeType>,
    /// _Optional_. Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// _Optional_. Caption of the MPEG-4 file to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the video animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
}
impl InlineQueryResultMpeg4Gif {
    /// Represents a link to a video animation (H.264/MPEG-4 AVC video without sound). By default, this animated MPEG-4 file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the animation.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        mpeg4_url: impl Into<String>,
        thumbnail_url: impl Into<String>,
    ) -> Self {
        Self {
            kind: ("mpeg4_gif").into(),
            id: id.into(),
            mpeg4_url: mpeg4_url.into(),
            mpeg4_width: None,
            mpeg4_height: None,
            mpeg4_duration: None,
            thumbnail_url: thumbnail_url.into(),
            thumbnail_mime_type: None,
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// A valid URL for the MPEG4 file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[must_use]
    pub fn mpeg4_url(mut self, value: impl Into<String>) -> Self {
        self.mpeg4_url = value.into();
        self
    }
    /// _Optional_. Video width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[must_use]
    pub fn mpeg4_width(mut self, value: impl Into<i64>) -> Self {
        self.mpeg4_width = Some(value.into());
        self
    }
    /// _Optional_. Video height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[must_use]
    pub fn mpeg4_height(mut self, value: impl Into<i64>) -> Self {
        self.mpeg4_height = Some(value.into());
        self
    }
    /// _Optional_. Video duration in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[must_use]
    pub fn mpeg4_duration(mut self, value: impl Into<i64>) -> Self {
        self.mpeg4_duration = Some(value.into());
        self
    }
    /// URL of the static (JPEG or GIF) or animated (MPEG4) thumbnail for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[must_use]
    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = value.into();
        self
    }
    /// _Optional_. MIME type of the thumbnail, must be one of “image/jpeg”, “image/gif”, or “video/mp4”. Defaults to “image/jpeg”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[must_use]
    pub fn thumbnail_mime_type(
        mut self,
        value: impl Into<crate::InlineQueryResultGifThumbnailMimeType>,
    ) -> Self {
        self.thumbnail_mime_type = Some(value.into());
        self
    }
    /// _Optional_. Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }
    /// _Optional_. Caption of the MPEG-4 file to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[must_use]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.show_caption_above_media = Some(value.into());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the video animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
}
/// Represents a link to a photo. By default, this photo will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the photo.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultPhoto {
    /// Type of the result, must be _photo_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    pub id: String,
    /// A valid URL of the photo. Photo must be in **JPEG** format. Photo size must not exceed 5MB.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    pub photo_url: String,
    /// URL of the thumbnail for the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    pub thumbnail_url: String,
    /// _Optional_. Width of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_width: Option<i64>,
    /// _Optional_. Height of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_height: Option<i64>,
    /// _Optional_. Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// _Optional_. Short description of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// _Optional_. Caption of the photo to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the photo caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
}
impl InlineQueryResultPhoto {
    /// Represents a link to a photo. By default, this photo will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the photo.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        photo_url: impl Into<String>,
        thumbnail_url: impl Into<String>,
    ) -> Self {
        Self {
            kind: ("photo").into(),
            id: id.into(),
            photo_url: photo_url.into(),
            thumbnail_url: thumbnail_url.into(),
            photo_width: None,
            photo_height: None,
            title: None,
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// A valid URL of the photo. Photo must be in **JPEG** format. Photo size must not exceed 5MB.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[must_use]
    pub fn photo_url(mut self, value: impl Into<String>) -> Self {
        self.photo_url = value.into();
        self
    }
    /// URL of the thumbnail for the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[must_use]
    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = value.into();
        self
    }
    /// _Optional_. Width of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[must_use]
    pub fn photo_width(mut self, value: impl Into<i64>) -> Self {
        self.photo_width = Some(value.into());
        self
    }
    /// _Optional_. Height of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[must_use]
    pub fn photo_height(mut self, value: impl Into<i64>) -> Self {
        self.photo_height = Some(value.into());
        self
    }
    /// _Optional_. Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }
    /// _Optional_. Short description of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }
    /// _Optional_. Caption of the photo to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the photo caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[must_use]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.show_caption_above_media = Some(value.into());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultphoto)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
}
/// Represents a venue. By default, the venue will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the venue.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultVenue {
    /// Type of the result, must be _venue_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 Bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    pub id: String,
    /// Latitude of the venue location in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    pub latitude: f64,
    /// Longitude of the venue location in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    pub longitude: f64,
    /// Title of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    pub title: String,
    /// Address of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    pub address: String,
    /// _Optional_. Foursquare identifier of the venue if known
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_id: Option<String>,
    /// _Optional_. Foursquare type of the venue, if known. (For example, “`arts_entertainment`/default”, “`arts_entertainment`/aquarium” or “food/icecream”.)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_type: Option<String>,
    /// _Optional_. Google Places identifier of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_id: Option<String>,
    /// _Optional_. Google Places type of the venue. (See [supported types](https://developers.google.com/places/web-service/supported_types).)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_type: Option<String>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
    /// _Optional_. Url of the thumbnail for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// _Optional_. Thumbnail width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_width: Option<i64>,
    /// _Optional_. Thumbnail height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_height: Option<i64>,
}
impl InlineQueryResultVenue {
    /// Represents a venue. By default, the venue will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the venue.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self {
            kind: ("venue").into(),
            id: id.into(),
            latitude: latitude.into(),
            longitude: longitude.into(),
            title: title.into(),
            address: address.into(),
            foursquare_id: None,
            foursquare_type: None,
            google_place_id: None,
            google_place_type: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
        }
    }
    /// Unique identifier for this result, 1-64 Bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// Latitude of the venue location in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[must_use]
    pub fn latitude(mut self, value: impl Into<f64>) -> Self {
        self.latitude = value.into();
        self
    }
    /// Longitude of the venue location in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[must_use]
    pub fn longitude(mut self, value: impl Into<f64>) -> Self {
        self.longitude = value.into();
        self
    }
    /// Title of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = value.into();
        self
    }
    /// Address of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[must_use]
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = value.into();
        self
    }
    /// _Optional_. Foursquare identifier of the venue if known
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[must_use]
    pub fn foursquare_id(mut self, value: impl Into<String>) -> Self {
        self.foursquare_id = Some(value.into());
        self
    }
    /// _Optional_. Foursquare type of the venue, if known. (For example, “`arts_entertainment`/default”, “`arts_entertainment`/aquarium” or “food/icecream”.)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[must_use]
    pub fn foursquare_type(mut self, value: impl Into<String>) -> Self {
        self.foursquare_type = Some(value.into());
        self
    }
    /// _Optional_. Google Places identifier of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[must_use]
    pub fn google_place_id(mut self, value: impl Into<String>) -> Self {
        self.google_place_id = Some(value.into());
        self
    }
    /// _Optional_. Google Places type of the venue. (See [supported types](https://developers.google.com/places/web-service/supported_types).)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[must_use]
    pub fn google_place_type(mut self, value: impl Into<String>) -> Self {
        self.google_place_type = Some(value.into());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
    /// _Optional_. Url of the thumbnail for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[must_use]
    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = Some(value.into());
        self
    }
    /// _Optional_. Thumbnail width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[must_use]
    pub fn thumbnail_width(mut self, value: impl Into<i64>) -> Self {
        self.thumbnail_width = Some(value.into());
        self
    }
    /// _Optional_. Thumbnail height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvenue)
    #[must_use]
    pub fn thumbnail_height(mut self, value: impl Into<i64>) -> Self {
        self.thumbnail_height = Some(value.into());
        self
    }
}
/// Represents a link to a page containing an embedded video player or a video file. By default, this video file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the video.
///
/// > If an `InlineQueryResultVideo` message contains an embedded video (e.g., `YouTube`), you **must** replace its content using _`input_message_content`_.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultVideo {
    /// Type of the result, must be _video_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    pub id: String,
    /// A valid URL for the embedded video player or video file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    pub video_url: String,
    /// MIME type of the content of the video URL, “text/html” or “video/mp4”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    pub mime_type: String,
    /// URL of the thumbnail (JPEG only) for the video
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    pub thumbnail_url: String,
    /// Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    pub title: String,
    /// _Optional_. Caption of the video to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the video caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// _Optional_. Video width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_width: Option<i64>,
    /// _Optional_. Video height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_height: Option<i64>,
    /// _Optional_. Video duration in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_duration: Option<i64>,
    /// _Optional_. Short description of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the video. This field is **required** if `InlineQueryResultVideo` is used to send an HTML page as a result (e.g., a `YouTube` video).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
}
impl InlineQueryResultVideo {
    /// Represents a link to a page containing an embedded video player or a video file. By default, this video file will be sent by the user with an optional caption. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the video.
    ///
    /// > If an `InlineQueryResultVideo` message contains an embedded video (e.g., `YouTube`), you **must** replace its content using _`input_message_content`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        video_url: impl Into<String>,
        mime_type: impl Into<String>,
        thumbnail_url: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            kind: ("video").into(),
            id: id.into(),
            video_url: video_url.into(),
            mime_type: mime_type.into(),
            thumbnail_url: thumbnail_url.into(),
            title: title.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            video_width: None,
            video_height: None,
            video_duration: None,
            description: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// A valid URL for the embedded video player or video file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn video_url(mut self, value: impl Into<String>) -> Self {
        self.video_url = value.into();
        self
    }
    /// MIME type of the content of the video URL, “text/html” or “video/mp4”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn mime_type(mut self, value: impl Into<String>) -> Self {
        self.mime_type = value.into();
        self
    }
    /// URL of the thumbnail (JPEG only) for the video
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = value.into();
        self
    }
    /// Title for the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = value.into();
        self
    }
    /// _Optional_. Caption of the video to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the video caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.show_caption_above_media = Some(value.into());
        self
    }
    /// _Optional_. Video width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn video_width(mut self, value: impl Into<i64>) -> Self {
        self.video_width = Some(value.into());
        self
    }
    /// _Optional_. Video height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn video_height(mut self, value: impl Into<i64>) -> Self {
        self.video_height = Some(value.into());
        self
    }
    /// _Optional_. Video duration in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn video_duration(mut self, value: impl Into<i64>) -> Self {
        self.video_duration = Some(value.into());
        self
    }
    /// _Optional_. Short description of the result
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the video. This field is **required** if `InlineQueryResultVideo` is used to send an HTML page as a result (e.g., a `YouTube` video).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvideo)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
}
/// Represents a link to a voice recording in an .OGG container encoded with OPUS. By default, this voice recording will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the voice message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultVoice {
    /// Type of the result, must be _voice_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    pub id: String,
    /// A valid URL for the voice recording
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    pub voice_url: String,
    /// Recording title
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    pub title: String,
    /// _Optional_. Caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the voice message caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Recording duration in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_duration: Option<i64>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
    /// _Optional_. Content of the message to be sent instead of the voice recording
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_message_content: Option<crate::InputMessageContent>,
}
impl InlineQueryResultVoice {
    /// Represents a link to a voice recording in an .OGG container encoded with OPUS. By default, this voice recording will be sent by the user. Alternatively, you can use _`input_message_content`_ to send a message with the specified content instead of the voice message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        voice_url: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            kind: ("voice").into(),
            id: id.into(),
            voice_url: voice_url.into(),
            title: title.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            voice_duration: None,
            reply_markup: None,
            input_message_content: None,
        }
    }
    /// Unique identifier for this result, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// A valid URL for the voice recording
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[must_use]
    pub fn voice_url(mut self, value: impl Into<String>) -> Self {
        self.voice_url = value.into();
        self
    }
    /// Recording title
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = value.into();
        self
    }
    /// _Optional_. Caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the voice message caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Recording duration in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[must_use]
    pub fn voice_duration(mut self, value: impl Into<i64>) -> Self {
        self.voice_duration = Some(value.into());
        self
    }
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[must_use]
    pub fn reply_markup(mut self, value: impl Into<crate::InlineKeyboardMarkup>) -> Self {
        self.reply_markup = Some(value.into());
        self
    }
    /// _Optional_. Content of the message to be sent instead of the voice recording
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultvoice)
    #[must_use]
    pub fn input_message_content(mut self, value: impl Into<crate::InputMessageContent>) -> Self {
        self.input_message_content = Some(value.into());
        self
    }
}
/// This object represents a button to be shown above inline query results. You **must** use exactly one of the optional fields.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultsbutton)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineQueryResultsButton {
    /// Label text on the button
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultsbutton)
    pub text: String,
    /// _Optional_. Description of the [Web App](https://core.telegram.org/bots/webapps) that will be launched when the user presses the button. The Web App will be able to switch back to the inline mode using the method [switchInlineQuery](https://core.telegram.org/bots/webapps#initializing-mini-apps) inside the Web App.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultsbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app: Option<crate::WebAppInfo>,
    /// _Optional_. [Deep-linking](https://core.telegram.org/bots/features#deep-linking) parameter for the /start message sent to the bot when a user presses the button. 1-64 characters, only `A-Z`, `a-z`, `0-9`, `_` and `-` are allowed.
    ///
    /// _Example:_ An inline bot that sends `YouTube` videos can ask the user to connect the bot to their `YouTube` account to adapt search results accordingly. To do this, it displays a 'Connect your `YouTube` account' button above the results, or even before showing any. The user presses the button, switches to a private chat with the bot and, in doing so, passes a start parameter that instructs the bot to return an `OAuth` link. Once done, the bot can offer a [_switch_inline_](https://core.telegram.org/bots/api#inlinekeyboardmarkup) button so that the user can easily return to the chat where they wanted to use the bot's inline capabilities.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultsbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_parameter: Option<String>,
}
impl InlineQueryResultsButton {
    /// This object represents a button to be shown above inline query results. You **must** use exactly one of the optional fields.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultsbutton)
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            web_app: None,
            start_parameter: None,
        }
    }
    /// Label text on the button
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultsbutton)
    #[must_use]
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = value.into();
        self
    }
    /// _Optional_. Description of the [Web App](https://core.telegram.org/bots/webapps) that will be launched when the user presses the button. The Web App will be able to switch back to the inline mode using the method [switchInlineQuery](https://core.telegram.org/bots/webapps#initializing-mini-apps) inside the Web App.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultsbutton)
    #[must_use]
    pub fn web_app(mut self, value: impl Into<crate::WebAppInfo>) -> Self {
        self.web_app = Some(value.into());
        self
    }
    /// _Optional_. [Deep-linking](https://core.telegram.org/bots/features#deep-linking) parameter for the /start message sent to the bot when a user presses the button. 1-64 characters, only `A-Z`, `a-z`, `0-9`, `_` and `-` are allowed.
    ///
    /// _Example:_ An inline bot that sends `YouTube` videos can ask the user to connect the bot to their `YouTube` account to adapt search results accordingly. To do this, it displays a 'Connect your `YouTube` account' button above the results, or even before showing any. The user presses the button, switches to a private chat with the bot and, in doing so, passes a start parameter that instructs the bot to return an `OAuth` link. Once done, the bot can offer a [_switch_inline_](https://core.telegram.org/bots/api#inlinekeyboardmarkup) button so that the user can easily return to the chat where they wanted to use the bot's inline capabilities.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultsbutton)
    #[must_use]
    pub fn start_parameter(mut self, value: impl Into<String>) -> Self {
        self.start_parameter = Some(value.into());
        self
    }
}
/// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a contact message to be sent as the result of an inline query.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputcontactmessagecontent)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputContactMessageContent {
    /// Contact's phone number
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputcontactmessagecontent)
    pub phone_number: String,
    /// Contact's first name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputcontactmessagecontent)
    pub first_name: String,
    /// _Optional_. Contact's last name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputcontactmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// _Optional_. Additional data about the contact in the form of a [vCard](https://en.wikipedia.org/wiki/VCard), 0-2048 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputcontactmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vcard: Option<String>,
}
impl InputContactMessageContent {
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a contact message to be sent as the result of an inline query.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputcontactmessagecontent)
    #[must_use]
    pub fn new(phone_number: impl Into<String>, first_name: impl Into<String>) -> Self {
        Self {
            phone_number: phone_number.into(),
            first_name: first_name.into(),
            last_name: None,
            vcard: None,
        }
    }
    /// Contact's phone number
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputcontactmessagecontent)
    #[must_use]
    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = value.into();
        self
    }
    /// Contact's first name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputcontactmessagecontent)
    #[must_use]
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = value.into();
        self
    }
    /// _Optional_. Contact's last name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputcontactmessagecontent)
    #[must_use]
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }
    /// _Optional_. Additional data about the contact in the form of a [vCard](https://en.wikipedia.org/wiki/VCard), 0-2048 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputcontactmessagecontent)
    #[must_use]
    pub fn vcard(mut self, value: impl Into<String>) -> Self {
        self.vcard = Some(value.into());
        self
    }
}
/// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of an invoice message to be sent as the result of an inline query.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
#[derive(Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputInvoiceMessageContent {
    /// Product name, 1-32 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    pub title: String,
    /// Product description, 1-255 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    pub description: String,
    /// Bot-defined invoice payload, 1-128 bytes. This will not be displayed to the user; use it for your internal processes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    pub payload: String,
    /// _Optional_. Payment provider token, obtained via [@BotFather](https://t.me/botfather). Pass an empty string for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_token: Option<String>,
    /// Three-letter ISO 4217 currency code, see [more on currencies](https://core.telegram.org/bots/payments#supported-currencies). Pass “XTR” for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    pub currency: String,
    /// Price breakdown, a JSON-serialized list of components (e.g. product price, tax, discount, delivery cost, delivery tax, bonus, etc.). Must contain exactly one item for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    pub prices: Vec<crate::LabeledPrice>,
    /// _Optional_. The maximum accepted amount for tips in the _smallest units_ of the currency (integer, **not** float/double). For example, for a maximum tip of `US$ 1.45` pass `max_tip_amount = 145`. See the _exp_ parameter in [currencies.json](https://core.telegram.org/bots/payments/currencies.json); it shows the number of digits past the decimal point for each currency (2 for the majority of currencies). Defaults to 0. Not supported for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tip_amount: Option<i64>,
    /// _Optional_. A JSON-serialized Array of suggested amounts of tips in the _smallest units_ of the currency (integer, **not** float/double). At most 4 suggested tip amounts can be specified. The suggested tip amounts must be positive, passed in a strictly increasing order and must not exceed _`max_tip_amount`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_tip_amounts: Option<Vec<i64>>,
    /// _Optional_. A JSON-serialized object for data about the invoice, which will be shared with the payment provider. A detailed description of the required fields should be provided by the payment provider.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_data: Option<String>,
    /// _Optional_. URL of the product photo for the invoice. Can be a photo of the goods or a marketing image for a service.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_url: Option<String>,
    /// _Optional_. Photo size in bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_size: Option<i64>,
    /// _Optional_. Photo width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_width: Option<i64>,
    /// _Optional_. Photo height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_height: Option<i64>,
    /// _Optional_. Pass _True_ if you require the user's full name to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub need_name: Option<bool>,
    /// _Optional_. Pass _True_ if you require the user's phone number to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub need_phone_number: Option<bool>,
    /// _Optional_. Pass _True_ if you require the user's email address to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub need_email: Option<bool>,
    /// _Optional_. Pass _True_ if you require the user's shipping address to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub need_shipping_address: Option<bool>,
    /// _Optional_. Pass _True_ if the user's phone number should be sent to the provider. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_phone_number_to_provider: Option<bool>,
    /// _Optional_. Pass _True_ if the user's email address should be sent to the provider. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_email_to_provider: Option<bool>,
    /// _Optional_. Pass _True_ if the final price depends on the shipping method. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_flexible: Option<bool>,
}
impl std::fmt::Debug for InputInvoiceMessageContent {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("InputInvoiceMessageContent")
            .field("title", &self.title)
            .field("description", &self.description)
            .field("payload", &self.payload)
            .field(
                "provider_token",
                &self.provider_token.as_ref().map(|_| "<redacted>"),
            )
            .field("currency", &self.currency)
            .field("prices", &self.prices)
            .field("max_tip_amount", &self.max_tip_amount)
            .field("suggested_tip_amounts", &self.suggested_tip_amounts)
            .field("provider_data", &self.provider_data)
            .field("photo_url", &self.photo_url)
            .field("photo_size", &self.photo_size)
            .field("photo_width", &self.photo_width)
            .field("photo_height", &self.photo_height)
            .field("need_name", &self.need_name)
            .field("need_phone_number", &self.need_phone_number)
            .field("need_email", &self.need_email)
            .field("need_shipping_address", &self.need_shipping_address)
            .field(
                "send_phone_number_to_provider",
                &self.send_phone_number_to_provider,
            )
            .field("send_email_to_provider", &self.send_email_to_provider)
            .field("is_flexible", &self.is_flexible)
            .finish()
    }
}
impl InputInvoiceMessageContent {
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of an invoice message to be sent as the result of an inline query.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: impl IntoIterator<Item = impl Into<crate::LabeledPrice>>,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            payload: payload.into(),
            provider_token: None,
            currency: currency.into(),
            prices: prices.into_iter().map(Into::into).collect(),
            max_tip_amount: None,
            suggested_tip_amounts: None,
            provider_data: None,
            photo_url: None,
            photo_size: None,
            photo_width: None,
            photo_height: None,
            need_name: None,
            need_phone_number: None,
            need_email: None,
            need_shipping_address: None,
            send_phone_number_to_provider: None,
            send_email_to_provider: None,
            is_flexible: None,
        }
    }
    /// Product name, 1-32 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = value.into();
        self
    }
    /// Product description, 1-255 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = value.into();
        self
    }
    /// Bot-defined invoice payload, 1-128 bytes. This will not be displayed to the user; use it for your internal processes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn payload(mut self, value: impl Into<String>) -> Self {
        self.payload = value.into();
        self
    }
    /// _Optional_. Payment provider token, obtained via [@BotFather](https://t.me/botfather). Pass an empty string for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn provider_token(mut self, value: impl Into<String>) -> Self {
        self.provider_token = Some(value.into());
        self
    }
    /// Three-letter ISO 4217 currency code, see [more on currencies](https://core.telegram.org/bots/payments#supported-currencies). Pass “XTR” for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = value.into();
        self
    }
    /// Price breakdown, a JSON-serialized list of components (e.g. product price, tax, discount, delivery cost, delivery tax, bonus, etc.). Must contain exactly one item for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn prices(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::LabeledPrice>>,
    ) -> Self {
        self.prices = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. The maximum accepted amount for tips in the _smallest units_ of the currency (integer, **not** float/double). For example, for a maximum tip of `US$ 1.45` pass `max_tip_amount = 145`. See the _exp_ parameter in [currencies.json](https://core.telegram.org/bots/payments/currencies.json); it shows the number of digits past the decimal point for each currency (2 for the majority of currencies). Defaults to 0. Not supported for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn max_tip_amount(mut self, value: impl Into<i64>) -> Self {
        self.max_tip_amount = Some(value.into());
        self
    }
    /// _Optional_. A JSON-serialized Array of suggested amounts of tips in the _smallest units_ of the currency (integer, **not** float/double). At most 4 suggested tip amounts can be specified. The suggested tip amounts must be positive, passed in a strictly increasing order and must not exceed _`max_tip_amount`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn suggested_tip_amounts(
        mut self,
        value: impl IntoIterator<Item = impl Into<i64>>,
    ) -> Self {
        self.suggested_tip_amounts = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. A JSON-serialized object for data about the invoice, which will be shared with the payment provider. A detailed description of the required fields should be provided by the payment provider.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn provider_data(mut self, value: impl Into<String>) -> Self {
        self.provider_data = Some(value.into());
        self
    }
    /// _Optional_. URL of the product photo for the invoice. Can be a photo of the goods or a marketing image for a service.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn photo_url(mut self, value: impl Into<String>) -> Self {
        self.photo_url = Some(value.into());
        self
    }
    /// _Optional_. Photo size in bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn photo_size(mut self, value: impl Into<i64>) -> Self {
        self.photo_size = Some(value.into());
        self
    }
    /// _Optional_. Photo width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn photo_width(mut self, value: impl Into<i64>) -> Self {
        self.photo_width = Some(value.into());
        self
    }
    /// _Optional_. Photo height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn photo_height(mut self, value: impl Into<i64>) -> Self {
        self.photo_height = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if you require the user's full name to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn need_name(mut self, value: impl Into<bool>) -> Self {
        self.need_name = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if you require the user's phone number to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn need_phone_number(mut self, value: impl Into<bool>) -> Self {
        self.need_phone_number = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if you require the user's email address to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn need_email(mut self, value: impl Into<bool>) -> Self {
        self.need_email = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if you require the user's shipping address to complete the order. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn need_shipping_address(mut self, value: impl Into<bool>) -> Self {
        self.need_shipping_address = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the user's phone number should be sent to the provider. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn send_phone_number_to_provider(mut self, value: impl Into<bool>) -> Self {
        self.send_phone_number_to_provider = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the user's email address should be sent to the provider. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn send_email_to_provider(mut self, value: impl Into<bool>) -> Self {
        self.send_email_to_provider = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the final price depends on the shipping method. Ignored for payments in [Telegram Stars](https://t.me/BotNews/90).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    #[must_use]
    pub fn is_flexible(mut self, value: impl Into<bool>) -> Self {
        self.is_flexible = Some(value.into());
        self
    }
}
/// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a location message to be sent as the result of an inline query.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputlocationmessagecontent)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputLocationMessageContent {
    /// Latitude of the location in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputlocationmessagecontent)
    pub latitude: f64,
    /// Longitude of the location in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputlocationmessagecontent)
    pub longitude: f64,
    /// _Optional_. The radius of uncertainty for the location, measured in meters; 0-1500
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputlocationmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_accuracy: Option<f64>,
    /// _Optional_. Period in seconds during which the location can be updated, must be between 60 and 86400, or `0x7FFFFFFF` for live locations that can be edited indefinitely
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputlocationmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_period: Option<i64>,
    /// _Optional_. For live locations, a direction in which the user is moving, in degrees. Must be between 1 and 360 if specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputlocationmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<i64>,
    /// _Optional_. For live locations, a maximum distance for proximity alerts about approaching another chat member, in meters. Must be between 1 and 100000 if specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputlocationmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proximity_alert_radius: Option<i64>,
}
impl InputLocationMessageContent {
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a location message to be sent as the result of an inline query.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputlocationmessagecontent)
    #[must_use]
    pub fn new(latitude: impl Into<f64>, longitude: impl Into<f64>) -> Self {
        Self {
            latitude: latitude.into(),
            longitude: longitude.into(),
            horizontal_accuracy: None,
            live_period: None,
            heading: None,
            proximity_alert_radius: None,
        }
    }
    /// Latitude of the location in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputlocationmessagecontent)
    #[must_use]
    pub fn latitude(mut self, value: impl Into<f64>) -> Self {
        self.latitude = value.into();
        self
    }
    /// Longitude of the location in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputlocationmessagecontent)
    #[must_use]
    pub fn longitude(mut self, value: impl Into<f64>) -> Self {
        self.longitude = value.into();
        self
    }
    /// _Optional_. The radius of uncertainty for the location, measured in meters; 0-1500
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputlocationmessagecontent)
    #[must_use]
    pub fn horizontal_accuracy(mut self, value: impl Into<f64>) -> Self {
        self.horizontal_accuracy = Some(value.into());
        self
    }
    /// _Optional_. Period in seconds during which the location can be updated, must be between 60 and 86400, or `0x7FFFFFFF` for live locations that can be edited indefinitely
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputlocationmessagecontent)
    #[must_use]
    pub fn live_period(mut self, value: impl Into<i64>) -> Self {
        self.live_period = Some(value.into());
        self
    }
    /// _Optional_. For live locations, a direction in which the user is moving, in degrees. Must be between 1 and 360 if specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputlocationmessagecontent)
    #[must_use]
    pub fn heading(mut self, value: impl Into<i64>) -> Self {
        self.heading = Some(value.into());
        self
    }
    /// _Optional_. For live locations, a maximum distance for proximity alerts about approaching another chat member, in meters. Must be between 1 and 100000 if specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputlocationmessagecontent)
    #[must_use]
    pub fn proximity_alert_radius(mut self, value: impl Into<i64>) -> Self {
        self.proximity_alert_radius = Some(value.into());
        self
    }
}
/// This object represents the content of a message to be sent as a result of an inline query. Telegram clients currently support the following types:
///
/// - [InputTextMessageContent](https://core.telegram.org/bots/api#inputtextmessagecontent)
///  - [InputRichMessageContent](https://core.telegram.org/bots/api#inputrichmessagecontent)
///  - [InputLocationMessageContent](https://core.telegram.org/bots/api#inputlocationmessagecontent)
///  - [InputVenueMessageContent](https://core.telegram.org/bots/api#inputvenuemessagecontent)
///  - [InputContactMessageContent](https://core.telegram.org/bots/api#inputcontactmessagecontent)
///  - [InputInvoiceMessageContent](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
///  - [InputWidgetMessageContent](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
///  - [InputSharedWidgetMessageContent](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputmessagecontent)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum InputMessageContent {
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a text message to be sent as the result of an inline query.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputtextmessagecontent)
    InputTextMessageContent(Box<crate::InputTextMessageContent>),
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a rich message to be sent as the result of an inline query.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessagecontent)
    InputRichMessageContent(Box<crate::InputRichMessageContent>),
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a location message to be sent as the result of an inline query.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputlocationmessagecontent)
    InputLocationMessageContent(Box<crate::InputLocationMessageContent>),
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a venue message to be sent as the result of an inline query.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    InputVenueMessageContent(Box<crate::InputVenueMessageContent>),
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a contact message to be sent as the result of an inline query.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputcontactmessagecontent)
    InputContactMessageContent(Box<crate::InputContactMessageContent>),
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of an invoice message to be sent as the result of an inline query.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputinvoicemessagecontent)
    InputInvoiceMessageContent(Box<crate::InputInvoiceMessageContent>),
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a message with an [HTML widget](https://core.telegram.org/bots/widgets) to be sent as the result of an inline query. Currently, widgets can't be sent in response to inline queries in the production environment.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    InputWidgetMessageContent(Box<crate::InputWidgetMessageContent>),
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a message with a shared widget to be sent as the result of an inline query. Currently, widgets can't be sent in response to inline queries in the production environment.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
    InputSharedWidgetMessageContent(Box<crate::InputSharedWidgetMessageContent>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for InputMessageContent {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Ok(Self::Unknown(value))
    }
}
impl From<crate::InputTextMessageContent> for InputMessageContent {
    fn from(value: crate::InputTextMessageContent) -> Self {
        Self::InputTextMessageContent(Box::new(value))
    }
}
impl From<crate::InputRichMessageContent> for InputMessageContent {
    fn from(value: crate::InputRichMessageContent) -> Self {
        Self::InputRichMessageContent(Box::new(value))
    }
}
impl From<crate::InputLocationMessageContent> for InputMessageContent {
    fn from(value: crate::InputLocationMessageContent) -> Self {
        Self::InputLocationMessageContent(Box::new(value))
    }
}
impl From<crate::InputVenueMessageContent> for InputMessageContent {
    fn from(value: crate::InputVenueMessageContent) -> Self {
        Self::InputVenueMessageContent(Box::new(value))
    }
}
impl From<crate::InputContactMessageContent> for InputMessageContent {
    fn from(value: crate::InputContactMessageContent) -> Self {
        Self::InputContactMessageContent(Box::new(value))
    }
}
impl From<crate::InputInvoiceMessageContent> for InputMessageContent {
    fn from(value: crate::InputInvoiceMessageContent) -> Self {
        Self::InputInvoiceMessageContent(Box::new(value))
    }
}
impl From<crate::InputWidgetMessageContent> for InputMessageContent {
    fn from(value: crate::InputWidgetMessageContent) -> Self {
        Self::InputWidgetMessageContent(Box::new(value))
    }
}
impl From<crate::InputSharedWidgetMessageContent> for InputMessageContent {
    fn from(value: crate::InputSharedWidgetMessageContent) -> Self {
        Self::InputSharedWidgetMessageContent(Box::new(value))
    }
}
/// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a rich message to be sent as the result of an inline query.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessagecontent)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichMessageContent {
    /// The message to be sent. Only previously uploaded files may be used in the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessagecontent)
    pub rich_message: crate::InputRichMessage,
}
impl InputRichMessageContent {
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a rich message to be sent as the result of an inline query.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessagecontent)
    #[must_use]
    pub fn new(rich_message: impl Into<crate::InputRichMessage>) -> Self {
        Self {
            rich_message: rich_message.into(),
        }
    }
    /// The message to be sent. Only previously uploaded files may be used in the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessagecontent)
    #[must_use]
    pub fn rich_message(mut self, value: impl Into<crate::InputRichMessage>) -> Self {
        self.rich_message = value.into();
        self
    }
}
/// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a message with a shared widget to be sent as the result of an inline query. Currently, widgets can't be sent in response to inline queries in the production environment.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputSharedWidgetMessageContent {
    /// Unique identifier of the shared widget created by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
    pub widget_id: String,
    /// _Optional_. Data of the widget, which is specific to the message, 0-1024 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_data: Option<String>,
    /// _Optional_. Widget caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the widget caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Pass _True_ if the caption must be shown above the widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
}
impl InputSharedWidgetMessageContent {
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a message with a shared widget to be sent as the result of an inline query. Currently, widgets can't be sent in response to inline queries in the production environment.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
    #[must_use]
    pub fn new(widget_id: impl Into<String>) -> Self {
        Self {
            widget_id: widget_id.into(),
            chat_data: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
        }
    }
    /// Unique identifier of the shared widget created by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
    #[must_use]
    pub fn widget_id(mut self, value: impl Into<String>) -> Self {
        self.widget_id = value.into();
        self
    }
    /// _Optional_. Data of the widget, which is specific to the message, 0-1024 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
    #[must_use]
    pub fn chat_data(mut self, value: impl Into<String>) -> Self {
        self.chat_data = Some(value.into());
        self
    }
    /// _Optional_. Widget caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the widget caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Pass _True_ if the caption must be shown above the widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent)
    #[must_use]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.show_caption_above_media = Some(value.into());
        self
    }
}
/// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a text message to be sent as the result of an inline query.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputtextmessagecontent)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputTextMessageContent {
    /// Text of the message to be sent, 1-4096 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputtextmessagecontent)
    pub message_text: String,
    /// _Optional_. Mode for parsing entities in the message text. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputtextmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in message text, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputtextmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Link preview generation options for the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputtextmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_preview_options: Option<crate::LinkPreviewOptions>,
}
impl InputTextMessageContent {
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a text message to be sent as the result of an inline query.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputtextmessagecontent)
    #[must_use]
    pub fn new(message_text: impl Into<crate::FormattedText>) -> Self {
        let (message_text, parse_mode, entities) = message_text.into().into_parts();
        Self {
            message_text,
            parse_mode,
            entities,
            link_preview_options: None,
        }
    }
    /// Text of the message to be sent, 1-4096 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputtextmessagecontent)
    #[must_use]
    pub fn message_text(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.message_text = text;
        self.parse_mode = parse_mode;
        self.entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the message text. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputtextmessagecontent)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in message text, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputtextmessagecontent)
    #[must_use]
    pub fn entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Link preview generation options for the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputtextmessagecontent)
    #[must_use]
    pub fn link_preview_options(mut self, value: impl Into<crate::LinkPreviewOptions>) -> Self {
        self.link_preview_options = Some(value.into());
        self
    }
}
/// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a venue message to be sent as the result of an inline query.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputVenueMessageContent {
    /// Latitude of the venue in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    pub latitude: f64,
    /// Longitude of the venue in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    pub longitude: f64,
    /// Name of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    pub title: String,
    /// Address of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    pub address: String,
    /// _Optional_. Foursquare identifier of the venue, if known
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_id: Option<String>,
    /// _Optional_. Foursquare type of the venue, if known. (For example, “`arts_entertainment`/default”, “`arts_entertainment`/aquarium” or “food/icecream”.)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_type: Option<String>,
    /// _Optional_. Google Places identifier of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_id: Option<String>,
    /// _Optional_. Google Places type of the venue. (See [supported types](https://developers.google.com/places/web-service/supported_types).)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_type: Option<String>,
}
impl InputVenueMessageContent {
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a venue message to be sent as the result of an inline query.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    #[must_use]
    pub fn new(
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self {
            latitude: latitude.into(),
            longitude: longitude.into(),
            title: title.into(),
            address: address.into(),
            foursquare_id: None,
            foursquare_type: None,
            google_place_id: None,
            google_place_type: None,
        }
    }
    /// Latitude of the venue in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    #[must_use]
    pub fn latitude(mut self, value: impl Into<f64>) -> Self {
        self.latitude = value.into();
        self
    }
    /// Longitude of the venue in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    #[must_use]
    pub fn longitude(mut self, value: impl Into<f64>) -> Self {
        self.longitude = value.into();
        self
    }
    /// Name of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = value.into();
        self
    }
    /// Address of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    #[must_use]
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = value.into();
        self
    }
    /// _Optional_. Foursquare identifier of the venue, if known
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    #[must_use]
    pub fn foursquare_id(mut self, value: impl Into<String>) -> Self {
        self.foursquare_id = Some(value.into());
        self
    }
    /// _Optional_. Foursquare type of the venue, if known. (For example, “`arts_entertainment`/default”, “`arts_entertainment`/aquarium” or “food/icecream”.)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    #[must_use]
    pub fn foursquare_type(mut self, value: impl Into<String>) -> Self {
        self.foursquare_type = Some(value.into());
        self
    }
    /// _Optional_. Google Places identifier of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    #[must_use]
    pub fn google_place_id(mut self, value: impl Into<String>) -> Self {
        self.google_place_id = Some(value.into());
        self
    }
    /// _Optional_. Google Places type of the venue. (See [supported types](https://developers.google.com/places/web-service/supported_types).)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputvenuemessagecontent)
    #[must_use]
    pub fn google_place_type(mut self, value: impl Into<String>) -> Self {
        self.google_place_type = Some(value.into());
        self
    }
}
/// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a message with an [HTML widget](https://core.telegram.org/bots/widgets) to be sent as the result of an inline query. Currently, widgets can't be sent in response to inline queries in the production environment.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputWidgetMessageContent {
    /// HTML code of the widget, 1-32768 bytes. The code must not exceed 4096 bytes when compressed by zlib with the maximum compression level.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    pub html: String,
    /// _Optional_. Width of the widget in logical pixels; omit if the widget must occupy the whole width of the message bubble. The width is clamped by the app to the range from 200 to the maximum width of the message bubble.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// _Optional_. Height of the widget in logical pixels; omit if the height of the widget isn't fixed. The height is clamped by the app to the range 50-600.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// _Optional_. Public data of the widget, 0-1024 bytes, which will be available wherever the widget is shown. If the widget is shared, then all messages with it will have the same public data.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_data: Option<String>,
    /// _Optional_. Data of the widget, which is specific to the message, 0-1024 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_data: Option<String>,
    /// _Optional_. Widget caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the widget caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Pass _True_ if the caption must be shown above the widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// _Optional_. Pass _True_ to allow the widget to send queries to the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_queries: Option<bool>,
    /// _Optional_. Pass _True_ to create a shared widget. Each message sent from the result creates a separate shared widget, whose identifier is received by the bot only in the field _`widget_id`_ of queries from the widget. To send an existing shared widget in response to an inline query, use [InputSharedWidgetMessageContent](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent) instead.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_shared: Option<bool>,
}
impl InputWidgetMessageContent {
    /// Represents the [content](https://core.telegram.org/bots/api#inputmessagecontent) of a message with an [HTML widget](https://core.telegram.org/bots/widgets) to be sent as the result of an inline query. Currently, widgets can't be sent in response to inline queries in the production environment.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[must_use]
    pub fn new(html: impl Into<String>) -> Self {
        Self {
            html: html.into(),
            width: None,
            height: None,
            public_data: None,
            chat_data: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            allow_queries: None,
            is_shared: None,
        }
    }
    /// HTML code of the widget, 1-32768 bytes. The code must not exceed 4096 bytes when compressed by zlib with the maximum compression level.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[must_use]
    pub fn html(mut self, value: impl Into<String>) -> Self {
        self.html = value.into();
        self
    }
    /// _Optional_. Width of the widget in logical pixels; omit if the widget must occupy the whole width of the message bubble. The width is clamped by the app to the range from 200 to the maximum width of the message bubble.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[must_use]
    pub fn width(mut self, value: impl Into<i64>) -> Self {
        self.width = Some(value.into());
        self
    }
    /// _Optional_. Height of the widget in logical pixels; omit if the height of the widget isn't fixed. The height is clamped by the app to the range 50-600.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[must_use]
    pub fn height(mut self, value: impl Into<i64>) -> Self {
        self.height = Some(value.into());
        self
    }
    /// _Optional_. Public data of the widget, 0-1024 bytes, which will be available wherever the widget is shown. If the widget is shared, then all messages with it will have the same public data.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[must_use]
    pub fn public_data(mut self, value: impl Into<String>) -> Self {
        self.public_data = Some(value.into());
        self
    }
    /// _Optional_. Data of the widget, which is specific to the message, 0-1024 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[must_use]
    pub fn chat_data(mut self, value: impl Into<String>) -> Self {
        self.chat_data = Some(value.into());
        self
    }
    /// _Optional_. Widget caption, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the widget caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Pass _True_ if the caption must be shown above the widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[must_use]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.show_caption_above_media = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ to allow the widget to send queries to the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[must_use]
    pub fn allow_queries(mut self, value: impl Into<bool>) -> Self {
        self.allow_queries = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ to create a shared widget. Each message sent from the result creates a separate shared widget, whose identifier is received by the bot only in the field _`widget_id`_ of queries from the widget. To send an existing shared widget in response to an inline query, use [InputSharedWidgetMessageContent](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent) instead.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputwidgetmessagecontent)
    #[must_use]
    pub fn is_shared(mut self, value: impl Into<bool>) -> Self {
        self.is_shared = Some(value.into());
        self
    }
}
/// _Optional_. Mode for parsing entities in the audio caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinequeryresultaudio)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ParseMode {
    Html,
    Markdown,
    MarkdownV2,
    Unknown(String),
}
impl AsRef<str> for ParseMode {
    fn as_ref(&self) -> &str {
        match self {
            Self::Html => "HTML",
            Self::Markdown => "Markdown",
            Self::MarkdownV2 => "MarkdownV2",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for ParseMode {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for ParseMode {
    fn from(value: &str) -> Self {
        match value {
            "HTML" => Self::Html,
            "Markdown" => Self::Markdown,
            "MarkdownV2" => Self::MarkdownV2,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for ParseMode {
    fn from(value: String) -> Self {
        match value.as_str() {
            "HTML" => Self::Html,
            "Markdown" => Self::Markdown,
            "MarkdownV2" => Self::MarkdownV2,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for ParseMode {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for ParseMode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for ParseMode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
