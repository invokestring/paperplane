/// This object describes a sticker to be added to a sticker set.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputsticker)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputSticker {
    /// The added sticker. Pass a _`file_id`_ as a String to send a file that already exists on the Telegram servers, pass an HTTP URL as a String for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new file using multipart/form-data under <`file_attach_name`> name. Animated and video stickers can't be uploaded via HTTP URL. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsticker)
    pub sticker: crate::InputFile,
    /// Format of the added sticker, must be one of “static” for a **.WEBP** or **.PNG** image, “animated” for a **.TGS** animation, “video” for a **.WEBM** video
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsticker)
    pub format: crate::InputStickerFormat,
    /// List of 1-20 emoji associated with the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsticker)
    pub emoji_list: Vec<String>,
    /// _Optional_. Position where the mask should be placed on faces. For “mask” stickers only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsticker)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask_position: Option<crate::MaskPosition>,
    /// _Optional_. List of 0-20 search keywords for the sticker with a total length of up to 64 characters. For “regular” and “`custom_emoji`” stickers only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsticker)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keywords: Option<Vec<String>>,
}
impl InputSticker {
    /// This object describes a sticker to be added to a sticker set.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsticker)
    #[must_use]
    pub fn new(
        sticker: impl Into<crate::InputFile>,
        format: impl Into<crate::InputStickerFormat>,
        emoji_list: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            sticker: sticker.into(),
            format: format.into(),
            emoji_list: emoji_list.into_iter().map(Into::into).collect(),
            mask_position: None,
            keywords: None,
        }
    }
    /// The added sticker. Pass a _`file_id`_ as a String to send a file that already exists on the Telegram servers, pass an HTTP URL as a String for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new file using multipart/form-data under <`file_attach_name`> name. Animated and video stickers can't be uploaded via HTTP URL. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsticker)
    #[must_use]
    pub fn sticker(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.sticker = value.into();
        self
    }
    /// Format of the added sticker, must be one of “static” for a **.WEBP** or **.PNG** image, “animated” for a **.TGS** animation, “video” for a **.WEBM** video
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsticker)
    #[must_use]
    pub fn format(mut self, value: impl Into<crate::InputStickerFormat>) -> Self {
        self.format = value.into();
        self
    }
    /// List of 1-20 emoji associated with the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsticker)
    #[must_use]
    pub fn emoji_list(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.emoji_list = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Position where the mask should be placed on faces. For “mask” stickers only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsticker)
    #[must_use]
    pub fn mask_position(mut self, value: impl Into<crate::MaskPosition>) -> Self {
        self.mask_position = Some(value.into());
        self
    }
    /// _Optional_. List of 0-20 search keywords for the sticker with a total length of up to 64 characters. For “regular” and “`custom_emoji`” stickers only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputsticker)
    #[must_use]
    pub fn keywords(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keywords = Some(value.into_iter().map(Into::into).collect());
        self
    }
}
/// Format of the added sticker, must be one of “static” for a **.WEBP** or **.PNG** image, “animated” for a **.TGS** animation, “video” for a **.WEBM** video
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputsticker)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InputStickerFormat {
    Animated,
    Static,
    Video,
    Unknown(String),
}
impl AsRef<str> for InputStickerFormat {
    fn as_ref(&self) -> &str {
        match self {
            Self::Animated => "animated",
            Self::Static => "static",
            Self::Video => "video",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for InputStickerFormat {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for InputStickerFormat {
    fn from(value: &str) -> Self {
        match value {
            "animated" => Self::Animated,
            "static" => Self::Static,
            "video" => Self::Video,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for InputStickerFormat {
    fn from(value: String) -> Self {
        match value.as_str() {
            "animated" => Self::Animated,
            "static" => Self::Static,
            "video" => Self::Video,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for InputStickerFormat {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for InputStickerFormat {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for InputStickerFormat {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// This object describes the position on faces where a mask should be placed by default.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#maskposition)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct MaskPosition {
    /// The part of the face relative to which the mask should be placed. One of “forehead”, “eyes”, “mouth”, or “chin”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#maskposition)
    pub point: String,
    /// Shift by X-axis measured in widths of the mask scaled to the face size, from left to right. For example, choosing -1.0 will place the mask just to the left of the default mask position.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#maskposition)
    pub x_shift: f64,
    /// Shift by Y-axis measured in heights of the mask scaled to the face size, from top to bottom. For example, 1.0 will place the mask just below the default mask position.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#maskposition)
    pub y_shift: f64,
    /// Mask scaling coefficient. For example, 2.0 means double size.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#maskposition)
    pub scale: f64,
}
impl MaskPosition {
    /// This object describes the position on faces where a mask should be placed by default.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#maskposition)
    #[must_use]
    pub fn new(
        point: impl Into<String>,
        x_shift: impl Into<f64>,
        y_shift: impl Into<f64>,
        scale: impl Into<f64>,
    ) -> Self {
        Self {
            point: point.into(),
            x_shift: x_shift.into(),
            y_shift: y_shift.into(),
            scale: scale.into(),
        }
    }
    /// The part of the face relative to which the mask should be placed. One of “forehead”, “eyes”, “mouth”, or “chin”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#maskposition)
    #[must_use]
    pub fn point(mut self, value: impl Into<String>) -> Self {
        self.point = value.into();
        self
    }
    /// Shift by X-axis measured in widths of the mask scaled to the face size, from left to right. For example, choosing -1.0 will place the mask just to the left of the default mask position.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#maskposition)
    #[must_use]
    pub fn x_shift(mut self, value: impl Into<f64>) -> Self {
        self.x_shift = value.into();
        self
    }
    /// Shift by Y-axis measured in heights of the mask scaled to the face size, from top to bottom. For example, 1.0 will place the mask just below the default mask position.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#maskposition)
    #[must_use]
    pub fn y_shift(mut self, value: impl Into<f64>) -> Self {
        self.y_shift = value.into();
        self
    }
    /// Mask scaling coefficient. For example, 2.0 means double size.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#maskposition)
    #[must_use]
    pub fn scale(mut self, value: impl Into<f64>) -> Self {
        self.scale = value.into();
        self
    }
}
/// This object represents a sticker.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Sticker {
    /// Identifier for this file, which can be used to download or reuse the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots. Can't be used to download or reuse the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
    pub file_unique_id: String,
    /// Type of the sticker, currently one of “regular”, “mask”, “`custom_emoji`”. The type of the sticker is independent from its format, which is determined by the fields _`is_animated`_ and _`is_video`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
    #[serde(rename = "type")]
    pub kind: crate::StickerType,
    /// Sticker width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
    pub width: i64,
    /// Sticker height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
    pub height: i64,
    /// _True_, if the sticker is [animated](https://telegram.org/blog/animated-stickers)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
    pub is_animated: bool,
    /// _True_, if the sticker is a [video sticker](https://telegram.org/blog/video-stickers-better-reactions)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
    pub is_video: bool,
    /// _Optional_. Sticker thumbnail in the .WEBP or .JPG format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::PhotoSize>,
    /// _Optional_. Emoji associated with the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
    /// _Optional_. Name of the sticker set to which the sticker belongs
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_name: Option<String>,
    /// _Optional_. For premium regular stickers, premium animation for the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub premium_animation: Option<crate::File>,
    /// _Optional_. For mask stickers, the position where the mask should be placed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask_position: Option<crate::MaskPosition>,
    /// _Optional_. For custom emoji stickers, unique identifier of the custom emoji
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_emoji_id: Option<String>,
    /// _Optional_. _True_, if the sticker must be repainted to a text color in messages, the color of the Telegram Premium badge in emoji status, white color on chat photos, or another appropriate color in other places
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub needs_repainting: bool,
    /// _Optional_. File size in bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}
/// This object represents a sticker set.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#stickerset)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct StickerSet {
    /// Sticker set name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stickerset)
    pub name: String,
    /// Sticker set title
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stickerset)
    pub title: String,
    /// Type of stickers in the set, currently one of “regular”, “mask”, “`custom_emoji`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stickerset)
    pub sticker_type: crate::StickerType,
    /// List of all set stickers
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stickerset)
    #[serde(default)]
    pub stickers: Vec<crate::Sticker>,
    /// _Optional_. Sticker set thumbnail in the .WEBP, .TGS, or .WEBM format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stickerset)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::PhotoSize>,
}
/// Type of the sticker, currently one of “regular”, “mask”, “`custom_emoji`”. The type of the sticker is independent from its format, which is determined by the fields _`is_animated`_ and _`is_video`_.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#sticker)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StickerType {
    CustomEmoji,
    Mask,
    Regular,
    Unknown(String),
}
impl AsRef<str> for StickerType {
    fn as_ref(&self) -> &str {
        match self {
            Self::CustomEmoji => "custom_emoji",
            Self::Mask => "mask",
            Self::Regular => "regular",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for StickerType {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for StickerType {
    fn from(value: &str) -> Self {
        match value {
            "custom_emoji" => Self::CustomEmoji,
            "mask" => Self::Mask,
            "regular" => Self::Regular,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for StickerType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "custom_emoji" => Self::CustomEmoji,
            "mask" => Self::Mask,
            "regular" => Self::Regular,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for StickerType {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for StickerType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for StickerType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
