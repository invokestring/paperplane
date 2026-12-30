/// This object describes the types of gifts that can be gifted to a user or a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#acceptedgifttypes)
#[expect(
    clippy::struct_excessive_bools,
    reason = "Bot API fields retain their specified boolean types"
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct AcceptedGiftTypes {
    /// _True_, if unlimited regular gifts are accepted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#acceptedgifttypes)
    pub unlimited_gifts: bool,
    /// _True_, if limited regular gifts are accepted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#acceptedgifttypes)
    pub limited_gifts: bool,
    /// _True_, if unique gifts or gifts that can be upgraded to unique for free are accepted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#acceptedgifttypes)
    pub unique_gifts: bool,
    /// _True_, if a Telegram Premium subscription is accepted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#acceptedgifttypes)
    pub premium_subscription: bool,
    /// _True_, if transfers of unique gifts from channels are accepted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#acceptedgifttypes)
    pub gifts_from_channels: bool,
}
impl AcceptedGiftTypes {
    /// This object describes the types of gifts that can be gifted to a user or a chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#acceptedgifttypes)
    #[must_use]
    pub fn new(
        unlimited_gifts: impl Into<bool>,
        limited_gifts: impl Into<bool>,
        unique_gifts: impl Into<bool>,
        premium_subscription: impl Into<bool>,
        gifts_from_channels: impl Into<bool>,
    ) -> Self {
        Self {
            unlimited_gifts: unlimited_gifts.into(),
            limited_gifts: limited_gifts.into(),
            unique_gifts: unique_gifts.into(),
            premium_subscription: premium_subscription.into(),
            gifts_from_channels: gifts_from_channels.into(),
        }
    }
    /// _True_, if unlimited regular gifts are accepted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#acceptedgifttypes)
    #[must_use]
    pub fn unlimited_gifts(mut self, value: impl Into<bool>) -> Self {
        self.unlimited_gifts = value.into();
        self
    }
    /// _True_, if limited regular gifts are accepted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#acceptedgifttypes)
    #[must_use]
    pub fn limited_gifts(mut self, value: impl Into<bool>) -> Self {
        self.limited_gifts = value.into();
        self
    }
    /// _True_, if unique gifts or gifts that can be upgraded to unique for free are accepted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#acceptedgifttypes)
    #[must_use]
    pub fn unique_gifts(mut self, value: impl Into<bool>) -> Self {
        self.unique_gifts = value.into();
        self
    }
    /// _True_, if a Telegram Premium subscription is accepted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#acceptedgifttypes)
    #[must_use]
    pub fn premium_subscription(mut self, value: impl Into<bool>) -> Self {
        self.premium_subscription = value.into();
        self
    }
    /// _True_, if transfers of unique gifts from channels are accepted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#acceptedgifttypes)
    #[must_use]
    pub fn gifts_from_channels(mut self, value: impl Into<bool>) -> Self {
        self.gifts_from_channels = value.into();
        self
    }
}
/// This object represents an animation file (GIF or H.264/MPEG-4 AVC video without sound).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#animation)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Animation {
    /// Identifier for this file, which can be used to download or reuse the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#animation)
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots. Can't be used to download or reuse the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#animation)
    pub file_unique_id: String,
    /// Video width as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#animation)
    pub width: i64,
    /// Video height as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#animation)
    pub height: i64,
    /// Duration of the video in seconds as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#animation)
    pub duration: i64,
    /// _Optional_. Animation thumbnail as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#animation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::PhotoSize>,
    /// _Optional_. Original animation filename as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#animation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// _Optional_. MIME type of the file as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#animation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// _Optional_. File size in bytes. It can be bigger than 2^31 and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this value.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#animation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}
/// Describes the position of a rectangle area on a story media or a TON wallet card.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#areaposition)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct AreaPosition {
    /// The abscissa of the area's center, as a percentage of the media or the card width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#areaposition)
    pub x_percentage: f64,
    /// The ordinate of the area's center, as a percentage of the media or the card height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#areaposition)
    pub y_percentage: f64,
    /// The width of the area's rectangle, as a percentage of the media or the card width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#areaposition)
    pub width_percentage: f64,
    /// The height of the area's rectangle, as a percentage of the media or the card height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#areaposition)
    pub height_percentage: f64,
    /// The clockwise rotation angle of the rectangle, in degrees; 0-360
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#areaposition)
    pub rotation_angle: f64,
    /// The radius of the rectangle corner rounding, as a percentage of the media or the card width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#areaposition)
    pub corner_radius_percentage: f64,
}
impl AreaPosition {
    /// Describes the position of a rectangle area on a story media or a TON wallet card.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#areaposition)
    #[must_use]
    pub fn new(
        x_percentage: impl Into<f64>,
        y_percentage: impl Into<f64>,
        width_percentage: impl Into<f64>,
        height_percentage: impl Into<f64>,
        rotation_angle: impl Into<f64>,
        corner_radius_percentage: impl Into<f64>,
    ) -> Self {
        Self {
            x_percentage: x_percentage.into(),
            y_percentage: y_percentage.into(),
            width_percentage: width_percentage.into(),
            height_percentage: height_percentage.into(),
            rotation_angle: rotation_angle.into(),
            corner_radius_percentage: corner_radius_percentage.into(),
        }
    }
    /// The abscissa of the area's center, as a percentage of the media or the card width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#areaposition)
    #[must_use]
    pub fn x_percentage(mut self, value: impl Into<f64>) -> Self {
        self.x_percentage = value.into();
        self
    }
    /// The ordinate of the area's center, as a percentage of the media or the card height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#areaposition)
    #[must_use]
    pub fn y_percentage(mut self, value: impl Into<f64>) -> Self {
        self.y_percentage = value.into();
        self
    }
    /// The width of the area's rectangle, as a percentage of the media or the card width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#areaposition)
    #[must_use]
    pub fn width_percentage(mut self, value: impl Into<f64>) -> Self {
        self.width_percentage = value.into();
        self
    }
    /// The height of the area's rectangle, as a percentage of the media or the card height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#areaposition)
    #[must_use]
    pub fn height_percentage(mut self, value: impl Into<f64>) -> Self {
        self.height_percentage = value.into();
        self
    }
    /// The clockwise rotation angle of the rectangle, in degrees; 0-360
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#areaposition)
    #[must_use]
    pub fn rotation_angle(mut self, value: impl Into<f64>) -> Self {
        self.rotation_angle = value.into();
        self
    }
    /// The radius of the rectangle corner rounding, as a percentage of the media or the card width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#areaposition)
    #[must_use]
    pub fn corner_radius_percentage(mut self, value: impl Into<f64>) -> Self {
        self.corner_radius_percentage = value.into();
        self
    }
}
/// This object represents an audio file to be treated as music by the Telegram clients.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#audio)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Audio {
    /// Identifier for this file, which can be used to download or reuse the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#audio)
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots. Can't be used to download or reuse the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#audio)
    pub file_unique_id: String,
    /// Duration of the audio in seconds as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#audio)
    pub duration: i64,
    /// _Optional_. Performer of the audio as defined by the sender or by audio tags
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#audio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performer: Option<String>,
    /// _Optional_. Title of the audio as defined by the sender or by audio tags
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#audio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// _Optional_. Original filename as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#audio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// _Optional_. MIME type of the file as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#audio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// _Optional_. File size in bytes. It can be bigger than 2^31 and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this value.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#audio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
    /// _Optional_. Thumbnail of the album cover to which the music file belongs
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#audio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::PhotoSize>,
}
/// This object describes the way a background is filled based on the selected colors. Currently, it can be one of
///
/// - [BackgroundFillSolid](https://core.telegram.org/bots/api#backgroundfillsolid)
///  - [BackgroundFillGradient](https://core.telegram.org/bots/api#backgroundfillgradient)
///  - [BackgroundFillFreeformGradient](https://core.telegram.org/bots/api#backgroundfillfreeformgradient)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundfill)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum BackgroundFill {
    /// The background is filled using the selected color.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundfillsolid)
    Solid(Box<crate::BackgroundFillSolid>),
    /// The background is a gradient fill.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundfillgradient)
    Gradient(Box<crate::BackgroundFillGradient>),
    /// The background is a freeform gradient that rotates after every message in the chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundfillfreeformgradient)
    FreeformGradient(Box<crate::BackgroundFillFreeformGradient>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for BackgroundFill {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl BackgroundFill {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("freeform_gradient") => serde_json::from_value(value).map(Self::FreeformGradient),
            Some("gradient") => serde_json::from_value(value).map(Self::Gradient),
            Some("solid") => serde_json::from_value(value).map(Self::Solid),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::BackgroundFillSolid> for BackgroundFill {
    fn from(value: crate::BackgroundFillSolid) -> Self {
        Self::Solid(Box::new(value))
    }
}
impl From<crate::BackgroundFillGradient> for BackgroundFill {
    fn from(value: crate::BackgroundFillGradient) -> Self {
        Self::Gradient(Box::new(value))
    }
}
impl From<crate::BackgroundFillFreeformGradient> for BackgroundFill {
    fn from(value: crate::BackgroundFillFreeformGradient) -> Self {
        Self::FreeformGradient(Box::new(value))
    }
}
/// The background is a freeform gradient that rotates after every message in the chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundfillfreeformgradient)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BackgroundFillFreeformGradient {
    /// Type of the background fill, always “`freeform_gradient`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundfillfreeformgradient)
    #[serde(rename = "type")]
    pub kind: String,
    /// A list of the 3 or 4 base colors that are used to generate the freeform gradient in the RGB24 format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundfillfreeformgradient)
    #[serde(default)]
    pub colors: Vec<i64>,
}
/// The background is a gradient fill.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundfillgradient)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BackgroundFillGradient {
    /// Type of the background fill, always “gradient”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundfillgradient)
    #[serde(rename = "type")]
    pub kind: String,
    /// Top color of the gradient in the RGB24 format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundfillgradient)
    pub top_color: i64,
    /// Bottom color of the gradient in the RGB24 format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundfillgradient)
    pub bottom_color: i64,
    /// Clockwise rotation angle of the background fill in degrees; 0-359
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundfillgradient)
    pub rotation_angle: i64,
}
/// The background is filled using the selected color.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundfillsolid)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BackgroundFillSolid {
    /// Type of the background fill, always “solid”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundfillsolid)
    #[serde(rename = "type")]
    pub kind: String,
    /// The color of the background fill in the RGB24 format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundfillsolid)
    pub color: i64,
}
/// This object describes the type of a background. Currently, it can be one of
///
/// - [BackgroundTypeFill](https://core.telegram.org/bots/api#backgroundtypefill)
///  - [BackgroundTypeWallpaper](https://core.telegram.org/bots/api#backgroundtypewallpaper)
///  - [BackgroundTypePattern](https://core.telegram.org/bots/api#backgroundtypepattern)
///  - [BackgroundTypeChatTheme](https://core.telegram.org/bots/api#backgroundtypechattheme)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtype)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum BackgroundType {
    /// The background is automatically filled based on the selected colors.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypefill)
    Fill(Box<crate::BackgroundTypeFill>),
    /// The background is a wallpaper in the JPEG format.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypewallpaper)
    Wallpaper(Box<crate::BackgroundTypeWallpaper>),
    /// The background is a .PNG or .TGV (gzipped subset of SVG with MIME type “application/x-tgwallpattern”) pattern to be combined with the background fill chosen by the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypepattern)
    Pattern(Box<crate::BackgroundTypePattern>),
    /// The background is taken directly from a built-in chat theme.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypechattheme)
    ChatTheme(Box<crate::BackgroundTypeChatTheme>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for BackgroundType {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl BackgroundType {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("chat_theme") => serde_json::from_value(value).map(Self::ChatTheme),
            Some("fill") => serde_json::from_value(value).map(Self::Fill),
            Some("pattern") => serde_json::from_value(value).map(Self::Pattern),
            Some("wallpaper") => serde_json::from_value(value).map(Self::Wallpaper),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::BackgroundTypeFill> for BackgroundType {
    fn from(value: crate::BackgroundTypeFill) -> Self {
        Self::Fill(Box::new(value))
    }
}
impl From<crate::BackgroundTypeWallpaper> for BackgroundType {
    fn from(value: crate::BackgroundTypeWallpaper) -> Self {
        Self::Wallpaper(Box::new(value))
    }
}
impl From<crate::BackgroundTypePattern> for BackgroundType {
    fn from(value: crate::BackgroundTypePattern) -> Self {
        Self::Pattern(Box::new(value))
    }
}
impl From<crate::BackgroundTypeChatTheme> for BackgroundType {
    fn from(value: crate::BackgroundTypeChatTheme) -> Self {
        Self::ChatTheme(Box::new(value))
    }
}
/// The background is taken directly from a built-in chat theme.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypechattheme)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BackgroundTypeChatTheme {
    /// Type of the background, always “`chat_theme`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypechattheme)
    #[serde(rename = "type")]
    pub kind: String,
    /// Name of the chat theme, which is usually an emoji
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypechattheme)
    pub theme_name: String,
}
/// The background is automatically filled based on the selected colors.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypefill)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BackgroundTypeFill {
    /// Type of the background, always “fill”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypefill)
    #[serde(rename = "type")]
    pub kind: String,
    /// The background fill
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypefill)
    pub fill: crate::BackgroundFill,
    /// Dimming of the background in dark themes, as a percentage; 0-100
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypefill)
    pub dark_theme_dimming: i64,
}
/// The background is a .PNG or .TGV (gzipped subset of SVG with MIME type “application/x-tgwallpattern”) pattern to be combined with the background fill chosen by the user.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypepattern)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BackgroundTypePattern {
    /// Type of the background, always “pattern”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypepattern)
    #[serde(rename = "type")]
    pub kind: String,
    /// Document with the pattern
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypepattern)
    pub document: crate::Document,
    /// The background fill that is combined with the pattern
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypepattern)
    pub fill: crate::BackgroundFill,
    /// Intensity of the pattern when it is shown above the filled background; 0-100
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypepattern)
    pub intensity: i64,
    /// _Optional_. _True_, if the background fill must be applied only to the pattern itself. All other pixels are black in this case. For dark themes only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypepattern)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_inverted: bool,
    /// _Optional_. _True_, if the background moves slightly when the device is tilted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypepattern)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_moving: bool,
}
/// The background is a wallpaper in the JPEG format.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypewallpaper)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BackgroundTypeWallpaper {
    /// Type of the background, always “wallpaper”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypewallpaper)
    #[serde(rename = "type")]
    pub kind: String,
    /// Document with the wallpaper
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypewallpaper)
    pub document: crate::Document,
    /// Dimming of the background in dark themes, as a percentage; 0-100
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypewallpaper)
    pub dark_theme_dimming: i64,
    /// _Optional_. _True_, if the wallpaper is downscaled to fit in a 450x450 square and then box-blurred with radius 12
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypewallpaper)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_blurred: bool,
    /// _Optional_. _True_, if the background moves slightly when the device is tilted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#backgroundtypewallpaper)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_moving: bool,
}
/// Describes the birthdate of a user.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#birthdate)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Birthdate {
    /// Day of the user's birth; 1-31
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#birthdate)
    pub day: i64,
    /// Month of the user's birth; 1-12
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#birthdate)
    pub month: i64,
    /// _Optional_. Year of the user's birth
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#birthdate)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i64>,
}
/// This object describes the access settings of a bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botaccesssettings)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BotAccessSettings {
    /// _True_, if only selected users can access the bot. The bot's owner can always access it.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botaccesssettings)
    pub is_access_restricted: bool,
    /// _Optional_. The list of other users who have access to the bot if the access is restricted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botaccesssettings)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added_users: Vec<crate::User>,
}
/// This object represents a bot command.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botcommand)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BotCommand {
    /// Text of the command; 1-32 characters. Can contain only lowercase English letters, digits and underscores.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommand)
    pub command: String,
    /// Description of the command; 1-256 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommand)
    pub description: String,
    /// _Optional_. _True_, if the command sends an ephemeral message, which can be seen only by the sender of the message and the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommand)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_ephemeral: Option<bool>,
}
impl BotCommand {
    /// This object represents a bot command.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommand)
    #[must_use]
    pub fn new(command: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            description: description.into(),
            is_ephemeral: None,
        }
    }
    /// Text of the command; 1-32 characters. Can contain only lowercase English letters, digits and underscores.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommand)
    #[must_use]
    pub fn command(mut self, value: impl Into<String>) -> Self {
        self.command = value.into();
        self
    }
    /// Description of the command; 1-256 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommand)
    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = value.into();
        self
    }
    /// _Optional_. _True_, if the command sends an ephemeral message, which can be seen only by the sender of the message and the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommand)
    #[must_use]
    pub fn is_ephemeral(mut self, value: impl Into<bool>) -> Self {
        self.is_ephemeral = Some(value.into());
        self
    }
}
/// This object represents the scope to which bot commands are applied. Currently, the following 7 scopes are supported:
///
/// - [BotCommandScopeDefault](https://core.telegram.org/bots/api#botcommandscopedefault)
///  - [BotCommandScopeAllPrivateChats](https://core.telegram.org/bots/api#botcommandscopeallprivatechats)
///  - [BotCommandScopeAllGroupChats](https://core.telegram.org/bots/api#botcommandscopeallgroupchats)
///  - [BotCommandScopeAllChatAdministrators](https://core.telegram.org/bots/api#botcommandscopeallchatadministrators)
///  - [BotCommandScopeChat](https://core.telegram.org/bots/api#botcommandscopechat)
///  - [BotCommandScopeChatAdministrators](https://core.telegram.org/bots/api#botcommandscopechatadministrators)
///  - [BotCommandScopeChatMember](https://core.telegram.org/bots/api#botcommandscopechatmember)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscope)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum BotCommandScope {
    /// Represents the default [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands. Default commands are used if no commands with a [narrower scope](https://core.telegram.org/bots/api#determining-list-of-commands) are specified for the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopedefault)
    Default(Box<crate::BotCommandScopeDefault>),
    /// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering all private chats.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopeallprivatechats)
    AllPrivateChats(Box<crate::BotCommandScopeAllPrivateChats>),
    /// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering all group and supergroup chats.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopeallgroupchats)
    AllGroupChats(Box<crate::BotCommandScopeAllGroupChats>),
    /// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering all group and supergroup chat administrators.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopeallchatadministrators)
    AllChatAdministrators(Box<crate::BotCommandScopeAllChatAdministrators>),
    /// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering a specific chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechat)
    Chat(Box<crate::BotCommandScopeChat>),
    /// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering all administrators of a specific group or supergroup chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechatadministrators)
    ChatAdministrators(Box<crate::BotCommandScopeChatAdministrators>),
    /// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering a specific member of a group or supergroup chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechatmember)
    ChatMember(Box<crate::BotCommandScopeChatMember>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for BotCommandScope {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl BotCommandScope {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("all_chat_administrators") => {
                serde_json::from_value(value).map(Self::AllChatAdministrators)
            }
            Some("all_group_chats") => serde_json::from_value(value).map(Self::AllGroupChats),
            Some("all_private_chats") => serde_json::from_value(value).map(Self::AllPrivateChats),
            Some("chat") => serde_json::from_value(value).map(Self::Chat),
            Some("chat_administrators") => {
                serde_json::from_value(value).map(Self::ChatAdministrators)
            }
            Some("chat_member") => serde_json::from_value(value).map(Self::ChatMember),
            Some("default") => serde_json::from_value(value).map(Self::Default),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::BotCommandScopeDefault> for BotCommandScope {
    fn from(value: crate::BotCommandScopeDefault) -> Self {
        Self::Default(Box::new(value))
    }
}
impl From<crate::BotCommandScopeAllPrivateChats> for BotCommandScope {
    fn from(value: crate::BotCommandScopeAllPrivateChats) -> Self {
        Self::AllPrivateChats(Box::new(value))
    }
}
impl From<crate::BotCommandScopeAllGroupChats> for BotCommandScope {
    fn from(value: crate::BotCommandScopeAllGroupChats) -> Self {
        Self::AllGroupChats(Box::new(value))
    }
}
impl From<crate::BotCommandScopeAllChatAdministrators> for BotCommandScope {
    fn from(value: crate::BotCommandScopeAllChatAdministrators) -> Self {
        Self::AllChatAdministrators(Box::new(value))
    }
}
impl From<crate::BotCommandScopeChat> for BotCommandScope {
    fn from(value: crate::BotCommandScopeChat) -> Self {
        Self::Chat(Box::new(value))
    }
}
impl From<crate::BotCommandScopeChatAdministrators> for BotCommandScope {
    fn from(value: crate::BotCommandScopeChatAdministrators) -> Self {
        Self::ChatAdministrators(Box::new(value))
    }
}
impl From<crate::BotCommandScopeChatMember> for BotCommandScope {
    fn from(value: crate::BotCommandScopeChatMember) -> Self {
        Self::ChatMember(Box::new(value))
    }
}
/// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering all group and supergroup chat administrators.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopeallchatadministrators)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BotCommandScopeAllChatAdministrators {
    /// Scope type, must be _`all_chat_administrators`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopeallchatadministrators)
    #[serde(rename = "type")]
    pub kind: String,
}
impl BotCommandScopeAllChatAdministrators {
    /// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering all group and supergroup chat administrators.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopeallchatadministrators)
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: ("all_chat_administrators").into(),
        }
    }
}
impl Default for BotCommandScopeAllChatAdministrators {
    fn default() -> Self {
        Self::new()
    }
}
/// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering all group and supergroup chats.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopeallgroupchats)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BotCommandScopeAllGroupChats {
    /// Scope type, must be _`all_group_chats`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopeallgroupchats)
    #[serde(rename = "type")]
    pub kind: String,
}
impl BotCommandScopeAllGroupChats {
    /// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering all group and supergroup chats.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopeallgroupchats)
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: ("all_group_chats").into(),
        }
    }
}
impl Default for BotCommandScopeAllGroupChats {
    fn default() -> Self {
        Self::new()
    }
}
/// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering all private chats.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopeallprivatechats)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BotCommandScopeAllPrivateChats {
    /// Scope type, must be _`all_private_chats`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopeallprivatechats)
    #[serde(rename = "type")]
    pub kind: String,
}
impl BotCommandScopeAllPrivateChats {
    /// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering all private chats.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopeallprivatechats)
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: ("all_private_chats").into(),
        }
    }
}
impl Default for BotCommandScopeAllPrivateChats {
    fn default() -> Self {
        Self::new()
    }
}
/// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering a specific chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechat)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BotCommandScopeChat {
    /// Scope type, must be _chat_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechat)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`. Channel direct messages chats and channel chats aren't supported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechat)
    pub chat_id: crate::Recipient,
}
impl BotCommandScopeChat {
    /// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering a specific chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechat)
    #[must_use]
    pub fn new(chat_id: impl Into<crate::Recipient>) -> Self {
        Self {
            kind: ("chat").into(),
            chat_id: chat_id.into(),
        }
    }
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`. Channel direct messages chats and channel chats aren't supported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechat)
    #[must_use]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.chat_id = value.into();
        self
    }
}
/// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering all administrators of a specific group or supergroup chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechatadministrators)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BotCommandScopeChatAdministrators {
    /// Scope type, must be _`chat_administrators`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechatadministrators)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`. Channel direct messages chats and channel chats aren't supported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechatadministrators)
    pub chat_id: crate::Recipient,
}
impl BotCommandScopeChatAdministrators {
    /// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering all administrators of a specific group or supergroup chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechatadministrators)
    #[must_use]
    pub fn new(chat_id: impl Into<crate::Recipient>) -> Self {
        Self {
            kind: ("chat_administrators").into(),
            chat_id: chat_id.into(),
        }
    }
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`. Channel direct messages chats and channel chats aren't supported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechatadministrators)
    #[must_use]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.chat_id = value.into();
        self
    }
}
/// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering a specific member of a group or supergroup chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechatmember)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BotCommandScopeChatMember {
    /// Scope type, must be _`chat_member`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechatmember)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`. Channel direct messages chats and channel chats aren't supported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechatmember)
    pub chat_id: crate::Recipient,
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechatmember)
    pub user_id: crate::UserId,
}
impl BotCommandScopeChatMember {
    /// Represents the [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands, covering a specific member of a group or supergroup chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechatmember)
    #[must_use]
    pub fn new(chat_id: impl Into<crate::Recipient>, user_id: impl Into<crate::UserId>) -> Self {
        Self {
            kind: ("chat_member").into(),
            chat_id: chat_id.into(),
            user_id: user_id.into(),
        }
    }
    /// Unique identifier for the target chat or username of the target supergroup in the format `@username`. Channel direct messages chats and channel chats aren't supported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechatmember)
    #[must_use]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.chat_id = value.into();
        self
    }
    /// Unique identifier of the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopechatmember)
    #[must_use]
    pub fn user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.user_id = value.into();
        self
    }
}
/// Represents the default [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands. Default commands are used if no commands with a [narrower scope](https://core.telegram.org/bots/api#determining-list-of-commands) are specified for the user.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopedefault)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BotCommandScopeDefault {
    /// Scope type, must be _default_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopedefault)
    #[serde(rename = "type")]
    pub kind: String,
}
impl BotCommandScopeDefault {
    /// Represents the default [scope](https://core.telegram.org/bots/api#botcommandscope) of bot commands. Default commands are used if no commands with a [narrower scope](https://core.telegram.org/bots/api#determining-list-of-commands) are specified for the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botcommandscopedefault)
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: ("default").into(),
        }
    }
}
impl Default for BotCommandScopeDefault {
    fn default() -> Self {
        Self::new()
    }
}
/// This object represents the bot's description.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botdescription)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BotDescription {
    /// The bot's description
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botdescription)
    pub description: String,
}
/// This object contains full information about the bot itself.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
#[expect(
    clippy::struct_excessive_bools,
    reason = "Bot API fields retain their specified boolean types"
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BotFullInfo {
    /// Unique identifier for this bot. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    pub id: crate::UserId,
    /// Always _True_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_bot: bool,
    /// Bot's first name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    pub first_name: String,
    /// _Optional_. Bot's username
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// _Optional_. If non-empty, the list of all [active usernames](https://telegram.org/blog/topics-in-groups-collectible-usernames#collectible-usernames) of the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub active_usernames: Vec<String>,
    /// _True_, if the bot can be added to groups
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    pub can_join_groups: bool,
    /// _True_, if [privacy mode](https://core.telegram.org/bots/features#privacy-mode) is disabled for the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    pub can_read_all_group_messages: bool,
    /// _True_, if the bot supports guest queries from chats it is not a member of
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    pub supports_guest_queries: bool,
    /// _True_, if the bot supports inline queries
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    pub supports_inline_queries: bool,
    /// _Optional_. Placeholder for inline queries, which is shown in the input field after the bot's username; omitted if the default placeholder is used
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_query_placeholder: Option<String>,
    /// _True_, if the bot requests the location of the user with every inline query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    pub needs_inline_query_location: bool,
    /// _True_, if the bot can be connected to a user account to manage it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    pub can_connect_to_business: bool,
    /// _True_, if the bot has a main Web App
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    pub has_main_web_app: bool,
    /// _True_, if the bot has forum topic mode enabled in private chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    pub has_topics_enabled: bool,
    /// _True_, if the bot allows users to create and delete topics in private chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    pub allows_users_to_create_topics: bool,
    /// _True_, if topics in private chats with the bot are shown in a sidebar
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    pub has_topic_sidebar: bool,
    /// _True_, if other bots can be created to be controlled by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    pub can_manage_bots: bool,
    /// _True_, if the bot supports join request queries and can be assigned to process them
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botfullinfo)
    pub supports_join_request_queries: bool,
}
/// This object represents the bot's name.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botname)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BotName {
    /// The bot's name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botname)
    pub name: String,
}
/// This object represents the bot's short description.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botshortdescription)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BotShortDescription {
    /// The bot's short description
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botshortdescription)
    pub short_description: String,
}
/// This object contains information about changes to a user payment subscription toward the current bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botsubscriptionupdated)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BotSubscriptionUpdated {
    /// User who subscribed for payments toward the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botsubscriptionupdated)
    pub user: crate::User,
    /// Bot-specified invoice payload
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botsubscriptionupdated)
    pub invoice_payload: String,
    /// The new state of the subscription. Currently, it can be one of “canceled” if the user canceled the subscription, “active” if the user re-enabled a previously canceled subscription, or “failed” if payment for the subscription failed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#botsubscriptionupdated)
    pub state: crate::BotSubscriptionUpdatedState,
}
/// The new state of the subscription. Currently, it can be one of “canceled” if the user canceled the subscription, “active” if the user re-enabled a previously canceled subscription, or “failed” if payment for the subscription failed.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#botsubscriptionupdated)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BotSubscriptionUpdatedState {
    Active,
    Canceled,
    Failed,
    Unknown(String),
}
impl AsRef<str> for BotSubscriptionUpdatedState {
    fn as_ref(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Canceled => "canceled",
            Self::Failed => "failed",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for BotSubscriptionUpdatedState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for BotSubscriptionUpdatedState {
    fn from(value: &str) -> Self {
        match value {
            "active" => Self::Active,
            "canceled" => Self::Canceled,
            "failed" => Self::Failed,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for BotSubscriptionUpdatedState {
    fn from(value: String) -> Self {
        match value.as_str() {
            "active" => Self::Active,
            "canceled" => Self::Canceled,
            "failed" => Self::Failed,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for BotSubscriptionUpdatedState {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for BotSubscriptionUpdatedState {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for BotSubscriptionUpdatedState {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// Represents the rights of a business bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#businessbotrights)
#[expect(
    clippy::struct_excessive_bools,
    reason = "Bot API fields retain their specified boolean types"
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BusinessBotRights {
    /// _Optional_. _True_, if the bot can send and edit messages in the private chats that had incoming messages in the last 24 hours
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessbotrights)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_reply: bool,
    /// _Optional_. _True_, if the bot can mark incoming private messages as read
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessbotrights)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_read_messages: bool,
    /// _Optional_. _True_, if the bot can delete messages sent by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessbotrights)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_delete_sent_messages: bool,
    /// _Optional_. _True_, if the bot can delete all private messages in managed chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessbotrights)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_delete_all_messages: bool,
    /// _Optional_. _True_, if the bot can edit the first and last name of the business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessbotrights)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_edit_name: bool,
    /// _Optional_. _True_, if the bot can edit the bio of the business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessbotrights)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_edit_bio: bool,
    /// _Optional_. _True_, if the bot can edit the profile photo of the business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessbotrights)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_edit_profile_photo: bool,
    /// _Optional_. _True_, if the bot can edit the username of the business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessbotrights)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_edit_username: bool,
    /// _Optional_. _True_, if the bot can change the privacy settings pertaining to gifts for the business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessbotrights)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_change_gift_settings: bool,
    /// _Optional_. _True_, if the bot can view gifts and the amount of Telegram Stars owned by the business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessbotrights)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_view_gifts_and_stars: bool,
    /// _Optional_. _True_, if the bot can convert regular gifts owned by the business account to Telegram Stars
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessbotrights)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_convert_gifts_to_stars: bool,
    /// _Optional_. _True_, if the bot can transfer and upgrade gifts owned by the business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessbotrights)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_transfer_and_upgrade_gifts: bool,
    /// _Optional_. _True_, if the bot can transfer Telegram Stars received by the business account to its own account, or use them to upgrade and transfer gifts
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessbotrights)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_transfer_stars: bool,
    /// _Optional_. _True_, if the bot can post, edit and delete stories on behalf of the business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessbotrights)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_manage_stories: bool,
}
/// Describes the connection of the bot with a business account.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#businessconnection)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BusinessConnection {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessconnection)
    pub id: String,
    /// Business account user that created the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessconnection)
    pub user: crate::User,
    /// Identifier of a private chat with the user who created the business connection. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessconnection)
    pub user_chat_id: crate::ChatId,
    /// Date the connection was established in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessconnection)
    pub date: crate::UnixTime,
    /// _Optional_. Rights of the business bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessconnection)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rights: Option<crate::BusinessBotRights>,
    /// _True_, if the connection is active
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessconnection)
    pub is_enabled: bool,
}
/// Contains information about the start page settings of a Telegram Business account.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#businessintro)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BusinessIntro {
    /// _Optional_. Title text of the business intro
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessintro)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// _Optional_. Message text of the business intro
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessintro)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// _Optional_. Sticker of the business intro
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessintro)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker: Option<crate::Sticker>,
}
/// Contains information about the location of a Telegram Business account.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#businesslocation)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BusinessLocation {
    /// Address of the business
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businesslocation)
    pub address: String,
    /// _Optional_. Location of the business
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businesslocation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<crate::Location>,
}
/// This object is received when messages are deleted from a connected business account.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#businessmessagesdeleted)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BusinessMessagesDeleted {
    /// Unique identifier of the business connection
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessmessagesdeleted)
    pub business_connection_id: String,
    /// Information about a chat in the business account. The bot may not have access to the chat or the corresponding user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessmessagesdeleted)
    pub chat: crate::Chat,
    /// The list of identifiers of deleted messages in the chat of the business account
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessmessagesdeleted)
    #[serde(default)]
    pub message_ids: Vec<i64>,
}
/// Describes the opening hours of a business.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#businessopeninghours)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BusinessOpeningHours {
    /// Unique name of the time zone for which the opening hours are defined
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessopeninghours)
    pub time_zone_name: String,
    /// List of time intervals describing business opening hours
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessopeninghours)
    #[serde(default)]
    pub opening_hours: Vec<crate::BusinessOpeningHoursInterval>,
}
/// Describes an interval of time during which a business is open.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#businessopeninghoursinterval)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct BusinessOpeningHoursInterval {
    /// The minute's sequence number in a week, starting on Monday, marking the start of the time interval during which the business is open; 0 - 7 * 24 * 60
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessopeninghoursinterval)
    pub opening_minute: i64,
    /// The minute's sequence number in a week, starting on Monday, marking the end of the time interval during which the business is open; 0 - 8 * 24 * 60
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#businessopeninghoursinterval)
    pub closing_minute: i64,
}
/// This object represents an incoming callback query from a callback button in an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) or in a [rich message](https://core.telegram.org/bots/api#richmessage). If the button that originated the query belongs to a message sent by the bot, the field _message_ will be present, unless the field _`inline_message_id`_ is used instead as specified by the parameter _`callback_query_mode`_ of the method [setMySettings](https://core.telegram.org/bots/api#setmysettings). If the button belongs to a message sent via the bot (in [inline mode](https://core.telegram.org/bots/api#inline-mode)), the field _`inline_message_id`_ will be present. Exactly one of the fields _data_ or _`game_short_name`_ will be present.
///
/// > **NOTE:** After the user presses a callback button, Telegram clients will display a progress bar until you call [answerCallbackQuery](https://core.telegram.org/bots/api#answercallbackquery). It is, therefore, necessary to react by calling [answerCallbackQuery](https://core.telegram.org/bots/api#answercallbackquery) even if no notification to the user is needed (e.g., without specifying any of the optional parameters).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct CallbackQuery {
    /// Unique identifier for this query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
    pub id: String,
    /// Sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
    pub from: crate::User,
    /// _Optional_. Message sent by the bot with the callback button that originated the query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<crate::MaybeInaccessibleMessage>,
    /// _Optional_. Identifier of the message sent via the bot in inline mode, that originated the query. Can also be present for messages sent by the bot, depending on the parameter _`callback_query_mode`_ of the method [setMySettings](https://core.telegram.org/bots/api#setmysettings).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// Global identifier, uniquely corresponding to the chat to which the message with the callback button was sent. Useful for high scores in [games](https://core.telegram.org/bots/api#games).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
    pub chat_instance: String,
    /// _Optional_. Data associated with the callback button. Be aware that the message that originated the query can contain no callback buttons with this data.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// _Optional_. Short name of a [Game](https://core.telegram.org/bots/api#game) to be returned, serves as the unique identifier for the game
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#callbackquery)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_short_name: Option<String>,
}
/// This object represents a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Chat {
    /// Unique identifier for this chat. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    pub id: crate::ChatId,
    /// Type of the chat, can be either “private”, “group”, “supergroup” or “channel”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    #[serde(rename = "type")]
    pub kind: crate::ChatType,
    /// _Optional_. Title, for supergroups, channels and group chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// _Optional_. Username, for private chats, supergroups and channels if available
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// _Optional_. First name of the other party in a private chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// _Optional_. Last name of the other party in a private chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// _Optional_. _True_, if the supergroup chat is a forum (has [topics](https://telegram.org/blog/topics-in-groups-collectible-usernames#topics-in-groups) enabled)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_forum: bool,
    /// _Optional_. _True_, if the chat is the direct messages chat of a channel
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_direct_messages: bool,
}
/// Represents the rights of an administrator in a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
#[expect(
    clippy::struct_excessive_bools,
    reason = "Bot API fields retain their specified boolean types"
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatAdministratorRights {
    /// _True_, if the user's presence in the chat is hidden
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    pub is_anonymous: bool,
    /// _True_, if the administrator can access the chat event log, get boost list, see hidden supergroup and channel members, report spam messages, ignore slow mode, and send messages to the chat without paying Telegram Stars. Implied by any other administrator privilege.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    pub can_manage_chat: bool,
    /// _True_, if the administrator can delete messages of other users
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    pub can_delete_messages: bool,
    /// _True_, if the administrator can manage video chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    pub can_manage_video_chats: bool,
    /// _True_, if the administrator can restrict, ban or unban chat members, or access supergroup statistics
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    pub can_restrict_members: bool,
    /// _True_, if the administrator can add new administrators with a subset of their own privileges or demote administrators that they have promoted, directly or indirectly (promoted by administrators that were appointed by the user)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    pub can_promote_members: bool,
    /// _True_, if the user is allowed to change the chat title, photo and other settings
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    pub can_change_info: bool,
    /// _True_, if the user is allowed to invite new users to the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    pub can_invite_users: bool,
    /// _True_, if the administrator can post stories to the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    pub can_post_stories: bool,
    /// _True_, if the administrator can edit stories posted by other users, post stories to the chat page, pin chat stories, and access the chat's story archive
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    pub can_edit_stories: bool,
    /// _True_, if the administrator can delete stories posted by other users
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    pub can_delete_stories: bool,
    /// _Optional_. _True_, if the administrator can post messages in the channel, approve suggested posts, or access channel statistics; for channels only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_post_messages: Option<bool>,
    /// _Optional_. _True_, if the administrator can edit messages of other users and can pin messages; for channels only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_messages: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to pin messages; for groups and supergroups only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_pin_messages: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to create, rename, close, and reopen forum topics; for supergroups only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_topics: Option<bool>,
    /// _Optional_. _True_, if the administrator can manage direct messages of the channel and decline suggested posts; for channels only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_direct_messages: Option<bool>,
    /// _Optional_. _True_, if the administrator can edit the tags of regular members; for groups and supergroups only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_tags: Option<bool>,
    /// _True_, if the administrator can manage chat welcome messages or directly send them in the case of bots
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    pub can_send_welcome_messages: bool,
}
impl ChatAdministratorRights {
    /// Represents the rights of an administrator in a chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    #[expect(
        clippy::too_many_arguments,
        reason = "Bot API mandatory fields retain specification order"
    )]
    pub fn new(
        is_anonymous: impl Into<bool>,
        can_manage_chat: impl Into<bool>,
        can_delete_messages: impl Into<bool>,
        can_manage_video_chats: impl Into<bool>,
        can_restrict_members: impl Into<bool>,
        can_promote_members: impl Into<bool>,
        can_change_info: impl Into<bool>,
        can_invite_users: impl Into<bool>,
        can_post_stories: impl Into<bool>,
        can_edit_stories: impl Into<bool>,
        can_delete_stories: impl Into<bool>,
        can_send_welcome_messages: impl Into<bool>,
    ) -> Self {
        Self {
            is_anonymous: is_anonymous.into(),
            can_manage_chat: can_manage_chat.into(),
            can_delete_messages: can_delete_messages.into(),
            can_manage_video_chats: can_manage_video_chats.into(),
            can_restrict_members: can_restrict_members.into(),
            can_promote_members: can_promote_members.into(),
            can_change_info: can_change_info.into(),
            can_invite_users: can_invite_users.into(),
            can_post_stories: can_post_stories.into(),
            can_edit_stories: can_edit_stories.into(),
            can_delete_stories: can_delete_stories.into(),
            can_post_messages: None,
            can_edit_messages: None,
            can_pin_messages: None,
            can_manage_topics: None,
            can_manage_direct_messages: None,
            can_manage_tags: None,
            can_send_welcome_messages: can_send_welcome_messages.into(),
        }
    }
    /// _True_, if the user's presence in the chat is hidden
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn is_anonymous(mut self, value: impl Into<bool>) -> Self {
        self.is_anonymous = value.into();
        self
    }
    /// _True_, if the administrator can access the chat event log, get boost list, see hidden supergroup and channel members, report spam messages, ignore slow mode, and send messages to the chat without paying Telegram Stars. Implied by any other administrator privilege.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_manage_chat(mut self, value: impl Into<bool>) -> Self {
        self.can_manage_chat = value.into();
        self
    }
    /// _True_, if the administrator can delete messages of other users
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_delete_messages(mut self, value: impl Into<bool>) -> Self {
        self.can_delete_messages = value.into();
        self
    }
    /// _True_, if the administrator can manage video chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_manage_video_chats(mut self, value: impl Into<bool>) -> Self {
        self.can_manage_video_chats = value.into();
        self
    }
    /// _True_, if the administrator can restrict, ban or unban chat members, or access supergroup statistics
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_restrict_members(mut self, value: impl Into<bool>) -> Self {
        self.can_restrict_members = value.into();
        self
    }
    /// _True_, if the administrator can add new administrators with a subset of their own privileges or demote administrators that they have promoted, directly or indirectly (promoted by administrators that were appointed by the user)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_promote_members(mut self, value: impl Into<bool>) -> Self {
        self.can_promote_members = value.into();
        self
    }
    /// _True_, if the user is allowed to change the chat title, photo and other settings
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_change_info(mut self, value: impl Into<bool>) -> Self {
        self.can_change_info = value.into();
        self
    }
    /// _True_, if the user is allowed to invite new users to the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_invite_users(mut self, value: impl Into<bool>) -> Self {
        self.can_invite_users = value.into();
        self
    }
    /// _True_, if the administrator can post stories to the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_post_stories(mut self, value: impl Into<bool>) -> Self {
        self.can_post_stories = value.into();
        self
    }
    /// _True_, if the administrator can edit stories posted by other users, post stories to the chat page, pin chat stories, and access the chat's story archive
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_edit_stories(mut self, value: impl Into<bool>) -> Self {
        self.can_edit_stories = value.into();
        self
    }
    /// _True_, if the administrator can delete stories posted by other users
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_delete_stories(mut self, value: impl Into<bool>) -> Self {
        self.can_delete_stories = value.into();
        self
    }
    /// _Optional_. _True_, if the administrator can post messages in the channel, approve suggested posts, or access channel statistics; for channels only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_post_messages(mut self, value: impl Into<bool>) -> Self {
        self.can_post_messages = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the administrator can edit messages of other users and can pin messages; for channels only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_edit_messages(mut self, value: impl Into<bool>) -> Self {
        self.can_edit_messages = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to pin messages; for groups and supergroups only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_pin_messages(mut self, value: impl Into<bool>) -> Self {
        self.can_pin_messages = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to create, rename, close, and reopen forum topics; for supergroups only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_manage_topics(mut self, value: impl Into<bool>) -> Self {
        self.can_manage_topics = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the administrator can manage direct messages of the channel and decline suggested posts; for channels only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_manage_direct_messages(mut self, value: impl Into<bool>) -> Self {
        self.can_manage_direct_messages = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the administrator can edit the tags of regular members; for groups and supergroups only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_manage_tags(mut self, value: impl Into<bool>) -> Self {
        self.can_manage_tags = Some(value.into());
        self
    }
    /// _True_, if the administrator can manage chat welcome messages or directly send them in the case of bots
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatadministratorrights)
    #[must_use]
    pub fn can_send_welcome_messages(mut self, value: impl Into<bool>) -> Self {
        self.can_send_welcome_messages = value.into();
        self
    }
}
/// This object represents a chat background.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatbackground)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatBackground {
    /// Type of the background
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatbackground)
    #[serde(rename = "type")]
    pub kind: crate::BackgroundType,
}
/// This object contains information about a chat boost.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatboost)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatBoost {
    /// Unique identifier of the boost
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboost)
    pub boost_id: String,
    /// Point in time (Unix timestamp) when the chat was boosted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboost)
    pub add_date: crate::UnixTime,
    /// Point in time (Unix timestamp) when the boost will automatically expire, unless the booster's Telegram Premium subscription is prolonged
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboost)
    pub expiration_date: crate::UnixTime,
    /// Source of the added boost
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboost)
    pub source: crate::ChatBoostSource,
}
/// This object represents a service message about a user boosting a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostadded)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatBoostAdded {
    /// Number of boosts added by the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostadded)
    pub boost_count: i64,
}
/// This object represents a boost removed from a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostremoved)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatBoostRemoved {
    /// Chat which was boosted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostremoved)
    pub chat: crate::Chat,
    /// Unique identifier of the boost
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostremoved)
    pub boost_id: String,
    /// Point in time (Unix timestamp) when the boost was removed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostremoved)
    pub remove_date: crate::UnixTime,
    /// Source of the removed boost
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostremoved)
    pub source: crate::ChatBoostSource,
}
/// This object describes the source of a chat boost. It can be one of
///
/// - [ChatBoostSourcePremium](https://core.telegram.org/bots/api#chatboostsourcepremium)
///  - [ChatBoostSourceGiftCode](https://core.telegram.org/bots/api#chatboostsourcegiftcode)
///  - [ChatBoostSourceGiveaway](https://core.telegram.org/bots/api#chatboostsourcegiveaway)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsource)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ChatBoostSource {
    /// The boost was obtained by subscribing to Telegram Premium or by gifting a Telegram Premium subscription to another user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsourcepremium)
    Premium(Box<crate::ChatBoostSourcePremium>),
    /// The boost was obtained by the creation of Telegram Premium gift codes to boost a chat. Each such code boosts the chat 4 times for the duration of the corresponding Telegram Premium subscription.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsourcegiftcode)
    GiftCode(Box<crate::ChatBoostSourceGiftCode>),
    /// The boost was obtained by the creation of a Telegram Premium or a Telegram Star giveaway. This boosts the chat 4 times for the duration of the corresponding Telegram Premium subscription for Telegram Premium giveaways and _`prize_star_count`_ / 500 times for one year for Telegram Star giveaways.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsourcegiveaway)
    Giveaway(Box<crate::ChatBoostSourceGiveaway>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for ChatBoostSource {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl ChatBoostSource {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("source").and_then(serde_json::Value::as_str) {
            Some("gift_code") => serde_json::from_value(value).map(Self::GiftCode),
            Some("giveaway") => serde_json::from_value(value).map(Self::Giveaway),
            Some("premium") => serde_json::from_value(value).map(Self::Premium),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::ChatBoostSourcePremium> for ChatBoostSource {
    fn from(value: crate::ChatBoostSourcePremium) -> Self {
        Self::Premium(Box::new(value))
    }
}
impl From<crate::ChatBoostSourceGiftCode> for ChatBoostSource {
    fn from(value: crate::ChatBoostSourceGiftCode) -> Self {
        Self::GiftCode(Box::new(value))
    }
}
impl From<crate::ChatBoostSourceGiveaway> for ChatBoostSource {
    fn from(value: crate::ChatBoostSourceGiveaway) -> Self {
        Self::Giveaway(Box::new(value))
    }
}
/// The boost was obtained by the creation of Telegram Premium gift codes to boost a chat. Each such code boosts the chat 4 times for the duration of the corresponding Telegram Premium subscription.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsourcegiftcode)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatBoostSourceGiftCode {
    /// Source of the boost, always “`gift_code`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsourcegiftcode)
    pub source: String,
    /// User for whom the gift code was created
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsourcegiftcode)
    pub user: crate::User,
}
/// The boost was obtained by the creation of a Telegram Premium or a Telegram Star giveaway. This boosts the chat 4 times for the duration of the corresponding Telegram Premium subscription for Telegram Premium giveaways and _`prize_star_count`_ / 500 times for one year for Telegram Star giveaways.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsourcegiveaway)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatBoostSourceGiveaway {
    /// Source of the boost, always “giveaway”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsourcegiveaway)
    pub source: String,
    /// Identifier of a message in the chat with the giveaway; the message could have been deleted already. May be 0 if the message isn't sent yet.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsourcegiveaway)
    pub giveaway_message_id: i64,
    /// _Optional_. User that won the prize in the giveaway if any; for Telegram Premium giveaways only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsourcegiveaway)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<crate::User>,
    /// _Optional_. The number of Telegram Stars to be split between giveaway winners; for Telegram Star giveaways only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsourcegiveaway)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_star_count: Option<i64>,
    /// _Optional_. _True_, if the giveaway was completed, but there was no user to win the prize
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsourcegiveaway)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_unclaimed: bool,
}
/// The boost was obtained by subscribing to Telegram Premium or by gifting a Telegram Premium subscription to another user.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsourcepremium)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatBoostSourcePremium {
    /// Source of the boost, always “premium”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsourcepremium)
    pub source: String,
    /// User that boosted the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostsourcepremium)
    pub user: crate::User,
}
/// This object represents a boost added to a chat or changed.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostupdated)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatBoostUpdated {
    /// Chat which was boosted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostupdated)
    pub chat: crate::Chat,
    /// Information about the chat boost
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatboostupdated)
    pub boost: crate::ChatBoost,
}
/// This object contains full information about a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
#[expect(
    clippy::struct_excessive_bools,
    reason = "Bot API fields retain their specified boolean types"
)]
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatFullInfo {
    /// Unique identifier for this chat. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    pub id: crate::ChatId,
    /// Type of the chat, can be either “private”, “group”, “supergroup” or “channel”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(rename = "type")]
    pub kind: crate::ChatType,
    /// _Optional_. Title, for supergroups, channels and group chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// _Optional_. Username, for private chats, supergroups and channels if available
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// _Optional_. First name of the other party in a private chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// _Optional_. Last name of the other party in a private chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// _Optional_. _True_, if the supergroup chat is a forum (has [topics](https://telegram.org/blog/topics-in-groups-collectible-usernames#topics-in-groups) enabled)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_forum: bool,
    /// _Optional_. _True_, if the chat is the direct messages chat of a channel
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_direct_messages: bool,
    /// Identifier of the accent color for the chat name and backgrounds of the chat photo, reply header, and link preview. See [accent colors](https://core.telegram.org/bots/api#accent-colors) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    pub accent_color_id: i64,
    /// The maximum number of reactions that can be set on a message in the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    pub max_reaction_count: i64,
    /// _Optional_. Chat photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<crate::ChatPhoto>,
    /// _Optional_. If non-empty, the list of all [active chat usernames](https://telegram.org/blog/topics-in-groups-collectible-usernames#collectible-usernames); for private chats, supergroups and channels
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub active_usernames: Vec<String>,
    /// _Optional_. For private chats, the date of birth of the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birthdate: Option<crate::Birthdate>,
    /// _Optional_. For private chats with business accounts, the intro of the business
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_intro: Option<crate::BusinessIntro>,
    /// _Optional_. For private chats with business accounts, the location of the business
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_location: Option<crate::BusinessLocation>,
    /// _Optional_. For private chats with business accounts, the opening hours of the business
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_opening_hours: Option<crate::BusinessOpeningHours>,
    /// _Optional_. For private chats, the personal channel of the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_chat: Option<crate::Chat>,
    /// _Optional_. Information about the corresponding channel chat; for direct messages chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_chat: Option<crate::Chat>,
    /// _Optional_. List of available reactions allowed in the chat. If omitted, then all [emoji reactions](https://core.telegram.org/bots/api#reactiontypeemoji) are allowed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub available_reactions: Vec<crate::ReactionType>,
    /// _Optional_. Custom emoji identifier of the emoji chosen by the chat for the reply header and link preview background
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_custom_emoji_id: Option<String>,
    /// _Optional_. Identifier of the accent color for the chat's profile background. See [profile accent colors](https://core.telegram.org/bots/api#profile-accent-colors) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_accent_color_id: Option<i64>,
    /// _Optional_. Custom emoji identifier of the emoji chosen by the chat for its profile background
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_background_custom_emoji_id: Option<String>,
    /// _Optional_. Custom emoji identifier of the emoji status of the chat or the other party in a private chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji_status_custom_emoji_id: Option<String>,
    /// _Optional_. Expiration date of the emoji status of the chat or the other party in a private chat, in Unix time, if any
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji_status_expiration_date: Option<crate::UnixTime>,
    /// _Optional_. Bio of the other party in a private chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bio: Option<String>,
    /// _Optional_. _True_, if the privacy settings of the other party in the private chat allow using `tg://user?id=<user_id>` links only in chats with the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_private_forwards: bool,
    /// _Optional_. _True_, if the privacy settings of the other party restrict sending voice and video note messages in the private chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_restricted_voice_and_video_messages: bool,
    /// _Optional_. _True_, if users need to join the supergroup before they can send messages
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub join_to_send_messages: bool,
    /// _Optional_. _True_, if all users directly joining the supergroup without using an invite link need to be approved by supergroup administrators
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub join_by_request: bool,
    /// _Optional_. Description, for groups, supergroups and channel chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// _Optional_. Primary invite link, for groups, supergroups and channel chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invite_link: Option<String>,
    /// _Optional_. The most recent pinned message (by sending date)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_message: Option<crate::Message>,
    /// _Optional_. Default chat member permissions, for groups and supergroups
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<crate::ChatPermissions>,
    /// Information about types of gifts that are accepted by the chat or by the corresponding user for private chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    pub accepted_gift_types: crate::AcceptedGiftTypes,
    /// _Optional_. _True_, if paid media messages can be sent or forwarded to the channel chat. The field is available only for channel chats.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_send_paid_media: bool,
    /// _Optional_. For supergroups, the minimum allowed delay between consecutive messages sent by each unprivileged user; in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slow_mode_delay: Option<i64>,
    /// _Optional_. For supergroups, the minimum number of boosts that a non-administrator user needs to add in order to ignore slow mode and chat permissions
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unrestrict_boost_count: Option<i64>,
    /// _Optional_. The time after which all messages sent to the chat will be automatically deleted; in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_auto_delete_time: Option<i64>,
    /// _Optional_. _True_, if aggressive anti-spam checks are enabled in the supergroup. The field is only available to chat administrators.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_aggressive_anti_spam_enabled: bool,
    /// _Optional_. _True_, if non-administrators can only get the list of bots and administrators in the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_hidden_members: bool,
    /// _Optional_. _True_, if messages from the chat can't be forwarded to other chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_protected_content: bool,
    /// _Optional_. _True_, if new chat members will have access to old messages; available only to chat administrators
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_visible_history: bool,
    /// _Optional_. For supergroups, name of the group sticker set
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker_set_name: Option<String>,
    /// _Optional_. _True_, if the bot can change the group sticker set
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_set_sticker_set: bool,
    /// _Optional_. For supergroups, the name of the group's custom emoji sticker set. Custom emoji from this set can be used by all users and bots in the group.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_emoji_sticker_set_name: Option<String>,
    /// _Optional_. Unique identifier for the linked chat, i.e. the discussion group identifier for a channel and vice versa; for supergroups and channel chats. This identifier may be greater than 32 bits and some programming languages may have difficulty/silent defects in interpreting it. But it is smaller than 52 bits, so a signed 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linked_chat_id: Option<crate::ChatId>,
    /// _Optional_. For supergroups, the location to which the supergroup is connected
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<crate::ChatLocation>,
    /// _Optional_. For private chats, the rating of the user if any
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<crate::UserRating>,
    /// _Optional_. For private chats, the first audio added to the profile of the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_profile_audio: Option<crate::Audio>,
    /// _Optional_. The color scheme based on a unique gift that must be used for the chat's name, message replies and link previews
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift_colors: Option<crate::UniqueGiftColors>,
    /// _Optional_. The number of Telegram Stars a general user has to pay to send a message to the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_message_star_count: Option<i64>,
    /// _Optional_. The bot that processes join request queries in the chat. The field is only available to chat administrators.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guard_bot: Option<crate::User>,
    /// _Optional_. The [Community](https://core.telegram.org/bots/api#community) to which the chat belongs
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community: Option<crate::Community>,
    /// _Optional_. For private chats, the TON wallet card of the user, which is shown on their profile page
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ton_wallet_card: Option<crate::TonWalletCard>,
    /// _Optional_. For private chats, supergroups and channels, the theme of the screen for sharing a link to the user or the chat; omitted if the default theme is used
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatfullinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share_theme: Option<crate::ChatShareTheme>,
}
/// Represents an invite link for a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatinvitelink)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatInviteLink {
    /// The invite link. If the link was created by another chat administrator, then the second part of the link will be replaced with “…”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatinvitelink)
    pub invite_link: String,
    /// Creator of the link
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatinvitelink)
    pub creator: crate::User,
    /// _True_, if users joining the chat via the link need to be approved by chat administrators
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatinvitelink)
    pub creates_join_request: bool,
    /// _True_, if the link is primary
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatinvitelink)
    pub is_primary: bool,
    /// _True_, if the link is revoked
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatinvitelink)
    pub is_revoked: bool,
    /// _Optional_. Invite link name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatinvitelink)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// _Optional_. Point in time (Unix timestamp) when the link will expire or has expired
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatinvitelink)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expire_date: Option<crate::UnixTime>,
    /// _Optional_. The maximum number of users that can be members of the chat simultaneously after joining the chat via this invite link; 1-99999
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatinvitelink)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member_limit: Option<i64>,
    /// _Optional_. Number of pending join requests created using this link
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatinvitelink)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_join_request_count: Option<i64>,
    /// _Optional_. The number of seconds the subscription will be active for before the next payment
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatinvitelink)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription_period: Option<i64>,
    /// _Optional_. The amount of Telegram Stars a user must pay initially and after each subsequent subscription period to be a member of the chat using the link
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatinvitelink)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription_price: Option<i64>,
}
/// Represents a join request sent to a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatJoinRequest {
    /// Chat to which the request was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
    pub chat: crate::Chat,
    /// User that sent the join request
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
    pub from: crate::User,
    /// Identifier of a private chat with the user who sent the join request. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision float type is safe for storing this identifier. The bot can use this identifier for 5 minutes to send messages until the join request is processed, assuming no other administrator contacted the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
    pub user_chat_id: crate::ChatId,
    /// Date the request was sent in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
    pub date: crate::UnixTime,
    /// _Optional_. Bio of the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bio: Option<String>,
    /// _Optional_. Chat invite link that was used by the user to send the join request
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invite_link: Option<crate::ChatInviteLink>,
    /// _Optional_. Identifier of the join request query; for bots assigned to process join requests only. If present, then the bot must call [sendChatJoinRequestWebApp](https://core.telegram.org/bots/api#sendchatjoinrequestwebapp) or directly call [answerChatJoinRequestQuery](https://core.telegram.org/bots/api#answerchatjoinrequestquery) within 10 seconds.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatjoinrequest)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query_id: Option<String>,
}
/// Represents a location to which a chat is connected.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatlocation)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatLocation {
    /// The location to which the supergroup is connected. Can't be a live location.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatlocation)
    pub location: crate::Location,
    /// Location address; 1-64 characters, as defined by the chat owner
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatlocation)
    pub address: String,
}
/// This object contains information about one member of a chat. Currently, the following 6 types of chat members are supported:
///
/// - [ChatMemberOwner](https://core.telegram.org/bots/api#chatmemberowner)
///  - [ChatMemberAdministrator](https://core.telegram.org/bots/api#chatmemberadministrator)
///  - [ChatMemberMember](https://core.telegram.org/bots/api#chatmembermember)
///  - [ChatMemberRestricted](https://core.telegram.org/bots/api#chatmemberrestricted)
///  - [ChatMemberLeft](https://core.telegram.org/bots/api#chatmemberleft)
///  - [ChatMemberBanned](https://core.telegram.org/bots/api#chatmemberbanned)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatmember)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ChatMember {
    /// Represents a [chat member](https://core.telegram.org/bots/api#chatmember) that owns the chat and has all administrator privileges.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberowner)
    Owner(Box<crate::ChatMemberOwner>),
    /// Represents a [chat member](https://core.telegram.org/bots/api#chatmember) that has some additional privileges.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    Administrator(Box<crate::ChatMemberAdministrator>),
    /// Represents a [chat member](https://core.telegram.org/bots/api#chatmember) that has no additional privileges or restrictions.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmembermember)
    Member(Box<crate::ChatMemberMember>),
    /// Represents a [chat member](https://core.telegram.org/bots/api#chatmember) that is under certain restrictions in the chat. Supergroups only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    Restricted(Box<crate::ChatMemberRestricted>),
    /// Represents a [chat member](https://core.telegram.org/bots/api#chatmember) that isn't currently a member of the chat, but may join it themselves.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberleft)
    Left(Box<crate::ChatMemberLeft>),
    /// Represents a [chat member](https://core.telegram.org/bots/api#chatmember) that was banned in the chat and can't return to the chat or view chat messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberbanned)
    Banned(Box<crate::ChatMemberBanned>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for ChatMember {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl ChatMember {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("status").and_then(serde_json::Value::as_str) {
            Some("administrator") => serde_json::from_value(value).map(Self::Administrator),
            Some("creator") => serde_json::from_value(value).map(Self::Owner),
            Some("kicked") => serde_json::from_value(value).map(Self::Banned),
            Some("left") => serde_json::from_value(value).map(Self::Left),
            Some("member") => serde_json::from_value(value).map(Self::Member),
            Some("restricted") => serde_json::from_value(value).map(Self::Restricted),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::ChatMemberOwner> for ChatMember {
    fn from(value: crate::ChatMemberOwner) -> Self {
        Self::Owner(Box::new(value))
    }
}
impl From<crate::ChatMemberAdministrator> for ChatMember {
    fn from(value: crate::ChatMemberAdministrator) -> Self {
        Self::Administrator(Box::new(value))
    }
}
impl From<crate::ChatMemberMember> for ChatMember {
    fn from(value: crate::ChatMemberMember) -> Self {
        Self::Member(Box::new(value))
    }
}
impl From<crate::ChatMemberRestricted> for ChatMember {
    fn from(value: crate::ChatMemberRestricted) -> Self {
        Self::Restricted(Box::new(value))
    }
}
impl From<crate::ChatMemberLeft> for ChatMember {
    fn from(value: crate::ChatMemberLeft) -> Self {
        Self::Left(Box::new(value))
    }
}
impl From<crate::ChatMemberBanned> for ChatMember {
    fn from(value: crate::ChatMemberBanned) -> Self {
        Self::Banned(Box::new(value))
    }
}
/// Represents a [chat member](https://core.telegram.org/bots/api#chatmember) that has some additional privileges.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
#[expect(
    clippy::struct_excessive_bools,
    reason = "Bot API fields retain their specified boolean types"
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatMemberAdministrator {
    /// The member's status in the chat, always “administrator”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    pub status: String,
    /// Information about the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    pub user: crate::User,
    /// _True_, if the bot is allowed to edit administrator privileges of that user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    pub can_be_edited: bool,
    /// _True_, if the user's presence in the chat is hidden
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    pub is_anonymous: bool,
    /// _True_, if the administrator can access the chat event log, get boost list, see hidden supergroup and channel members, report spam messages, ignore slow mode, and send messages to the chat without paying Telegram Stars. Implied by any other administrator privilege.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    pub can_manage_chat: bool,
    /// _True_, if the administrator can delete messages of other users
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    pub can_delete_messages: bool,
    /// _True_, if the administrator can manage video chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    pub can_manage_video_chats: bool,
    /// _True_, if the administrator can restrict, ban or unban chat members, or access supergroup statistics
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    pub can_restrict_members: bool,
    /// _True_, if the administrator can add new administrators with a subset of their own privileges or demote administrators that they have promoted, directly or indirectly (promoted by administrators that were appointed by the user)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    pub can_promote_members: bool,
    /// _True_, if the user is allowed to change the chat title, photo and other settings
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    pub can_change_info: bool,
    /// _True_, if the user is allowed to invite new users to the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    pub can_invite_users: bool,
    /// _True_, if the administrator can post stories to the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    pub can_post_stories: bool,
    /// _True_, if the administrator can edit stories posted by other users, post stories to the chat page, pin chat stories, and access the chat's story archive
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    pub can_edit_stories: bool,
    /// _True_, if the administrator can delete stories posted by other users
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    pub can_delete_stories: bool,
    /// _Optional_. _True_, if the administrator can post messages in the channel, approve suggested posts, or access channel statistics; for channels only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_post_messages: Option<bool>,
    /// _Optional_. _True_, if the administrator can edit messages of other users and can pin messages; for channels only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_messages: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to pin messages; for groups and supergroups only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_pin_messages: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to create, rename, close, and reopen forum topics; for supergroups only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_topics: Option<bool>,
    /// _Optional_. _True_, if the administrator can manage direct messages of the channel and decline suggested posts; for channels only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_direct_messages: Option<bool>,
    /// _Optional_. _True_, if the administrator can edit the tags of regular members; for groups and supergroups only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_tags: Option<bool>,
    /// _True_, if the administrator can manage chat welcome messages or directly send them in the case of bots
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    pub can_send_welcome_messages: bool,
    /// _Optional_. Custom title for this user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberadministrator)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_title: Option<String>,
}
/// Represents a [chat member](https://core.telegram.org/bots/api#chatmember) that was banned in the chat and can't return to the chat or view chat messages.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberbanned)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatMemberBanned {
    /// The member's status in the chat, always “kicked”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberbanned)
    pub status: String,
    /// Information about the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberbanned)
    pub user: crate::User,
    /// Date when restrictions will be lifted for this user; Unix time. If 0, then the user is banned forever.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberbanned)
    pub until_date: crate::UnixTime,
}
/// Represents a [chat member](https://core.telegram.org/bots/api#chatmember) that isn't currently a member of the chat, but may join it themselves.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberleft)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatMemberLeft {
    /// The member's status in the chat, always “left”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberleft)
    pub status: String,
    /// Information about the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberleft)
    pub user: crate::User,
}
/// Represents a [chat member](https://core.telegram.org/bots/api#chatmember) that has no additional privileges or restrictions.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatmembermember)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatMemberMember {
    /// The member's status in the chat, always “member”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmembermember)
    pub status: String,
    /// _Optional_. Tag of the member
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmembermember)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Information about the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmembermember)
    pub user: crate::User,
    /// _Optional_. Date when the user's subscription will expire; Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmembermember)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until_date: Option<crate::UnixTime>,
}
/// Represents a [chat member](https://core.telegram.org/bots/api#chatmember) that owns the chat and has all administrator privileges.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberowner)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatMemberOwner {
    /// The member's status in the chat, always “creator”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberowner)
    pub status: String,
    /// Information about the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberowner)
    pub user: crate::User,
    /// _True_, if the user's presence in the chat is hidden
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberowner)
    pub is_anonymous: bool,
    /// _Optional_. Custom title for this user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberowner)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_title: Option<String>,
}
/// Represents a [chat member](https://core.telegram.org/bots/api#chatmember) that is under certain restrictions in the chat. Supergroups only.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
#[expect(
    clippy::struct_excessive_bools,
    reason = "Bot API fields retain their specified boolean types"
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatMemberRestricted {
    /// The member's status in the chat, always “restricted”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub status: String,
    /// _Optional_. Tag of the member
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Information about the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub user: crate::User,
    /// _True_, if the user is a member of the chat at the moment of the request
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub is_member: bool,
    /// _True_, if the user is allowed to send text messages, rich messages, contacts, giveaways, giveaway winners, invoices, locations and venues
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_send_messages: bool,
    /// _True_, if the user is allowed to send audios
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_send_audios: bool,
    /// _True_, if the user is allowed to send documents
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_send_documents: bool,
    /// _True_, if the user is allowed to send photos
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_send_photos: bool,
    /// _True_, if the user is allowed to send videos
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_send_videos: bool,
    /// _True_, if the user is allowed to send video notes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_send_video_notes: bool,
    /// _True_, if the user is allowed to send voice notes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_send_voice_notes: bool,
    /// _True_, if the user is allowed to send polls and checklists
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_send_polls: bool,
    /// _True_, if the user is allowed to send animations, games, stickers, widgets and use inline bots
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_send_other_messages: bool,
    /// _True_, if the user is allowed to add web page previews to their messages
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_add_web_page_previews: bool,
    /// _True_, if the user is allowed to react to messages
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_react_to_messages: bool,
    /// _True_, if the user is allowed to edit their own tag
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_edit_tag: bool,
    /// _True_, if the user is allowed to change the chat title, photo and other settings
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_change_info: bool,
    /// _True_, if the user is allowed to invite new users to the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_invite_users: bool,
    /// _True_, if the user is allowed to pin messages
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_pin_messages: bool,
    /// _True_, if the user is allowed to create forum topics
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub can_manage_topics: bool,
    /// Date when restrictions will be lifted for this user; Unix time. If 0, then the user is restricted forever.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberrestricted)
    pub until_date: crate::UnixTime,
}
/// This object represents changes in the status of a chat member.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatMemberUpdated {
    /// Chat the user belongs to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    pub chat: crate::Chat,
    /// Performer of the action, which resulted in the change
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    pub from: crate::User,
    /// Date the change was done in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    pub date: crate::UnixTime,
    /// Previous information about the chat member
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    pub old_chat_member: crate::ChatMember,
    /// New information about the chat member
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    pub new_chat_member: crate::ChatMember,
    /// _Optional_. Chat invite link, which was used by the user to join the chat; for joining by invite link events only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invite_link: Option<crate::ChatInviteLink>,
    /// _Optional_. _True_, if the user joined the chat after sending a direct join request without using an invite link and being approved by an administrator
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via_join_request: Option<bool>,
    /// _Optional_. _True_, if the user joined the chat via a chat folder invite link
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatmemberupdated)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via_chat_folder_invite_link: Option<bool>,
}
/// Describes a service message about an ownership change in the chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatownerchanged)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatOwnerChanged {
    /// The new owner of the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatownerchanged)
    pub new_owner: crate::User,
}
/// Describes a service message about the chat owner leaving the chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatownerleft)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatOwnerLeft {
    /// _Optional_. The user who will become the new owner of the chat if the previous owner does not return to the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatownerleft)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_owner: Option<crate::User>,
}
/// Describes actions that a non-administrator user is allowed to take in a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatPermissions {
    /// _Optional_. _True_, if the user is allowed to send text messages, rich messages, contacts, giveaways, giveaway winners, invoices, locations and venues
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_messages: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to send audios
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_audios: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to send documents
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_documents: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to send photos
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_photos: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to send videos
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_videos: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to send video notes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_video_notes: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to send voice notes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_voice_notes: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to send polls and checklists
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_polls: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to send animations, games, stickers, widgets and use inline bots
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_send_other_messages: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to add web page previews to their messages
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_add_web_page_previews: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to react to messages. If omitted, defaults to the value of _`can_send_messages`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_react_to_messages: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to edit their own tag. If omitted, defaults to the value of _`can_pin_messages`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_edit_tag: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to change the chat title, photo and other settings. Ignored in public supergroups.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_change_info: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to invite new users to the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_invite_users: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to pin messages. Ignored in public supergroups.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_pin_messages: Option<bool>,
    /// _Optional_. _True_, if the user is allowed to create forum topics. If omitted, defaults to the value of `can_pin_messages`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_topics: Option<bool>,
}
impl ChatPermissions {
    /// Describes actions that a non-administrator user is allowed to take in a chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn new() -> Self {
        Self {
            can_send_messages: None,
            can_send_audios: None,
            can_send_documents: None,
            can_send_photos: None,
            can_send_videos: None,
            can_send_video_notes: None,
            can_send_voice_notes: None,
            can_send_polls: None,
            can_send_other_messages: None,
            can_add_web_page_previews: None,
            can_react_to_messages: None,
            can_edit_tag: None,
            can_change_info: None,
            can_invite_users: None,
            can_pin_messages: None,
            can_manage_topics: None,
        }
    }
    /// _Optional_. _True_, if the user is allowed to send text messages, rich messages, contacts, giveaways, giveaway winners, invoices, locations and venues
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_send_messages(mut self, value: impl Into<bool>) -> Self {
        self.can_send_messages = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to send audios
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_send_audios(mut self, value: impl Into<bool>) -> Self {
        self.can_send_audios = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to send documents
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_send_documents(mut self, value: impl Into<bool>) -> Self {
        self.can_send_documents = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to send photos
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_send_photos(mut self, value: impl Into<bool>) -> Self {
        self.can_send_photos = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to send videos
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_send_videos(mut self, value: impl Into<bool>) -> Self {
        self.can_send_videos = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to send video notes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_send_video_notes(mut self, value: impl Into<bool>) -> Self {
        self.can_send_video_notes = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to send voice notes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_send_voice_notes(mut self, value: impl Into<bool>) -> Self {
        self.can_send_voice_notes = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to send polls and checklists
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_send_polls(mut self, value: impl Into<bool>) -> Self {
        self.can_send_polls = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to send animations, games, stickers, widgets and use inline bots
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_send_other_messages(mut self, value: impl Into<bool>) -> Self {
        self.can_send_other_messages = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to add web page previews to their messages
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_add_web_page_previews(mut self, value: impl Into<bool>) -> Self {
        self.can_add_web_page_previews = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to react to messages. If omitted, defaults to the value of _`can_send_messages`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_react_to_messages(mut self, value: impl Into<bool>) -> Self {
        self.can_react_to_messages = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to edit their own tag. If omitted, defaults to the value of _`can_pin_messages`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_edit_tag(mut self, value: impl Into<bool>) -> Self {
        self.can_edit_tag = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to change the chat title, photo and other settings. Ignored in public supergroups.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_change_info(mut self, value: impl Into<bool>) -> Self {
        self.can_change_info = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to invite new users to the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_invite_users(mut self, value: impl Into<bool>) -> Self {
        self.can_invite_users = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to pin messages. Ignored in public supergroups.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_pin_messages(mut self, value: impl Into<bool>) -> Self {
        self.can_pin_messages = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the user is allowed to create forum topics. If omitted, defaults to the value of `can_pin_messages`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatpermissions)
    #[must_use]
    pub fn can_manage_topics(mut self, value: impl Into<bool>) -> Self {
        self.can_manage_topics = Some(value.into());
        self
    }
}
impl Default for ChatPermissions {
    fn default() -> Self {
        Self::new()
    }
}
/// This object represents a chat photo.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatphoto)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatPhoto {
    /// File identifier of small (160x160) chat photo. This `file_id` can be used only for photo download and only for as long as the photo is not changed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatphoto)
    pub small_file_id: String,
    /// Unique file identifier of small (160x160) chat photo, which is supposed to be the same over time and for different bots. Can't be used to download or reuse the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatphoto)
    pub small_file_unique_id: String,
    /// File identifier of big (640x640) chat photo. This `file_id` can be used only for photo download and only for as long as the photo is not changed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatphoto)
    pub big_file_id: String,
    /// Unique file identifier of big (640x640) chat photo, which is supposed to be the same over time and for different bots. Can't be used to download or reuse the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatphoto)
    pub big_file_unique_id: String,
}
/// This object describes the theme of the screen for sharing a link to a user or a chat. Currently, it can be one of
///
/// - [ChatShareThemeEmoji](https://core.telegram.org/bots/api#chatsharethemeemoji)
///  - [ChatShareThemeUniqueGift](https://core.telegram.org/bots/api#chatsharethemeuniquegift)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharetheme)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ChatShareTheme {
    /// The theme with emoji placed on a background.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharethemeemoji)
    Emoji(Box<crate::ChatShareThemeEmoji>),
    /// The theme based on a unique gift owned by the user or the chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharethemeuniquegift)
    UniqueGift(Box<crate::ChatShareThemeUniqueGift>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for ChatShareTheme {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl ChatShareTheme {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("emoji") => serde_json::from_value(value).map(Self::Emoji),
            Some("unique_gift") => serde_json::from_value(value).map(Self::UniqueGift),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::ChatShareThemeEmoji> for ChatShareTheme {
    fn from(value: crate::ChatShareThemeEmoji) -> Self {
        Self::Emoji(Box::new(value))
    }
}
impl From<crate::ChatShareThemeUniqueGift> for ChatShareTheme {
    fn from(value: crate::ChatShareThemeUniqueGift) -> Self {
        Self::UniqueGift(Box::new(value))
    }
}
/// This object describes a backdrop, which can be used as the background of a theme of the screen for sharing a link to a user or a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharethemebackdrop)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatShareThemeBackdrop {
    /// Unique identifier of the backdrop
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharethemebackdrop)
    pub id: i64,
    /// Name of the backdrop
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharethemebackdrop)
    pub name: String,
    /// Colors of the backdrop
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharethemebackdrop)
    pub colors: crate::UniqueGiftBackdropColors,
}
/// This object contains a list of backdrops, which can be used as the background of a theme of the screen for sharing a link to a user or a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharethemebackdrops)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatShareThemeBackdrops {
    /// The list of backdrops
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharethemebackdrops)
    #[serde(default)]
    pub backdrops: Vec<crate::ChatShareThemeBackdrop>,
}
/// The theme with emoji placed on a background.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharethemeemoji)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatShareThemeEmoji {
    /// Type of the theme, always “emoji”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharethemeemoji)
    #[serde(rename = "type")]
    pub kind: String,
    /// The emoji; 0-6 regular or custom emoji
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharethemeemoji)
    #[serde(default)]
    pub emojis: Vec<crate::EmojiType>,
    /// _Optional_. Identifier of the backdrop used as the background; omitted if the default background is used. Use [getChatShareThemeBackdrops](https://core.telegram.org/bots/api#getchatsharethemebackdrops) to get details about the backdrop.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharethemeemoji)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_backdrop_id: Option<i64>,
}
/// The theme based on a unique gift owned by the user or the chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharethemeuniquegift)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatShareThemeUniqueGift {
    /// Type of the theme, always “`unique_gift`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharethemeuniquegift)
    #[serde(rename = "type")]
    pub kind: String,
    /// The gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatsharethemeuniquegift)
    pub gift: crate::UniqueGift,
}
/// This object contains information about a chat that was shared with the bot using a [KeyboardButtonRequestChat](https://core.telegram.org/bots/api#keyboardbuttonrequestchat) button.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chatshared)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChatShared {
    /// Identifier of the request
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatshared)
    pub request_id: i64,
    /// Identifier of the shared chat. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision float type is safe for storing this identifier. The bot may not have access to the chat and could be unable to use this identifier, unless the chat is already known to the bot by some other means.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatshared)
    pub chat_id: crate::ChatId,
    /// _Optional_. Title of the chat, if the title was requested by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatshared)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// _Optional_. Username of the chat, if the username was requested by the bot and available
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatshared)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// _Optional_. Available sizes of the chat photo, if the photo was requested by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#chatshared)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub photo: Vec<crate::PhotoSize>,
}
/// Type of the chat, can be either “private”, “group”, “supergroup” or “channel”
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ChatType {
    Channel,
    Group,
    Private,
    Supergroup,
    Unknown(String),
}
impl AsRef<str> for ChatType {
    fn as_ref(&self) -> &str {
        match self {
            Self::Channel => "channel",
            Self::Group => "group",
            Self::Private => "private",
            Self::Supergroup => "supergroup",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for ChatType {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for ChatType {
    fn from(value: &str) -> Self {
        match value {
            "channel" => Self::Channel,
            "group" => Self::Group,
            "private" => Self::Private,
            "supergroup" => Self::Supergroup,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for ChatType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "channel" => Self::Channel,
            "group" => Self::Group,
            "private" => Self::Private,
            "supergroup" => Self::Supergroup,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for ChatType {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for ChatType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for ChatType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// Describes a checklist.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#checklist)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Checklist {
    /// Title of the checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklist)
    pub title: String,
    /// _Optional_. Special entities that appear in the checklist title
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklist)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub title_entities: Vec<crate::MessageEntity>,
    /// List of tasks in the checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklist)
    #[serde(default)]
    pub tasks: Vec<crate::ChecklistTask>,
    /// _Optional_. _True_, if users other than the creator of the list can add tasks to the list
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklist)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub others_can_add_tasks: bool,
    /// _Optional_. _True_, if users other than the creator of the list can mark tasks as done or not done
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklist)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub others_can_mark_tasks_as_done: bool,
}
/// Describes a task in a checklist.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#checklisttask)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChecklistTask {
    /// Unique identifier of the task
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklisttask)
    pub id: i64,
    /// Text of the task
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklisttask)
    pub text: String,
    /// _Optional_. Special entities that appear in the task text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklisttask)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub text_entities: Vec<crate::MessageEntity>,
    /// _Optional_. User that completed the task; omitted if the task wasn't completed by a user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklisttask)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_by_user: Option<crate::User>,
    /// _Optional_. Chat that completed the task; omitted if the task wasn't completed by a chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklisttask)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_by_chat: Option<crate::Chat>,
    /// _Optional_. Point in time (Unix timestamp) when the task was completed; 0 if the task wasn't completed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklisttask)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completion_date: Option<crate::UnixTime>,
}
/// Describes a service message about tasks added to a checklist.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#checklisttasksadded)
#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChecklistTasksAdded {
    /// _Optional_. Message containing the checklist to which the tasks were added. Note that the [Message](https://core.telegram.org/bots/api#message) object in this field will not contain the _`reply_to_message`_ field even if it itself is a reply.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklisttasksadded)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "crate::Message::deserialize_optional_boxed")]
    pub checklist_message: Option<Box<crate::Message>>,
    /// List of tasks added to the checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklisttasksadded)
    #[serde(default)]
    pub tasks: Vec<crate::ChecklistTask>,
}
impl Clone for ChecklistTasksAdded {
    fn clone(&self) -> Self {
        Self {
            checklist_message: self
                .checklist_message
                .as_deref()
                .map(crate::Message::clone_boxed),
            tasks: std::clone::Clone::clone(&self.tasks),
        }
    }
}
/// Describes a service message about checklist tasks marked as done or not done.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#checklisttasksdone)
#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ChecklistTasksDone {
    /// _Optional_. Message containing the checklist whose tasks were marked as done or not done. Note that the [Message](https://core.telegram.org/bots/api#message) object in this field will not contain the _`reply_to_message`_ field even if it itself is a reply.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklisttasksdone)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "crate::Message::deserialize_optional_boxed")]
    pub checklist_message: Option<Box<crate::Message>>,
    /// _Optional_. Identifiers of the tasks that were marked as done
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklisttasksdone)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marked_as_done_task_ids: Vec<i64>,
    /// _Optional_. Identifiers of the tasks that were marked as not done
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#checklisttasksdone)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marked_as_not_done_task_ids: Vec<i64>,
}
impl Clone for ChecklistTasksDone {
    fn clone(&self) -> Self {
        Self {
            checklist_message: self
                .checklist_message
                .as_deref()
                .map(crate::Message::clone_boxed),
            marked_as_done_task_ids: std::clone::Clone::clone(&self.marked_as_done_task_ids),
            marked_as_not_done_task_ids: std::clone::Clone::clone(
                &self.marked_as_not_done_task_ids,
            ),
        }
    }
}
/// Represents a community (a group of chats).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#community)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Community {
    /// Unique identifier for this community. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#community)
    pub id: i64,
    /// Name of the community
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#community)
    pub name: String,
}
/// Describes a service message about a chat or a bot being added to a community.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#communitychatadded)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct CommunityChatAdded {
    /// The new community to which the chat or the bot belongs
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#communitychatadded)
    pub community: crate::Community,
}
/// Describes a service message about a chat being joined by a user from a community.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#communitychatjoined)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct CommunityChatJoined {
    /// The community from which the chat was joined
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#communitychatjoined)
    pub community: crate::Community,
}
/// Describes a service message about a chat or a bot being removed from a community. Currently holds no information.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#communitychatremoved)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct CommunityChatRemoved {}
/// This object represents a phone contact.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#contact)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Contact {
    /// Contact's phone number
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#contact)
    pub phone_number: String,
    /// Contact's first name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#contact)
    pub first_name: String,
    /// _Optional_. Contact's last name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#contact)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// _Optional_. Contact's user identifier in Telegram. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#contact)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<crate::UserId>,
    /// _Optional_. Additional data about the contact in the form of a [vCard](https://en.wikipedia.org/wiki/VCard)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#contact)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vcard: Option<String>,
}
/// This object represents a message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#message)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ContentType {
    Text,
    RichMessage,
    Animation,
    Audio,
    Document,
    LivePhoto,
    PaidMedia,
    Photo,
    Sticker,
    Story,
    Video,
    VideoNote,
    Voice,
    Checklist,
    Contact,
    Dice,
    Game,
    Poll,
    Venue,
    Location,
    NewChatMembers,
    LeftChatMember,
    ChatOwnerLeft,
    ChatOwnerChanged,
    NewChatTitle,
    NewChatPhoto,
    DeleteChatPhoto,
    GroupChatCreated,
    SupergroupChatCreated,
    ChannelChatCreated,
    MessageAutoDeleteTimerChanged,
    MigrateToChatId,
    MigrateFromChatId,
    PinnedMessage,
    Invoice,
    SuccessfulPayment,
    RefundedPayment,
    UsersShared,
    ChatShared,
    Gift,
    UniqueGift,
    GiftUpgradeSent,
    ConnectedWebsite,
    WriteAccessAllowed,
    PassportData,
    ProximityAlertTriggered,
    BoostAdded,
    ChatBackgroundSet,
    ChecklistTasksDone,
    ChecklistTasksAdded,
    CommunityChatAdded,
    CommunityChatJoined,
    CommunityChatRemoved,
    DirectMessagePriceChanged,
    ForumTopicCreated,
    ForumTopicEdited,
    ForumTopicClosed,
    ForumTopicReopened,
    GeneralForumTopicHidden,
    GeneralForumTopicUnhidden,
    GiveawayCreated,
    Giveaway,
    GiveawayWinners,
    GiveawayCompleted,
    ManagedBotCreated,
    PaidMessagePriceChanged,
    PollOptionAdded,
    PollOptionDeleted,
    SuggestedPostApproved,
    SuggestedPostApprovalFailed,
    SuggestedPostDeclined,
    SuggestedPostPaid,
    SuggestedPostRefunded,
    VideoChatScheduled,
    VideoChatStarted,
    VideoChatEnded,
    VideoChatParticipantsInvited,
    WebAppData,
    Widget,
    TonWalletTransfer,
    PaidMessagesWaived,
    Unknown,
}
/// This object represents an inline keyboard button that copies specified text to the clipboard.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#copytextbutton)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct CopyTextButton {
    /// The text to be copied to the clipboard; 1-256 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copytextbutton)
    pub text: String,
}
impl CopyTextButton {
    /// This object represents an inline keyboard button that copies specified text to the clipboard.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copytextbutton)
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
    /// The text to be copied to the clipboard; 1-256 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copytextbutton)
    #[must_use]
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = value.into();
        self
    }
}
/// This object represents an animated emoji that displays a random value.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#dice)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Dice {
    /// Emoji on which the dice throw animation is based
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#dice)
    pub emoji: String,
    /// Value of the dice, 1-6 for “🎲”, “🎯” and “🎳” base emoji, 1-5 for “🏀” and “⚽” base emoji, 1-64 for “🎰” base emoji
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#dice)
    pub value: i64,
}
/// Describes a service message about a change in the price of direct messages sent to a channel chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#directmessagepricechanged)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct DirectMessagePriceChanged {
    /// _True_, if direct messages are enabled for the channel chat; _False_ otherwise
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#directmessagepricechanged)
    pub are_direct_messages_enabled: bool,
    /// _Optional_. The new number of Telegram Stars that must be paid by users for each direct message sent to the channel. Does not apply to users who have been exempted by administrators. Defaults to 0.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#directmessagepricechanged)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_message_star_count: Option<i64>,
}
/// Describes a topic of a direct messages chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#directmessagestopic)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct DirectMessagesTopic {
    /// Unique identifier of the topic. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#directmessagestopic)
    pub topic_id: i64,
    /// _Optional_. Information about the user that created the topic. Currently, it is always present.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#directmessagestopic)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<crate::User>,
}
/// This object represents a disabled button which does nothing. Currently holds no information.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#disabledbutton)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct DisabledButton {}
impl DisabledButton {
    /// This object represents a disabled button which does nothing. Currently holds no information.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#disabledbutton)
    #[must_use]
    pub fn new() -> Self {
        Self {}
    }
}
impl Default for DisabledButton {
    fn default() -> Self {
        Self::new()
    }
}
/// This object represents a general file (as opposed to [photos](https://core.telegram.org/bots/api#photosize), [voice messages](https://core.telegram.org/bots/api#voice) and [audio files](https://core.telegram.org/bots/api#audio)).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#document)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Document {
    /// Identifier for this file, which can be used to download or reuse the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#document)
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots. Can't be used to download or reuse the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#document)
    pub file_unique_id: String,
    /// _Optional_. Document thumbnail as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#document)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::PhotoSize>,
    /// _Optional_. Original filename as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#document)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// _Optional_. MIME type of the file as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#document)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// _Optional_. File size in bytes. It can be bigger than 2^31 and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this value.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#document)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}
/// This object describes an emoji. Currently, it can be one of
///
/// - [EmojiTypeEmoji](https://core.telegram.org/bots/api#emojitypeemoji)
///  - [EmojiTypeCustomEmoji](https://core.telegram.org/bots/api#emojitypecustomemoji)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#emojitype)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum EmojiType {
    /// A regular emoji.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#emojitypeemoji)
    Emoji(Box<crate::EmojiTypeEmoji>),
    /// A custom emoji.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#emojitypecustomemoji)
    CustomEmoji(Box<crate::EmojiTypeCustomEmoji>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for EmojiType {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl EmojiType {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("custom_emoji") => serde_json::from_value(value).map(Self::CustomEmoji),
            Some("emoji") => serde_json::from_value(value).map(Self::Emoji),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::EmojiTypeEmoji> for EmojiType {
    fn from(value: crate::EmojiTypeEmoji) -> Self {
        Self::Emoji(Box::new(value))
    }
}
impl From<crate::EmojiTypeCustomEmoji> for EmojiType {
    fn from(value: crate::EmojiTypeCustomEmoji) -> Self {
        Self::CustomEmoji(Box::new(value))
    }
}
/// A custom emoji.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#emojitypecustomemoji)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct EmojiTypeCustomEmoji {
    /// Type of the emoji, always “`custom_emoji`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#emojitypecustomemoji)
    #[serde(rename = "type")]
    pub kind: String,
    /// Identifier of the custom emoji. Use [getCustomEmojiStickers](https://core.telegram.org/bots/api#getcustomemojistickers) to get full information about the sticker.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#emojitypecustomemoji)
    pub custom_emoji_id: String,
}
/// A regular emoji.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#emojitypeemoji)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct EmojiTypeEmoji {
    /// Type of the emoji, always “emoji”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#emojitypeemoji)
    #[serde(rename = "type")]
    pub kind: String,
    /// The emoji
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#emojitypeemoji)
    pub emoji: String,
}
/// Describes the parameters of an ephemeral message to be sent.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#ephemeralmessageparameters)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct EphemeralMessageParameters {
    /// _Optional_. Identifier of the user who will receive the message; required unless the message is sent as an ephemeral reply to a callback query. If omitted, then the parameter _`chat_id`_ of the method is ignored. If specified together with _`callback_query_id`_, then it must be the identifier of the user who pressed the button. Must be omitted for messages sent in chats where the bot isn't a member, unless the message is a reply to an ephemeral message. It is not guaranteed that the user will receive the message, especially if they are offline. See [here](https://core.telegram.org/bots/api#ephemeral-messages-and-commands) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ephemeralmessageparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receiver_user_id: Option<crate::UserId>,
    /// _Optional_. Identifier of the callback query which triggered the message, if any. If specified and _`receiver_user_id`_ is omitted, then the message is sent as an ephemeral reply to the callback query and will be shown only to the user who pressed the button. Ephemeral replies can't be sent to callback queries from messages in channel direct messages chats. The bot must still answer the callback query using [answerCallbackQuery](https://core.telegram.org/bots/api#answercallbackquery).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ephemeralmessageparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_query_id: Option<String>,
    /// _Optional_. Pass _True_ if the ephemeral message must be shown in place of the original message. Must be _False_ for callback queries from ephemeral messages, which must be edited using regular _`editEphemeralMessage`…_ methods.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ephemeralmessageparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replace_callback_query_message: Option<bool>,
}
impl EphemeralMessageParameters {
    /// Describes the parameters of an ephemeral message to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ephemeralmessageparameters)
    #[must_use]
    pub fn new() -> Self {
        Self {
            receiver_user_id: None,
            callback_query_id: None,
            replace_callback_query_message: None,
        }
    }
    /// _Optional_. Identifier of the user who will receive the message; required unless the message is sent as an ephemeral reply to a callback query. If omitted, then the parameter _`chat_id`_ of the method is ignored. If specified together with _`callback_query_id`_, then it must be the identifier of the user who pressed the button. Must be omitted for messages sent in chats where the bot isn't a member, unless the message is a reply to an ephemeral message. It is not guaranteed that the user will receive the message, especially if they are offline. See [here](https://core.telegram.org/bots/api#ephemeral-messages-and-commands) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ephemeralmessageparameters)
    #[must_use]
    pub fn receiver_user_id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.receiver_user_id = Some(value.into());
        self
    }
    /// _Optional_. Identifier of the callback query which triggered the message, if any. If specified and _`receiver_user_id`_ is omitted, then the message is sent as an ephemeral reply to the callback query and will be shown only to the user who pressed the button. Ephemeral replies can't be sent to callback queries from messages in channel direct messages chats. The bot must still answer the callback query using [answerCallbackQuery](https://core.telegram.org/bots/api#answercallbackquery).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ephemeralmessageparameters)
    #[must_use]
    pub fn callback_query_id(mut self, value: impl Into<String>) -> Self {
        self.callback_query_id = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the ephemeral message must be shown in place of the original message. Must be _False_ for callback queries from ephemeral messages, which must be edited using regular _`editEphemeralMessage`…_ methods.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ephemeralmessageparameters)
    #[must_use]
    pub fn replace_callback_query_message(mut self, value: impl Into<bool>) -> Self {
        self.replace_callback_query_message = Some(value.into());
        self
    }
}
impl Default for EphemeralMessageParameters {
    fn default() -> Self {
        Self::new()
    }
}
/// This object contains information about a message that is being replied to, which may come from another chat or forum topic.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ExternalReplyInfo {
    /// Origin of the message replied to by the given message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    pub origin: crate::MessageOrigin,
    /// _Optional_. Chat the original message belongs to. Available only if the chat is a supergroup or a channel.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat: Option<crate::Chat>,
    /// _Optional_. Unique message identifier inside the original chat. Available only if the original chat is a supergroup or a channel.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// _Optional_. Options used for link preview generation for the original message, if it is a text message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_preview_options: Option<crate::LinkPreviewOptions>,
    /// _Optional_. Message is an animation, information about the animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<crate::Animation>,
    /// _Optional_. Message is an audio file, information about the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<crate::Audio>,
    /// _Optional_. Message is a general file, information about the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<crate::Document>,
    /// _Optional_. Message is a live photo, information about the live photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_photo: Option<crate::LivePhoto>,
    /// _Optional_. Message contains paid media; information about the paid media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_media: Option<crate::PaidMediaInfo>,
    /// _Optional_. Message is a photo, available sizes of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub photo: Vec<crate::PhotoSize>,
    /// _Optional_. Message is a sticker, information about the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker: Option<crate::Sticker>,
    /// _Optional_. Message is a forwarded story
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<crate::Story>,
    /// _Optional_. Message is a video, information about the video
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<crate::Video>,
    /// _Optional_. Message is a [video note](https://telegram.org/blog/video-messages-and-telescope), information about the video message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_note: Option<crate::VideoNote>,
    /// _Optional_. Message is a voice message, information about the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<crate::Voice>,
    /// _Optional_. Message is an HTML widget, information about the widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widget: Option<crate::Widget>,
    /// _Optional_. _True_, if the message media is covered by a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_media_spoiler: bool,
    /// _Optional_. Message is a checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist: Option<crate::Checklist>,
    /// _Optional_. Message is a shared contact, information about the contact
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact: Option<crate::Contact>,
    /// _Optional_. Message is a dice with random value
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dice: Option<crate::Dice>,
    /// _Optional_. Message is a game, information about the game. [More about games »](https://core.telegram.org/bots/api#games)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<crate::Game>,
    /// _Optional_. Message is a scheduled giveaway, information about the giveaway
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway: Option<crate::Giveaway>,
    /// _Optional_. A giveaway with public winners was completed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_winners: Option<crate::GiveawayWinners>,
    /// _Optional_. Message is an invoice for a [payment](https://core.telegram.org/bots/api#payments), information about the invoice. [More about payments »](https://core.telegram.org/bots/api#payments)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice: Option<crate::Invoice>,
    /// _Optional_. Message is a shared location, information about the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<crate::Location>,
    /// _Optional_. Message is a native poll, information about the poll
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<crate::Poll>,
    /// _Optional_. Message is a venue, information about the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#externalreplyinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venue: Option<crate::Venue>,
}
/// This object represents a file ready to be downloaded. The file can be downloaded via the link `https://api.telegram.org/file/bot<token>/<file_path>`. It is guaranteed that the link will be valid for at least 1 hour. When the link expires, a new one can be requested by calling [getFile](https://core.telegram.org/bots/api#getfile).
///
/// > The maximum file size to download is 20 MB
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#file)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct File {
    /// Identifier for this file, which can be used to download or reuse the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#file)
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots. Can't be used to download or reuse the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#file)
    pub file_unique_id: String,
    /// _Optional_. File size in bytes. It can be bigger than 2^31 and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this value.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#file)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
    /// _Optional_. File path. Use `https://api.telegram.org/file/bot<token>/<file_path>` to get the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#file)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_path: Option<String>,
}
/// Upon receiving a message with this object, Telegram clients will display a reply interface to the user (act as if the user has selected the bot's message and tapped 'Reply'). This can be extremely useful if you want to create user-friendly step-by-step interfaces without having to sacrifice [privacy mode](https://core.telegram.org/bots/features#privacy-mode). Not supported in channels and for messages sent on behalf of a business account.
///
/// > **Example:** A [poll bot](https://t.me/PollBot) for groups runs in privacy mode (only receives commands, replies to its messages and mentions). There could be two ways to create a new poll:  - Explain to the user how to send a command with parameters (e.g. /newpoll question answer1 answer2). May be appealing for hardcore users but lacks modern-day polish.
/// >  - Guide the user through a step-by-step process. 'Please send me your question', 'Cool, now let's add the first answer option', 'Great. Keep adding answer options, then send /done when you're ready'.
/// >   The last option is definitely more attractive. And if you use [ForceReply](https://core.telegram.org/bots/api#forcereply) in your bot's questions, it will receive the user's answers even if it only receives replies, commands and mentions - without any extra work for the user.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#forcereply)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ForceReply {
    /// Shows reply interface to the user, as if they had manually selected the bot's message and tapped 'Reply'
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forcereply)
    pub force_reply: bool,
    /// _Optional_. The placeholder to be shown in the input field when the reply is active; 1-64 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forcereply)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_field_placeholder: Option<String>,
    /// _Optional_. Use this parameter if you want to force reply from specific users only. Targets: 1) users that are @mentioned in the _text_ of the [Message](https://core.telegram.org/bots/api#message) object; 2) if the bot's message is a reply to a message in the same chat and forum topic, sender of the original message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forcereply)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selective: Option<bool>,
}
impl ForceReply {
    /// Upon receiving a message with this object, Telegram clients will display a reply interface to the user (act as if the user has selected the bot's message and tapped 'Reply'). This can be extremely useful if you want to create user-friendly step-by-step interfaces without having to sacrifice [privacy mode](https://core.telegram.org/bots/features#privacy-mode). Not supported in channels and for messages sent on behalf of a business account.
    ///
    /// > **Example:** A [poll bot](https://t.me/PollBot) for groups runs in privacy mode (only receives commands, replies to its messages and mentions). There could be two ways to create a new poll:  - Explain to the user how to send a command with parameters (e.g. /newpoll question answer1 answer2). May be appealing for hardcore users but lacks modern-day polish.
    /// >  - Guide the user through a step-by-step process. 'Please send me your question', 'Cool, now let's add the first answer option', 'Great. Keep adding answer options, then send /done when you're ready'.
    /// >   The last option is definitely more attractive. And if you use [ForceReply](https://core.telegram.org/bots/api#forcereply) in your bot's questions, it will receive the user's answers even if it only receives replies, commands and mentions - without any extra work for the user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forcereply)
    #[must_use]
    pub fn new() -> Self {
        Self {
            force_reply: true,
            input_field_placeholder: None,
            selective: None,
        }
    }
    /// Shows reply interface to the user, as if they had manually selected the bot's message and tapped 'Reply'
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forcereply)
    #[must_use]
    pub fn force_reply(mut self, value: impl Into<bool>) -> Self {
        self.force_reply = value.into();
        self
    }
    /// _Optional_. The placeholder to be shown in the input field when the reply is active; 1-64 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forcereply)
    #[must_use]
    pub fn input_field_placeholder(mut self, value: impl Into<String>) -> Self {
        self.input_field_placeholder = Some(value.into());
        self
    }
    /// _Optional_. Use this parameter if you want to force reply from specific users only. Targets: 1) users that are @mentioned in the _text_ of the [Message](https://core.telegram.org/bots/api#message) object; 2) if the bot's message is a reply to a message in the same chat and forum topic, sender of the original message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forcereply)
    #[must_use]
    pub fn selective(mut self, value: impl Into<bool>) -> Self {
        self.selective = Some(value.into());
        self
    }
}
impl Default for ForceReply {
    fn default() -> Self {
        Self::new()
    }
}
/// This object represents a forum topic.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopic)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ForumTopic {
    /// Unique identifier of the forum topic
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopic)
    pub message_thread_id: i64,
    /// Name of the topic
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopic)
    pub name: String,
    /// Color of the topic icon in RGB format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopic)
    pub icon_color: i64,
    /// _Optional_. Unique identifier of the custom emoji shown as the topic icon
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopic)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
    /// _Optional_. _True_, if the name of the topic wasn't specified explicitly by its creator and likely needs to be changed by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopic)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_name_implicit: bool,
}
/// This object represents a service message about a forum topic closed in the chat. Currently holds no information.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopicclosed)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ForumTopicClosed {}
/// This object represents a service message about a new forum topic created in the chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopiccreated)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ForumTopicCreated {
    /// Name of the topic
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopiccreated)
    pub name: String,
    /// Color of the topic icon in RGB format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopiccreated)
    pub icon_color: i64,
    /// _Optional_. Unique identifier of the custom emoji shown as the topic icon
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopiccreated)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
    /// _Optional_. _True_, if the name of the topic wasn't specified explicitly by its creator and likely needs to be changed by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopiccreated)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_name_implicit: bool,
}
/// This object represents a service message about an edited forum topic.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopicedited)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ForumTopicEdited {
    /// _Optional_. New name of the topic, if it was edited
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopicedited)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// _Optional_. New identifier of the custom emoji shown as the topic icon, if it was edited; an empty string if the icon was removed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopicedited)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
}
/// This object represents a service message about a forum topic reopened in the chat. Currently holds no information.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#forumtopicreopened)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ForumTopicReopened {}
/// This object represents a service message about the General forum topic hidden in the chat. Currently holds no information.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#generalforumtopichidden)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct GeneralForumTopicHidden {}
/// This object represents a service message about the General forum topic unhidden in the chat. Currently holds no information.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#generalforumtopicunhidden)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct GeneralForumTopicUnhidden {}
/// This object represents a gift that can be sent by the bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#gift)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Gift {
    /// Unique identifier of the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gift)
    pub id: String,
    /// The sticker that represents the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gift)
    pub sticker: crate::Sticker,
    /// The number of Telegram Stars that must be paid to send the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gift)
    pub star_count: i64,
    /// _Optional_. The number of Telegram Stars that must be paid to upgrade the gift to a unique one
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gift)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upgrade_star_count: Option<i64>,
    /// _Optional_. _True_, if the gift can only be purchased by Telegram Premium subscribers
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gift)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_premium: bool,
    /// _Optional_. _True_, if the gift can be used (after being upgraded) to customize a user's appearance
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gift)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_colors: bool,
    /// _Optional_. The total number of gifts of this type that can be sent by all users; for limited gifts only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gift)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
    /// _Optional_. The number of remaining gifts of this type that can be sent by all users; for limited gifts only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gift)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining_count: Option<i64>,
    /// _Optional_. The total number of gifts of this type that can be sent by the bot; for limited gifts only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gift)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_total_count: Option<i64>,
    /// _Optional_. The number of remaining gifts of this type that can be sent by the bot; for limited gifts only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gift)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_remaining_count: Option<i64>,
    /// _Optional_. Background of the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gift)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<crate::GiftBackground>,
    /// _Optional_. The total number of different unique gifts that can be obtained by upgrading the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gift)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift_variant_count: Option<i64>,
    /// _Optional_. Information about the chat that published the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gift)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher_chat: Option<crate::Chat>,
}
/// This object describes the background of a gift.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#giftbackground)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct GiftBackground {
    /// Center color of the background in RGB format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftbackground)
    pub center_color: i64,
    /// Edge color of the background in RGB format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftbackground)
    pub edge_color: i64,
    /// Text color of the background in RGB format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftbackground)
    pub text_color: i64,
}
/// Describes a service message about a regular gift that was sent or received.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#giftinfo)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct GiftInfo {
    /// Information about the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftinfo)
    pub gift: crate::Gift,
    /// _Optional_. Unique identifier of the received gift for the bot; only present for gifts received on behalf of business accounts
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_gift_id: Option<String>,
    /// _Optional_. Number of Telegram Stars that can be claimed by the receiver by converting the gift; omitted if conversion to Telegram Stars is impossible
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convert_star_count: Option<i64>,
    /// _Optional_. Number of Telegram Stars that were prepaid for the ability to upgrade the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prepaid_upgrade_star_count: Option<i64>,
    /// _Optional_. _True_, if the gift's upgrade was purchased after the gift was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_upgrade_separate: bool,
    /// _Optional_. _True_, if the gift can be upgraded to a unique gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_be_upgraded: bool,
    /// _Optional_. Text of the message that was added to the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// _Optional_. Special entities that appear in the text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftinfo)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entities: Vec<crate::MessageEntity>,
    /// _Optional_. _True_, if the sender and gift text are shown only to the gift receiver; otherwise, everyone will be able to see them
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_private: bool,
    /// _Optional_. Unique number reserved for this gift when upgraded. See the _number_ field in [UniqueGift](https://core.telegram.org/bots/api#uniquegift).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift_number: Option<i64>,
}
/// This object represents a list of gifts.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#gifts)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Gifts {
    /// The list of gifts
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gifts)
    #[serde(default)]
    pub gifts: Vec<crate::Gift>,
}
/// This object represents a message about a scheduled giveaway.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#giveaway)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Giveaway {
    /// The list of chats which the user must join to participate in the giveaway
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveaway)
    #[serde(default)]
    pub chats: Vec<crate::Chat>,
    /// Point in time (Unix timestamp) when winners of the giveaway will be selected
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveaway)
    pub winners_selection_date: crate::UnixTime,
    /// The number of users who are supposed to be selected as winners of the giveaway
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveaway)
    pub winner_count: i64,
    /// _Optional_. _True_, if only users who join the chats after the giveaway started should be eligible to win
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveaway)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub only_new_members: bool,
    /// _Optional_. _True_, if the list of giveaway winners will be visible to everyone
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveaway)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_public_winners: bool,
    /// _Optional_. Description of an additional giveaway prize
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveaway)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_description: Option<String>,
    /// _Optional_. A list of two-letter [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) country codes indicating the countries from which eligible users for the giveaway must come. If empty, then all users can participate in the giveaway. Users with a phone number that was bought on Fragment can always participate in giveaways.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveaway)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub country_codes: Vec<String>,
    /// _Optional_. The number of Telegram Stars to be split between giveaway winners; for Telegram Star giveaways only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveaway)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_star_count: Option<i64>,
    /// _Optional_. The number of months the Telegram Premium subscription won from the giveaway will be active for; for Telegram Premium giveaways only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveaway)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub premium_subscription_month_count: Option<i64>,
}
/// This object represents a service message about the completion of a giveaway without public winners.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaycompleted)
#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct GiveawayCompleted {
    /// Number of winners in the giveaway
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaycompleted)
    pub winner_count: i64,
    /// _Optional_. Number of undistributed prizes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaycompleted)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unclaimed_prize_count: Option<i64>,
    /// _Optional_. Message with the giveaway that was completed, if it wasn't deleted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaycompleted)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "crate::Message::deserialize_optional_boxed")]
    pub giveaway_message: Option<Box<crate::Message>>,
    /// _Optional_. _True_, if the giveaway is a Telegram Star giveaway. Otherwise, currently, the giveaway is a Telegram Premium giveaway.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaycompleted)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_star_giveaway: bool,
}
impl Clone for GiveawayCompleted {
    fn clone(&self) -> Self {
        Self {
            winner_count: self.winner_count,
            unclaimed_prize_count: self.unclaimed_prize_count,
            giveaway_message: self
                .giveaway_message
                .as_deref()
                .map(crate::Message::clone_boxed),
            is_star_giveaway: self.is_star_giveaway,
        }
    }
}
/// This object represents a service message about the creation of a scheduled giveaway.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaycreated)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct GiveawayCreated {
    /// _Optional_. The number of Telegram Stars to be split between giveaway winners; for Telegram Star giveaways only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaycreated)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_star_count: Option<i64>,
}
/// This object represents a message about the completion of a giveaway with public winners.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaywinners)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct GiveawayWinners {
    /// The chat that created the giveaway
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaywinners)
    pub chat: crate::Chat,
    /// Identifier of the message with the giveaway in the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaywinners)
    pub giveaway_message_id: i64,
    /// Point in time (Unix timestamp) when winners of the giveaway were selected
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaywinners)
    pub winners_selection_date: crate::UnixTime,
    /// Total number of winners in the giveaway
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaywinners)
    pub winner_count: i64,
    /// List of up to 100 winners of the giveaway
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaywinners)
    #[serde(default)]
    pub winners: Vec<crate::User>,
    /// _Optional_. The number of other chats the user had to join in order to be eligible for the giveaway
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaywinners)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub additional_chat_count: Option<i64>,
    /// _Optional_. The number of Telegram Stars that were split between giveaway winners; for Telegram Star giveaways only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaywinners)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_star_count: Option<i64>,
    /// _Optional_. The number of months the Telegram Premium subscription won from the giveaway will be active for; for Telegram Premium giveaways only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaywinners)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub premium_subscription_month_count: Option<i64>,
    /// _Optional_. Number of undistributed prizes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaywinners)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unclaimed_prize_count: Option<i64>,
    /// _Optional_. _True_, if only users who had joined the chats after the giveaway started were eligible to win
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaywinners)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub only_new_members: bool,
    /// _Optional_. _True_, if the giveaway was canceled because the payment for it was refunded
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaywinners)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub was_refunded: bool,
    /// _Optional_. Description of an additional giveaway prize
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giveawaywinners)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prize_description: Option<String>,
}
/// This object describes a message that was deleted or is otherwise inaccessible to the bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inaccessiblemessage)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InaccessibleMessage {
    /// Chat the message belonged to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inaccessiblemessage)
    pub chat: crate::Chat,
    /// Unique message identifier inside the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inaccessiblemessage)
    pub message_id: i64,
    /// Always 0. The field can be used to differentiate regular and inaccessible messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inaccessiblemessage)
    pub date: crate::UnixTime,
}
/// This object represents one button of an inline keyboard. Exactly one of the fields other than _text_, _`icon_custom_emoji_id`_, and _style_ must be used to specify the type of the button.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineKeyboardButton {
    /// Label text on the button
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    pub text: String,
    /// _Optional_. Unique identifier of the custom emoji shown before the text of the button. Can only be used by bots that purchased additional usernames on [Fragment](https://fragment.com) or in the messages directly sent by the bot to private, group and supergroup chats if the owner of the bot has a Telegram Premium subscription.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
    /// _Optional_. Style of the button. Must be one of “danger” (red), “success” (green) or “primary” (blue). If omitted, then an app-specific style is used.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<crate::InlineKeyboardButtonStyle>,
    /// _Optional_. HTTP or tg:// URL to be opened when the button is pressed. Links `tg://user?id=<user_id>` can be used to mention a user by their identifier without using a username, if this is allowed by their privacy settings.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// _Optional_. Data to be sent in a [callback query](https://core.telegram.org/bots/api#callbackquery) to the bot when the button is pressed, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_data: Option<String>,
    /// _Optional_. Description of the [Web App](https://core.telegram.org/bots/webapps) that will be launched when the user presses the button. The Web App will be able to send an arbitrary message on behalf of the user using the method [answerWebAppQuery](https://core.telegram.org/bots/api#answerwebappquery). Available only in private chats between a user and the bot. Not supported for messages sent on behalf of a business account and ephemeral messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app: Option<crate::WebAppInfo>,
    /// _Optional_. An HTTPS URL used to automatically authorize the user. Can be used as a replacement for the [Telegram Login Widget](https://core.telegram.org/widgets/login). Not supported for ephemeral messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login_url: Option<crate::LoginUrl>,
    /// _Optional_. If set, pressing the button will prompt the user to select one of their chats, open that chat and insert the bot's username and the specified inline query in the input field. May be empty, in which case just the bot's username will be inserted. Not supported for messages sent in channel direct messages chats and on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query: Option<String>,
    /// _Optional_. If set, pressing the button will insert the bot's username and the specified inline query in the current chat's input field. May be empty, in which case only the bot's username will be inserted.
    ///
    /// This offers a quick way for the user to open your bot in inline mode in the same chat - good for selecting something from multiple options. Not supported in channels and for messages sent in channel direct messages chats and on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query_current_chat: Option<String>,
    /// _Optional_. If set, pressing the button will prompt the user to select one of their chats of the specified type, open that chat and insert the bot's username and the specified inline query in the input field. Not supported for messages sent in channel direct messages chats and on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query_chosen_chat: Option<crate::SwitchInlineQueryChosenChat>,
    /// _Optional_. Description of the button that copies the specified text to the clipboard
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_text: Option<crate::CopyTextButton>,
    /// _Optional_. Description of the game that will be launched when the user presses the button.
    ///
    /// **NOTE:** This type of button **must** always be the first button in the first row.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_game: Option<crate::CallbackGame>,
    /// _Optional_. Specify _True_ to send a [Pay button](https://core.telegram.org/bots/api#payments). Substrings “⭐” and “XTR” in the button's text will be replaced with a Telegram Star icon.
    ///
    /// **NOTE:** This type of button **must** always be the first button in the first row and can only be used in invoice messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pay: Option<bool>,
    /// _Optional_. If set, then the button is disabled and does nothing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled: Option<crate::DisabledButton>,
}
impl InlineKeyboardButton {
    /// This object represents one button of an inline keyboard. Exactly one of the fields other than _text_, _`icon_custom_emoji_id`_, and _style_ must be used to specify the type of the button.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            icon_custom_emoji_id: None,
            style: None,
            url: None,
            callback_data: None,
            web_app: None,
            login_url: None,
            switch_inline_query: None,
            switch_inline_query_current_chat: None,
            switch_inline_query_chosen_chat: None,
            copy_text: None,
            callback_game: None,
            pay: None,
            disabled: None,
        }
    }
    /// Label text on the button
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[must_use]
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = value.into();
        self
    }
    /// _Optional_. Unique identifier of the custom emoji shown before the text of the button. Can only be used by bots that purchased additional usernames on [Fragment](https://fragment.com) or in the messages directly sent by the bot to private, group and supergroup chats if the owner of the bot has a Telegram Premium subscription.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[must_use]
    pub fn icon_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.icon_custom_emoji_id = Some(value.into());
        self
    }
    /// _Optional_. Style of the button. Must be one of “danger” (red), “success” (green) or “primary” (blue). If omitted, then an app-specific style is used.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[must_use]
    pub fn style(mut self, value: impl Into<crate::InlineKeyboardButtonStyle>) -> Self {
        self.style = Some(value.into());
        self
    }
    /// _Optional_. HTTP or tg:// URL to be opened when the button is pressed. Links `tg://user?id=<user_id>` can be used to mention a user by their identifier without using a username, if this is allowed by their privacy settings.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }
    /// _Optional_. Data to be sent in a [callback query](https://core.telegram.org/bots/api#callbackquery) to the bot when the button is pressed, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[must_use]
    pub fn callback_data(mut self, value: impl Into<String>) -> Self {
        self.callback_data = Some(value.into());
        self
    }
    /// _Optional_. Description of the [Web App](https://core.telegram.org/bots/webapps) that will be launched when the user presses the button. The Web App will be able to send an arbitrary message on behalf of the user using the method [answerWebAppQuery](https://core.telegram.org/bots/api#answerwebappquery). Available only in private chats between a user and the bot. Not supported for messages sent on behalf of a business account and ephemeral messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[must_use]
    pub fn web_app(mut self, value: impl Into<crate::WebAppInfo>) -> Self {
        self.web_app = Some(value.into());
        self
    }
    /// _Optional_. An HTTPS URL used to automatically authorize the user. Can be used as a replacement for the [Telegram Login Widget](https://core.telegram.org/widgets/login). Not supported for ephemeral messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[must_use]
    pub fn login_url(mut self, value: impl Into<crate::LoginUrl>) -> Self {
        self.login_url = Some(value.into());
        self
    }
    /// _Optional_. If set, pressing the button will prompt the user to select one of their chats, open that chat and insert the bot's username and the specified inline query in the input field. May be empty, in which case just the bot's username will be inserted. Not supported for messages sent in channel direct messages chats and on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[must_use]
    pub fn switch_inline_query(mut self, value: impl Into<String>) -> Self {
        self.switch_inline_query = Some(value.into());
        self
    }
    /// _Optional_. If set, pressing the button will insert the bot's username and the specified inline query in the current chat's input field. May be empty, in which case only the bot's username will be inserted.
    ///
    /// This offers a quick way for the user to open your bot in inline mode in the same chat - good for selecting something from multiple options. Not supported in channels and for messages sent in channel direct messages chats and on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[must_use]
    pub fn switch_inline_query_current_chat(mut self, value: impl Into<String>) -> Self {
        self.switch_inline_query_current_chat = Some(value.into());
        self
    }
    /// _Optional_. If set, pressing the button will prompt the user to select one of their chats of the specified type, open that chat and insert the bot's username and the specified inline query in the input field. Not supported for messages sent in channel direct messages chats and on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[must_use]
    pub fn switch_inline_query_chosen_chat(
        mut self,
        value: impl Into<crate::SwitchInlineQueryChosenChat>,
    ) -> Self {
        self.switch_inline_query_chosen_chat = Some(value.into());
        self
    }
    /// _Optional_. Description of the button that copies the specified text to the clipboard
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[must_use]
    pub fn copy_text(mut self, value: impl Into<crate::CopyTextButton>) -> Self {
        self.copy_text = Some(value.into());
        self
    }
    /// _Optional_. Description of the game that will be launched when the user presses the button.
    ///
    /// **NOTE:** This type of button **must** always be the first button in the first row.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[must_use]
    pub fn callback_game(mut self, value: impl Into<crate::CallbackGame>) -> Self {
        self.callback_game = Some(value.into());
        self
    }
    /// _Optional_. Specify _True_ to send a [Pay button](https://core.telegram.org/bots/api#payments). Substrings “⭐” and “XTR” in the button's text will be replaced with a Telegram Star icon.
    ///
    /// **NOTE:** This type of button **must** always be the first button in the first row and can only be used in invoice messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[must_use]
    pub fn pay(mut self, value: impl Into<bool>) -> Self {
        self.pay = Some(value.into());
        self
    }
    /// _Optional_. If set, then the button is disabled and does nothing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
    #[must_use]
    pub fn disabled(mut self, value: impl Into<crate::DisabledButton>) -> Self {
        self.disabled = Some(value.into());
        self
    }
}
/// _Optional_. Style of the button. Must be one of “danger” (red), “success” (green) or “primary” (blue). If omitted, then an app-specific style is used.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardbutton)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InlineKeyboardButtonStyle {
    Danger,
    Primary,
    Success,
    Unknown(String),
}
impl AsRef<str> for InlineKeyboardButtonStyle {
    fn as_ref(&self) -> &str {
        match self {
            Self::Danger => "danger",
            Self::Primary => "primary",
            Self::Success => "success",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for InlineKeyboardButtonStyle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for InlineKeyboardButtonStyle {
    fn from(value: &str) -> Self {
        match value {
            "danger" => Self::Danger,
            "primary" => Self::Primary,
            "success" => Self::Success,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for InlineKeyboardButtonStyle {
    fn from(value: String) -> Self {
        match value.as_str() {
            "danger" => Self::Danger,
            "primary" => Self::Primary,
            "success" => Self::Success,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for InlineKeyboardButtonStyle {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for InlineKeyboardButtonStyle {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for InlineKeyboardButtonStyle {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// This object represents an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) that appears right next to the message it belongs to.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardmarkup)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InlineKeyboardMarkup {
    /// Array of button rows, each represented by an Array of [InlineKeyboardButton](https://core.telegram.org/bots/api#inlinekeyboardbutton) objects
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardmarkup)
    #[serde(default)]
    pub inline_keyboard: Vec<Vec<crate::InlineKeyboardButton>>,
    /// _Optional_. Pass _True_ if the reply interface must be shown to the user, as if they had manually selected the bot's message and tapped 'Reply'. The value of the field can't be changed when the inline keyboard is edited.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardmarkup)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub force_reply: Option<bool>,
}
impl InlineKeyboardMarkup {
    /// This object represents an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) that appears right next to the message it belongs to.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardmarkup)
    #[must_use]
    pub fn new(
        inline_keyboard: impl IntoIterator<
            Item = impl IntoIterator<Item = impl Into<crate::InlineKeyboardButton>>,
        >,
    ) -> Self {
        Self {
            inline_keyboard: inline_keyboard
                .into_iter()
                .map(|item| item.into_iter().map(Into::into).collect())
                .collect(),
            force_reply: None,
        }
    }
    /// Array of button rows, each represented by an Array of [InlineKeyboardButton](https://core.telegram.org/bots/api#inlinekeyboardbutton) objects
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardmarkup)
    #[must_use]
    pub fn inline_keyboard(
        mut self,
        value: impl IntoIterator<
            Item = impl IntoIterator<Item = impl Into<crate::InlineKeyboardButton>>,
        >,
    ) -> Self {
        self.inline_keyboard = value
            .into_iter()
            .map(|item| item.into_iter().map(Into::into).collect())
            .collect();
        self
    }
    /// _Optional_. Pass _True_ if the reply interface must be shown to the user, as if they had manually selected the bot's message and tapped 'Reply'. The value of the field can't be changed when the inline keyboard is edited.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inlinekeyboardmarkup)
    #[must_use]
    pub fn force_reply(mut self, value: impl Into<bool>) -> Self {
        self.force_reply = Some(value.into());
        self
    }
}
/// Describes a checklist to create.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklist)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputChecklist {
    /// Title of the checklist; 1-255 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklist)
    pub title: String,
    /// _Optional_. Mode for parsing entities in the title. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklist)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the title, which can be specified instead of `parse_mode`. Currently, only _bold_, _italic_, _underline_, _strikethrough_, _spoiler_, _`custom_emoji`_, and _`date_time`_ entities are allowed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklist)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_entities: Option<Vec<crate::MessageEntity>>,
    /// List of 1-30 tasks in the checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklist)
    pub tasks: Vec<crate::InputChecklistTask>,
    /// _Optional_. Pass _True_ if other users can add tasks to the checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklist)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub others_can_add_tasks: Option<bool>,
    /// _Optional_. Pass _True_ if other users can mark tasks as done or not done in the checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklist)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub others_can_mark_tasks_as_done: Option<bool>,
}
impl InputChecklist {
    /// Describes a checklist to create.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklist)
    #[must_use]
    pub fn new(
        title: impl Into<crate::FormattedText>,
        tasks: impl IntoIterator<Item = impl Into<crate::InputChecklistTask>>,
    ) -> Self {
        let (title, parse_mode, title_entities) = title.into().into_parts();
        Self {
            title,
            parse_mode,
            title_entities,
            tasks: tasks.into_iter().map(Into::into).collect(),
            others_can_add_tasks: None,
            others_can_mark_tasks_as_done: None,
        }
    }
    /// Title of the checklist; 1-255 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklist)
    #[must_use]
    pub fn title(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.title = text;
        self.parse_mode = parse_mode;
        self.title_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the title. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklist)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the title, which can be specified instead of `parse_mode`. Currently, only _bold_, _italic_, _underline_, _strikethrough_, _spoiler_, _`custom_emoji`_, and _`date_time`_ entities are allowed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklist)
    #[must_use]
    pub fn title_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.title_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// List of 1-30 tasks in the checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklist)
    #[must_use]
    pub fn tasks(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::InputChecklistTask>>,
    ) -> Self {
        self.tasks = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Pass _True_ if other users can add tasks to the checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklist)
    #[must_use]
    pub fn others_can_add_tasks(mut self, value: impl Into<bool>) -> Self {
        self.others_can_add_tasks = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if other users can mark tasks as done or not done in the checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklist)
    #[must_use]
    pub fn others_can_mark_tasks_as_done(mut self, value: impl Into<bool>) -> Self {
        self.others_can_mark_tasks_as_done = Some(value.into());
        self
    }
}
/// Describes a task to add to a checklist.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklisttask)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputChecklistTask {
    /// Unique identifier of the task; must be positive and unique among all task identifiers currently present in the checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklisttask)
    pub id: i64,
    /// Text of the task; 1-100 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklisttask)
    pub text: String,
    /// _Optional_. Mode for parsing entities in the text. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklisttask)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the text, which can be specified instead of `parse_mode`. Currently, only _bold_, _italic_, _underline_, _strikethrough_, _spoiler_, _`custom_emoji`_, and _`date_time`_ entities are allowed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklisttask)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_entities: Option<Vec<crate::MessageEntity>>,
}
impl InputChecklistTask {
    /// Describes a task to add to a checklist.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklisttask)
    #[must_use]
    pub fn new(id: impl Into<i64>, text: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, text_entities) = text.into().into_parts();
        Self {
            id: id.into(),
            text,
            parse_mode,
            text_entities,
        }
    }
    /// Unique identifier of the task; must be positive and unique among all task identifiers currently present in the checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklisttask)
    #[must_use]
    pub fn id(mut self, value: impl Into<i64>) -> Self {
        self.id = value.into();
        self
    }
    /// Text of the task; 1-100 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklisttask)
    #[must_use]
    pub fn text(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.text = text;
        self.parse_mode = parse_mode;
        self.text_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the text. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklisttask)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the text, which can be specified instead of `parse_mode`. Currently, only _bold_, _italic_, _underline_, _strikethrough_, _spoiler_, _`custom_emoji`_, and _`date_time`_ entities are allowed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputchecklisttask)
    #[must_use]
    pub fn text_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.text_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
}
/// This object represents the content of a media message to be sent. It should be one of
///
/// - [InputMediaAnimation](https://core.telegram.org/bots/api#inputmediaanimation)
///  - [InputMediaAudio](https://core.telegram.org/bots/api#inputmediaaudio)
///  - [InputMediaDocument](https://core.telegram.org/bots/api#inputmediadocument)
///  - [InputMediaLivePhoto](https://core.telegram.org/bots/api#inputmedialivephoto)
///  - [InputMediaPhoto](https://core.telegram.org/bots/api#inputmediaphoto)
///  - [InputMediaVideo](https://core.telegram.org/bots/api#inputmediavideo)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedia)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum InputMedia {
    /// Represents an animation file (GIF or H.264/MPEG-4 AVC video without sound) to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    Animation(Box<crate::InputMediaAnimation>),
    /// Represents an audio file to be treated as music to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    Audio(Box<crate::InputMediaAudio>),
    /// Represents a general file to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
    Document(Box<crate::InputMediaDocument>),
    /// Represents a live photo to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    LivePhoto(Box<crate::InputMediaLivePhoto>),
    /// Represents a photo to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    Photo(Box<crate::InputMediaPhoto>),
    /// Represents a video to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    Video(Box<crate::InputMediaVideo>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for InputMedia {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl InputMedia {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("animation") => serde_json::from_value(value).map(Self::Animation),
            Some("audio") => serde_json::from_value(value).map(Self::Audio),
            Some("document") => serde_json::from_value(value).map(Self::Document),
            Some("live_photo") => serde_json::from_value(value).map(Self::LivePhoto),
            Some("photo") => serde_json::from_value(value).map(Self::Photo),
            Some("video") => serde_json::from_value(value).map(Self::Video),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::InputMediaAnimation> for InputMedia {
    fn from(value: crate::InputMediaAnimation) -> Self {
        Self::Animation(Box::new(value))
    }
}
impl From<crate::InputMediaAudio> for InputMedia {
    fn from(value: crate::InputMediaAudio) -> Self {
        Self::Audio(Box::new(value))
    }
}
impl From<crate::InputMediaDocument> for InputMedia {
    fn from(value: crate::InputMediaDocument) -> Self {
        Self::Document(Box::new(value))
    }
}
impl From<crate::InputMediaLivePhoto> for InputMedia {
    fn from(value: crate::InputMediaLivePhoto) -> Self {
        Self::LivePhoto(Box::new(value))
    }
}
impl From<crate::InputMediaPhoto> for InputMedia {
    fn from(value: crate::InputMediaPhoto) -> Self {
        Self::Photo(Box::new(value))
    }
}
impl From<crate::InputMediaVideo> for InputMedia {
    fn from(value: crate::InputMediaVideo) -> Self {
        Self::Video(Box::new(value))
    }
}
/// Represents an animation file (GIF or H.264/MPEG-4 AVC video without sound) to be sent.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputMediaAnimation {
    /// Type of the media, must be _animation_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[serde(rename = "type")]
    pub kind: String,
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    pub media: crate::InputFile,
    /// _Optional_. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported server-side. The thumbnail should be in JPEG format and less than 200 `kB` in size. A thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using multipart/form-data. Thumbnails can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the thumbnail was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::InputFile>,
    /// _Optional_. Caption of the animation to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the animation caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// _Optional_. Animation width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// _Optional_. Animation height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// _Optional_. Animation duration in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// _Optional_. Pass _True_ if the animation needs to be covered with a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
}
impl InputMediaAnimation {
    /// Represents an animation file (GIF or H.264/MPEG-4 AVC video without sound) to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[must_use]
    pub fn new(media: impl Into<crate::InputFile>) -> Self {
        Self {
            kind: ("animation").into(),
            media: media.into(),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            width: None,
            height: None,
            duration: None,
            has_spoiler: None,
        }
    }
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[must_use]
    pub fn media(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.media = value.into();
        self
    }
    /// _Optional_. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported server-side. The thumbnail should be in JPEG format and less than 200 `kB` in size. A thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using multipart/form-data. Thumbnails can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the thumbnail was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[must_use]
    pub fn thumbnail(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }
    /// _Optional_. Caption of the animation to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the animation caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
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
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[must_use]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.show_caption_above_media = Some(value.into());
        self
    }
    /// _Optional_. Animation width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[must_use]
    pub fn width(mut self, value: impl Into<i64>) -> Self {
        self.width = Some(value.into());
        self
    }
    /// _Optional_. Animation height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[must_use]
    pub fn height(mut self, value: impl Into<i64>) -> Self {
        self.height = Some(value.into());
        self
    }
    /// _Optional_. Animation duration in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[must_use]
    pub fn duration(mut self, value: impl Into<i64>) -> Self {
        self.duration = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the animation needs to be covered with a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    #[must_use]
    pub fn has_spoiler(mut self, value: impl Into<bool>) -> Self {
        self.has_spoiler = Some(value.into());
        self
    }
}
/// Represents an audio file to be treated as music to be sent.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputMediaAudio {
    /// Type of the media, must be _audio_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[serde(rename = "type")]
    pub kind: String,
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    pub media: crate::InputFile,
    /// _Optional_. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported server-side. The thumbnail should be in JPEG format and less than 200 `kB` in size. A thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using multipart/form-data. Thumbnails can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the thumbnail was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::InputFile>,
    /// _Optional_. Caption of the audio to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the audio caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Duration of the audio in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// _Optional_. Performer of the audio
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performer: Option<String>,
    /// _Optional_. Title of the audio
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}
impl InputMediaAudio {
    /// Represents an audio file to be treated as music to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[must_use]
    pub fn new(media: impl Into<crate::InputFile>) -> Self {
        Self {
            kind: ("audio").into(),
            media: media.into(),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            duration: None,
            performer: None,
            title: None,
        }
    }
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[must_use]
    pub fn media(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.media = value.into();
        self
    }
    /// _Optional_. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported server-side. The thumbnail should be in JPEG format and less than 200 `kB` in size. A thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using multipart/form-data. Thumbnails can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the thumbnail was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[must_use]
    pub fn thumbnail(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }
    /// _Optional_. Caption of the audio to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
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
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Duration of the audio in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[must_use]
    pub fn duration(mut self, value: impl Into<i64>) -> Self {
        self.duration = Some(value.into());
        self
    }
    /// _Optional_. Performer of the audio
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[must_use]
    pub fn performer(mut self, value: impl Into<String>) -> Self {
        self.performer = Some(value.into());
        self
    }
    /// _Optional_. Title of the audio
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }
}
/// Represents a general file to be sent.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputMediaDocument {
    /// Type of the media, must be _document_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
    #[serde(rename = "type")]
    pub kind: String,
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
    pub media: crate::InputFile,
    /// _Optional_. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported server-side. The thumbnail should be in JPEG format and less than 200 `kB` in size. A thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using multipart/form-data. Thumbnails can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the thumbnail was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::InputFile>,
    /// _Optional_. Caption of the document to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the document caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Disables automatic server-side content type detection for files uploaded using multipart/form-data. Always _True_, if the document is sent as part of an album.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disable_content_type_detection: Option<bool>,
}
impl InputMediaDocument {
    /// Represents a general file to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
    #[must_use]
    pub fn new(media: impl Into<crate::InputFile>) -> Self {
        Self {
            kind: ("document").into(),
            media: media.into(),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            disable_content_type_detection: None,
        }
    }
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
    #[must_use]
    pub fn media(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.media = value.into();
        self
    }
    /// _Optional_. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported server-side. The thumbnail should be in JPEG format and less than 200 `kB` in size. A thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using multipart/form-data. Thumbnails can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the thumbnail was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
    #[must_use]
    pub fn thumbnail(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }
    /// _Optional_. Caption of the document to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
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
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Disables automatic server-side content type detection for files uploaded using multipart/form-data. Always _True_, if the document is sent as part of an album.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
    #[must_use]
    pub fn disable_content_type_detection(mut self, value: impl Into<bool>) -> Self {
        self.disable_content_type_detection = Some(value.into());
        self
    }
}
/// Represents an HTTP link to be sent.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialink)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputMediaLink {
    /// Type of the media, must be _link_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialink)
    #[serde(rename = "type")]
    pub kind: String,
    /// HTTP URL of the link
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialink)
    pub url: String,
}
impl InputMediaLink {
    /// Represents an HTTP link to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialink)
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            kind: ("link").into(),
            url: url.into(),
        }
    }
    /// HTTP URL of the link
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialink)
    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = value.into();
        self
    }
}
/// Represents a live photo to be sent.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputMediaLivePhoto {
    /// Type of the media, must be _`live_photo`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    #[serde(rename = "type")]
    pub kind: String,
    /// Video of the live photo to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended) or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files). Sending live photos by a URL is currently unsupported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    pub media: crate::InputFile,
    /// The static photo to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended) or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files). Sending live photos by a URL is currently unsupported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    pub photo: crate::InputFile,
    /// _Optional_. Caption of the live photo to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the live photo caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// _Optional_. Pass _True_ if the live photo needs to be covered with a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
}
impl InputMediaLivePhoto {
    /// Represents a live photo to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    #[must_use]
    pub fn new(media: impl Into<crate::InputFile>, photo: impl Into<crate::InputFile>) -> Self {
        Self {
            kind: ("live_photo").into(),
            media: media.into(),
            photo: photo.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
        }
    }
    /// Video of the live photo to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended) or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files). Sending live photos by a URL is currently unsupported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    #[must_use]
    pub fn media(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.media = value.into();
        self
    }
    /// The static photo to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended) or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files). Sending live photos by a URL is currently unsupported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    #[must_use]
    pub fn photo(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.photo = value.into();
        self
    }
    /// _Optional_. Caption of the live photo to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.caption = Some(text);
        self.parse_mode = parse_mode;
        self.caption_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the live photo caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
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
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    #[must_use]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.show_caption_above_media = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the live photo needs to be covered with a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    #[must_use]
    pub fn has_spoiler(mut self, value: impl Into<bool>) -> Self {
        self.has_spoiler = Some(value.into());
        self
    }
}
/// Represents a location to be sent.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialocation)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputMediaLocation {
    /// Type of the media, must be _location_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialocation)
    #[serde(rename = "type")]
    pub kind: String,
    /// Latitude of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialocation)
    pub latitude: f64,
    /// Longitude of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialocation)
    pub longitude: f64,
    /// _Optional_. The radius of uncertainty for the location, measured in meters; 0-1500
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialocation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_accuracy: Option<f64>,
}
impl InputMediaLocation {
    /// Represents a location to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialocation)
    #[must_use]
    pub fn new(latitude: impl Into<f64>, longitude: impl Into<f64>) -> Self {
        Self {
            kind: ("location").into(),
            latitude: latitude.into(),
            longitude: longitude.into(),
            horizontal_accuracy: None,
        }
    }
    /// Latitude of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialocation)
    #[must_use]
    pub fn latitude(mut self, value: impl Into<f64>) -> Self {
        self.latitude = value.into();
        self
    }
    /// Longitude of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialocation)
    #[must_use]
    pub fn longitude(mut self, value: impl Into<f64>) -> Self {
        self.longitude = value.into();
        self
    }
    /// _Optional_. The radius of uncertainty for the location, measured in meters; 0-1500
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialocation)
    #[must_use]
    pub fn horizontal_accuracy(mut self, value: impl Into<f64>) -> Self {
        self.horizontal_accuracy = Some(value.into());
        self
    }
}
/// Represents a photo to be sent.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputMediaPhoto {
    /// Type of the media, must be _photo_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    #[serde(rename = "type")]
    pub kind: String,
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    pub media: crate::InputFile,
    /// _Optional_. Caption of the photo to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the photo caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// _Optional_. Pass _True_ if the photo needs to be covered with a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
}
impl InputMediaPhoto {
    /// Represents a photo to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    #[must_use]
    pub fn new(media: impl Into<crate::InputFile>) -> Self {
        Self {
            kind: ("photo").into(),
            media: media.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
        }
    }
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    #[must_use]
    pub fn media(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.media = value.into();
        self
    }
    /// _Optional_. Caption of the photo to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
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
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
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
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    #[must_use]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.show_caption_above_media = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the photo needs to be covered with a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    #[must_use]
    pub fn has_spoiler(mut self, value: impl Into<bool>) -> Self {
        self.has_spoiler = Some(value.into());
        self
    }
}
/// Represents a sticker file to be sent.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediasticker)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputMediaSticker {
    /// Type of the media, must be _sticker_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediasticker)
    #[serde(rename = "type")]
    pub kind: String,
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a .WEBP sticker from the Internet, or pass “attach://<`file_attach_name`>” to upload a new .WEBP, .TGS, or .WEBM sticker using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediasticker)
    pub media: crate::InputFile,
    /// _Optional_. Emoji associated with the sticker; only for just uploaded stickers
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediasticker)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
}
impl InputMediaSticker {
    /// Represents a sticker file to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediasticker)
    #[must_use]
    pub fn new(media: impl Into<crate::InputFile>) -> Self {
        Self {
            kind: ("sticker").into(),
            media: media.into(),
            emoji: None,
        }
    }
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a .WEBP sticker from the Internet, or pass “attach://<`file_attach_name`>” to upload a new .WEBP, .TGS, or .WEBM sticker using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediasticker)
    #[must_use]
    pub fn media(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.media = value.into();
        self
    }
    /// _Optional_. Emoji associated with the sticker; only for just uploaded stickers
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediasticker)
    #[must_use]
    pub fn emoji(mut self, value: impl Into<String>) -> Self {
        self.emoji = Some(value.into());
        self
    }
}
/// Represents a venue to be sent.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputMediaVenue {
    /// Type of the media, must be _venue_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    #[serde(rename = "type")]
    pub kind: String,
    /// Latitude of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    pub latitude: f64,
    /// Longitude of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    pub longitude: f64,
    /// Name of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    pub title: String,
    /// Address of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    pub address: String,
    /// _Optional_. Foursquare identifier of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_id: Option<String>,
    /// _Optional_. Foursquare type of the venue, if known. (For example, “`arts_entertainment`/default”, “`arts_entertainment`/aquarium” or “food/icecream”.)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_type: Option<String>,
    /// _Optional_. Google Places identifier of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_id: Option<String>,
    /// _Optional_. Google Places type of the venue. (See [supported types](https://developers.google.com/places/web-service/supported_types).)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_type: Option<String>,
}
impl InputMediaVenue {
    /// Represents a venue to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    #[must_use]
    pub fn new(
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self {
            kind: ("venue").into(),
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
    /// Latitude of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    #[must_use]
    pub fn latitude(mut self, value: impl Into<f64>) -> Self {
        self.latitude = value.into();
        self
    }
    /// Longitude of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    #[must_use]
    pub fn longitude(mut self, value: impl Into<f64>) -> Self {
        self.longitude = value.into();
        self
    }
    /// Name of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    #[must_use]
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = value.into();
        self
    }
    /// Address of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    #[must_use]
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = value.into();
        self
    }
    /// _Optional_. Foursquare identifier of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    #[must_use]
    pub fn foursquare_id(mut self, value: impl Into<String>) -> Self {
        self.foursquare_id = Some(value.into());
        self
    }
    /// _Optional_. Foursquare type of the venue, if known. (For example, “`arts_entertainment`/default”, “`arts_entertainment`/aquarium” or “food/icecream”.)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    #[must_use]
    pub fn foursquare_type(mut self, value: impl Into<String>) -> Self {
        self.foursquare_type = Some(value.into());
        self
    }
    /// _Optional_. Google Places identifier of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    #[must_use]
    pub fn google_place_id(mut self, value: impl Into<String>) -> Self {
        self.google_place_id = Some(value.into());
        self
    }
    /// _Optional_. Google Places type of the venue. (See [supported types](https://developers.google.com/places/web-service/supported_types).)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    #[must_use]
    pub fn google_place_type(mut self, value: impl Into<String>) -> Self {
        self.google_place_type = Some(value.into());
        self
    }
}
/// Represents a video to be sent.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputMediaVideo {
    /// Type of the media, must be _video_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[serde(rename = "type")]
    pub kind: String,
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    pub media: crate::InputFile,
    /// _Optional_. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported server-side. The thumbnail should be in JPEG format and less than 200 `kB` in size. A thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using multipart/form-data. Thumbnails can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the thumbnail was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::InputFile>,
    /// _Optional_. Cover for the video in the message. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<crate::InputFile>,
    /// _Optional_. Start timestamp for the video in the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_timestamp: Option<i64>,
    /// _Optional_. Caption of the video to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the video caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Pass _True_ if the caption must be shown above the message media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// _Optional_. Video width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// _Optional_. Video height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// _Optional_. Video duration in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// _Optional_. Pass _True_ if the uploaded video is suitable for streaming
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_streaming: Option<bool>,
    /// _Optional_. Pass _True_ if the video needs to be covered with a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
}
impl InputMediaVideo {
    /// Represents a video to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[must_use]
    pub fn new(media: impl Into<crate::InputFile>) -> Self {
        Self {
            kind: ("video").into(),
            media: media.into(),
            thumbnail: None,
            cover: None,
            start_timestamp: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            width: None,
            height: None,
            duration: None,
            supports_streaming: None,
            has_spoiler: None,
        }
    }
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[must_use]
    pub fn media(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.media = value.into();
        self
    }
    /// _Optional_. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported server-side. The thumbnail should be in JPEG format and less than 200 `kB` in size. A thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using multipart/form-data. Thumbnails can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the thumbnail was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[must_use]
    pub fn thumbnail(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }
    /// _Optional_. Cover for the video in the message. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[must_use]
    pub fn cover(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.cover = Some(value.into());
        self
    }
    /// _Optional_. Start timestamp for the video in the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[must_use]
    pub fn start_timestamp(mut self, value: impl Into<i64>) -> Self {
        self.start_timestamp = Some(value.into());
        self
    }
    /// _Optional_. Caption of the video to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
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
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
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
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[must_use]
    pub fn show_caption_above_media(mut self, value: impl Into<bool>) -> Self {
        self.show_caption_above_media = Some(value.into());
        self
    }
    /// _Optional_. Video width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[must_use]
    pub fn width(mut self, value: impl Into<i64>) -> Self {
        self.width = Some(value.into());
        self
    }
    /// _Optional_. Video height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[must_use]
    pub fn height(mut self, value: impl Into<i64>) -> Self {
        self.height = Some(value.into());
        self
    }
    /// _Optional_. Video duration in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[must_use]
    pub fn duration(mut self, value: impl Into<i64>) -> Self {
        self.duration = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the uploaded video is suitable for streaming
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[must_use]
    pub fn supports_streaming(mut self, value: impl Into<bool>) -> Self {
        self.supports_streaming = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the video needs to be covered with a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    #[must_use]
    pub fn has_spoiler(mut self, value: impl Into<bool>) -> Self {
        self.has_spoiler = Some(value.into());
        self
    }
}
/// Represents a voice message file to be sent.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavoicenote)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputMediaVoiceNote {
    /// Type of the media, must be _`voice_note`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavoicenote)
    #[serde(rename = "type")]
    pub kind: String,
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavoicenote)
    pub media: crate::InputFile,
    /// _Optional_. Caption of the voice message to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavoicenote)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. Mode for parsing entities in the voice message caption. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavoicenote)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_mode: Option<crate::ParseMode>,
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavoicenote)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Duration of the voice message in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavoicenote)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
}
impl InputMediaVoiceNote {
    /// Represents a voice message file to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavoicenote)
    #[must_use]
    pub fn new(media: impl Into<crate::InputFile>) -> Self {
        Self {
            kind: ("voice_note").into(),
            media: media.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            duration: None,
        }
    }
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavoicenote)
    #[must_use]
    pub fn media(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.media = value.into();
        self
    }
    /// _Optional_. Caption of the voice message to be sent, 0-1024 characters after entities parsing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavoicenote)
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
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavoicenote)
    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }
    /// _Optional_. List of special entities that appear in the caption, which can be specified instead of _`parse_mode`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavoicenote)
    #[must_use]
    pub fn caption_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.caption_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Duration of the voice message in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavoicenote)
    #[must_use]
    pub fn duration(mut self, value: impl Into<i64>) -> Self {
        self.duration = Some(value.into());
        self
    }
}
/// This object describes the paid media to be sent. Currently, it can be one of
///
/// - [InputPaidMediaLivePhoto](https://core.telegram.org/bots/api#inputpaidmedialivephoto)
///  - [InputPaidMediaPhoto](https://core.telegram.org/bots/api#inputpaidmediaphoto)
///  - [InputPaidMediaVideo](https://core.telegram.org/bots/api#inputpaidmediavideo)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmedia)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum InputPaidMedia {
    /// The paid media to send is a live photo.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmedialivephoto)
    LivePhoto(Box<crate::InputPaidMediaLivePhoto>),
    /// The paid media to send is a photo.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediaphoto)
    Photo(Box<crate::InputPaidMediaPhoto>),
    /// The paid media to send is a video.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    Video(Box<crate::InputPaidMediaVideo>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for InputPaidMedia {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl InputPaidMedia {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("live_photo") => serde_json::from_value(value).map(Self::LivePhoto),
            Some("photo") => serde_json::from_value(value).map(Self::Photo),
            Some("video") => serde_json::from_value(value).map(Self::Video),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::InputPaidMediaLivePhoto> for InputPaidMedia {
    fn from(value: crate::InputPaidMediaLivePhoto) -> Self {
        Self::LivePhoto(Box::new(value))
    }
}
impl From<crate::InputPaidMediaPhoto> for InputPaidMedia {
    fn from(value: crate::InputPaidMediaPhoto) -> Self {
        Self::Photo(Box::new(value))
    }
}
impl From<crate::InputPaidMediaVideo> for InputPaidMedia {
    fn from(value: crate::InputPaidMediaVideo) -> Self {
        Self::Video(Box::new(value))
    }
}
/// The paid media to send is a live photo.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmedialivephoto)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputPaidMediaLivePhoto {
    /// Type of the media, must be _`live_photo`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmedialivephoto)
    #[serde(rename = "type")]
    pub kind: String,
    /// Video of the live photo to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended) or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files). Sending live photos by a URL is currently unsupported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmedialivephoto)
    pub media: crate::InputFile,
    /// The static photo to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended) or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files). Sending live photos by a URL is currently unsupported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmedialivephoto)
    pub photo: crate::InputFile,
}
impl InputPaidMediaLivePhoto {
    /// The paid media to send is a live photo.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmedialivephoto)
    #[must_use]
    pub fn new(media: impl Into<crate::InputFile>, photo: impl Into<crate::InputFile>) -> Self {
        Self {
            kind: ("live_photo").into(),
            media: media.into(),
            photo: photo.into(),
        }
    }
    /// Video of the live photo to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended) or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files). Sending live photos by a URL is currently unsupported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmedialivephoto)
    #[must_use]
    pub fn media(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.media = value.into();
        self
    }
    /// The static photo to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended) or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files). Sending live photos by a URL is currently unsupported.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmedialivephoto)
    #[must_use]
    pub fn photo(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.photo = value.into();
        self
    }
}
/// The paid media to send is a photo.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediaphoto)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputPaidMediaPhoto {
    /// Type of the media, must be _photo_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediaphoto)
    #[serde(rename = "type")]
    pub kind: String,
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediaphoto)
    pub media: crate::InputFile,
}
impl InputPaidMediaPhoto {
    /// The paid media to send is a photo.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediaphoto)
    #[must_use]
    pub fn new(media: impl Into<crate::InputFile>) -> Self {
        Self {
            kind: ("photo").into(),
            media: media.into(),
        }
    }
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediaphoto)
    #[must_use]
    pub fn media(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.media = value.into();
        self
    }
}
/// The paid media to send is a video.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputPaidMediaVideo {
    /// Type of the media, must be _video_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[serde(rename = "type")]
    pub kind: String,
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    pub media: crate::InputFile,
    /// _Optional_. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported server-side. The thumbnail should be in JPEG format and less than 200 `kB` in size. A thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using multipart/form-data. Thumbnails can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the thumbnail was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::InputFile>,
    /// _Optional_. Cover for the video in the message. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<crate::InputFile>,
    /// _Optional_. Start timestamp for the video in the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_timestamp: Option<i64>,
    /// _Optional_. Video width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// _Optional_. Video height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// _Optional_. Video duration in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// _Optional_. Pass _True_ if the uploaded video is suitable for streaming
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_streaming: Option<bool>,
}
impl InputPaidMediaVideo {
    /// The paid media to send is a video.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[must_use]
    pub fn new(media: impl Into<crate::InputFile>) -> Self {
        Self {
            kind: ("video").into(),
            media: media.into(),
            thumbnail: None,
            cover: None,
            start_timestamp: None,
            width: None,
            height: None,
            duration: None,
            supports_streaming: None,
        }
    }
    /// File to send. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[must_use]
    pub fn media(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.media = value.into();
        self
    }
    /// _Optional_. Thumbnail of the file sent; can be ignored if thumbnail generation for the file is supported server-side. The thumbnail should be in JPEG format and less than 200 `kB` in size. A thumbnail's width and height should not exceed 320. Ignored if the file is not uploaded using multipart/form-data. Thumbnails can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the thumbnail was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[must_use]
    pub fn thumbnail(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }
    /// _Optional_. Cover for the video in the message. Pass a `file_id` to send a file that exists on the Telegram servers (recommended), pass an HTTP URL for Telegram to get a file from the Internet, or pass “attach://<`file_attach_name`>” to upload a new one using multipart/form-data under <`file_attach_name`> name. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[must_use]
    pub fn cover(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.cover = Some(value.into());
        self
    }
    /// _Optional_. Start timestamp for the video in the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[must_use]
    pub fn start_timestamp(mut self, value: impl Into<i64>) -> Self {
        self.start_timestamp = Some(value.into());
        self
    }
    /// _Optional_. Video width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[must_use]
    pub fn width(mut self, value: impl Into<i64>) -> Self {
        self.width = Some(value.into());
        self
    }
    /// _Optional_. Video height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[must_use]
    pub fn height(mut self, value: impl Into<i64>) -> Self {
        self.height = Some(value.into());
        self
    }
    /// _Optional_. Video duration in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[must_use]
    pub fn duration(mut self, value: impl Into<i64>) -> Self {
        self.duration = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the uploaded video is suitable for streaming
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpaidmediavideo)
    #[must_use]
    pub fn supports_streaming(mut self, value: impl Into<bool>) -> Self {
        self.supports_streaming = Some(value.into());
        self
    }
}
/// This object represents the content of a poll description or a quiz explanation to be sent. It should be one of
///
/// - [InputMediaAnimation](https://core.telegram.org/bots/api#inputmediaanimation)
///  - [InputMediaAudio](https://core.telegram.org/bots/api#inputmediaaudio)
///  - [InputMediaDocument](https://core.telegram.org/bots/api#inputmediadocument)
///  - [InputMediaLivePhoto](https://core.telegram.org/bots/api#inputmedialivephoto)
///  - [InputMediaLocation](https://core.telegram.org/bots/api#inputmedialocation)
///  - [InputMediaPhoto](https://core.telegram.org/bots/api#inputmediaphoto)
///  - [InputMediaVenue](https://core.telegram.org/bots/api#inputmediavenue)
///  - [InputMediaVideo](https://core.telegram.org/bots/api#inputmediavideo)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputpollmedia)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum InputPollMedia {
    /// Represents an animation file (GIF or H.264/MPEG-4 AVC video without sound) to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    InputMediaAnimation(Box<crate::InputMediaAnimation>),
    /// Represents an audio file to be treated as music to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaaudio)
    InputMediaAudio(Box<crate::InputMediaAudio>),
    /// Represents a general file to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediadocument)
    InputMediaDocument(Box<crate::InputMediaDocument>),
    /// Represents a live photo to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    InputMediaLivePhoto(Box<crate::InputMediaLivePhoto>),
    /// Represents a location to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialocation)
    InputMediaLocation(Box<crate::InputMediaLocation>),
    /// Represents a photo to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    InputMediaPhoto(Box<crate::InputMediaPhoto>),
    /// Represents a venue to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    InputMediaVenue(Box<crate::InputMediaVenue>),
    /// Represents a video to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    InputMediaVideo(Box<crate::InputMediaVideo>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for InputPollMedia {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl InputPollMedia {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("animation") => serde_json::from_value(value).map(Self::InputMediaAnimation),
            Some("audio") => serde_json::from_value(value).map(Self::InputMediaAudio),
            Some("document") => serde_json::from_value(value).map(Self::InputMediaDocument),
            Some("live_photo") => serde_json::from_value(value).map(Self::InputMediaLivePhoto),
            Some("location") => serde_json::from_value(value).map(Self::InputMediaLocation),
            Some("photo") => serde_json::from_value(value).map(Self::InputMediaPhoto),
            Some("venue") => serde_json::from_value(value).map(Self::InputMediaVenue),
            Some("video") => serde_json::from_value(value).map(Self::InputMediaVideo),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::InputMediaAnimation> for InputPollMedia {
    fn from(value: crate::InputMediaAnimation) -> Self {
        Self::InputMediaAnimation(Box::new(value))
    }
}
impl From<crate::InputMediaAudio> for InputPollMedia {
    fn from(value: crate::InputMediaAudio) -> Self {
        Self::InputMediaAudio(Box::new(value))
    }
}
impl From<crate::InputMediaDocument> for InputPollMedia {
    fn from(value: crate::InputMediaDocument) -> Self {
        Self::InputMediaDocument(Box::new(value))
    }
}
impl From<crate::InputMediaLivePhoto> for InputPollMedia {
    fn from(value: crate::InputMediaLivePhoto) -> Self {
        Self::InputMediaLivePhoto(Box::new(value))
    }
}
impl From<crate::InputMediaLocation> for InputPollMedia {
    fn from(value: crate::InputMediaLocation) -> Self {
        Self::InputMediaLocation(Box::new(value))
    }
}
impl From<crate::InputMediaPhoto> for InputPollMedia {
    fn from(value: crate::InputMediaPhoto) -> Self {
        Self::InputMediaPhoto(Box::new(value))
    }
}
impl From<crate::InputMediaVenue> for InputPollMedia {
    fn from(value: crate::InputMediaVenue) -> Self {
        Self::InputMediaVenue(Box::new(value))
    }
}
impl From<crate::InputMediaVideo> for InputPollMedia {
    fn from(value: crate::InputMediaVideo) -> Self {
        Self::InputMediaVideo(Box::new(value))
    }
}
/// This object contains information about one answer option in a poll to be sent.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputpolloption)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputPollOption {
    /// Option text, 1-100 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpolloption)
    pub text: String,
    /// _Optional_. Mode for parsing entities in the text. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details. Currently, only custom emoji entities are allowed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpolloption)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_parse_mode: Option<crate::ParseMode>,
    /// _Optional_. A JSON-serialized list of special entities that appear in the poll option text. It can be specified instead of _`text_parse_mode`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpolloption)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. Media added to the poll option
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpolloption)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<crate::InputPollOptionMedia>,
}
impl InputPollOption {
    /// This object contains information about one answer option in a poll to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpolloption)
    #[must_use]
    pub fn new(text: impl Into<crate::FormattedText>) -> Self {
        let (text, text_parse_mode, text_entities) = text.into().into_parts();
        Self {
            text,
            text_parse_mode,
            text_entities,
            media: None,
        }
    }
    /// Option text, 1-100 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpolloption)
    #[must_use]
    pub fn text(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.text = text;
        self.text_parse_mode = parse_mode;
        self.text_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the text. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details. Currently, only custom emoji entities are allowed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpolloption)
    #[must_use]
    pub fn text_parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.text_parse_mode = Some(value.into());
        self
    }
    /// _Optional_. A JSON-serialized list of special entities that appear in the poll option text. It can be specified instead of _`text_parse_mode`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpolloption)
    #[must_use]
    pub fn text_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.text_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Media added to the poll option
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputpolloption)
    #[must_use]
    pub fn media(mut self, value: impl Into<crate::InputPollOptionMedia>) -> Self {
        self.media = Some(value.into());
        self
    }
}
/// This object represents the content of a poll option to be sent. It should be one of
///
/// - [InputMediaAnimation](https://core.telegram.org/bots/api#inputmediaanimation)
///  - [InputMediaLink](https://core.telegram.org/bots/api#inputmedialink)
///  - [InputMediaLivePhoto](https://core.telegram.org/bots/api#inputmedialivephoto)
///  - [InputMediaLocation](https://core.telegram.org/bots/api#inputmedialocation)
///  - [InputMediaPhoto](https://core.telegram.org/bots/api#inputmediaphoto)
///  - [InputMediaSticker](https://core.telegram.org/bots/api#inputmediasticker)
///  - [InputMediaVenue](https://core.telegram.org/bots/api#inputmediavenue)
///  - [InputMediaVideo](https://core.telegram.org/bots/api#inputmediavideo)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputpolloptionmedia)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum InputPollOptionMedia {
    /// Represents an animation file (GIF or H.264/MPEG-4 AVC video without sound) to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaanimation)
    InputMediaAnimation(Box<crate::InputMediaAnimation>),
    /// Represents an HTTP link to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialink)
    InputMediaLink(Box<crate::InputMediaLink>),
    /// Represents a live photo to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialivephoto)
    InputMediaLivePhoto(Box<crate::InputMediaLivePhoto>),
    /// Represents a location to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmedialocation)
    InputMediaLocation(Box<crate::InputMediaLocation>),
    /// Represents a photo to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    InputMediaPhoto(Box<crate::InputMediaPhoto>),
    /// Represents a sticker file to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediasticker)
    InputMediaSticker(Box<crate::InputMediaSticker>),
    /// Represents a venue to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavenue)
    InputMediaVenue(Box<crate::InputMediaVenue>),
    /// Represents a video to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    InputMediaVideo(Box<crate::InputMediaVideo>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for InputPollOptionMedia {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl InputPollOptionMedia {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("animation") => serde_json::from_value(value).map(Self::InputMediaAnimation),
            Some("link") => serde_json::from_value(value).map(Self::InputMediaLink),
            Some("live_photo") => serde_json::from_value(value).map(Self::InputMediaLivePhoto),
            Some("location") => serde_json::from_value(value).map(Self::InputMediaLocation),
            Some("photo") => serde_json::from_value(value).map(Self::InputMediaPhoto),
            Some("sticker") => serde_json::from_value(value).map(Self::InputMediaSticker),
            Some("venue") => serde_json::from_value(value).map(Self::InputMediaVenue),
            Some("video") => serde_json::from_value(value).map(Self::InputMediaVideo),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::InputMediaAnimation> for InputPollOptionMedia {
    fn from(value: crate::InputMediaAnimation) -> Self {
        Self::InputMediaAnimation(Box::new(value))
    }
}
impl From<crate::InputMediaLink> for InputPollOptionMedia {
    fn from(value: crate::InputMediaLink) -> Self {
        Self::InputMediaLink(Box::new(value))
    }
}
impl From<crate::InputMediaLivePhoto> for InputPollOptionMedia {
    fn from(value: crate::InputMediaLivePhoto) -> Self {
        Self::InputMediaLivePhoto(Box::new(value))
    }
}
impl From<crate::InputMediaLocation> for InputPollOptionMedia {
    fn from(value: crate::InputMediaLocation) -> Self {
        Self::InputMediaLocation(Box::new(value))
    }
}
impl From<crate::InputMediaPhoto> for InputPollOptionMedia {
    fn from(value: crate::InputMediaPhoto) -> Self {
        Self::InputMediaPhoto(Box::new(value))
    }
}
impl From<crate::InputMediaSticker> for InputPollOptionMedia {
    fn from(value: crate::InputMediaSticker) -> Self {
        Self::InputMediaSticker(Box::new(value))
    }
}
impl From<crate::InputMediaVenue> for InputPollOptionMedia {
    fn from(value: crate::InputMediaVenue) -> Self {
        Self::InputMediaVenue(Box::new(value))
    }
}
impl From<crate::InputMediaVideo> for InputPollOptionMedia {
    fn from(value: crate::InputMediaVideo) -> Self {
        Self::InputMediaVideo(Box::new(value))
    }
}
/// This object describes a profile photo to set. Currently, it can be one of
///
/// - [InputProfilePhotoStatic](https://core.telegram.org/bots/api#inputprofilephotostatic)
///  - [InputProfilePhotoAnimated](https://core.telegram.org/bots/api#inputprofilephotoanimated)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputprofilephoto)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum InputProfilePhoto {
    /// A static profile photo in the .JPG format.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputprofilephotostatic)
    Static(Box<crate::InputProfilePhotoStatic>),
    /// An animated profile photo in the MPEG4 format.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputprofilephotoanimated)
    Animated(Box<crate::InputProfilePhotoAnimated>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for InputProfilePhoto {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl InputProfilePhoto {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("animated") => serde_json::from_value(value).map(Self::Animated),
            Some("static") => serde_json::from_value(value).map(Self::Static),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::InputProfilePhotoStatic> for InputProfilePhoto {
    fn from(value: crate::InputProfilePhotoStatic) -> Self {
        Self::Static(Box::new(value))
    }
}
impl From<crate::InputProfilePhotoAnimated> for InputProfilePhoto {
    fn from(value: crate::InputProfilePhotoAnimated) -> Self {
        Self::Animated(Box::new(value))
    }
}
/// An animated profile photo in the MPEG4 format.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputprofilephotoanimated)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputProfilePhotoAnimated {
    /// Type of the profile photo, must be _animated_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputprofilephotoanimated)
    #[serde(rename = "type")]
    pub kind: String,
    /// The animated profile photo. Profile photos can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the photo was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputprofilephotoanimated)
    pub animation: crate::InputFile,
    /// _Optional_. Timestamp in seconds of the frame that will be used as the static profile photo. Defaults to 0.0.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputprofilephotoanimated)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main_frame_timestamp: Option<f64>,
}
impl InputProfilePhotoAnimated {
    /// An animated profile photo in the MPEG4 format.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputprofilephotoanimated)
    #[must_use]
    pub fn new(animation: impl Into<crate::InputFile>) -> Self {
        Self {
            kind: ("animated").into(),
            animation: animation.into(),
            main_frame_timestamp: None,
        }
    }
    /// The animated profile photo. Profile photos can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the photo was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputprofilephotoanimated)
    #[must_use]
    pub fn animation(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.animation = value.into();
        self
    }
    /// _Optional_. Timestamp in seconds of the frame that will be used as the static profile photo. Defaults to 0.0.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputprofilephotoanimated)
    #[must_use]
    pub fn main_frame_timestamp(mut self, value: impl Into<f64>) -> Self {
        self.main_frame_timestamp = Some(value.into());
        self
    }
}
/// A static profile photo in the .JPG format.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputprofilephotostatic)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputProfilePhotoStatic {
    /// Type of the profile photo, must be _static_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputprofilephotostatic)
    #[serde(rename = "type")]
    pub kind: String,
    /// The static profile photo. Profile photos can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the photo was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputprofilephotostatic)
    pub photo: crate::InputFile,
}
impl InputProfilePhotoStatic {
    /// A static profile photo in the .JPG format.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputprofilephotostatic)
    #[must_use]
    pub fn new(photo: impl Into<crate::InputFile>) -> Self {
        Self {
            kind: ("static").into(),
            photo: photo.into(),
        }
    }
    /// The static profile photo. Profile photos can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the photo was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputprofilephotostatic)
    #[must_use]
    pub fn photo(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.photo = value.into();
        self
    }
}
/// This object describes the content of a story to post. Currently, it can be one of
///
/// - [InputStoryContentPhoto](https://core.telegram.org/bots/api#inputstorycontentphoto)
///  - [InputStoryContentVideo](https://core.telegram.org/bots/api#inputstorycontentvideo)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontent)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum InputStoryContent {
    /// Describes a photo to post as a story.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentphoto)
    Photo(Box<crate::InputStoryContentPhoto>),
    /// Describes a video to post as a story.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentvideo)
    Video(Box<crate::InputStoryContentVideo>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for InputStoryContent {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl InputStoryContent {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("photo") => serde_json::from_value(value).map(Self::Photo),
            Some("video") => serde_json::from_value(value).map(Self::Video),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::InputStoryContentPhoto> for InputStoryContent {
    fn from(value: crate::InputStoryContentPhoto) -> Self {
        Self::Photo(Box::new(value))
    }
}
impl From<crate::InputStoryContentVideo> for InputStoryContent {
    fn from(value: crate::InputStoryContentVideo) -> Self {
        Self::Video(Box::new(value))
    }
}
/// Describes a photo to post as a story.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentphoto)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputStoryContentPhoto {
    /// Type of the content, must be _photo_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentphoto)
    #[serde(rename = "type")]
    pub kind: String,
    /// The photo to post as a story. The photo must be of the size 1080x1920 and must not exceed 10 MB. The photo can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the photo was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentphoto)
    pub photo: crate::InputFile,
}
impl InputStoryContentPhoto {
    /// Describes a photo to post as a story.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentphoto)
    #[must_use]
    pub fn new(photo: impl Into<crate::InputFile>) -> Self {
        Self {
            kind: ("photo").into(),
            photo: photo.into(),
        }
    }
    /// The photo to post as a story. The photo must be of the size 1080x1920 and must not exceed 10 MB. The photo can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the photo was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentphoto)
    #[must_use]
    pub fn photo(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.photo = value.into();
        self
    }
}
/// Describes a video to post as a story.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentvideo)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputStoryContentVideo {
    /// Type of the content, must be _video_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentvideo)
    #[serde(rename = "type")]
    pub kind: String,
    /// The video to post as a story. The video must be of the size 720x1280, streamable, encoded with H.265 codec, with key frames added each second in the MPEG4 format, and must not exceed 30 MB. The video can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the video was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentvideo)
    pub video: crate::InputFile,
    /// _Optional_. Precise duration of the video in seconds; 0-60
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    /// _Optional_. Timestamp in seconds of the frame that will be used as the static cover for the story. Defaults to 0.0.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_frame_timestamp: Option<f64>,
    /// _Optional_. Pass _True_ if the video has no sound
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_animation: Option<bool>,
}
impl InputStoryContentVideo {
    /// Describes a video to post as a story.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentvideo)
    #[must_use]
    pub fn new(video: impl Into<crate::InputFile>) -> Self {
        Self {
            kind: ("video").into(),
            video: video.into(),
            duration: None,
            cover_frame_timestamp: None,
            is_animation: None,
        }
    }
    /// The video to post as a story. The video must be of the size 720x1280, streamable, encoded with H.265 codec, with key frames added each second in the MPEG4 format, and must not exceed 30 MB. The video can't be reused and can only be uploaded as a new file, so you can pass “attach://<`file_attach_name`>” if the video was uploaded using multipart/form-data under <`file_attach_name`>. [More information on Sending Files »](https://core.telegram.org/bots/api#sending-files)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentvideo)
    #[must_use]
    pub fn video(mut self, value: impl Into<crate::InputFile>) -> Self {
        self.video = value.into();
        self
    }
    /// _Optional_. Precise duration of the video in seconds; 0-60
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentvideo)
    #[must_use]
    pub fn duration(mut self, value: impl Into<f64>) -> Self {
        self.duration = Some(value.into());
        self
    }
    /// _Optional_. Timestamp in seconds of the frame that will be used as the static cover for the story. Defaults to 0.0.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentvideo)
    #[must_use]
    pub fn cover_frame_timestamp(mut self, value: impl Into<f64>) -> Self {
        self.cover_frame_timestamp = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the video has no sound
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputstorycontentvideo)
    #[must_use]
    pub fn is_animation(mut self, value: impl Into<bool>) -> Self {
        self.is_animation = Some(value.into());
        self
    }
}
/// This object represents one button of the reply keyboard. At most one of the fields other than _text_, _`icon_custom_emoji_id`_, and _style_ must be used to specify the type of the button. For simple text buttons, _String_ can be used instead of this object to specify the button text.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct KeyboardButton {
    /// Text of the button. If none of the fields other than _text_, _`icon_custom_emoji_id`_, and _style_ are used, it will be sent as a message when the button is pressed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    pub text: String,
    /// _Optional_. Unique identifier of the custom emoji shown before the text of the button. Can only be used by bots that purchased additional usernames on [Fragment](https://fragment.com) or in the messages directly sent by the bot to private, group and supergroup chats if the owner of the bot has a Telegram Premium subscription.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
    /// _Optional_. Style of the button. Must be one of “danger” (red), “success” (green) or “primary” (blue). If omitted, then an app-specific style is used.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<crate::InlineKeyboardButtonStyle>,
    /// _Optional_. If specified, pressing the button will open a list of suitable users. Identifiers of selected users will be sent to the bot in a “`users_shared`” service message. Available in private chats only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_users: Option<crate::KeyboardButtonRequestUsers>,
    /// _Optional_. If specified, pressing the button will open a list of suitable chats. Tapping on a chat will send its identifier to the bot in a “`chat_shared`” service message. Available in private chats only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_chat: Option<crate::KeyboardButtonRequestChat>,
    /// _Optional_. If specified, pressing the button will ask the user to create and share a bot that will be managed by the current bot. Available for bots that enabled management of other bots in the [@BotFather](https://t.me/BotFather) Mini App or using the parameter _`can_manage_bots`_ of the method [setMySettings](https://core.telegram.org/bots/api#setmysettings). Available in private chats only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_managed_bot: Option<crate::KeyboardButtonRequestManagedBot>,
    /// _Optional_. If _True_, the user's phone number will be sent as a contact when the button is pressed. Available in private chats only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_contact: Option<bool>,
    /// _Optional_. If _True_, the user's current location will be sent when the button is pressed. Available in private chats only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_location: Option<bool>,
    /// _Optional_. If specified, the user will be asked to create a poll and send it to the bot when the button is pressed. Available in private chats only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_poll: Option<crate::KeyboardButtonPollType>,
    /// _Optional_. If specified, the described [Web App](https://core.telegram.org/bots/webapps) will be launched when the button is pressed. The Web App will be able to send a “`web_app_data`” service message. Available in private chats only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app: Option<crate::WebAppInfo>,
}
impl KeyboardButton {
    /// This object represents one button of the reply keyboard. At most one of the fields other than _text_, _`icon_custom_emoji_id`_, and _style_ must be used to specify the type of the button. For simple text buttons, _String_ can be used instead of this object to specify the button text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            icon_custom_emoji_id: None,
            style: None,
            request_users: None,
            request_chat: None,
            request_managed_bot: None,
            request_contact: None,
            request_location: None,
            request_poll: None,
            web_app: None,
        }
    }
    /// Text of the button. If none of the fields other than _text_, _`icon_custom_emoji_id`_, and _style_ are used, it will be sent as a message when the button is pressed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[must_use]
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = value.into();
        self
    }
    /// _Optional_. Unique identifier of the custom emoji shown before the text of the button. Can only be used by bots that purchased additional usernames on [Fragment](https://fragment.com) or in the messages directly sent by the bot to private, group and supergroup chats if the owner of the bot has a Telegram Premium subscription.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[must_use]
    pub fn icon_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.icon_custom_emoji_id = Some(value.into());
        self
    }
    /// _Optional_. Style of the button. Must be one of “danger” (red), “success” (green) or “primary” (blue). If omitted, then an app-specific style is used.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[must_use]
    pub fn style(mut self, value: impl Into<crate::InlineKeyboardButtonStyle>) -> Self {
        self.style = Some(value.into());
        self
    }
    /// _Optional_. If specified, pressing the button will open a list of suitable users. Identifiers of selected users will be sent to the bot in a “`users_shared`” service message. Available in private chats only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[must_use]
    pub fn request_users(mut self, value: impl Into<crate::KeyboardButtonRequestUsers>) -> Self {
        self.request_users = Some(value.into());
        self
    }
    /// _Optional_. If specified, pressing the button will open a list of suitable chats. Tapping on a chat will send its identifier to the bot in a “`chat_shared`” service message. Available in private chats only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[must_use]
    pub fn request_chat(mut self, value: impl Into<crate::KeyboardButtonRequestChat>) -> Self {
        self.request_chat = Some(value.into());
        self
    }
    /// _Optional_. If specified, pressing the button will ask the user to create and share a bot that will be managed by the current bot. Available for bots that enabled management of other bots in the [@BotFather](https://t.me/BotFather) Mini App or using the parameter _`can_manage_bots`_ of the method [setMySettings](https://core.telegram.org/bots/api#setmysettings). Available in private chats only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[must_use]
    pub fn request_managed_bot(
        mut self,
        value: impl Into<crate::KeyboardButtonRequestManagedBot>,
    ) -> Self {
        self.request_managed_bot = Some(value.into());
        self
    }
    /// _Optional_. If _True_, the user's phone number will be sent as a contact when the button is pressed. Available in private chats only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[must_use]
    pub fn request_contact(mut self, value: impl Into<bool>) -> Self {
        self.request_contact = Some(value.into());
        self
    }
    /// _Optional_. If _True_, the user's current location will be sent when the button is pressed. Available in private chats only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[must_use]
    pub fn request_location(mut self, value: impl Into<bool>) -> Self {
        self.request_location = Some(value.into());
        self
    }
    /// _Optional_. If specified, the user will be asked to create a poll and send it to the bot when the button is pressed. Available in private chats only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[must_use]
    pub fn request_poll(mut self, value: impl Into<crate::KeyboardButtonPollType>) -> Self {
        self.request_poll = Some(value.into());
        self
    }
    /// _Optional_. If specified, the described [Web App](https://core.telegram.org/bots/webapps) will be launched when the button is pressed. The Web App will be able to send a “`web_app_data`” service message. Available in private chats only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbutton)
    #[must_use]
    pub fn web_app(mut self, value: impl Into<crate::WebAppInfo>) -> Self {
        self.web_app = Some(value.into());
        self
    }
}
/// This object represents the type of a poll, which is allowed to be created and sent when the corresponding button is pressed.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonpolltype)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct KeyboardButtonPollType {
    /// _Optional_. If _quiz_ is passed, the user will be allowed to create only polls in the quiz mode. If _regular_ is passed, only regular polls will be allowed. Otherwise, the user will be allowed to create a poll of any type.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonpolltype)
    #[serde(rename = "type")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}
impl KeyboardButtonPollType {
    /// This object represents the type of a poll, which is allowed to be created and sent when the corresponding button is pressed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonpolltype)
    #[must_use]
    pub fn new() -> Self {
        Self { kind: None }
    }
    /// _Optional_. If _quiz_ is passed, the user will be allowed to create only polls in the quiz mode. If _regular_ is passed, only regular polls will be allowed. Otherwise, the user will be allowed to create a poll of any type.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonpolltype)
    #[must_use]
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = Some(value.into());
        self
    }
}
impl Default for KeyboardButtonPollType {
    fn default() -> Self {
        Self::new()
    }
}
/// This object defines the criteria used to request a suitable chat. Information about the selected chat will be shared with the bot when the corresponding button is pressed. The bot will be granted the requested rights in the chat if appropriate. [More about requesting chats »](https://core.telegram.org/bots/features#chat-and-user-selection).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct KeyboardButtonRequestChat {
    /// Signed 32-bit identifier of the request, which will be received back in the [ChatShared](https://core.telegram.org/bots/api#chatshared) object. Must be unique within the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    pub request_id: i64,
    /// Pass _True_ to request a channel chat, pass _False_ to request a group or a supergroup chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    pub chat_is_channel: bool,
    /// _Optional_. Pass _True_ to request a forum supergroup, pass _False_ to request a non-forum chat. If not specified, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_is_forum: Option<bool>,
    /// _Optional_. Pass _True_ to request a supergroup or a channel with a username, pass _False_ to request a chat without a username. If not specified, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_has_username: Option<bool>,
    /// _Optional_. Pass _True_ to request a chat owned by the user. Otherwise, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_is_created: Option<bool>,
    /// _Optional_. A JSON-serialized object listing the required administrator rights of the user in the chat. The rights must be a superset of _`bot_administrator_rights`_. If not specified, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_administrator_rights: Option<crate::ChatAdministratorRights>,
    /// _Optional_. A JSON-serialized object listing the required administrator rights of the bot in the chat. The rights must be a subset of _`user_administrator_rights`_. If not specified, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot_administrator_rights: Option<crate::ChatAdministratorRights>,
    /// _Optional_. Pass _True_ to request a chat with the bot as a member. Otherwise, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot_is_member: Option<bool>,
    /// _Optional_. Pass _True_ to request the chat's title
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_title: Option<bool>,
    /// _Optional_. Pass _True_ to request the chat's username
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_username: Option<bool>,
    /// _Optional_. Pass _True_ to request the chat's photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_photo: Option<bool>,
}
impl KeyboardButtonRequestChat {
    /// This object defines the criteria used to request a suitable chat. Information about the selected chat will be shared with the bot when the corresponding button is pressed. The bot will be granted the requested rights in the chat if appropriate. [More about requesting chats »](https://core.telegram.org/bots/features#chat-and-user-selection).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[must_use]
    pub fn new(request_id: impl Into<i64>, chat_is_channel: impl Into<bool>) -> Self {
        Self {
            request_id: request_id.into(),
            chat_is_channel: chat_is_channel.into(),
            chat_is_forum: None,
            chat_has_username: None,
            chat_is_created: None,
            user_administrator_rights: None,
            bot_administrator_rights: None,
            bot_is_member: None,
            request_title: None,
            request_username: None,
            request_photo: None,
        }
    }
    /// Signed 32-bit identifier of the request, which will be received back in the [ChatShared](https://core.telegram.org/bots/api#chatshared) object. Must be unique within the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[must_use]
    pub fn request_id(mut self, value: impl Into<i64>) -> Self {
        self.request_id = value.into();
        self
    }
    /// Pass _True_ to request a channel chat, pass _False_ to request a group or a supergroup chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[must_use]
    pub fn chat_is_channel(mut self, value: impl Into<bool>) -> Self {
        self.chat_is_channel = value.into();
        self
    }
    /// _Optional_. Pass _True_ to request a forum supergroup, pass _False_ to request a non-forum chat. If not specified, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[must_use]
    pub fn chat_is_forum(mut self, value: impl Into<bool>) -> Self {
        self.chat_is_forum = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ to request a supergroup or a channel with a username, pass _False_ to request a chat without a username. If not specified, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[must_use]
    pub fn chat_has_username(mut self, value: impl Into<bool>) -> Self {
        self.chat_has_username = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ to request a chat owned by the user. Otherwise, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[must_use]
    pub fn chat_is_created(mut self, value: impl Into<bool>) -> Self {
        self.chat_is_created = Some(value.into());
        self
    }
    /// _Optional_. A JSON-serialized object listing the required administrator rights of the user in the chat. The rights must be a superset of _`bot_administrator_rights`_. If not specified, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[must_use]
    pub fn user_administrator_rights(
        mut self,
        value: impl Into<crate::ChatAdministratorRights>,
    ) -> Self {
        self.user_administrator_rights = Some(value.into());
        self
    }
    /// _Optional_. A JSON-serialized object listing the required administrator rights of the bot in the chat. The rights must be a subset of _`user_administrator_rights`_. If not specified, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[must_use]
    pub fn bot_administrator_rights(
        mut self,
        value: impl Into<crate::ChatAdministratorRights>,
    ) -> Self {
        self.bot_administrator_rights = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ to request a chat with the bot as a member. Otherwise, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[must_use]
    pub fn bot_is_member(mut self, value: impl Into<bool>) -> Self {
        self.bot_is_member = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ to request the chat's title
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[must_use]
    pub fn request_title(mut self, value: impl Into<bool>) -> Self {
        self.request_title = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ to request the chat's username
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[must_use]
    pub fn request_username(mut self, value: impl Into<bool>) -> Self {
        self.request_username = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ to request the chat's photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestchat)
    #[must_use]
    pub fn request_photo(mut self, value: impl Into<bool>) -> Self {
        self.request_photo = Some(value.into());
        self
    }
}
/// This object defines the parameters for the creation of a managed bot. Information about the created bot will be shared with the bot using the update _`managed_bot`_ and a [Message](https://core.telegram.org/bots/api#message) with the field _`managed_bot_created`_.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestmanagedbot)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct KeyboardButtonRequestManagedBot {
    /// Signed 32-bit identifier of the request. Must be unique within the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestmanagedbot)
    pub request_id: i64,
    /// _Optional_. Suggested name for the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestmanagedbot)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_name: Option<String>,
    /// _Optional_. Suggested username for the bot. The username must end with “bot”. If the user creating the bot has a Telegram Premium subscription, then the username can also end with “agent”, “ai”, “app”, “game”, or “gay”; in this case, the username will be assigned to the bot as a secondary username, and a regular username ending with “bot” will be assigned to the bot automatically.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestmanagedbot)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_username: Option<String>,
}
impl KeyboardButtonRequestManagedBot {
    /// This object defines the parameters for the creation of a managed bot. Information about the created bot will be shared with the bot using the update _`managed_bot`_ and a [Message](https://core.telegram.org/bots/api#message) with the field _`managed_bot_created`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestmanagedbot)
    #[must_use]
    pub fn new(request_id: impl Into<i64>) -> Self {
        Self {
            request_id: request_id.into(),
            suggested_name: None,
            suggested_username: None,
        }
    }
    /// Signed 32-bit identifier of the request. Must be unique within the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestmanagedbot)
    #[must_use]
    pub fn request_id(mut self, value: impl Into<i64>) -> Self {
        self.request_id = value.into();
        self
    }
    /// _Optional_. Suggested name for the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestmanagedbot)
    #[must_use]
    pub fn suggested_name(mut self, value: impl Into<String>) -> Self {
        self.suggested_name = Some(value.into());
        self
    }
    /// _Optional_. Suggested username for the bot. The username must end with “bot”. If the user creating the bot has a Telegram Premium subscription, then the username can also end with “agent”, “ai”, “app”, “game”, or “gay”; in this case, the username will be assigned to the bot as a secondary username, and a regular username ending with “bot” will be assigned to the bot automatically.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestmanagedbot)
    #[must_use]
    pub fn suggested_username(mut self, value: impl Into<String>) -> Self {
        self.suggested_username = Some(value.into());
        self
    }
}
/// This object defines the criteria used to request suitable users. Information about the selected users will be shared with the bot when the corresponding button is pressed. [More about requesting users »](https://core.telegram.org/bots/features#chat-and-user-selection)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct KeyboardButtonRequestUsers {
    /// Signed 32-bit identifier of the request that will be received back in the [UsersShared](https://core.telegram.org/bots/api#usersshared) object. Must be unique within the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
    pub request_id: i64,
    /// _Optional_. Pass _True_ to request bots, pass _False_ to request regular users. If not specified, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_is_bot: Option<bool>,
    /// _Optional_. Pass _True_ to request premium users, pass _False_ to request non-premium users. If not specified, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_is_premium: Option<bool>,
    /// _Optional_. The maximum number of users to be selected; 1-10. Defaults to 1.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_quantity: Option<i64>,
    /// _Optional_. Pass _True_ to request the users' first and last names
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_name: Option<bool>,
    /// _Optional_. Pass _True_ to request the users' usernames
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_username: Option<bool>,
    /// _Optional_. Pass _True_ to request the users' photos
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_photo: Option<bool>,
}
impl KeyboardButtonRequestUsers {
    /// This object defines the criteria used to request suitable users. Information about the selected users will be shared with the bot when the corresponding button is pressed. [More about requesting users »](https://core.telegram.org/bots/features#chat-and-user-selection)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
    #[must_use]
    pub fn new(request_id: impl Into<i64>) -> Self {
        Self {
            request_id: request_id.into(),
            user_is_bot: None,
            user_is_premium: None,
            max_quantity: None,
            request_name: None,
            request_username: None,
            request_photo: None,
        }
    }
    /// Signed 32-bit identifier of the request that will be received back in the [UsersShared](https://core.telegram.org/bots/api#usersshared) object. Must be unique within the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
    #[must_use]
    pub fn request_id(mut self, value: impl Into<i64>) -> Self {
        self.request_id = value.into();
        self
    }
    /// _Optional_. Pass _True_ to request bots, pass _False_ to request regular users. If not specified, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
    #[must_use]
    pub fn user_is_bot(mut self, value: impl Into<bool>) -> Self {
        self.user_is_bot = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ to request premium users, pass _False_ to request non-premium users. If not specified, no additional restrictions are applied.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
    #[must_use]
    pub fn user_is_premium(mut self, value: impl Into<bool>) -> Self {
        self.user_is_premium = Some(value.into());
        self
    }
    /// _Optional_. The maximum number of users to be selected; 1-10. Defaults to 1.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
    #[must_use]
    pub fn max_quantity(mut self, value: impl Into<i64>) -> Self {
        self.max_quantity = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ to request the users' first and last names
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
    #[must_use]
    pub fn request_name(mut self, value: impl Into<bool>) -> Self {
        self.request_name = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ to request the users' usernames
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
    #[must_use]
    pub fn request_username(mut self, value: impl Into<bool>) -> Self {
        self.request_username = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ to request the users' photos
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#keyboardbuttonrequestusers)
    #[must_use]
    pub fn request_photo(mut self, value: impl Into<bool>) -> Self {
        self.request_photo = Some(value.into());
        self
    }
}
/// Represents an HTTP link.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#link)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Link {
    /// URL of the link
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#link)
    pub url: String,
}
/// Describes the options used for link preview generation.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#linkpreviewoptions)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct LinkPreviewOptions {
    /// _Optional_. _True_, if the link preview is disabled
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#linkpreviewoptions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_disabled: Option<bool>,
    /// _Optional_. URL to use for the link preview. If empty, then the first URL found in the message text will be used.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#linkpreviewoptions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// _Optional_. _True_, if the media in the link preview is supposed to be shrunk; ignored if the URL isn't explicitly specified or media size change isn't supported for the preview
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#linkpreviewoptions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefer_small_media: Option<bool>,
    /// _Optional_. _True_, if the media in the link preview is supposed to be enlarged; ignored if the URL isn't explicitly specified or media size change isn't supported for the preview
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#linkpreviewoptions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefer_large_media: Option<bool>,
    /// _Optional_. _True_, if the link preview must be shown above the message text; otherwise, the link preview will be shown below the message text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#linkpreviewoptions)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_above_text: Option<bool>,
}
impl LinkPreviewOptions {
    /// Describes the options used for link preview generation.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#linkpreviewoptions)
    #[must_use]
    pub fn new() -> Self {
        Self {
            is_disabled: None,
            url: None,
            prefer_small_media: None,
            prefer_large_media: None,
            show_above_text: None,
        }
    }
    /// _Optional_. _True_, if the link preview is disabled
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#linkpreviewoptions)
    #[must_use]
    pub fn is_disabled(mut self, value: impl Into<bool>) -> Self {
        self.is_disabled = Some(value.into());
        self
    }
    /// _Optional_. URL to use for the link preview. If empty, then the first URL found in the message text will be used.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#linkpreviewoptions)
    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the media in the link preview is supposed to be shrunk; ignored if the URL isn't explicitly specified or media size change isn't supported for the preview
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#linkpreviewoptions)
    #[must_use]
    pub fn prefer_small_media(mut self, value: impl Into<bool>) -> Self {
        self.prefer_small_media = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the media in the link preview is supposed to be enlarged; ignored if the URL isn't explicitly specified or media size change isn't supported for the preview
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#linkpreviewoptions)
    #[must_use]
    pub fn prefer_large_media(mut self, value: impl Into<bool>) -> Self {
        self.prefer_large_media = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the link preview must be shown above the message text; otherwise, the link preview will be shown below the message text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#linkpreviewoptions)
    #[must_use]
    pub fn show_above_text(mut self, value: impl Into<bool>) -> Self {
        self.show_above_text = Some(value.into());
        self
    }
}
impl Default for LinkPreviewOptions {
    fn default() -> Self {
        Self::new()
    }
}
/// This object represents a live photo.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#livephoto)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct LivePhoto {
    /// _Optional_. Available sizes of the corresponding static photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#livephoto)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub photo: Vec<crate::PhotoSize>,
    /// Identifier for the video file, which can be used to download or reuse the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#livephoto)
    pub file_id: String,
    /// Unique identifier for the video file, which is supposed to be the same over time and for different bots. Can't be used to download or reuse the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#livephoto)
    pub file_unique_id: String,
    /// Video width as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#livephoto)
    pub width: i64,
    /// Video height as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#livephoto)
    pub height: i64,
    /// Duration of the video in seconds as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#livephoto)
    pub duration: i64,
    /// _Optional_. MIME type of the file as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#livephoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// _Optional_. File size in bytes. It can be bigger than 2^31 and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this value.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#livephoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}
/// This object represents a point on the map.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#location)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Location {
    /// Latitude as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#location)
    pub latitude: f64,
    /// Longitude as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#location)
    pub longitude: f64,
    /// _Optional_. The radius of uncertainty for the location, measured in meters; 0-1500
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#location)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_accuracy: Option<f64>,
    /// _Optional_. Time relative to the message sending date, during which the location can be updated; in seconds. For active live locations only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#location)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_period: Option<i64>,
    /// _Optional_. The direction in which the user is moving, in degrees; 1-360. For active live locations only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#location)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<i64>,
    /// _Optional_. The maximum distance for proximity alerts about approaching another chat member, in meters. For sent live locations only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#location)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proximity_alert_radius: Option<i64>,
}
impl Location {
    /// This object represents a point on the map.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#location)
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
    /// Latitude as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#location)
    #[must_use]
    pub fn latitude(mut self, value: impl Into<f64>) -> Self {
        self.latitude = value.into();
        self
    }
    /// Longitude as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#location)
    #[must_use]
    pub fn longitude(mut self, value: impl Into<f64>) -> Self {
        self.longitude = value.into();
        self
    }
    /// _Optional_. The radius of uncertainty for the location, measured in meters; 0-1500
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#location)
    #[must_use]
    pub fn horizontal_accuracy(mut self, value: impl Into<f64>) -> Self {
        self.horizontal_accuracy = Some(value.into());
        self
    }
    /// _Optional_. Time relative to the message sending date, during which the location can be updated; in seconds. For active live locations only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#location)
    #[must_use]
    pub fn live_period(mut self, value: impl Into<i64>) -> Self {
        self.live_period = Some(value.into());
        self
    }
    /// _Optional_. The direction in which the user is moving, in degrees; 1-360. For active live locations only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#location)
    #[must_use]
    pub fn heading(mut self, value: impl Into<i64>) -> Self {
        self.heading = Some(value.into());
        self
    }
    /// _Optional_. The maximum distance for proximity alerts about approaching another chat member, in meters. For sent live locations only.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#location)
    #[must_use]
    pub fn proximity_alert_radius(mut self, value: impl Into<i64>) -> Self {
        self.proximity_alert_radius = Some(value.into());
        self
    }
}
/// Describes the physical address of a location.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#locationaddress)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct LocationAddress {
    /// The two-letter ISO 3166-1 alpha-2 country code of the country where the location is located
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#locationaddress)
    pub country_code: String,
    /// _Optional_. State of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#locationaddress)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// _Optional_. City of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#locationaddress)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// _Optional_. Street address of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#locationaddress)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
}
impl LocationAddress {
    /// Describes the physical address of a location.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#locationaddress)
    #[must_use]
    pub fn new(country_code: impl Into<String>) -> Self {
        Self {
            country_code: country_code.into(),
            state: None,
            city: None,
            street: None,
        }
    }
    /// The two-letter ISO 3166-1 alpha-2 country code of the country where the location is located
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#locationaddress)
    #[must_use]
    pub fn country_code(mut self, value: impl Into<String>) -> Self {
        self.country_code = value.into();
        self
    }
    /// _Optional_. State of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#locationaddress)
    #[must_use]
    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }
    /// _Optional_. City of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#locationaddress)
    #[must_use]
    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }
    /// _Optional_. Street address of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#locationaddress)
    #[must_use]
    pub fn street(mut self, value: impl Into<String>) -> Self {
        self.street = Some(value.into());
        self
    }
}
/// This object represents a parameter of the inline keyboard button used to automatically authorize a user. It serves as a great replacement for the [Telegram Login Widget](https://core.telegram.org/widgets/login) when the user is coming from Telegram. All the user needs to do is tap/click a button and confirm that they want to log in:
///
/// > Sample bot: [@DiscussBot](https://t.me/discussbot)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#loginurl)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct LoginUrl {
    /// An HTTPS URL to be opened with user authorization data added to the query string when the button is pressed. If the user refuses to provide authorization data, the original URL without information about the user will be opened. The data added is the same as described in [Receiving authorization data](https://core.telegram.org/widgets/login#receiving-authorization-data).
    ///
    /// **NOTE:** You **must** always check the hash of the received data to verify the authentication and the integrity of the data as described in [Checking authorization](https://core.telegram.org/widgets/login#checking-authorization).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#loginurl)
    pub url: String,
    /// _Optional_. New text of the button in forwarded messages
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#loginurl)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forward_text: Option<String>,
    /// _Optional_. Username of a bot, which will be used for user authorization; not supported in [RichMessageButton](https://core.telegram.org/bots/api#richmessagebutton). See [Setting up a bot](https://core.telegram.org/widgets/login#setting-up-a-bot) for more details. If not specified, the current bot's username will be assumed. The _url_'s domain must be the same as the domain linked with the bot. See [Linking your domain to the bot](https://core.telegram.org/widgets/login#linking-your-domain-to-the-bot) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#loginurl)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot_username: Option<String>,
    /// _Optional_. Pass _True_ to request the permission for your bot to send messages to the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#loginurl)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_write_access: Option<bool>,
}
impl LoginUrl {
    /// This object represents a parameter of the inline keyboard button used to automatically authorize a user. It serves as a great replacement for the [Telegram Login Widget](https://core.telegram.org/widgets/login) when the user is coming from Telegram. All the user needs to do is tap/click a button and confirm that they want to log in:
    ///
    /// > Sample bot: [@DiscussBot](https://t.me/discussbot)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#loginurl)
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            forward_text: None,
            bot_username: None,
            request_write_access: None,
        }
    }
    /// An HTTPS URL to be opened with user authorization data added to the query string when the button is pressed. If the user refuses to provide authorization data, the original URL without information about the user will be opened. The data added is the same as described in [Receiving authorization data](https://core.telegram.org/widgets/login#receiving-authorization-data).
    ///
    /// **NOTE:** You **must** always check the hash of the received data to verify the authentication and the integrity of the data as described in [Checking authorization](https://core.telegram.org/widgets/login#checking-authorization).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#loginurl)
    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = value.into();
        self
    }
    /// _Optional_. New text of the button in forwarded messages
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#loginurl)
    #[must_use]
    pub fn forward_text(mut self, value: impl Into<String>) -> Self {
        self.forward_text = Some(value.into());
        self
    }
    /// _Optional_. Username of a bot, which will be used for user authorization; not supported in [RichMessageButton](https://core.telegram.org/bots/api#richmessagebutton). See [Setting up a bot](https://core.telegram.org/widgets/login#setting-up-a-bot) for more details. If not specified, the current bot's username will be assumed. The _url_'s domain must be the same as the domain linked with the bot. See [Linking your domain to the bot](https://core.telegram.org/widgets/login#linking-your-domain-to-the-bot) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#loginurl)
    #[must_use]
    pub fn bot_username(mut self, value: impl Into<String>) -> Self {
        self.bot_username = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ to request the permission for your bot to send messages to the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#loginurl)
    #[must_use]
    pub fn request_write_access(mut self, value: impl Into<bool>) -> Self {
        self.request_write_access = Some(value.into());
        self
    }
}
/// This object contains information about the bot that was created to be managed by the current bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#managedbotcreated)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ManagedBotCreated {
    /// Information about the bot. The bot's token can be fetched using the method [getManagedBotToken](https://core.telegram.org/bots/api#getmanagedbottoken).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#managedbotcreated)
    pub bot: crate::User,
}
/// This object contains information about the creation, token update, or owner update of a bot that is managed by the current bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#managedbotupdated)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ManagedBotUpdated {
    /// User that created the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#managedbotupdated)
    pub user: crate::User,
    /// Information about the bot. The token of the bot can be fetched using the method [getManagedBotToken](https://core.telegram.org/bots/api#getmanagedbottoken).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#managedbotupdated)
    pub bot: crate::User,
}
/// This object describes a message that can be inaccessible to the bot. It can be one of
///
/// - [Message](https://core.telegram.org/bots/api#message)
///  - [InaccessibleMessage](https://core.telegram.org/bots/api#inaccessiblemessage)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#maybeinaccessiblemessage)
#[derive(Debug, PartialEq, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum MaybeInaccessibleMessage {
    /// This object represents a message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Message(Box<crate::Message>),
    /// This object describes a message that was deleted or is otherwise inaccessible to the bot.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inaccessiblemessage)
    InaccessibleMessage(Box<crate::InaccessibleMessage>),
    Unknown(serde_json::Value),
}
impl Clone for MaybeInaccessibleMessage {
    fn clone(&self) -> Self {
        match self {
            Self::Message(value) => Self::Message(value.clone_boxed()),
            Self::InaccessibleMessage(value) => {
                Self::InaccessibleMessage(std::clone::Clone::clone(value))
            }
            Self::Unknown(value) => Self::Unknown(value.clone()),
        }
    }
}
impl<'de> serde::Deserialize<'de> for MaybeInaccessibleMessage {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl MaybeInaccessibleMessage {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        let Some(discriminator) = value.get("date").filter(|field| field.is_i64()) else {
            return Ok(Self::Unknown(value));
        };
        if discriminator == &serde_json::json!(0) {
            serde_json::from_value(value).map(Self::InaccessibleMessage)
        } else {
            crate::Message::deserialize_boxed(value).map(Self::Message)
        }
    }
}
impl From<crate::Message> for MaybeInaccessibleMessage {
    fn from(value: crate::Message) -> Self {
        Self::Message(Box::new(value))
    }
}
impl From<crate::InaccessibleMessage> for MaybeInaccessibleMessage {
    fn from(value: crate::InaccessibleMessage) -> Self {
        Self::InaccessibleMessage(Box::new(value))
    }
}
/// This object describes the bot's menu button in a private chat. It should be one of
///
/// - [MenuButtonCommands](https://core.telegram.org/bots/api#menubuttoncommands)
///  - [MenuButtonWebApp](https://core.telegram.org/bots/api#menubuttonwebapp)
///  - [MenuButtonDefault](https://core.telegram.org/bots/api#menubuttondefault)
///
/// If a menu button other than [MenuButtonDefault](https://core.telegram.org/bots/api#menubuttondefault) is set for a private chat, then it is applied in the chat. Otherwise the default menu button is applied. By default, the menu button opens the list of bot commands.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#menubutton)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum MenuButton {
    /// Represents a menu button, which opens the bot's list of commands.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttoncommands)
    Commands(Box<crate::MenuButtonCommands>),
    /// Represents a menu button, which launches a [Web App](https://core.telegram.org/bots/webapps).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttonwebapp)
    WebApp(Box<crate::MenuButtonWebApp>),
    /// Describes that no specific value for the menu button was set.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttondefault)
    Default(Box<crate::MenuButtonDefault>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for MenuButton {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl MenuButton {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("commands") => serde_json::from_value(value).map(Self::Commands),
            Some("default") => serde_json::from_value(value).map(Self::Default),
            Some("web_app") => serde_json::from_value(value).map(Self::WebApp),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::MenuButtonCommands> for MenuButton {
    fn from(value: crate::MenuButtonCommands) -> Self {
        Self::Commands(Box::new(value))
    }
}
impl From<crate::MenuButtonWebApp> for MenuButton {
    fn from(value: crate::MenuButtonWebApp) -> Self {
        Self::WebApp(Box::new(value))
    }
}
impl From<crate::MenuButtonDefault> for MenuButton {
    fn from(value: crate::MenuButtonDefault) -> Self {
        Self::Default(Box::new(value))
    }
}
/// Represents a menu button, which opens the bot's list of commands.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttoncommands)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct MenuButtonCommands {
    /// Type of the button, must be _commands_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttoncommands)
    #[serde(rename = "type")]
    pub kind: String,
}
impl MenuButtonCommands {
    /// Represents a menu button, which opens the bot's list of commands.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttoncommands)
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: ("commands").into(),
        }
    }
}
impl Default for MenuButtonCommands {
    fn default() -> Self {
        Self::new()
    }
}
/// Describes that no specific value for the menu button was set.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttondefault)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct MenuButtonDefault {
    /// Type of the button, must be _default_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttondefault)
    #[serde(rename = "type")]
    pub kind: String,
}
impl MenuButtonDefault {
    /// Describes that no specific value for the menu button was set.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttondefault)
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: ("default").into(),
        }
    }
}
impl Default for MenuButtonDefault {
    fn default() -> Self {
        Self::new()
    }
}
/// Represents a menu button, which launches a [Web App](https://core.telegram.org/bots/webapps).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttonwebapp)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct MenuButtonWebApp {
    /// Type of the button, must be _`web_app`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttonwebapp)
    #[serde(rename = "type")]
    pub kind: String,
    /// Text on the button
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttonwebapp)
    pub text: String,
    /// Description of the Web App that will be launched when the user presses the button. The Web App will be able to send an arbitrary message on behalf of the user using the method [answerWebAppQuery](https://core.telegram.org/bots/api#answerwebappquery). Alternatively, a `t.me` link to a Web App of the bot can be specified in the object instead of the Web App's URL, in which case the Web App will be opened as if the user pressed the link.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttonwebapp)
    pub web_app: crate::WebAppInfo,
}
impl MenuButtonWebApp {
    /// Represents a menu button, which launches a [Web App](https://core.telegram.org/bots/webapps).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttonwebapp)
    #[must_use]
    pub fn new(text: impl Into<String>, web_app: impl Into<crate::WebAppInfo>) -> Self {
        Self {
            kind: ("web_app").into(),
            text: text.into(),
            web_app: web_app.into(),
        }
    }
    /// Text on the button
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttonwebapp)
    #[must_use]
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = value.into();
        self
    }
    /// Description of the Web App that will be launched when the user presses the button. The Web App will be able to send an arbitrary message on behalf of the user using the method [answerWebAppQuery](https://core.telegram.org/bots/api#answerwebappquery). Alternatively, a `t.me` link to a Web App of the bot can be specified in the object instead of the Web App's URL, in which case the Web App will be opened as if the user pressed the link.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#menubuttonwebapp)
    #[must_use]
    pub fn web_app(mut self, value: impl Into<crate::WebAppInfo>) -> Self {
        self.web_app = value.into();
        self
    }
}
/// This object represents a message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#message)
#[expect(
    clippy::struct_excessive_bools,
    reason = "Bot API fields retain their specified boolean types"
)]
#[derive(Debug, PartialEq, serde::Serialize)]
#[non_exhaustive]
pub struct Message {
    /// Unique message identifier inside this chat; 0 for ephemeral messages. In specific instances (e.g., a message containing a video sent to a big chat), the server might automatically schedule a message instead of sending it immediately. In such cases, this field will be 0 and the relevant message will be unusable until it is actually sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    pub message_id: i64,
    /// _Optional_. Unique identifier of a message thread or forum topic to which the message belongs; for supergroups and private chats only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// _Optional_. Information about the direct messages chat topic that contains the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic: Option<crate::DirectMessagesTopic>,
    /// _Optional_. Sender of the message; may be empty for messages sent to channels. For backward compatibility, if the message was sent on behalf of a chat, the field contains a fake sender user in non-channel chats.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<crate::User>,
    /// _Optional_. Sender of the message when sent on behalf of a chat. For example, the supergroup itself for messages sent by its anonymous administrators or a linked channel for messages automatically forwarded to the channel's discussion group. For backward compatibility, if the message was sent on behalf of a chat, the field _from_ contains a fake sender user in non-channel chats.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_chat: Option<crate::Chat>,
    /// _Optional_. If the sender of the message boosted the chat, the number of boosts added by the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_boost_count: Option<i64>,
    /// _Optional_. The bot that actually sent the message on behalf of the business account. Available only for outgoing messages sent on behalf of the connected business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_business_bot: Option<crate::User>,
    /// _Optional_. Tag or custom title of the sender of the message; for supergroups only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_tag: Option<String>,
    /// _Optional_. For ephemeral messages, the user who received the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receiver_user: Option<crate::User>,
    /// _Optional_. For ephemeral messages, identifier of the ephemeral message inside this chat. The identifier may be reused for another ephemeral message after the message is deleted or expires.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_id: Option<i64>,
    /// Date the message was sent in Unix time. It is always a positive number, representing a valid date.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    pub date: crate::UnixTime,
    /// _Optional_. The unique identifier for the guest query. Use this identifier with the method [answerGuestQuery](https://core.telegram.org/bots/api#answerguestquery) to send a response message. If non-empty, the message belongs to the chat where the guest bot was summoned, which may not coincide with other existing bot chats sharing the same identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_query_id: Option<String>,
    /// _Optional_. Unique identifier of the business connection from which the message was received. If non-empty, the message belongs to a chat of the corresponding business account that is independent from any potential bot chat which might share the same identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// Chat the message belongs to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    pub chat: crate::Chat,
    /// _Optional_. Information about the original message for forwarded messages
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forward_origin: Option<crate::MessageOrigin>,
    /// _Optional_. _True_, if the message is sent to a topic in a forum supergroup or a private chat with the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_topic_message: bool,
    /// _Optional_. _True_, if the message is a channel post that was automatically forwarded to the connected discussion group
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_automatic_forward: bool,
    /// _Optional_. For replies in the same chat and message thread, the original message. Note that the [Message](https://core.telegram.org/bots/api#message) object in this field will not contain further _`reply_to_message`_ fields even if it itself is a reply. If the message is a reply to an ephemeral message, then this field may be omitted.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_message: Option<Box<crate::Message>>,
    /// _Optional_. Information about the message that is being replied to, which may come from another chat or forum topic
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_reply: Option<crate::ExternalReplyInfo>,
    /// _Optional_. For replies that quote part of the original message, the quoted part of the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<crate::TextQuote>,
    /// _Optional_. For replies to a story, the original story
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_story: Option<crate::Story>,
    /// _Optional_. Identifier of the specific checklist task that is being replied to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_checklist_task_id: Option<i64>,
    /// _Optional_. Persistent identifier of the specific poll option that is being replied to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_poll_option_id: Option<String>,
    /// _Optional_. Bot through which the message was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via_bot: Option<crate::User>,
    /// _Optional_. For a message sent by a guest bot, this is the user whose original message triggered the bot's response
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_bot_caller_user: Option<crate::User>,
    /// _Optional_. For a message sent by a guest bot, this is the chat whose original message triggered the bot's response
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_bot_caller_chat: Option<crate::Chat>,
    /// _Optional_. Date the message was last edited in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edit_date: Option<crate::UnixTime>,
    /// _Optional_. _True_, if the message can't be forwarded
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_protected_content: bool,
    /// _Optional_. _True_, if the message was sent by an implicit action, for example, as an away or a greeting business message, or as a scheduled message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_from_offline: bool,
    /// _Optional_. _True_, if the message is a paid post. Note that such posts must not be deleted for 24 hours to receive the payment and can't be edited.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_paid_post: bool,
    /// _Optional_. The unique identifier inside this chat of a media message group this message belongs to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_group_id: Option<String>,
    /// _Optional_. Signature of the post author for messages in channels, or the custom title of an anonymous group administrator
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_signature: Option<String>,
    /// _Optional_. The number of Telegram Stars that were paid by the sender of the message to send it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_star_count: Option<i64>,
    /// _Optional_. For text messages, the actual UTF-8 text of the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// _Optional_. For text messages, special entities like usernames, `URLs`, bot commands, etc. that appear in the text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entities: Vec<crate::MessageEntity>,
    /// _Optional_. Options used for link preview generation for the message, if it is a text message and link preview options were changed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_preview_options: Option<crate::LinkPreviewOptions>,
    /// _Optional_. Information about suggested post parameters if the message is a suggested post in a channel direct messages chat. If the message is an approved or declined suggested post, then it can't be edited.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_info: Option<crate::SuggestedPostInfo>,
    /// _Optional_. Unique identifier of the message effect added to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_id: Option<String>,
    /// _Optional_. Message is a rich formatted message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rich_message: Option<crate::RichMessage>,
    /// _Optional_. Message is an animation, information about the animation. For backward compatibility, when this field is set, the _document_ field will also be set.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<crate::Animation>,
    /// _Optional_. Message is an audio file, information about the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<crate::Audio>,
    /// _Optional_. Message is a general file, information about the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<crate::Document>,
    /// _Optional_. Message is a live photo, information about the live photo. For backward compatibility, when this field is set, the _photo_ field will also be set.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_photo: Option<crate::LivePhoto>,
    /// _Optional_. Message contains paid media; information about the paid media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_media: Option<crate::PaidMediaInfo>,
    /// _Optional_. Message is a photo, available sizes of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub photo: Vec<crate::PhotoSize>,
    /// _Optional_. Message is a sticker, information about the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker: Option<crate::Sticker>,
    /// _Optional_. Message is a forwarded story
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<crate::Story>,
    /// _Optional_. Message is a video, information about the video
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<crate::Video>,
    /// _Optional_. Message is a [video note](https://telegram.org/blog/video-messages-and-telescope), information about the video message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_note: Option<crate::VideoNote>,
    /// _Optional_. Message is a voice message, information about the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<crate::Voice>,
    /// _Optional_. Message is an HTML widget, information about the widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widget: Option<crate::Widget>,
    /// _Optional_. Caption for the animation, audio, document, live photo, paid media, photo, video, voice, or widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// _Optional_. For messages with a caption, special entities like usernames, `URLs`, bot commands, etc. that appear in the caption
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub caption_entities: Vec<crate::MessageEntity>,
    /// _Optional_. _True_, if the caption must be shown above the message media or the widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub show_caption_above_media: bool,
    /// _Optional_. _True_, if the message media is covered by a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_media_spoiler: bool,
    /// _Optional_. Message is a checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist: Option<crate::Checklist>,
    /// _Optional_. Message is a shared contact, information about the contact
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact: Option<crate::Contact>,
    /// _Optional_. Message is a dice with random value
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dice: Option<crate::Dice>,
    /// _Optional_. Message is a game, information about the game. [More about games »](https://core.telegram.org/bots/api#games)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<crate::Game>,
    /// _Optional_. Message is a native poll, information about the poll
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<crate::Poll>,
    /// _Optional_. Message is a venue, information about the venue. For backward compatibility, when this field is set, the _location_ field will also be set.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venue: Option<crate::Venue>,
    /// _Optional_. Message is a shared location, information about the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<crate::Location>,
    /// _Optional_. New members that were added to the group or supergroup and information about them (the bot itself may be one of these members)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub new_chat_members: Vec<crate::User>,
    /// _Optional_. A member was removed from the group, information about them (this member may be the bot itself)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_chat_member: Option<crate::User>,
    /// _Optional_. Service message: chat owner has left
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_owner_left: Option<crate::ChatOwnerLeft>,
    /// _Optional_. Service message: chat owner has changed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_owner_changed: Option<crate::ChatOwnerChanged>,
    /// _Optional_. A chat title was changed to this value
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_chat_title: Option<String>,
    /// _Optional_. A chat photo was changed to this value
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub new_chat_photo: Vec<crate::PhotoSize>,
    /// _Optional_. Service message: the chat photo was deleted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub delete_chat_photo: bool,
    /// _Optional_. Service message: the group has been created
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub group_chat_created: bool,
    /// _Optional_. Service message: the supergroup has been created. This field can't be received in a message coming through updates, because a bot can't be a member of a supergroup when it is created. It can only be found in `reply_to_message` if someone replies to the very first message in a directly created supergroup.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub supergroup_chat_created: bool,
    /// _Optional_. Service message: the channel has been created. This field can't be received in a message coming through updates, because a bot can't be a member of a channel when it is created. It can only be found in `reply_to_message` if someone replies to the very first message in a channel.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub channel_chat_created: bool,
    /// _Optional_. Service message: auto-delete timer settings changed in the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_auto_delete_timer_changed: Option<crate::MessageAutoDeleteTimerChanged>,
    /// _Optional_. The group has been migrated to a supergroup with the specified identifier. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migrate_to_chat_id: Option<crate::ChatId>,
    /// _Optional_. The supergroup has been migrated from a group with the specified identifier. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migrate_from_chat_id: Option<crate::ChatId>,
    /// _Optional_. Specified message was pinned. Note that the [Message](https://core.telegram.org/bots/api#message) object in this field will not contain further _`reply_to_message`_ fields even if it itself is a reply.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_message: Option<Box<crate::MaybeInaccessibleMessage>>,
    /// _Optional_. Message is an invoice for a [payment](https://core.telegram.org/bots/api#payments), information about the invoice. [More about payments »](https://core.telegram.org/bots/api#payments)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice: Option<crate::Invoice>,
    /// _Optional_. Message is a service message about a successful payment, information about the payment. [More about payments »](https://core.telegram.org/bots/api#payments)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub successful_payment: Option<crate::SuccessfulPayment>,
    /// _Optional_. Message is a service message about a refunded payment, information about the payment. [More about payments »](https://core.telegram.org/bots/api#payments)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refunded_payment: Option<crate::RefundedPayment>,
    /// _Optional_. Service message: users were shared with the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub users_shared: Option<crate::UsersShared>,
    /// _Optional_. Service message: a chat was shared with the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_shared: Option<crate::ChatShared>,
    /// _Optional_. Service message: a regular gift was sent or received
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<crate::GiftInfo>,
    /// _Optional_. Service message: a unique gift was sent or received
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift: Option<crate::UniqueGiftInfo>,
    /// _Optional_. Service message: upgrade of a gift was purchased after the gift was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift_upgrade_sent: Option<crate::GiftInfo>,
    /// _Optional_. The domain name of the website on which the user has logged in. [More about Telegram Login »](https://core.telegram.org/widgets/login)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connected_website: Option<String>,
    /// _Optional_. Service message: the user allowed the bot to write messages after adding it to the attachment or side menu, launching a Web App from a link, or accepting an explicit request from a Web App sent by the method [requestWriteAccess](https://core.telegram.org/bots/webapps#initializing-mini-apps), or the user was invited to the private chat with the bot by the owner of the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub write_access_allowed: Option<crate::WriteAccessAllowed>,
    /// _Optional_. Telegram Passport data
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passport_data: Option<crate::PassportData>,
    /// _Optional_. Service message: a user in the chat triggered another user's proximity alert while sharing Live Location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proximity_alert_triggered: Option<crate::ProximityAlertTriggered>,
    /// _Optional_. Service message: user boosted the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boost_added: Option<crate::ChatBoostAdded>,
    /// _Optional_. Service message: chat background set
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_background_set: Option<crate::ChatBackground>,
    /// _Optional_. Service message: some tasks in a checklist were marked as done or not done
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_tasks_done: Option<Box<crate::ChecklistTasksDone>>,
    /// _Optional_. Service message: tasks were added to a checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_tasks_added: Option<Box<crate::ChecklistTasksAdded>>,
    /// _Optional_. Service message: chat or bot added to a [Community](https://core.telegram.org/bots/api#community)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_chat_added: Option<crate::CommunityChatAdded>,
    /// _Optional_. Service message: chat was joined by a user from a [Community](https://core.telegram.org/bots/api#community)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_chat_joined: Option<crate::CommunityChatJoined>,
    /// _Optional_. Service message: chat or bot removed from a [Community](https://core.telegram.org/bots/api#community)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_chat_removed: Option<crate::CommunityChatRemoved>,
    /// _Optional_. Service message: the price for paid messages in the corresponding direct messages chat of a channel has changed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_message_price_changed: Option<crate::DirectMessagePriceChanged>,
    /// _Optional_. Service message: forum topic created
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_created: Option<crate::ForumTopicCreated>,
    /// _Optional_. Service message: forum topic edited
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_edited: Option<crate::ForumTopicEdited>,
    /// _Optional_. Service message: forum topic closed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_closed: Option<crate::ForumTopicClosed>,
    /// _Optional_. Service message: forum topic reopened
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_reopened: Option<crate::ForumTopicReopened>,
    /// _Optional_. Service message: the 'General' forum topic hidden
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub general_forum_topic_hidden: Option<crate::GeneralForumTopicHidden>,
    /// _Optional_. Service message: the 'General' forum topic unhidden
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub general_forum_topic_unhidden: Option<crate::GeneralForumTopicUnhidden>,
    /// _Optional_. Service message: a scheduled giveaway was created
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_created: Option<crate::GiveawayCreated>,
    /// _Optional_. The message is a scheduled giveaway message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway: Option<crate::Giveaway>,
    /// _Optional_. A giveaway with public winners was completed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_winners: Option<crate::GiveawayWinners>,
    /// _Optional_. Service message: a giveaway without public winners was completed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_completed: Option<Box<crate::GiveawayCompleted>>,
    /// _Optional_. Service message: user created a bot that will be managed by the current bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub managed_bot_created: Option<crate::ManagedBotCreated>,
    /// _Optional_. Service message: the price for paid messages has changed in the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_message_price_changed: Option<crate::PaidMessagePriceChanged>,
    /// _Optional_. Service message: the sender of the message used a link of the other user, which allows sending messages to the user without paying Telegram Stars
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_messages_waived: Option<crate::PaidMessagesWaived>,
    /// _Optional_. Service message: answer option was added to a poll
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_option_added: Option<Box<crate::PollOptionAdded>>,
    /// _Optional_. Service message: answer option was deleted from a poll
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_option_deleted: Option<Box<crate::PollOptionDeleted>>,
    /// _Optional_. Service message: a suggested post was approved
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_approved: Option<Box<crate::SuggestedPostApproved>>,
    /// _Optional_. Service message: approval of a suggested post has failed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_approval_failed: Option<Box<crate::SuggestedPostApprovalFailed>>,
    /// _Optional_. Service message: a suggested post was declined
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_declined: Option<Box<crate::SuggestedPostDeclined>>,
    /// _Optional_. Service message: payment for a suggested post was received
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_paid: Option<Box<crate::SuggestedPostPaid>>,
    /// _Optional_. Service message: payment for a suggested post was refunded
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_refunded: Option<Box<crate::SuggestedPostRefunded>>,
    /// _Optional_. Service message: a transfer with a TON wallet
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ton_wallet_transfer: Option<crate::TonWalletTransfer>,
    /// _Optional_. Service message: video chat scheduled
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_scheduled: Option<crate::VideoChatScheduled>,
    /// _Optional_. Service message: video chat started
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_started: Option<crate::VideoChatStarted>,
    /// _Optional_. Service message: video chat ended
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_ended: Option<crate::VideoChatEnded>,
    /// _Optional_. Service message: new participants invited to a video chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_participants_invited: Option<crate::VideoChatParticipantsInvited>,
    /// _Optional_. Service message: data sent by a Web App
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app_data: Option<crate::WebAppData>,
    /// _Optional_. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message. `login_url` buttons are represented as ordinary `url` buttons.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<crate::InlineKeyboardMarkup>,
}
impl<'de> serde::Deserialize<'de> for Message {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Self::deserialize_boxed(deserializer).map(|value| *value)
    }
}
impl Message {
    pub(crate) fn deserialize_optional_boxed<'de, D>(
        deserializer: D,
    ) -> Result<Option<Box<Self>>, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = Option<Box<Message>>;
            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str(concat!("optional ", stringify!(Message)))
            }
            fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
                Ok(None)
            }
            fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
                Ok(None)
            }
            fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                Message::deserialize_boxed(deserializer).map(Some)
            }
        }
        deserializer.deserialize_option(Visitor)
    }
    #[expect(
        clippy::too_many_lines,
        reason = "Heap visitor retains all Bot API fields without recursive stack temporaries"
    )]
    pub(crate) fn deserialize_boxed<'de, D>(deserializer: D) -> Result<Box<Self>, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Fields {
            message_id: std::cell::OnceCell<i64>,
            message_thread_id: std::cell::OnceCell<Option<i64>>,
            direct_messages_topic: std::cell::OnceCell<Option<crate::DirectMessagesTopic>>,
            from: std::cell::OnceCell<Option<crate::User>>,
            sender_chat: std::cell::OnceCell<Option<crate::Chat>>,
            sender_boost_count: std::cell::OnceCell<Option<i64>>,
            sender_business_bot: std::cell::OnceCell<Option<crate::User>>,
            sender_tag: std::cell::OnceCell<Option<String>>,
            receiver_user: std::cell::OnceCell<Option<crate::User>>,
            ephemeral_message_id: std::cell::OnceCell<Option<i64>>,
            date: std::cell::OnceCell<crate::UnixTime>,
            guest_query_id: std::cell::OnceCell<Option<String>>,
            business_connection_id: std::cell::OnceCell<Option<String>>,
            chat: std::cell::OnceCell<crate::Chat>,
            forward_origin: std::cell::OnceCell<Option<crate::MessageOrigin>>,
            is_topic_message: std::cell::OnceCell<bool>,
            is_automatic_forward: std::cell::OnceCell<bool>,
            reply_to_message: std::cell::OnceCell<Option<Box<crate::Message>>>,
            external_reply: std::cell::OnceCell<Option<crate::ExternalReplyInfo>>,
            quote: std::cell::OnceCell<Option<crate::TextQuote>>,
            reply_to_story: std::cell::OnceCell<Option<crate::Story>>,
            reply_to_checklist_task_id: std::cell::OnceCell<Option<i64>>,
            reply_to_poll_option_id: std::cell::OnceCell<Option<String>>,
            via_bot: std::cell::OnceCell<Option<crate::User>>,
            guest_bot_caller_user: std::cell::OnceCell<Option<crate::User>>,
            guest_bot_caller_chat: std::cell::OnceCell<Option<crate::Chat>>,
            edit_date: std::cell::OnceCell<Option<crate::UnixTime>>,
            has_protected_content: std::cell::OnceCell<bool>,
            is_from_offline: std::cell::OnceCell<bool>,
            is_paid_post: std::cell::OnceCell<bool>,
            media_group_id: std::cell::OnceCell<Option<String>>,
            author_signature: std::cell::OnceCell<Option<String>>,
            paid_star_count: std::cell::OnceCell<Option<i64>>,
            text: std::cell::OnceCell<Option<String>>,
            entities: std::cell::OnceCell<Vec<crate::MessageEntity>>,
            link_preview_options: std::cell::OnceCell<Option<crate::LinkPreviewOptions>>,
            suggested_post_info: std::cell::OnceCell<Option<crate::SuggestedPostInfo>>,
            effect_id: std::cell::OnceCell<Option<String>>,
            rich_message: std::cell::OnceCell<Option<crate::RichMessage>>,
            animation: std::cell::OnceCell<Option<crate::Animation>>,
            audio: std::cell::OnceCell<Option<crate::Audio>>,
            document: std::cell::OnceCell<Option<crate::Document>>,
            live_photo: std::cell::OnceCell<Option<crate::LivePhoto>>,
            paid_media: std::cell::OnceCell<Option<crate::PaidMediaInfo>>,
            photo: std::cell::OnceCell<Vec<crate::PhotoSize>>,
            sticker: std::cell::OnceCell<Option<crate::Sticker>>,
            story: std::cell::OnceCell<Option<crate::Story>>,
            video: std::cell::OnceCell<Option<crate::Video>>,
            video_note: std::cell::OnceCell<Option<crate::VideoNote>>,
            voice: std::cell::OnceCell<Option<crate::Voice>>,
            widget: std::cell::OnceCell<Option<crate::Widget>>,
            caption: std::cell::OnceCell<Option<String>>,
            caption_entities: std::cell::OnceCell<Vec<crate::MessageEntity>>,
            show_caption_above_media: std::cell::OnceCell<bool>,
            has_media_spoiler: std::cell::OnceCell<bool>,
            checklist: std::cell::OnceCell<Option<crate::Checklist>>,
            contact: std::cell::OnceCell<Option<crate::Contact>>,
            dice: std::cell::OnceCell<Option<crate::Dice>>,
            game: std::cell::OnceCell<Option<crate::Game>>,
            poll: std::cell::OnceCell<Option<crate::Poll>>,
            venue: std::cell::OnceCell<Option<crate::Venue>>,
            location: std::cell::OnceCell<Option<crate::Location>>,
            new_chat_members: std::cell::OnceCell<Vec<crate::User>>,
            left_chat_member: std::cell::OnceCell<Option<crate::User>>,
            chat_owner_left: std::cell::OnceCell<Option<crate::ChatOwnerLeft>>,
            chat_owner_changed: std::cell::OnceCell<Option<crate::ChatOwnerChanged>>,
            new_chat_title: std::cell::OnceCell<Option<String>>,
            new_chat_photo: std::cell::OnceCell<Vec<crate::PhotoSize>>,
            delete_chat_photo: std::cell::OnceCell<bool>,
            group_chat_created: std::cell::OnceCell<bool>,
            supergroup_chat_created: std::cell::OnceCell<bool>,
            channel_chat_created: std::cell::OnceCell<bool>,
            message_auto_delete_timer_changed:
                std::cell::OnceCell<Option<crate::MessageAutoDeleteTimerChanged>>,
            migrate_to_chat_id: std::cell::OnceCell<Option<crate::ChatId>>,
            migrate_from_chat_id: std::cell::OnceCell<Option<crate::ChatId>>,
            pinned_message: std::cell::OnceCell<Option<Box<crate::MaybeInaccessibleMessage>>>,
            invoice: std::cell::OnceCell<Option<crate::Invoice>>,
            successful_payment: std::cell::OnceCell<Option<crate::SuccessfulPayment>>,
            refunded_payment: std::cell::OnceCell<Option<crate::RefundedPayment>>,
            users_shared: std::cell::OnceCell<Option<crate::UsersShared>>,
            chat_shared: std::cell::OnceCell<Option<crate::ChatShared>>,
            gift: std::cell::OnceCell<Option<crate::GiftInfo>>,
            unique_gift: std::cell::OnceCell<Option<crate::UniqueGiftInfo>>,
            gift_upgrade_sent: std::cell::OnceCell<Option<crate::GiftInfo>>,
            connected_website: std::cell::OnceCell<Option<String>>,
            write_access_allowed: std::cell::OnceCell<Option<crate::WriteAccessAllowed>>,
            passport_data: std::cell::OnceCell<Option<crate::PassportData>>,
            proximity_alert_triggered: std::cell::OnceCell<Option<crate::ProximityAlertTriggered>>,
            boost_added: std::cell::OnceCell<Option<crate::ChatBoostAdded>>,
            chat_background_set: std::cell::OnceCell<Option<crate::ChatBackground>>,
            checklist_tasks_done: std::cell::OnceCell<Option<Box<crate::ChecklistTasksDone>>>,
            checklist_tasks_added: std::cell::OnceCell<Option<Box<crate::ChecklistTasksAdded>>>,
            community_chat_added: std::cell::OnceCell<Option<crate::CommunityChatAdded>>,
            community_chat_joined: std::cell::OnceCell<Option<crate::CommunityChatJoined>>,
            community_chat_removed: std::cell::OnceCell<Option<crate::CommunityChatRemoved>>,
            direct_message_price_changed:
                std::cell::OnceCell<Option<crate::DirectMessagePriceChanged>>,
            forum_topic_created: std::cell::OnceCell<Option<crate::ForumTopicCreated>>,
            forum_topic_edited: std::cell::OnceCell<Option<crate::ForumTopicEdited>>,
            forum_topic_closed: std::cell::OnceCell<Option<crate::ForumTopicClosed>>,
            forum_topic_reopened: std::cell::OnceCell<Option<crate::ForumTopicReopened>>,
            general_forum_topic_hidden: std::cell::OnceCell<Option<crate::GeneralForumTopicHidden>>,
            general_forum_topic_unhidden:
                std::cell::OnceCell<Option<crate::GeneralForumTopicUnhidden>>,
            giveaway_created: std::cell::OnceCell<Option<crate::GiveawayCreated>>,
            giveaway: std::cell::OnceCell<Option<crate::Giveaway>>,
            giveaway_winners: std::cell::OnceCell<Option<crate::GiveawayWinners>>,
            giveaway_completed: std::cell::OnceCell<Option<Box<crate::GiveawayCompleted>>>,
            managed_bot_created: std::cell::OnceCell<Option<crate::ManagedBotCreated>>,
            paid_message_price_changed: std::cell::OnceCell<Option<crate::PaidMessagePriceChanged>>,
            paid_messages_waived: std::cell::OnceCell<Option<crate::PaidMessagesWaived>>,
            poll_option_added: std::cell::OnceCell<Option<Box<crate::PollOptionAdded>>>,
            poll_option_deleted: std::cell::OnceCell<Option<Box<crate::PollOptionDeleted>>>,
            suggested_post_approved: std::cell::OnceCell<Option<Box<crate::SuggestedPostApproved>>>,
            suggested_post_approval_failed:
                std::cell::OnceCell<Option<Box<crate::SuggestedPostApprovalFailed>>>,
            suggested_post_declined: std::cell::OnceCell<Option<Box<crate::SuggestedPostDeclined>>>,
            suggested_post_paid: std::cell::OnceCell<Option<Box<crate::SuggestedPostPaid>>>,
            suggested_post_refunded: std::cell::OnceCell<Option<Box<crate::SuggestedPostRefunded>>>,
            ton_wallet_transfer: std::cell::OnceCell<Option<crate::TonWalletTransfer>>,
            video_chat_scheduled: std::cell::OnceCell<Option<crate::VideoChatScheduled>>,
            video_chat_started: std::cell::OnceCell<Option<crate::VideoChatStarted>>,
            video_chat_ended: std::cell::OnceCell<Option<crate::VideoChatEnded>>,
            video_chat_participants_invited:
                std::cell::OnceCell<Option<crate::VideoChatParticipantsInvited>>,
            web_app_data: std::cell::OnceCell<Option<crate::WebAppData>>,
            reply_markup: std::cell::OnceCell<Option<crate::InlineKeyboardMarkup>>,
        }
        impl Fields {
            #[inline(never)]
            #[expect(
                clippy::too_many_lines,
                reason = "Wide recursive DTO fields must be initialized outside the recursive stack frame"
            )]
            fn new() -> Box<Self> {
                Box::new(Self {
                    message_id: std::cell::OnceCell::new(),
                    message_thread_id: std::cell::OnceCell::new(),
                    direct_messages_topic: std::cell::OnceCell::new(),
                    from: std::cell::OnceCell::new(),
                    sender_chat: std::cell::OnceCell::new(),
                    sender_boost_count: std::cell::OnceCell::new(),
                    sender_business_bot: std::cell::OnceCell::new(),
                    sender_tag: std::cell::OnceCell::new(),
                    receiver_user: std::cell::OnceCell::new(),
                    ephemeral_message_id: std::cell::OnceCell::new(),
                    date: std::cell::OnceCell::new(),
                    guest_query_id: std::cell::OnceCell::new(),
                    business_connection_id: std::cell::OnceCell::new(),
                    chat: std::cell::OnceCell::new(),
                    forward_origin: std::cell::OnceCell::new(),
                    is_topic_message: std::cell::OnceCell::new(),
                    is_automatic_forward: std::cell::OnceCell::new(),
                    reply_to_message: std::cell::OnceCell::new(),
                    external_reply: std::cell::OnceCell::new(),
                    quote: std::cell::OnceCell::new(),
                    reply_to_story: std::cell::OnceCell::new(),
                    reply_to_checklist_task_id: std::cell::OnceCell::new(),
                    reply_to_poll_option_id: std::cell::OnceCell::new(),
                    via_bot: std::cell::OnceCell::new(),
                    guest_bot_caller_user: std::cell::OnceCell::new(),
                    guest_bot_caller_chat: std::cell::OnceCell::new(),
                    edit_date: std::cell::OnceCell::new(),
                    has_protected_content: std::cell::OnceCell::new(),
                    is_from_offline: std::cell::OnceCell::new(),
                    is_paid_post: std::cell::OnceCell::new(),
                    media_group_id: std::cell::OnceCell::new(),
                    author_signature: std::cell::OnceCell::new(),
                    paid_star_count: std::cell::OnceCell::new(),
                    text: std::cell::OnceCell::new(),
                    entities: std::cell::OnceCell::new(),
                    link_preview_options: std::cell::OnceCell::new(),
                    suggested_post_info: std::cell::OnceCell::new(),
                    effect_id: std::cell::OnceCell::new(),
                    rich_message: std::cell::OnceCell::new(),
                    animation: std::cell::OnceCell::new(),
                    audio: std::cell::OnceCell::new(),
                    document: std::cell::OnceCell::new(),
                    live_photo: std::cell::OnceCell::new(),
                    paid_media: std::cell::OnceCell::new(),
                    photo: std::cell::OnceCell::new(),
                    sticker: std::cell::OnceCell::new(),
                    story: std::cell::OnceCell::new(),
                    video: std::cell::OnceCell::new(),
                    video_note: std::cell::OnceCell::new(),
                    voice: std::cell::OnceCell::new(),
                    widget: std::cell::OnceCell::new(),
                    caption: std::cell::OnceCell::new(),
                    caption_entities: std::cell::OnceCell::new(),
                    show_caption_above_media: std::cell::OnceCell::new(),
                    has_media_spoiler: std::cell::OnceCell::new(),
                    checklist: std::cell::OnceCell::new(),
                    contact: std::cell::OnceCell::new(),
                    dice: std::cell::OnceCell::new(),
                    game: std::cell::OnceCell::new(),
                    poll: std::cell::OnceCell::new(),
                    venue: std::cell::OnceCell::new(),
                    location: std::cell::OnceCell::new(),
                    new_chat_members: std::cell::OnceCell::new(),
                    left_chat_member: std::cell::OnceCell::new(),
                    chat_owner_left: std::cell::OnceCell::new(),
                    chat_owner_changed: std::cell::OnceCell::new(),
                    new_chat_title: std::cell::OnceCell::new(),
                    new_chat_photo: std::cell::OnceCell::new(),
                    delete_chat_photo: std::cell::OnceCell::new(),
                    group_chat_created: std::cell::OnceCell::new(),
                    supergroup_chat_created: std::cell::OnceCell::new(),
                    channel_chat_created: std::cell::OnceCell::new(),
                    message_auto_delete_timer_changed: std::cell::OnceCell::new(),
                    migrate_to_chat_id: std::cell::OnceCell::new(),
                    migrate_from_chat_id: std::cell::OnceCell::new(),
                    pinned_message: std::cell::OnceCell::new(),
                    invoice: std::cell::OnceCell::new(),
                    successful_payment: std::cell::OnceCell::new(),
                    refunded_payment: std::cell::OnceCell::new(),
                    users_shared: std::cell::OnceCell::new(),
                    chat_shared: std::cell::OnceCell::new(),
                    gift: std::cell::OnceCell::new(),
                    unique_gift: std::cell::OnceCell::new(),
                    gift_upgrade_sent: std::cell::OnceCell::new(),
                    connected_website: std::cell::OnceCell::new(),
                    write_access_allowed: std::cell::OnceCell::new(),
                    passport_data: std::cell::OnceCell::new(),
                    proximity_alert_triggered: std::cell::OnceCell::new(),
                    boost_added: std::cell::OnceCell::new(),
                    chat_background_set: std::cell::OnceCell::new(),
                    checklist_tasks_done: std::cell::OnceCell::new(),
                    checklist_tasks_added: std::cell::OnceCell::new(),
                    community_chat_added: std::cell::OnceCell::new(),
                    community_chat_joined: std::cell::OnceCell::new(),
                    community_chat_removed: std::cell::OnceCell::new(),
                    direct_message_price_changed: std::cell::OnceCell::new(),
                    forum_topic_created: std::cell::OnceCell::new(),
                    forum_topic_edited: std::cell::OnceCell::new(),
                    forum_topic_closed: std::cell::OnceCell::new(),
                    forum_topic_reopened: std::cell::OnceCell::new(),
                    general_forum_topic_hidden: std::cell::OnceCell::new(),
                    general_forum_topic_unhidden: std::cell::OnceCell::new(),
                    giveaway_created: std::cell::OnceCell::new(),
                    giveaway: std::cell::OnceCell::new(),
                    giveaway_winners: std::cell::OnceCell::new(),
                    giveaway_completed: std::cell::OnceCell::new(),
                    managed_bot_created: std::cell::OnceCell::new(),
                    paid_message_price_changed: std::cell::OnceCell::new(),
                    paid_messages_waived: std::cell::OnceCell::new(),
                    poll_option_added: std::cell::OnceCell::new(),
                    poll_option_deleted: std::cell::OnceCell::new(),
                    suggested_post_approved: std::cell::OnceCell::new(),
                    suggested_post_approval_failed: std::cell::OnceCell::new(),
                    suggested_post_declined: std::cell::OnceCell::new(),
                    suggested_post_paid: std::cell::OnceCell::new(),
                    suggested_post_refunded: std::cell::OnceCell::new(),
                    ton_wallet_transfer: std::cell::OnceCell::new(),
                    video_chat_scheduled: std::cell::OnceCell::new(),
                    video_chat_started: std::cell::OnceCell::new(),
                    video_chat_ended: std::cell::OnceCell::new(),
                    video_chat_participants_invited: std::cell::OnceCell::new(),
                    web_app_data: std::cell::OnceCell::new(),
                    reply_markup: std::cell::OnceCell::new(),
                })
            }
            #[inline(never)]
            #[expect(
                clippy::too_many_lines,
                reason = "Required fields are checked after recursive parsing has returned"
            )]
            fn finish<E: serde::de::Error>(&mut self) -> Result<Box<Message>, E> {
                Ok(Box::new(Message {
                    message_id: self
                        .message_id
                        .take()
                        .ok_or_else(|| serde::de::Error::missing_field("message_id"))?,
                    message_thread_id: self.message_thread_id.take().unwrap_or_default(),
                    direct_messages_topic: self.direct_messages_topic.take().unwrap_or_default(),
                    from: self.from.take().unwrap_or_default(),
                    sender_chat: self.sender_chat.take().unwrap_or_default(),
                    sender_boost_count: self.sender_boost_count.take().unwrap_or_default(),
                    sender_business_bot: self.sender_business_bot.take().unwrap_or_default(),
                    sender_tag: self.sender_tag.take().unwrap_or_default(),
                    receiver_user: self.receiver_user.take().unwrap_or_default(),
                    ephemeral_message_id: self.ephemeral_message_id.take().unwrap_or_default(),
                    date: self
                        .date
                        .take()
                        .ok_or_else(|| serde::de::Error::missing_field("date"))?,
                    guest_query_id: self.guest_query_id.take().unwrap_or_default(),
                    business_connection_id: self.business_connection_id.take().unwrap_or_default(),
                    chat: self
                        .chat
                        .take()
                        .ok_or_else(|| serde::de::Error::missing_field("chat"))?,
                    forward_origin: self.forward_origin.take().unwrap_or_default(),
                    is_topic_message: self.is_topic_message.take().unwrap_or_default(),
                    is_automatic_forward: self.is_automatic_forward.take().unwrap_or_default(),
                    reply_to_message: self.reply_to_message.take().unwrap_or_default(),
                    external_reply: self.external_reply.take().unwrap_or_default(),
                    quote: self.quote.take().unwrap_or_default(),
                    reply_to_story: self.reply_to_story.take().unwrap_or_default(),
                    reply_to_checklist_task_id: self
                        .reply_to_checklist_task_id
                        .take()
                        .unwrap_or_default(),
                    reply_to_poll_option_id: self
                        .reply_to_poll_option_id
                        .take()
                        .unwrap_or_default(),
                    via_bot: self.via_bot.take().unwrap_or_default(),
                    guest_bot_caller_user: self.guest_bot_caller_user.take().unwrap_or_default(),
                    guest_bot_caller_chat: self.guest_bot_caller_chat.take().unwrap_or_default(),
                    edit_date: self.edit_date.take().unwrap_or_default(),
                    has_protected_content: self.has_protected_content.take().unwrap_or_default(),
                    is_from_offline: self.is_from_offline.take().unwrap_or_default(),
                    is_paid_post: self.is_paid_post.take().unwrap_or_default(),
                    media_group_id: self.media_group_id.take().unwrap_or_default(),
                    author_signature: self.author_signature.take().unwrap_or_default(),
                    paid_star_count: self.paid_star_count.take().unwrap_or_default(),
                    text: self.text.take().unwrap_or_default(),
                    entities: self.entities.take().unwrap_or_default(),
                    link_preview_options: self.link_preview_options.take().unwrap_or_default(),
                    suggested_post_info: self.suggested_post_info.take().unwrap_or_default(),
                    effect_id: self.effect_id.take().unwrap_or_default(),
                    rich_message: self.rich_message.take().unwrap_or_default(),
                    animation: self.animation.take().unwrap_or_default(),
                    audio: self.audio.take().unwrap_or_default(),
                    document: self.document.take().unwrap_or_default(),
                    live_photo: self.live_photo.take().unwrap_or_default(),
                    paid_media: self.paid_media.take().unwrap_or_default(),
                    photo: self.photo.take().unwrap_or_default(),
                    sticker: self.sticker.take().unwrap_or_default(),
                    story: self.story.take().unwrap_or_default(),
                    video: self.video.take().unwrap_or_default(),
                    video_note: self.video_note.take().unwrap_or_default(),
                    voice: self.voice.take().unwrap_or_default(),
                    widget: self.widget.take().unwrap_or_default(),
                    caption: self.caption.take().unwrap_or_default(),
                    caption_entities: self.caption_entities.take().unwrap_or_default(),
                    show_caption_above_media: self
                        .show_caption_above_media
                        .take()
                        .unwrap_or_default(),
                    has_media_spoiler: self.has_media_spoiler.take().unwrap_or_default(),
                    checklist: self.checklist.take().unwrap_or_default(),
                    contact: self.contact.take().unwrap_or_default(),
                    dice: self.dice.take().unwrap_or_default(),
                    game: self.game.take().unwrap_or_default(),
                    poll: self.poll.take().unwrap_or_default(),
                    venue: self.venue.take().unwrap_or_default(),
                    location: self.location.take().unwrap_or_default(),
                    new_chat_members: self.new_chat_members.take().unwrap_or_default(),
                    left_chat_member: self.left_chat_member.take().unwrap_or_default(),
                    chat_owner_left: self.chat_owner_left.take().unwrap_or_default(),
                    chat_owner_changed: self.chat_owner_changed.take().unwrap_or_default(),
                    new_chat_title: self.new_chat_title.take().unwrap_or_default(),
                    new_chat_photo: self.new_chat_photo.take().unwrap_or_default(),
                    delete_chat_photo: self.delete_chat_photo.take().unwrap_or_default(),
                    group_chat_created: self.group_chat_created.take().unwrap_or_default(),
                    supergroup_chat_created: self
                        .supergroup_chat_created
                        .take()
                        .unwrap_or_default(),
                    channel_chat_created: self.channel_chat_created.take().unwrap_or_default(),
                    message_auto_delete_timer_changed: self
                        .message_auto_delete_timer_changed
                        .take()
                        .unwrap_or_default(),
                    migrate_to_chat_id: self.migrate_to_chat_id.take().unwrap_or_default(),
                    migrate_from_chat_id: self.migrate_from_chat_id.take().unwrap_or_default(),
                    pinned_message: self.pinned_message.take().unwrap_or_default(),
                    invoice: self.invoice.take().unwrap_or_default(),
                    successful_payment: self.successful_payment.take().unwrap_or_default(),
                    refunded_payment: self.refunded_payment.take().unwrap_or_default(),
                    users_shared: self.users_shared.take().unwrap_or_default(),
                    chat_shared: self.chat_shared.take().unwrap_or_default(),
                    gift: self.gift.take().unwrap_or_default(),
                    unique_gift: self.unique_gift.take().unwrap_or_default(),
                    gift_upgrade_sent: self.gift_upgrade_sent.take().unwrap_or_default(),
                    connected_website: self.connected_website.take().unwrap_or_default(),
                    write_access_allowed: self.write_access_allowed.take().unwrap_or_default(),
                    passport_data: self.passport_data.take().unwrap_or_default(),
                    proximity_alert_triggered: self
                        .proximity_alert_triggered
                        .take()
                        .unwrap_or_default(),
                    boost_added: self.boost_added.take().unwrap_or_default(),
                    chat_background_set: self.chat_background_set.take().unwrap_or_default(),
                    checklist_tasks_done: self.checklist_tasks_done.take().unwrap_or_default(),
                    checklist_tasks_added: self.checklist_tasks_added.take().unwrap_or_default(),
                    community_chat_added: self.community_chat_added.take().unwrap_or_default(),
                    community_chat_joined: self.community_chat_joined.take().unwrap_or_default(),
                    community_chat_removed: self.community_chat_removed.take().unwrap_or_default(),
                    direct_message_price_changed: self
                        .direct_message_price_changed
                        .take()
                        .unwrap_or_default(),
                    forum_topic_created: self.forum_topic_created.take().unwrap_or_default(),
                    forum_topic_edited: self.forum_topic_edited.take().unwrap_or_default(),
                    forum_topic_closed: self.forum_topic_closed.take().unwrap_or_default(),
                    forum_topic_reopened: self.forum_topic_reopened.take().unwrap_or_default(),
                    general_forum_topic_hidden: self
                        .general_forum_topic_hidden
                        .take()
                        .unwrap_or_default(),
                    general_forum_topic_unhidden: self
                        .general_forum_topic_unhidden
                        .take()
                        .unwrap_or_default(),
                    giveaway_created: self.giveaway_created.take().unwrap_or_default(),
                    giveaway: self.giveaway.take().unwrap_or_default(),
                    giveaway_winners: self.giveaway_winners.take().unwrap_or_default(),
                    giveaway_completed: self.giveaway_completed.take().unwrap_or_default(),
                    managed_bot_created: self.managed_bot_created.take().unwrap_or_default(),
                    paid_message_price_changed: self
                        .paid_message_price_changed
                        .take()
                        .unwrap_or_default(),
                    paid_messages_waived: self.paid_messages_waived.take().unwrap_or_default(),
                    poll_option_added: self.poll_option_added.take().unwrap_or_default(),
                    poll_option_deleted: self.poll_option_deleted.take().unwrap_or_default(),
                    suggested_post_approved: self
                        .suggested_post_approved
                        .take()
                        .unwrap_or_default(),
                    suggested_post_approval_failed: self
                        .suggested_post_approval_failed
                        .take()
                        .unwrap_or_default(),
                    suggested_post_declined: self
                        .suggested_post_declined
                        .take()
                        .unwrap_or_default(),
                    suggested_post_paid: self.suggested_post_paid.take().unwrap_or_default(),
                    suggested_post_refunded: self
                        .suggested_post_refunded
                        .take()
                        .unwrap_or_default(),
                    ton_wallet_transfer: self.ton_wallet_transfer.take().unwrap_or_default(),
                    video_chat_scheduled: self.video_chat_scheduled.take().unwrap_or_default(),
                    video_chat_started: self.video_chat_started.take().unwrap_or_default(),
                    video_chat_ended: self.video_chat_ended.take().unwrap_or_default(),
                    video_chat_participants_invited: self
                        .video_chat_participants_invited
                        .take()
                        .unwrap_or_default(),
                    web_app_data: self.web_app_data.take().unwrap_or_default(),
                    reply_markup: self.reply_markup.take().unwrap_or_default(),
                }))
            }
            #[inline(never)]
            fn read_map<'de, A, S>(
                slot: &mut std::cell::OnceCell<S::Value>,
                map: &mut A,
                name: &'static str,
                seed: S,
            ) -> Result<(), A::Error>
            where
                A: serde::de::MapAccess<'de>,
                S: serde::de::DeserializeSeed<'de>,
            {
                if slot.get().is_some() {
                    return Err(serde::de::Error::duplicate_field(name));
                }
                *slot = std::cell::OnceCell::from(map.next_value_seed(seed)?);
                Ok(())
            }
            #[inline(never)]
            fn read_sequence<'de, A, S>(
                slot: &mut std::cell::OnceCell<S::Value>,
                sequence: &mut A,
                seed: S,
            ) -> Result<(), A::Error>
            where
                A: serde::de::SeqAccess<'de>,
                S: serde::de::DeserializeSeed<'de>,
            {
                if let Some(value) = sequence.next_element_seed(seed)? {
                    *slot = std::cell::OnceCell::from(value);
                }
                Ok(())
            }
        }
        struct OptionalBoxedSeed;
        impl<'de> serde::de::DeserializeSeed<'de> for OptionalBoxedSeed {
            type Value = Option<Box<Message>>;
            fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                Message::deserialize_optional_boxed(deserializer)
            }
        }
        #[derive(serde::Deserialize)]
        #[serde(field_identifier)]
        enum Key {
            #[serde(rename = "message_id")]
            F0,
            #[serde(rename = "message_thread_id")]
            F1,
            #[serde(rename = "direct_messages_topic")]
            F2,
            #[serde(rename = "from")]
            F3,
            #[serde(rename = "sender_chat")]
            F4,
            #[serde(rename = "sender_boost_count")]
            F5,
            #[serde(rename = "sender_business_bot")]
            F6,
            #[serde(rename = "sender_tag")]
            F7,
            #[serde(rename = "receiver_user")]
            F8,
            #[serde(rename = "ephemeral_message_id")]
            F9,
            #[serde(rename = "date")]
            F10,
            #[serde(rename = "guest_query_id")]
            F11,
            #[serde(rename = "business_connection_id")]
            F12,
            #[serde(rename = "chat")]
            F13,
            #[serde(rename = "forward_origin")]
            F14,
            #[serde(rename = "is_topic_message")]
            F15,
            #[serde(rename = "is_automatic_forward")]
            F16,
            #[serde(rename = "reply_to_message")]
            F17,
            #[serde(rename = "external_reply")]
            F18,
            #[serde(rename = "quote")]
            F19,
            #[serde(rename = "reply_to_story")]
            F20,
            #[serde(rename = "reply_to_checklist_task_id")]
            F21,
            #[serde(rename = "reply_to_poll_option_id")]
            F22,
            #[serde(rename = "via_bot")]
            F23,
            #[serde(rename = "guest_bot_caller_user")]
            F24,
            #[serde(rename = "guest_bot_caller_chat")]
            F25,
            #[serde(rename = "edit_date")]
            F26,
            #[serde(rename = "has_protected_content")]
            F27,
            #[serde(rename = "is_from_offline")]
            F28,
            #[serde(rename = "is_paid_post")]
            F29,
            #[serde(rename = "media_group_id")]
            F30,
            #[serde(rename = "author_signature")]
            F31,
            #[serde(rename = "paid_star_count")]
            F32,
            #[serde(rename = "text")]
            F33,
            #[serde(rename = "entities")]
            F34,
            #[serde(rename = "link_preview_options")]
            F35,
            #[serde(rename = "suggested_post_info")]
            F36,
            #[serde(rename = "effect_id")]
            F37,
            #[serde(rename = "rich_message")]
            F38,
            #[serde(rename = "animation")]
            F39,
            #[serde(rename = "audio")]
            F40,
            #[serde(rename = "document")]
            F41,
            #[serde(rename = "live_photo")]
            F42,
            #[serde(rename = "paid_media")]
            F43,
            #[serde(rename = "photo")]
            F44,
            #[serde(rename = "sticker")]
            F45,
            #[serde(rename = "story")]
            F46,
            #[serde(rename = "video")]
            F47,
            #[serde(rename = "video_note")]
            F48,
            #[serde(rename = "voice")]
            F49,
            #[serde(rename = "widget")]
            F50,
            #[serde(rename = "caption")]
            F51,
            #[serde(rename = "caption_entities")]
            F52,
            #[serde(rename = "show_caption_above_media")]
            F53,
            #[serde(rename = "has_media_spoiler")]
            F54,
            #[serde(rename = "checklist")]
            F55,
            #[serde(rename = "contact")]
            F56,
            #[serde(rename = "dice")]
            F57,
            #[serde(rename = "game")]
            F58,
            #[serde(rename = "poll")]
            F59,
            #[serde(rename = "venue")]
            F60,
            #[serde(rename = "location")]
            F61,
            #[serde(rename = "new_chat_members")]
            F62,
            #[serde(rename = "left_chat_member")]
            F63,
            #[serde(rename = "chat_owner_left")]
            F64,
            #[serde(rename = "chat_owner_changed")]
            F65,
            #[serde(rename = "new_chat_title")]
            F66,
            #[serde(rename = "new_chat_photo")]
            F67,
            #[serde(rename = "delete_chat_photo")]
            F68,
            #[serde(rename = "group_chat_created")]
            F69,
            #[serde(rename = "supergroup_chat_created")]
            F70,
            #[serde(rename = "channel_chat_created")]
            F71,
            #[serde(rename = "message_auto_delete_timer_changed")]
            F72,
            #[serde(rename = "migrate_to_chat_id")]
            F73,
            #[serde(rename = "migrate_from_chat_id")]
            F74,
            #[serde(rename = "pinned_message")]
            F75,
            #[serde(rename = "invoice")]
            F76,
            #[serde(rename = "successful_payment")]
            F77,
            #[serde(rename = "refunded_payment")]
            F78,
            #[serde(rename = "users_shared")]
            F79,
            #[serde(rename = "chat_shared")]
            F80,
            #[serde(rename = "gift")]
            F81,
            #[serde(rename = "unique_gift")]
            F82,
            #[serde(rename = "gift_upgrade_sent")]
            F83,
            #[serde(rename = "connected_website")]
            F84,
            #[serde(rename = "write_access_allowed")]
            F85,
            #[serde(rename = "passport_data")]
            F86,
            #[serde(rename = "proximity_alert_triggered")]
            F87,
            #[serde(rename = "boost_added")]
            F88,
            #[serde(rename = "chat_background_set")]
            F89,
            #[serde(rename = "checklist_tasks_done")]
            F90,
            #[serde(rename = "checklist_tasks_added")]
            F91,
            #[serde(rename = "community_chat_added")]
            F92,
            #[serde(rename = "community_chat_joined")]
            F93,
            #[serde(rename = "community_chat_removed")]
            F94,
            #[serde(rename = "direct_message_price_changed")]
            F95,
            #[serde(rename = "forum_topic_created")]
            F96,
            #[serde(rename = "forum_topic_edited")]
            F97,
            #[serde(rename = "forum_topic_closed")]
            F98,
            #[serde(rename = "forum_topic_reopened")]
            F99,
            #[serde(rename = "general_forum_topic_hidden")]
            F100,
            #[serde(rename = "general_forum_topic_unhidden")]
            F101,
            #[serde(rename = "giveaway_created")]
            F102,
            #[serde(rename = "giveaway")]
            F103,
            #[serde(rename = "giveaway_winners")]
            F104,
            #[serde(rename = "giveaway_completed")]
            F105,
            #[serde(rename = "managed_bot_created")]
            F106,
            #[serde(rename = "paid_message_price_changed")]
            F107,
            #[serde(rename = "paid_messages_waived")]
            F108,
            #[serde(rename = "poll_option_added")]
            F109,
            #[serde(rename = "poll_option_deleted")]
            F110,
            #[serde(rename = "suggested_post_approved")]
            F111,
            #[serde(rename = "suggested_post_approval_failed")]
            F112,
            #[serde(rename = "suggested_post_declined")]
            F113,
            #[serde(rename = "suggested_post_paid")]
            F114,
            #[serde(rename = "suggested_post_refunded")]
            F115,
            #[serde(rename = "ton_wallet_transfer")]
            F116,
            #[serde(rename = "video_chat_scheduled")]
            F117,
            #[serde(rename = "video_chat_started")]
            F118,
            #[serde(rename = "video_chat_ended")]
            F119,
            #[serde(rename = "video_chat_participants_invited")]
            F120,
            #[serde(rename = "web_app_data")]
            F121,
            #[serde(rename = "reply_markup")]
            F122,
            #[serde(other)]
            Unknown,
        }
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = Box<Message>;
            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str(stringify!(Message))
            }
            #[expect(
                clippy::too_many_lines,
                reason = "Bot API fields each require typed deserialization"
            )]
            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                let mut fields = Fields::new();
                while let Some(key) = map.next_key()? {
                    match key {
                        Key::F0 => {
                            Fields::read_map(
                                &mut fields.message_id,
                                &mut map,
                                "message_id",
                                std::marker::PhantomData::<i64>,
                            )?;
                        }
                        Key::F1 => {
                            Fields::read_map(
                                &mut fields.message_thread_id,
                                &mut map,
                                "message_thread_id",
                                std::marker::PhantomData::<Option<i64>>,
                            )?;
                        }
                        Key::F2 => {
                            Fields::read_map(
                                &mut fields.direct_messages_topic,
                                &mut map,
                                "direct_messages_topic",
                                std::marker::PhantomData::<Option<crate::DirectMessagesTopic>>,
                            )?;
                        }
                        Key::F3 => {
                            Fields::read_map(
                                &mut fields.from,
                                &mut map,
                                "from",
                                std::marker::PhantomData::<Option<crate::User>>,
                            )?;
                        }
                        Key::F4 => {
                            Fields::read_map(
                                &mut fields.sender_chat,
                                &mut map,
                                "sender_chat",
                                std::marker::PhantomData::<Option<crate::Chat>>,
                            )?;
                        }
                        Key::F5 => {
                            Fields::read_map(
                                &mut fields.sender_boost_count,
                                &mut map,
                                "sender_boost_count",
                                std::marker::PhantomData::<Option<i64>>,
                            )?;
                        }
                        Key::F6 => {
                            Fields::read_map(
                                &mut fields.sender_business_bot,
                                &mut map,
                                "sender_business_bot",
                                std::marker::PhantomData::<Option<crate::User>>,
                            )?;
                        }
                        Key::F7 => {
                            Fields::read_map(
                                &mut fields.sender_tag,
                                &mut map,
                                "sender_tag",
                                std::marker::PhantomData::<Option<String>>,
                            )?;
                        }
                        Key::F8 => {
                            Fields::read_map(
                                &mut fields.receiver_user,
                                &mut map,
                                "receiver_user",
                                std::marker::PhantomData::<Option<crate::User>>,
                            )?;
                        }
                        Key::F9 => {
                            Fields::read_map(
                                &mut fields.ephemeral_message_id,
                                &mut map,
                                "ephemeral_message_id",
                                std::marker::PhantomData::<Option<i64>>,
                            )?;
                        }
                        Key::F10 => {
                            Fields::read_map(
                                &mut fields.date,
                                &mut map,
                                "date",
                                std::marker::PhantomData::<crate::UnixTime>,
                            )?;
                        }
                        Key::F11 => {
                            Fields::read_map(
                                &mut fields.guest_query_id,
                                &mut map,
                                "guest_query_id",
                                std::marker::PhantomData::<Option<String>>,
                            )?;
                        }
                        Key::F12 => {
                            Fields::read_map(
                                &mut fields.business_connection_id,
                                &mut map,
                                "business_connection_id",
                                std::marker::PhantomData::<Option<String>>,
                            )?;
                        }
                        Key::F13 => {
                            Fields::read_map(
                                &mut fields.chat,
                                &mut map,
                                "chat",
                                std::marker::PhantomData::<crate::Chat>,
                            )?;
                        }
                        Key::F14 => {
                            Fields::read_map(
                                &mut fields.forward_origin,
                                &mut map,
                                "forward_origin",
                                std::marker::PhantomData::<Option<crate::MessageOrigin>>,
                            )?;
                        }
                        Key::F15 => {
                            Fields::read_map(
                                &mut fields.is_topic_message,
                                &mut map,
                                "is_topic_message",
                                std::marker::PhantomData::<bool>,
                            )?;
                        }
                        Key::F16 => {
                            Fields::read_map(
                                &mut fields.is_automatic_forward,
                                &mut map,
                                "is_automatic_forward",
                                std::marker::PhantomData::<bool>,
                            )?;
                        }
                        Key::F17 => {
                            Fields::read_map(
                                &mut fields.reply_to_message,
                                &mut map,
                                "reply_to_message",
                                OptionalBoxedSeed,
                            )?;
                        }
                        Key::F18 => {
                            Fields::read_map(
                                &mut fields.external_reply,
                                &mut map,
                                "external_reply",
                                std::marker::PhantomData::<Option<crate::ExternalReplyInfo>>,
                            )?;
                        }
                        Key::F19 => {
                            Fields::read_map(
                                &mut fields.quote,
                                &mut map,
                                "quote",
                                std::marker::PhantomData::<Option<crate::TextQuote>>,
                            )?;
                        }
                        Key::F20 => {
                            Fields::read_map(
                                &mut fields.reply_to_story,
                                &mut map,
                                "reply_to_story",
                                std::marker::PhantomData::<Option<crate::Story>>,
                            )?;
                        }
                        Key::F21 => {
                            Fields::read_map(
                                &mut fields.reply_to_checklist_task_id,
                                &mut map,
                                "reply_to_checklist_task_id",
                                std::marker::PhantomData::<Option<i64>>,
                            )?;
                        }
                        Key::F22 => {
                            Fields::read_map(
                                &mut fields.reply_to_poll_option_id,
                                &mut map,
                                "reply_to_poll_option_id",
                                std::marker::PhantomData::<Option<String>>,
                            )?;
                        }
                        Key::F23 => {
                            Fields::read_map(
                                &mut fields.via_bot,
                                &mut map,
                                "via_bot",
                                std::marker::PhantomData::<Option<crate::User>>,
                            )?;
                        }
                        Key::F24 => {
                            Fields::read_map(
                                &mut fields.guest_bot_caller_user,
                                &mut map,
                                "guest_bot_caller_user",
                                std::marker::PhantomData::<Option<crate::User>>,
                            )?;
                        }
                        Key::F25 => {
                            Fields::read_map(
                                &mut fields.guest_bot_caller_chat,
                                &mut map,
                                "guest_bot_caller_chat",
                                std::marker::PhantomData::<Option<crate::Chat>>,
                            )?;
                        }
                        Key::F26 => {
                            Fields::read_map(
                                &mut fields.edit_date,
                                &mut map,
                                "edit_date",
                                std::marker::PhantomData::<Option<crate::UnixTime>>,
                            )?;
                        }
                        Key::F27 => {
                            Fields::read_map(
                                &mut fields.has_protected_content,
                                &mut map,
                                "has_protected_content",
                                std::marker::PhantomData::<bool>,
                            )?;
                        }
                        Key::F28 => {
                            Fields::read_map(
                                &mut fields.is_from_offline,
                                &mut map,
                                "is_from_offline",
                                std::marker::PhantomData::<bool>,
                            )?;
                        }
                        Key::F29 => {
                            Fields::read_map(
                                &mut fields.is_paid_post,
                                &mut map,
                                "is_paid_post",
                                std::marker::PhantomData::<bool>,
                            )?;
                        }
                        Key::F30 => {
                            Fields::read_map(
                                &mut fields.media_group_id,
                                &mut map,
                                "media_group_id",
                                std::marker::PhantomData::<Option<String>>,
                            )?;
                        }
                        Key::F31 => {
                            Fields::read_map(
                                &mut fields.author_signature,
                                &mut map,
                                "author_signature",
                                std::marker::PhantomData::<Option<String>>,
                            )?;
                        }
                        Key::F32 => {
                            Fields::read_map(
                                &mut fields.paid_star_count,
                                &mut map,
                                "paid_star_count",
                                std::marker::PhantomData::<Option<i64>>,
                            )?;
                        }
                        Key::F33 => {
                            Fields::read_map(
                                &mut fields.text,
                                &mut map,
                                "text",
                                std::marker::PhantomData::<Option<String>>,
                            )?;
                        }
                        Key::F34 => {
                            Fields::read_map(
                                &mut fields.entities,
                                &mut map,
                                "entities",
                                std::marker::PhantomData::<Vec<crate::MessageEntity>>,
                            )?;
                        }
                        Key::F35 => {
                            Fields::read_map(
                                &mut fields.link_preview_options,
                                &mut map,
                                "link_preview_options",
                                std::marker::PhantomData::<Option<crate::LinkPreviewOptions>>,
                            )?;
                        }
                        Key::F36 => {
                            Fields::read_map(
                                &mut fields.suggested_post_info,
                                &mut map,
                                "suggested_post_info",
                                std::marker::PhantomData::<Option<crate::SuggestedPostInfo>>,
                            )?;
                        }
                        Key::F37 => {
                            Fields::read_map(
                                &mut fields.effect_id,
                                &mut map,
                                "effect_id",
                                std::marker::PhantomData::<Option<String>>,
                            )?;
                        }
                        Key::F38 => {
                            Fields::read_map(
                                &mut fields.rich_message,
                                &mut map,
                                "rich_message",
                                std::marker::PhantomData::<Option<crate::RichMessage>>,
                            )?;
                        }
                        Key::F39 => {
                            Fields::read_map(
                                &mut fields.animation,
                                &mut map,
                                "animation",
                                std::marker::PhantomData::<Option<crate::Animation>>,
                            )?;
                        }
                        Key::F40 => {
                            Fields::read_map(
                                &mut fields.audio,
                                &mut map,
                                "audio",
                                std::marker::PhantomData::<Option<crate::Audio>>,
                            )?;
                        }
                        Key::F41 => {
                            Fields::read_map(
                                &mut fields.document,
                                &mut map,
                                "document",
                                std::marker::PhantomData::<Option<crate::Document>>,
                            )?;
                        }
                        Key::F42 => {
                            Fields::read_map(
                                &mut fields.live_photo,
                                &mut map,
                                "live_photo",
                                std::marker::PhantomData::<Option<crate::LivePhoto>>,
                            )?;
                        }
                        Key::F43 => {
                            Fields::read_map(
                                &mut fields.paid_media,
                                &mut map,
                                "paid_media",
                                std::marker::PhantomData::<Option<crate::PaidMediaInfo>>,
                            )?;
                        }
                        Key::F44 => {
                            Fields::read_map(
                                &mut fields.photo,
                                &mut map,
                                "photo",
                                std::marker::PhantomData::<Vec<crate::PhotoSize>>,
                            )?;
                        }
                        Key::F45 => {
                            Fields::read_map(
                                &mut fields.sticker,
                                &mut map,
                                "sticker",
                                std::marker::PhantomData::<Option<crate::Sticker>>,
                            )?;
                        }
                        Key::F46 => {
                            Fields::read_map(
                                &mut fields.story,
                                &mut map,
                                "story",
                                std::marker::PhantomData::<Option<crate::Story>>,
                            )?;
                        }
                        Key::F47 => {
                            Fields::read_map(
                                &mut fields.video,
                                &mut map,
                                "video",
                                std::marker::PhantomData::<Option<crate::Video>>,
                            )?;
                        }
                        Key::F48 => {
                            Fields::read_map(
                                &mut fields.video_note,
                                &mut map,
                                "video_note",
                                std::marker::PhantomData::<Option<crate::VideoNote>>,
                            )?;
                        }
                        Key::F49 => {
                            Fields::read_map(
                                &mut fields.voice,
                                &mut map,
                                "voice",
                                std::marker::PhantomData::<Option<crate::Voice>>,
                            )?;
                        }
                        Key::F50 => {
                            Fields::read_map(
                                &mut fields.widget,
                                &mut map,
                                "widget",
                                std::marker::PhantomData::<Option<crate::Widget>>,
                            )?;
                        }
                        Key::F51 => {
                            Fields::read_map(
                                &mut fields.caption,
                                &mut map,
                                "caption",
                                std::marker::PhantomData::<Option<String>>,
                            )?;
                        }
                        Key::F52 => {
                            Fields::read_map(
                                &mut fields.caption_entities,
                                &mut map,
                                "caption_entities",
                                std::marker::PhantomData::<Vec<crate::MessageEntity>>,
                            )?;
                        }
                        Key::F53 => {
                            Fields::read_map(
                                &mut fields.show_caption_above_media,
                                &mut map,
                                "show_caption_above_media",
                                std::marker::PhantomData::<bool>,
                            )?;
                        }
                        Key::F54 => {
                            Fields::read_map(
                                &mut fields.has_media_spoiler,
                                &mut map,
                                "has_media_spoiler",
                                std::marker::PhantomData::<bool>,
                            )?;
                        }
                        Key::F55 => {
                            Fields::read_map(
                                &mut fields.checklist,
                                &mut map,
                                "checklist",
                                std::marker::PhantomData::<Option<crate::Checklist>>,
                            )?;
                        }
                        Key::F56 => {
                            Fields::read_map(
                                &mut fields.contact,
                                &mut map,
                                "contact",
                                std::marker::PhantomData::<Option<crate::Contact>>,
                            )?;
                        }
                        Key::F57 => {
                            Fields::read_map(
                                &mut fields.dice,
                                &mut map,
                                "dice",
                                std::marker::PhantomData::<Option<crate::Dice>>,
                            )?;
                        }
                        Key::F58 => {
                            Fields::read_map(
                                &mut fields.game,
                                &mut map,
                                "game",
                                std::marker::PhantomData::<Option<crate::Game>>,
                            )?;
                        }
                        Key::F59 => {
                            Fields::read_map(
                                &mut fields.poll,
                                &mut map,
                                "poll",
                                std::marker::PhantomData::<Option<crate::Poll>>,
                            )?;
                        }
                        Key::F60 => {
                            Fields::read_map(
                                &mut fields.venue,
                                &mut map,
                                "venue",
                                std::marker::PhantomData::<Option<crate::Venue>>,
                            )?;
                        }
                        Key::F61 => {
                            Fields::read_map(
                                &mut fields.location,
                                &mut map,
                                "location",
                                std::marker::PhantomData::<Option<crate::Location>>,
                            )?;
                        }
                        Key::F62 => {
                            Fields::read_map(
                                &mut fields.new_chat_members,
                                &mut map,
                                "new_chat_members",
                                std::marker::PhantomData::<Vec<crate::User>>,
                            )?;
                        }
                        Key::F63 => {
                            Fields::read_map(
                                &mut fields.left_chat_member,
                                &mut map,
                                "left_chat_member",
                                std::marker::PhantomData::<Option<crate::User>>,
                            )?;
                        }
                        Key::F64 => {
                            Fields::read_map(
                                &mut fields.chat_owner_left,
                                &mut map,
                                "chat_owner_left",
                                std::marker::PhantomData::<Option<crate::ChatOwnerLeft>>,
                            )?;
                        }
                        Key::F65 => {
                            Fields::read_map(
                                &mut fields.chat_owner_changed,
                                &mut map,
                                "chat_owner_changed",
                                std::marker::PhantomData::<Option<crate::ChatOwnerChanged>>,
                            )?;
                        }
                        Key::F66 => {
                            Fields::read_map(
                                &mut fields.new_chat_title,
                                &mut map,
                                "new_chat_title",
                                std::marker::PhantomData::<Option<String>>,
                            )?;
                        }
                        Key::F67 => {
                            Fields::read_map(
                                &mut fields.new_chat_photo,
                                &mut map,
                                "new_chat_photo",
                                std::marker::PhantomData::<Vec<crate::PhotoSize>>,
                            )?;
                        }
                        Key::F68 => {
                            Fields::read_map(
                                &mut fields.delete_chat_photo,
                                &mut map,
                                "delete_chat_photo",
                                std::marker::PhantomData::<bool>,
                            )?;
                        }
                        Key::F69 => {
                            Fields::read_map(
                                &mut fields.group_chat_created,
                                &mut map,
                                "group_chat_created",
                                std::marker::PhantomData::<bool>,
                            )?;
                        }
                        Key::F70 => {
                            Fields::read_map(
                                &mut fields.supergroup_chat_created,
                                &mut map,
                                "supergroup_chat_created",
                                std::marker::PhantomData::<bool>,
                            )?;
                        }
                        Key::F71 => {
                            Fields::read_map(
                                &mut fields.channel_chat_created,
                                &mut map,
                                "channel_chat_created",
                                std::marker::PhantomData::<bool>,
                            )?;
                        }
                        Key::F72 => {
                            Fields::read_map(
                                &mut fields.message_auto_delete_timer_changed,
                                &mut map,
                                "message_auto_delete_timer_changed",
                                std::marker::PhantomData::<
                                    Option<crate::MessageAutoDeleteTimerChanged>,
                                >,
                            )?;
                        }
                        Key::F73 => {
                            Fields::read_map(
                                &mut fields.migrate_to_chat_id,
                                &mut map,
                                "migrate_to_chat_id",
                                std::marker::PhantomData::<Option<crate::ChatId>>,
                            )?;
                        }
                        Key::F74 => {
                            Fields::read_map(
                                &mut fields.migrate_from_chat_id,
                                &mut map,
                                "migrate_from_chat_id",
                                std::marker::PhantomData::<Option<crate::ChatId>>,
                            )?;
                        }
                        Key::F75 => {
                            Fields::read_map(
                                &mut fields.pinned_message,
                                &mut map,
                                "pinned_message",
                                std::marker::PhantomData::<
                                    Option<Box<crate::MaybeInaccessibleMessage>>,
                                >,
                            )?;
                        }
                        Key::F76 => {
                            Fields::read_map(
                                &mut fields.invoice,
                                &mut map,
                                "invoice",
                                std::marker::PhantomData::<Option<crate::Invoice>>,
                            )?;
                        }
                        Key::F77 => {
                            Fields::read_map(
                                &mut fields.successful_payment,
                                &mut map,
                                "successful_payment",
                                std::marker::PhantomData::<Option<crate::SuccessfulPayment>>,
                            )?;
                        }
                        Key::F78 => {
                            Fields::read_map(
                                &mut fields.refunded_payment,
                                &mut map,
                                "refunded_payment",
                                std::marker::PhantomData::<Option<crate::RefundedPayment>>,
                            )?;
                        }
                        Key::F79 => {
                            Fields::read_map(
                                &mut fields.users_shared,
                                &mut map,
                                "users_shared",
                                std::marker::PhantomData::<Option<crate::UsersShared>>,
                            )?;
                        }
                        Key::F80 => {
                            Fields::read_map(
                                &mut fields.chat_shared,
                                &mut map,
                                "chat_shared",
                                std::marker::PhantomData::<Option<crate::ChatShared>>,
                            )?;
                        }
                        Key::F81 => {
                            Fields::read_map(
                                &mut fields.gift,
                                &mut map,
                                "gift",
                                std::marker::PhantomData::<Option<crate::GiftInfo>>,
                            )?;
                        }
                        Key::F82 => {
                            Fields::read_map(
                                &mut fields.unique_gift,
                                &mut map,
                                "unique_gift",
                                std::marker::PhantomData::<Option<crate::UniqueGiftInfo>>,
                            )?;
                        }
                        Key::F83 => {
                            Fields::read_map(
                                &mut fields.gift_upgrade_sent,
                                &mut map,
                                "gift_upgrade_sent",
                                std::marker::PhantomData::<Option<crate::GiftInfo>>,
                            )?;
                        }
                        Key::F84 => {
                            Fields::read_map(
                                &mut fields.connected_website,
                                &mut map,
                                "connected_website",
                                std::marker::PhantomData::<Option<String>>,
                            )?;
                        }
                        Key::F85 => {
                            Fields::read_map(
                                &mut fields.write_access_allowed,
                                &mut map,
                                "write_access_allowed",
                                std::marker::PhantomData::<Option<crate::WriteAccessAllowed>>,
                            )?;
                        }
                        Key::F86 => {
                            Fields::read_map(
                                &mut fields.passport_data,
                                &mut map,
                                "passport_data",
                                std::marker::PhantomData::<Option<crate::PassportData>>,
                            )?;
                        }
                        Key::F87 => {
                            Fields::read_map(
                                &mut fields.proximity_alert_triggered,
                                &mut map,
                                "proximity_alert_triggered",
                                std::marker::PhantomData::<Option<crate::ProximityAlertTriggered>>,
                            )?;
                        }
                        Key::F88 => {
                            Fields::read_map(
                                &mut fields.boost_added,
                                &mut map,
                                "boost_added",
                                std::marker::PhantomData::<Option<crate::ChatBoostAdded>>,
                            )?;
                        }
                        Key::F89 => {
                            Fields::read_map(
                                &mut fields.chat_background_set,
                                &mut map,
                                "chat_background_set",
                                std::marker::PhantomData::<Option<crate::ChatBackground>>,
                            )?;
                        }
                        Key::F90 => {
                            Fields::read_map(
                                &mut fields.checklist_tasks_done,
                                &mut map,
                                "checklist_tasks_done",
                                std::marker::PhantomData::<Option<Box<crate::ChecklistTasksDone>>>,
                            )?;
                        }
                        Key::F91 => {
                            Fields::read_map(
                                &mut fields.checklist_tasks_added,
                                &mut map,
                                "checklist_tasks_added",
                                std::marker::PhantomData::<Option<Box<crate::ChecklistTasksAdded>>>,
                            )?;
                        }
                        Key::F92 => {
                            Fields::read_map(
                                &mut fields.community_chat_added,
                                &mut map,
                                "community_chat_added",
                                std::marker::PhantomData::<Option<crate::CommunityChatAdded>>,
                            )?;
                        }
                        Key::F93 => {
                            Fields::read_map(
                                &mut fields.community_chat_joined,
                                &mut map,
                                "community_chat_joined",
                                std::marker::PhantomData::<Option<crate::CommunityChatJoined>>,
                            )?;
                        }
                        Key::F94 => {
                            Fields::read_map(
                                &mut fields.community_chat_removed,
                                &mut map,
                                "community_chat_removed",
                                std::marker::PhantomData::<Option<crate::CommunityChatRemoved>>,
                            )?;
                        }
                        Key::F95 => {
                            Fields::read_map(
                                &mut fields.direct_message_price_changed,
                                &mut map,
                                "direct_message_price_changed",
                                std::marker::PhantomData::<Option<crate::DirectMessagePriceChanged>>,
                            )?;
                        }
                        Key::F96 => {
                            Fields::read_map(
                                &mut fields.forum_topic_created,
                                &mut map,
                                "forum_topic_created",
                                std::marker::PhantomData::<Option<crate::ForumTopicCreated>>,
                            )?;
                        }
                        Key::F97 => {
                            Fields::read_map(
                                &mut fields.forum_topic_edited,
                                &mut map,
                                "forum_topic_edited",
                                std::marker::PhantomData::<Option<crate::ForumTopicEdited>>,
                            )?;
                        }
                        Key::F98 => {
                            Fields::read_map(
                                &mut fields.forum_topic_closed,
                                &mut map,
                                "forum_topic_closed",
                                std::marker::PhantomData::<Option<crate::ForumTopicClosed>>,
                            )?;
                        }
                        Key::F99 => {
                            Fields::read_map(
                                &mut fields.forum_topic_reopened,
                                &mut map,
                                "forum_topic_reopened",
                                std::marker::PhantomData::<Option<crate::ForumTopicReopened>>,
                            )?;
                        }
                        Key::F100 => {
                            Fields::read_map(
                                &mut fields.general_forum_topic_hidden,
                                &mut map,
                                "general_forum_topic_hidden",
                                std::marker::PhantomData::<Option<crate::GeneralForumTopicHidden>>,
                            )?;
                        }
                        Key::F101 => {
                            Fields::read_map(
                                &mut fields.general_forum_topic_unhidden,
                                &mut map,
                                "general_forum_topic_unhidden",
                                std::marker::PhantomData::<Option<crate::GeneralForumTopicUnhidden>>,
                            )?;
                        }
                        Key::F102 => {
                            Fields::read_map(
                                &mut fields.giveaway_created,
                                &mut map,
                                "giveaway_created",
                                std::marker::PhantomData::<Option<crate::GiveawayCreated>>,
                            )?;
                        }
                        Key::F103 => {
                            Fields::read_map(
                                &mut fields.giveaway,
                                &mut map,
                                "giveaway",
                                std::marker::PhantomData::<Option<crate::Giveaway>>,
                            )?;
                        }
                        Key::F104 => {
                            Fields::read_map(
                                &mut fields.giveaway_winners,
                                &mut map,
                                "giveaway_winners",
                                std::marker::PhantomData::<Option<crate::GiveawayWinners>>,
                            )?;
                        }
                        Key::F105 => {
                            Fields::read_map(
                                &mut fields.giveaway_completed,
                                &mut map,
                                "giveaway_completed",
                                std::marker::PhantomData::<Option<Box<crate::GiveawayCompleted>>>,
                            )?;
                        }
                        Key::F106 => {
                            Fields::read_map(
                                &mut fields.managed_bot_created,
                                &mut map,
                                "managed_bot_created",
                                std::marker::PhantomData::<Option<crate::ManagedBotCreated>>,
                            )?;
                        }
                        Key::F107 => {
                            Fields::read_map(
                                &mut fields.paid_message_price_changed,
                                &mut map,
                                "paid_message_price_changed",
                                std::marker::PhantomData::<Option<crate::PaidMessagePriceChanged>>,
                            )?;
                        }
                        Key::F108 => {
                            Fields::read_map(
                                &mut fields.paid_messages_waived,
                                &mut map,
                                "paid_messages_waived",
                                std::marker::PhantomData::<Option<crate::PaidMessagesWaived>>,
                            )?;
                        }
                        Key::F109 => {
                            Fields::read_map(
                                &mut fields.poll_option_added,
                                &mut map,
                                "poll_option_added",
                                std::marker::PhantomData::<Option<Box<crate::PollOptionAdded>>>,
                            )?;
                        }
                        Key::F110 => {
                            Fields::read_map(
                                &mut fields.poll_option_deleted,
                                &mut map,
                                "poll_option_deleted",
                                std::marker::PhantomData::<Option<Box<crate::PollOptionDeleted>>>,
                            )?;
                        }
                        Key::F111 => {
                            Fields::read_map(
                                &mut fields.suggested_post_approved,
                                &mut map,
                                "suggested_post_approved",
                                std::marker::PhantomData::<Option<Box<crate::SuggestedPostApproved>>>,
                            )?;
                        }
                        Key::F112 => {
                            Fields::read_map(
                                &mut fields.suggested_post_approval_failed,
                                &mut map,
                                "suggested_post_approval_failed",
                                std::marker::PhantomData::<
                                    Option<Box<crate::SuggestedPostApprovalFailed>>,
                                >,
                            )?;
                        }
                        Key::F113 => {
                            Fields::read_map(
                                &mut fields.suggested_post_declined,
                                &mut map,
                                "suggested_post_declined",
                                std::marker::PhantomData::<Option<Box<crate::SuggestedPostDeclined>>>,
                            )?;
                        }
                        Key::F114 => {
                            Fields::read_map(
                                &mut fields.suggested_post_paid,
                                &mut map,
                                "suggested_post_paid",
                                std::marker::PhantomData::<Option<Box<crate::SuggestedPostPaid>>>,
                            )?;
                        }
                        Key::F115 => {
                            Fields::read_map(
                                &mut fields.suggested_post_refunded,
                                &mut map,
                                "suggested_post_refunded",
                                std::marker::PhantomData::<Option<Box<crate::SuggestedPostRefunded>>>,
                            )?;
                        }
                        Key::F116 => {
                            Fields::read_map(
                                &mut fields.ton_wallet_transfer,
                                &mut map,
                                "ton_wallet_transfer",
                                std::marker::PhantomData::<Option<crate::TonWalletTransfer>>,
                            )?;
                        }
                        Key::F117 => {
                            Fields::read_map(
                                &mut fields.video_chat_scheduled,
                                &mut map,
                                "video_chat_scheduled",
                                std::marker::PhantomData::<Option<crate::VideoChatScheduled>>,
                            )?;
                        }
                        Key::F118 => {
                            Fields::read_map(
                                &mut fields.video_chat_started,
                                &mut map,
                                "video_chat_started",
                                std::marker::PhantomData::<Option<crate::VideoChatStarted>>,
                            )?;
                        }
                        Key::F119 => {
                            Fields::read_map(
                                &mut fields.video_chat_ended,
                                &mut map,
                                "video_chat_ended",
                                std::marker::PhantomData::<Option<crate::VideoChatEnded>>,
                            )?;
                        }
                        Key::F120 => {
                            Fields::read_map(
                                &mut fields.video_chat_participants_invited,
                                &mut map,
                                "video_chat_participants_invited",
                                std::marker::PhantomData::<
                                    Option<crate::VideoChatParticipantsInvited>,
                                >,
                            )?;
                        }
                        Key::F121 => {
                            Fields::read_map(
                                &mut fields.web_app_data,
                                &mut map,
                                "web_app_data",
                                std::marker::PhantomData::<Option<crate::WebAppData>>,
                            )?;
                        }
                        Key::F122 => {
                            Fields::read_map(
                                &mut fields.reply_markup,
                                &mut map,
                                "reply_markup",
                                std::marker::PhantomData::<Option<crate::InlineKeyboardMarkup>>,
                            )?;
                        }
                        Key::Unknown => {
                            map.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                fields.finish()
            }
            #[expect(
                clippy::too_many_lines,
                reason = "Serde sequence representation retains every Bot API field in specification order"
            )]
            fn visit_seq<A>(self, mut sequence: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::SeqAccess<'de>,
            {
                let mut fields = Fields::new();
                Fields::read_sequence(
                    &mut fields.message_id,
                    &mut sequence,
                    std::marker::PhantomData::<i64>,
                )?;
                Fields::read_sequence(
                    &mut fields.message_thread_id,
                    &mut sequence,
                    std::marker::PhantomData::<Option<i64>>,
                )?;
                Fields::read_sequence(
                    &mut fields.direct_messages_topic,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::DirectMessagesTopic>>,
                )?;
                Fields::read_sequence(
                    &mut fields.from,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::User>>,
                )?;
                Fields::read_sequence(
                    &mut fields.sender_chat,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Chat>>,
                )?;
                Fields::read_sequence(
                    &mut fields.sender_boost_count,
                    &mut sequence,
                    std::marker::PhantomData::<Option<i64>>,
                )?;
                Fields::read_sequence(
                    &mut fields.sender_business_bot,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::User>>,
                )?;
                Fields::read_sequence(
                    &mut fields.sender_tag,
                    &mut sequence,
                    std::marker::PhantomData::<Option<String>>,
                )?;
                Fields::read_sequence(
                    &mut fields.receiver_user,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::User>>,
                )?;
                Fields::read_sequence(
                    &mut fields.ephemeral_message_id,
                    &mut sequence,
                    std::marker::PhantomData::<Option<i64>>,
                )?;
                Fields::read_sequence(
                    &mut fields.date,
                    &mut sequence,
                    std::marker::PhantomData::<crate::UnixTime>,
                )?;
                Fields::read_sequence(
                    &mut fields.guest_query_id,
                    &mut sequence,
                    std::marker::PhantomData::<Option<String>>,
                )?;
                Fields::read_sequence(
                    &mut fields.business_connection_id,
                    &mut sequence,
                    std::marker::PhantomData::<Option<String>>,
                )?;
                Fields::read_sequence(
                    &mut fields.chat,
                    &mut sequence,
                    std::marker::PhantomData::<crate::Chat>,
                )?;
                Fields::read_sequence(
                    &mut fields.forward_origin,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::MessageOrigin>>,
                )?;
                Fields::read_sequence(
                    &mut fields.is_topic_message,
                    &mut sequence,
                    std::marker::PhantomData::<bool>,
                )?;
                Fields::read_sequence(
                    &mut fields.is_automatic_forward,
                    &mut sequence,
                    std::marker::PhantomData::<bool>,
                )?;
                Fields::read_sequence(
                    &mut fields.reply_to_message,
                    &mut sequence,
                    OptionalBoxedSeed,
                )?;
                Fields::read_sequence(
                    &mut fields.external_reply,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::ExternalReplyInfo>>,
                )?;
                Fields::read_sequence(
                    &mut fields.quote,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::TextQuote>>,
                )?;
                Fields::read_sequence(
                    &mut fields.reply_to_story,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Story>>,
                )?;
                Fields::read_sequence(
                    &mut fields.reply_to_checklist_task_id,
                    &mut sequence,
                    std::marker::PhantomData::<Option<i64>>,
                )?;
                Fields::read_sequence(
                    &mut fields.reply_to_poll_option_id,
                    &mut sequence,
                    std::marker::PhantomData::<Option<String>>,
                )?;
                Fields::read_sequence(
                    &mut fields.via_bot,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::User>>,
                )?;
                Fields::read_sequence(
                    &mut fields.guest_bot_caller_user,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::User>>,
                )?;
                Fields::read_sequence(
                    &mut fields.guest_bot_caller_chat,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Chat>>,
                )?;
                Fields::read_sequence(
                    &mut fields.edit_date,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::UnixTime>>,
                )?;
                Fields::read_sequence(
                    &mut fields.has_protected_content,
                    &mut sequence,
                    std::marker::PhantomData::<bool>,
                )?;
                Fields::read_sequence(
                    &mut fields.is_from_offline,
                    &mut sequence,
                    std::marker::PhantomData::<bool>,
                )?;
                Fields::read_sequence(
                    &mut fields.is_paid_post,
                    &mut sequence,
                    std::marker::PhantomData::<bool>,
                )?;
                Fields::read_sequence(
                    &mut fields.media_group_id,
                    &mut sequence,
                    std::marker::PhantomData::<Option<String>>,
                )?;
                Fields::read_sequence(
                    &mut fields.author_signature,
                    &mut sequence,
                    std::marker::PhantomData::<Option<String>>,
                )?;
                Fields::read_sequence(
                    &mut fields.paid_star_count,
                    &mut sequence,
                    std::marker::PhantomData::<Option<i64>>,
                )?;
                Fields::read_sequence(
                    &mut fields.text,
                    &mut sequence,
                    std::marker::PhantomData::<Option<String>>,
                )?;
                Fields::read_sequence(
                    &mut fields.entities,
                    &mut sequence,
                    std::marker::PhantomData::<Vec<crate::MessageEntity>>,
                )?;
                Fields::read_sequence(
                    &mut fields.link_preview_options,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::LinkPreviewOptions>>,
                )?;
                Fields::read_sequence(
                    &mut fields.suggested_post_info,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::SuggestedPostInfo>>,
                )?;
                Fields::read_sequence(
                    &mut fields.effect_id,
                    &mut sequence,
                    std::marker::PhantomData::<Option<String>>,
                )?;
                Fields::read_sequence(
                    &mut fields.rich_message,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::RichMessage>>,
                )?;
                Fields::read_sequence(
                    &mut fields.animation,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Animation>>,
                )?;
                Fields::read_sequence(
                    &mut fields.audio,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Audio>>,
                )?;
                Fields::read_sequence(
                    &mut fields.document,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Document>>,
                )?;
                Fields::read_sequence(
                    &mut fields.live_photo,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::LivePhoto>>,
                )?;
                Fields::read_sequence(
                    &mut fields.paid_media,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::PaidMediaInfo>>,
                )?;
                Fields::read_sequence(
                    &mut fields.photo,
                    &mut sequence,
                    std::marker::PhantomData::<Vec<crate::PhotoSize>>,
                )?;
                Fields::read_sequence(
                    &mut fields.sticker,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Sticker>>,
                )?;
                Fields::read_sequence(
                    &mut fields.story,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Story>>,
                )?;
                Fields::read_sequence(
                    &mut fields.video,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Video>>,
                )?;
                Fields::read_sequence(
                    &mut fields.video_note,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::VideoNote>>,
                )?;
                Fields::read_sequence(
                    &mut fields.voice,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Voice>>,
                )?;
                Fields::read_sequence(
                    &mut fields.widget,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Widget>>,
                )?;
                Fields::read_sequence(
                    &mut fields.caption,
                    &mut sequence,
                    std::marker::PhantomData::<Option<String>>,
                )?;
                Fields::read_sequence(
                    &mut fields.caption_entities,
                    &mut sequence,
                    std::marker::PhantomData::<Vec<crate::MessageEntity>>,
                )?;
                Fields::read_sequence(
                    &mut fields.show_caption_above_media,
                    &mut sequence,
                    std::marker::PhantomData::<bool>,
                )?;
                Fields::read_sequence(
                    &mut fields.has_media_spoiler,
                    &mut sequence,
                    std::marker::PhantomData::<bool>,
                )?;
                Fields::read_sequence(
                    &mut fields.checklist,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Checklist>>,
                )?;
                Fields::read_sequence(
                    &mut fields.contact,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Contact>>,
                )?;
                Fields::read_sequence(
                    &mut fields.dice,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Dice>>,
                )?;
                Fields::read_sequence(
                    &mut fields.game,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Game>>,
                )?;
                Fields::read_sequence(
                    &mut fields.poll,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Poll>>,
                )?;
                Fields::read_sequence(
                    &mut fields.venue,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Venue>>,
                )?;
                Fields::read_sequence(
                    &mut fields.location,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Location>>,
                )?;
                Fields::read_sequence(
                    &mut fields.new_chat_members,
                    &mut sequence,
                    std::marker::PhantomData::<Vec<crate::User>>,
                )?;
                Fields::read_sequence(
                    &mut fields.left_chat_member,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::User>>,
                )?;
                Fields::read_sequence(
                    &mut fields.chat_owner_left,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::ChatOwnerLeft>>,
                )?;
                Fields::read_sequence(
                    &mut fields.chat_owner_changed,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::ChatOwnerChanged>>,
                )?;
                Fields::read_sequence(
                    &mut fields.new_chat_title,
                    &mut sequence,
                    std::marker::PhantomData::<Option<String>>,
                )?;
                Fields::read_sequence(
                    &mut fields.new_chat_photo,
                    &mut sequence,
                    std::marker::PhantomData::<Vec<crate::PhotoSize>>,
                )?;
                Fields::read_sequence(
                    &mut fields.delete_chat_photo,
                    &mut sequence,
                    std::marker::PhantomData::<bool>,
                )?;
                Fields::read_sequence(
                    &mut fields.group_chat_created,
                    &mut sequence,
                    std::marker::PhantomData::<bool>,
                )?;
                Fields::read_sequence(
                    &mut fields.supergroup_chat_created,
                    &mut sequence,
                    std::marker::PhantomData::<bool>,
                )?;
                Fields::read_sequence(
                    &mut fields.channel_chat_created,
                    &mut sequence,
                    std::marker::PhantomData::<bool>,
                )?;
                Fields::read_sequence(
                    &mut fields.message_auto_delete_timer_changed,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::MessageAutoDeleteTimerChanged>>,
                )?;
                Fields::read_sequence(
                    &mut fields.migrate_to_chat_id,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::ChatId>>,
                )?;
                Fields::read_sequence(
                    &mut fields.migrate_from_chat_id,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::ChatId>>,
                )?;
                Fields::read_sequence(
                    &mut fields.pinned_message,
                    &mut sequence,
                    std::marker::PhantomData::<Option<Box<crate::MaybeInaccessibleMessage>>>,
                )?;
                Fields::read_sequence(
                    &mut fields.invoice,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Invoice>>,
                )?;
                Fields::read_sequence(
                    &mut fields.successful_payment,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::SuccessfulPayment>>,
                )?;
                Fields::read_sequence(
                    &mut fields.refunded_payment,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::RefundedPayment>>,
                )?;
                Fields::read_sequence(
                    &mut fields.users_shared,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::UsersShared>>,
                )?;
                Fields::read_sequence(
                    &mut fields.chat_shared,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::ChatShared>>,
                )?;
                Fields::read_sequence(
                    &mut fields.gift,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::GiftInfo>>,
                )?;
                Fields::read_sequence(
                    &mut fields.unique_gift,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::UniqueGiftInfo>>,
                )?;
                Fields::read_sequence(
                    &mut fields.gift_upgrade_sent,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::GiftInfo>>,
                )?;
                Fields::read_sequence(
                    &mut fields.connected_website,
                    &mut sequence,
                    std::marker::PhantomData::<Option<String>>,
                )?;
                Fields::read_sequence(
                    &mut fields.write_access_allowed,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::WriteAccessAllowed>>,
                )?;
                Fields::read_sequence(
                    &mut fields.passport_data,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::PassportData>>,
                )?;
                Fields::read_sequence(
                    &mut fields.proximity_alert_triggered,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::ProximityAlertTriggered>>,
                )?;
                Fields::read_sequence(
                    &mut fields.boost_added,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::ChatBoostAdded>>,
                )?;
                Fields::read_sequence(
                    &mut fields.chat_background_set,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::ChatBackground>>,
                )?;
                Fields::read_sequence(
                    &mut fields.checklist_tasks_done,
                    &mut sequence,
                    std::marker::PhantomData::<Option<Box<crate::ChecklistTasksDone>>>,
                )?;
                Fields::read_sequence(
                    &mut fields.checklist_tasks_added,
                    &mut sequence,
                    std::marker::PhantomData::<Option<Box<crate::ChecklistTasksAdded>>>,
                )?;
                Fields::read_sequence(
                    &mut fields.community_chat_added,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::CommunityChatAdded>>,
                )?;
                Fields::read_sequence(
                    &mut fields.community_chat_joined,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::CommunityChatJoined>>,
                )?;
                Fields::read_sequence(
                    &mut fields.community_chat_removed,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::CommunityChatRemoved>>,
                )?;
                Fields::read_sequence(
                    &mut fields.direct_message_price_changed,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::DirectMessagePriceChanged>>,
                )?;
                Fields::read_sequence(
                    &mut fields.forum_topic_created,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::ForumTopicCreated>>,
                )?;
                Fields::read_sequence(
                    &mut fields.forum_topic_edited,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::ForumTopicEdited>>,
                )?;
                Fields::read_sequence(
                    &mut fields.forum_topic_closed,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::ForumTopicClosed>>,
                )?;
                Fields::read_sequence(
                    &mut fields.forum_topic_reopened,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::ForumTopicReopened>>,
                )?;
                Fields::read_sequence(
                    &mut fields.general_forum_topic_hidden,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::GeneralForumTopicHidden>>,
                )?;
                Fields::read_sequence(
                    &mut fields.general_forum_topic_unhidden,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::GeneralForumTopicUnhidden>>,
                )?;
                Fields::read_sequence(
                    &mut fields.giveaway_created,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::GiveawayCreated>>,
                )?;
                Fields::read_sequence(
                    &mut fields.giveaway,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::Giveaway>>,
                )?;
                Fields::read_sequence(
                    &mut fields.giveaway_winners,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::GiveawayWinners>>,
                )?;
                Fields::read_sequence(
                    &mut fields.giveaway_completed,
                    &mut sequence,
                    std::marker::PhantomData::<Option<Box<crate::GiveawayCompleted>>>,
                )?;
                Fields::read_sequence(
                    &mut fields.managed_bot_created,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::ManagedBotCreated>>,
                )?;
                Fields::read_sequence(
                    &mut fields.paid_message_price_changed,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::PaidMessagePriceChanged>>,
                )?;
                Fields::read_sequence(
                    &mut fields.paid_messages_waived,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::PaidMessagesWaived>>,
                )?;
                Fields::read_sequence(
                    &mut fields.poll_option_added,
                    &mut sequence,
                    std::marker::PhantomData::<Option<Box<crate::PollOptionAdded>>>,
                )?;
                Fields::read_sequence(
                    &mut fields.poll_option_deleted,
                    &mut sequence,
                    std::marker::PhantomData::<Option<Box<crate::PollOptionDeleted>>>,
                )?;
                Fields::read_sequence(
                    &mut fields.suggested_post_approved,
                    &mut sequence,
                    std::marker::PhantomData::<Option<Box<crate::SuggestedPostApproved>>>,
                )?;
                Fields::read_sequence(
                    &mut fields.suggested_post_approval_failed,
                    &mut sequence,
                    std::marker::PhantomData::<Option<Box<crate::SuggestedPostApprovalFailed>>>,
                )?;
                Fields::read_sequence(
                    &mut fields.suggested_post_declined,
                    &mut sequence,
                    std::marker::PhantomData::<Option<Box<crate::SuggestedPostDeclined>>>,
                )?;
                Fields::read_sequence(
                    &mut fields.suggested_post_paid,
                    &mut sequence,
                    std::marker::PhantomData::<Option<Box<crate::SuggestedPostPaid>>>,
                )?;
                Fields::read_sequence(
                    &mut fields.suggested_post_refunded,
                    &mut sequence,
                    std::marker::PhantomData::<Option<Box<crate::SuggestedPostRefunded>>>,
                )?;
                Fields::read_sequence(
                    &mut fields.ton_wallet_transfer,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::TonWalletTransfer>>,
                )?;
                Fields::read_sequence(
                    &mut fields.video_chat_scheduled,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::VideoChatScheduled>>,
                )?;
                Fields::read_sequence(
                    &mut fields.video_chat_started,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::VideoChatStarted>>,
                )?;
                Fields::read_sequence(
                    &mut fields.video_chat_ended,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::VideoChatEnded>>,
                )?;
                Fields::read_sequence(
                    &mut fields.video_chat_participants_invited,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::VideoChatParticipantsInvited>>,
                )?;
                Fields::read_sequence(
                    &mut fields.web_app_data,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::WebAppData>>,
                )?;
                Fields::read_sequence(
                    &mut fields.reply_markup,
                    &mut sequence,
                    std::marker::PhantomData::<Option<crate::InlineKeyboardMarkup>>,
                )?;
                fields.finish()
            }
        }
        deserializer.deserialize_struct(
            stringify!(Message),
            &[
                "message_id",
                "message_thread_id",
                "direct_messages_topic",
                "from",
                "sender_chat",
                "sender_boost_count",
                "sender_business_bot",
                "sender_tag",
                "receiver_user",
                "ephemeral_message_id",
                "date",
                "guest_query_id",
                "business_connection_id",
                "chat",
                "forward_origin",
                "is_topic_message",
                "is_automatic_forward",
                "reply_to_message",
                "external_reply",
                "quote",
                "reply_to_story",
                "reply_to_checklist_task_id",
                "reply_to_poll_option_id",
                "via_bot",
                "guest_bot_caller_user",
                "guest_bot_caller_chat",
                "edit_date",
                "has_protected_content",
                "is_from_offline",
                "is_paid_post",
                "media_group_id",
                "author_signature",
                "paid_star_count",
                "text",
                "entities",
                "link_preview_options",
                "suggested_post_info",
                "effect_id",
                "rich_message",
                "animation",
                "audio",
                "document",
                "live_photo",
                "paid_media",
                "photo",
                "sticker",
                "story",
                "video",
                "video_note",
                "voice",
                "widget",
                "caption",
                "caption_entities",
                "show_caption_above_media",
                "has_media_spoiler",
                "checklist",
                "contact",
                "dice",
                "game",
                "poll",
                "venue",
                "location",
                "new_chat_members",
                "left_chat_member",
                "chat_owner_left",
                "chat_owner_changed",
                "new_chat_title",
                "new_chat_photo",
                "delete_chat_photo",
                "group_chat_created",
                "supergroup_chat_created",
                "channel_chat_created",
                "message_auto_delete_timer_changed",
                "migrate_to_chat_id",
                "migrate_from_chat_id",
                "pinned_message",
                "invoice",
                "successful_payment",
                "refunded_payment",
                "users_shared",
                "chat_shared",
                "gift",
                "unique_gift",
                "gift_upgrade_sent",
                "connected_website",
                "write_access_allowed",
                "passport_data",
                "proximity_alert_triggered",
                "boost_added",
                "chat_background_set",
                "checklist_tasks_done",
                "checklist_tasks_added",
                "community_chat_added",
                "community_chat_joined",
                "community_chat_removed",
                "direct_message_price_changed",
                "forum_topic_created",
                "forum_topic_edited",
                "forum_topic_closed",
                "forum_topic_reopened",
                "general_forum_topic_hidden",
                "general_forum_topic_unhidden",
                "giveaway_created",
                "giveaway",
                "giveaway_winners",
                "giveaway_completed",
                "managed_bot_created",
                "paid_message_price_changed",
                "paid_messages_waived",
                "poll_option_added",
                "poll_option_deleted",
                "suggested_post_approved",
                "suggested_post_approval_failed",
                "suggested_post_declined",
                "suggested_post_paid",
                "suggested_post_refunded",
                "ton_wallet_transfer",
                "video_chat_scheduled",
                "video_chat_started",
                "video_chat_ended",
                "video_chat_participants_invited",
                "web_app_data",
                "reply_markup",
            ],
            Visitor,
        )
    }
}
impl Clone for Message {
    fn clone(&self) -> Self {
        *self.clone_boxed()
    }
}
impl Message {
    #[expect(
        clippy::too_many_lines,
        reason = "Heap cloning retains every Bot API field without recursive stack temporaries"
    )]
    pub(crate) fn clone_boxed(&self) -> Box<Self> {
        struct Fields {
            message_id: std::cell::OnceCell<i64>,
            message_thread_id: std::cell::OnceCell<Option<i64>>,
            direct_messages_topic: std::cell::OnceCell<Option<crate::DirectMessagesTopic>>,
            from: std::cell::OnceCell<Option<crate::User>>,
            sender_chat: std::cell::OnceCell<Option<crate::Chat>>,
            sender_boost_count: std::cell::OnceCell<Option<i64>>,
            sender_business_bot: std::cell::OnceCell<Option<crate::User>>,
            sender_tag: std::cell::OnceCell<Option<String>>,
            receiver_user: std::cell::OnceCell<Option<crate::User>>,
            ephemeral_message_id: std::cell::OnceCell<Option<i64>>,
            date: std::cell::OnceCell<crate::UnixTime>,
            guest_query_id: std::cell::OnceCell<Option<String>>,
            business_connection_id: std::cell::OnceCell<Option<String>>,
            chat: std::cell::OnceCell<crate::Chat>,
            forward_origin: std::cell::OnceCell<Option<crate::MessageOrigin>>,
            is_topic_message: std::cell::OnceCell<bool>,
            is_automatic_forward: std::cell::OnceCell<bool>,
            reply_to_message: std::cell::OnceCell<Option<Box<crate::Message>>>,
            external_reply: std::cell::OnceCell<Option<crate::ExternalReplyInfo>>,
            quote: std::cell::OnceCell<Option<crate::TextQuote>>,
            reply_to_story: std::cell::OnceCell<Option<crate::Story>>,
            reply_to_checklist_task_id: std::cell::OnceCell<Option<i64>>,
            reply_to_poll_option_id: std::cell::OnceCell<Option<String>>,
            via_bot: std::cell::OnceCell<Option<crate::User>>,
            guest_bot_caller_user: std::cell::OnceCell<Option<crate::User>>,
            guest_bot_caller_chat: std::cell::OnceCell<Option<crate::Chat>>,
            edit_date: std::cell::OnceCell<Option<crate::UnixTime>>,
            has_protected_content: std::cell::OnceCell<bool>,
            is_from_offline: std::cell::OnceCell<bool>,
            is_paid_post: std::cell::OnceCell<bool>,
            media_group_id: std::cell::OnceCell<Option<String>>,
            author_signature: std::cell::OnceCell<Option<String>>,
            paid_star_count: std::cell::OnceCell<Option<i64>>,
            text: std::cell::OnceCell<Option<String>>,
            entities: std::cell::OnceCell<Vec<crate::MessageEntity>>,
            link_preview_options: std::cell::OnceCell<Option<crate::LinkPreviewOptions>>,
            suggested_post_info: std::cell::OnceCell<Option<crate::SuggestedPostInfo>>,
            effect_id: std::cell::OnceCell<Option<String>>,
            rich_message: std::cell::OnceCell<Option<crate::RichMessage>>,
            animation: std::cell::OnceCell<Option<crate::Animation>>,
            audio: std::cell::OnceCell<Option<crate::Audio>>,
            document: std::cell::OnceCell<Option<crate::Document>>,
            live_photo: std::cell::OnceCell<Option<crate::LivePhoto>>,
            paid_media: std::cell::OnceCell<Option<crate::PaidMediaInfo>>,
            photo: std::cell::OnceCell<Vec<crate::PhotoSize>>,
            sticker: std::cell::OnceCell<Option<crate::Sticker>>,
            story: std::cell::OnceCell<Option<crate::Story>>,
            video: std::cell::OnceCell<Option<crate::Video>>,
            video_note: std::cell::OnceCell<Option<crate::VideoNote>>,
            voice: std::cell::OnceCell<Option<crate::Voice>>,
            widget: std::cell::OnceCell<Option<crate::Widget>>,
            caption: std::cell::OnceCell<Option<String>>,
            caption_entities: std::cell::OnceCell<Vec<crate::MessageEntity>>,
            show_caption_above_media: std::cell::OnceCell<bool>,
            has_media_spoiler: std::cell::OnceCell<bool>,
            checklist: std::cell::OnceCell<Option<crate::Checklist>>,
            contact: std::cell::OnceCell<Option<crate::Contact>>,
            dice: std::cell::OnceCell<Option<crate::Dice>>,
            game: std::cell::OnceCell<Option<crate::Game>>,
            poll: std::cell::OnceCell<Option<crate::Poll>>,
            venue: std::cell::OnceCell<Option<crate::Venue>>,
            location: std::cell::OnceCell<Option<crate::Location>>,
            new_chat_members: std::cell::OnceCell<Vec<crate::User>>,
            left_chat_member: std::cell::OnceCell<Option<crate::User>>,
            chat_owner_left: std::cell::OnceCell<Option<crate::ChatOwnerLeft>>,
            chat_owner_changed: std::cell::OnceCell<Option<crate::ChatOwnerChanged>>,
            new_chat_title: std::cell::OnceCell<Option<String>>,
            new_chat_photo: std::cell::OnceCell<Vec<crate::PhotoSize>>,
            delete_chat_photo: std::cell::OnceCell<bool>,
            group_chat_created: std::cell::OnceCell<bool>,
            supergroup_chat_created: std::cell::OnceCell<bool>,
            channel_chat_created: std::cell::OnceCell<bool>,
            message_auto_delete_timer_changed:
                std::cell::OnceCell<Option<crate::MessageAutoDeleteTimerChanged>>,
            migrate_to_chat_id: std::cell::OnceCell<Option<crate::ChatId>>,
            migrate_from_chat_id: std::cell::OnceCell<Option<crate::ChatId>>,
            pinned_message: std::cell::OnceCell<Option<Box<crate::MaybeInaccessibleMessage>>>,
            invoice: std::cell::OnceCell<Option<crate::Invoice>>,
            successful_payment: std::cell::OnceCell<Option<crate::SuccessfulPayment>>,
            refunded_payment: std::cell::OnceCell<Option<crate::RefundedPayment>>,
            users_shared: std::cell::OnceCell<Option<crate::UsersShared>>,
            chat_shared: std::cell::OnceCell<Option<crate::ChatShared>>,
            gift: std::cell::OnceCell<Option<crate::GiftInfo>>,
            unique_gift: std::cell::OnceCell<Option<crate::UniqueGiftInfo>>,
            gift_upgrade_sent: std::cell::OnceCell<Option<crate::GiftInfo>>,
            connected_website: std::cell::OnceCell<Option<String>>,
            write_access_allowed: std::cell::OnceCell<Option<crate::WriteAccessAllowed>>,
            passport_data: std::cell::OnceCell<Option<crate::PassportData>>,
            proximity_alert_triggered: std::cell::OnceCell<Option<crate::ProximityAlertTriggered>>,
            boost_added: std::cell::OnceCell<Option<crate::ChatBoostAdded>>,
            chat_background_set: std::cell::OnceCell<Option<crate::ChatBackground>>,
            checklist_tasks_done: std::cell::OnceCell<Option<Box<crate::ChecklistTasksDone>>>,
            checklist_tasks_added: std::cell::OnceCell<Option<Box<crate::ChecklistTasksAdded>>>,
            community_chat_added: std::cell::OnceCell<Option<crate::CommunityChatAdded>>,
            community_chat_joined: std::cell::OnceCell<Option<crate::CommunityChatJoined>>,
            community_chat_removed: std::cell::OnceCell<Option<crate::CommunityChatRemoved>>,
            direct_message_price_changed:
                std::cell::OnceCell<Option<crate::DirectMessagePriceChanged>>,
            forum_topic_created: std::cell::OnceCell<Option<crate::ForumTopicCreated>>,
            forum_topic_edited: std::cell::OnceCell<Option<crate::ForumTopicEdited>>,
            forum_topic_closed: std::cell::OnceCell<Option<crate::ForumTopicClosed>>,
            forum_topic_reopened: std::cell::OnceCell<Option<crate::ForumTopicReopened>>,
            general_forum_topic_hidden: std::cell::OnceCell<Option<crate::GeneralForumTopicHidden>>,
            general_forum_topic_unhidden:
                std::cell::OnceCell<Option<crate::GeneralForumTopicUnhidden>>,
            giveaway_created: std::cell::OnceCell<Option<crate::GiveawayCreated>>,
            giveaway: std::cell::OnceCell<Option<crate::Giveaway>>,
            giveaway_winners: std::cell::OnceCell<Option<crate::GiveawayWinners>>,
            giveaway_completed: std::cell::OnceCell<Option<Box<crate::GiveawayCompleted>>>,
            managed_bot_created: std::cell::OnceCell<Option<crate::ManagedBotCreated>>,
            paid_message_price_changed: std::cell::OnceCell<Option<crate::PaidMessagePriceChanged>>,
            paid_messages_waived: std::cell::OnceCell<Option<crate::PaidMessagesWaived>>,
            poll_option_added: std::cell::OnceCell<Option<Box<crate::PollOptionAdded>>>,
            poll_option_deleted: std::cell::OnceCell<Option<Box<crate::PollOptionDeleted>>>,
            suggested_post_approved: std::cell::OnceCell<Option<Box<crate::SuggestedPostApproved>>>,
            suggested_post_approval_failed:
                std::cell::OnceCell<Option<Box<crate::SuggestedPostApprovalFailed>>>,
            suggested_post_declined: std::cell::OnceCell<Option<Box<crate::SuggestedPostDeclined>>>,
            suggested_post_paid: std::cell::OnceCell<Option<Box<crate::SuggestedPostPaid>>>,
            suggested_post_refunded: std::cell::OnceCell<Option<Box<crate::SuggestedPostRefunded>>>,
            ton_wallet_transfer: std::cell::OnceCell<Option<crate::TonWalletTransfer>>,
            video_chat_scheduled: std::cell::OnceCell<Option<crate::VideoChatScheduled>>,
            video_chat_started: std::cell::OnceCell<Option<crate::VideoChatStarted>>,
            video_chat_ended: std::cell::OnceCell<Option<crate::VideoChatEnded>>,
            video_chat_participants_invited:
                std::cell::OnceCell<Option<crate::VideoChatParticipantsInvited>>,
            web_app_data: std::cell::OnceCell<Option<crate::WebAppData>>,
            reply_markup: std::cell::OnceCell<Option<crate::InlineKeyboardMarkup>>,
        }
        impl Fields {
            #[inline(never)]
            #[expect(
                clippy::too_many_lines,
                reason = "Wide recursive DTO clone storage is initialized outside the recursive stack frame"
            )]
            fn new() -> Box<Self> {
                Box::new(Self {
                    message_id: std::cell::OnceCell::new(),
                    message_thread_id: std::cell::OnceCell::new(),
                    direct_messages_topic: std::cell::OnceCell::new(),
                    from: std::cell::OnceCell::new(),
                    sender_chat: std::cell::OnceCell::new(),
                    sender_boost_count: std::cell::OnceCell::new(),
                    sender_business_bot: std::cell::OnceCell::new(),
                    sender_tag: std::cell::OnceCell::new(),
                    receiver_user: std::cell::OnceCell::new(),
                    ephemeral_message_id: std::cell::OnceCell::new(),
                    date: std::cell::OnceCell::new(),
                    guest_query_id: std::cell::OnceCell::new(),
                    business_connection_id: std::cell::OnceCell::new(),
                    chat: std::cell::OnceCell::new(),
                    forward_origin: std::cell::OnceCell::new(),
                    is_topic_message: std::cell::OnceCell::new(),
                    is_automatic_forward: std::cell::OnceCell::new(),
                    reply_to_message: std::cell::OnceCell::new(),
                    external_reply: std::cell::OnceCell::new(),
                    quote: std::cell::OnceCell::new(),
                    reply_to_story: std::cell::OnceCell::new(),
                    reply_to_checklist_task_id: std::cell::OnceCell::new(),
                    reply_to_poll_option_id: std::cell::OnceCell::new(),
                    via_bot: std::cell::OnceCell::new(),
                    guest_bot_caller_user: std::cell::OnceCell::new(),
                    guest_bot_caller_chat: std::cell::OnceCell::new(),
                    edit_date: std::cell::OnceCell::new(),
                    has_protected_content: std::cell::OnceCell::new(),
                    is_from_offline: std::cell::OnceCell::new(),
                    is_paid_post: std::cell::OnceCell::new(),
                    media_group_id: std::cell::OnceCell::new(),
                    author_signature: std::cell::OnceCell::new(),
                    paid_star_count: std::cell::OnceCell::new(),
                    text: std::cell::OnceCell::new(),
                    entities: std::cell::OnceCell::new(),
                    link_preview_options: std::cell::OnceCell::new(),
                    suggested_post_info: std::cell::OnceCell::new(),
                    effect_id: std::cell::OnceCell::new(),
                    rich_message: std::cell::OnceCell::new(),
                    animation: std::cell::OnceCell::new(),
                    audio: std::cell::OnceCell::new(),
                    document: std::cell::OnceCell::new(),
                    live_photo: std::cell::OnceCell::new(),
                    paid_media: std::cell::OnceCell::new(),
                    photo: std::cell::OnceCell::new(),
                    sticker: std::cell::OnceCell::new(),
                    story: std::cell::OnceCell::new(),
                    video: std::cell::OnceCell::new(),
                    video_note: std::cell::OnceCell::new(),
                    voice: std::cell::OnceCell::new(),
                    widget: std::cell::OnceCell::new(),
                    caption: std::cell::OnceCell::new(),
                    caption_entities: std::cell::OnceCell::new(),
                    show_caption_above_media: std::cell::OnceCell::new(),
                    has_media_spoiler: std::cell::OnceCell::new(),
                    checklist: std::cell::OnceCell::new(),
                    contact: std::cell::OnceCell::new(),
                    dice: std::cell::OnceCell::new(),
                    game: std::cell::OnceCell::new(),
                    poll: std::cell::OnceCell::new(),
                    venue: std::cell::OnceCell::new(),
                    location: std::cell::OnceCell::new(),
                    new_chat_members: std::cell::OnceCell::new(),
                    left_chat_member: std::cell::OnceCell::new(),
                    chat_owner_left: std::cell::OnceCell::new(),
                    chat_owner_changed: std::cell::OnceCell::new(),
                    new_chat_title: std::cell::OnceCell::new(),
                    new_chat_photo: std::cell::OnceCell::new(),
                    delete_chat_photo: std::cell::OnceCell::new(),
                    group_chat_created: std::cell::OnceCell::new(),
                    supergroup_chat_created: std::cell::OnceCell::new(),
                    channel_chat_created: std::cell::OnceCell::new(),
                    message_auto_delete_timer_changed: std::cell::OnceCell::new(),
                    migrate_to_chat_id: std::cell::OnceCell::new(),
                    migrate_from_chat_id: std::cell::OnceCell::new(),
                    pinned_message: std::cell::OnceCell::new(),
                    invoice: std::cell::OnceCell::new(),
                    successful_payment: std::cell::OnceCell::new(),
                    refunded_payment: std::cell::OnceCell::new(),
                    users_shared: std::cell::OnceCell::new(),
                    chat_shared: std::cell::OnceCell::new(),
                    gift: std::cell::OnceCell::new(),
                    unique_gift: std::cell::OnceCell::new(),
                    gift_upgrade_sent: std::cell::OnceCell::new(),
                    connected_website: std::cell::OnceCell::new(),
                    write_access_allowed: std::cell::OnceCell::new(),
                    passport_data: std::cell::OnceCell::new(),
                    proximity_alert_triggered: std::cell::OnceCell::new(),
                    boost_added: std::cell::OnceCell::new(),
                    chat_background_set: std::cell::OnceCell::new(),
                    checklist_tasks_done: std::cell::OnceCell::new(),
                    checklist_tasks_added: std::cell::OnceCell::new(),
                    community_chat_added: std::cell::OnceCell::new(),
                    community_chat_joined: std::cell::OnceCell::new(),
                    community_chat_removed: std::cell::OnceCell::new(),
                    direct_message_price_changed: std::cell::OnceCell::new(),
                    forum_topic_created: std::cell::OnceCell::new(),
                    forum_topic_edited: std::cell::OnceCell::new(),
                    forum_topic_closed: std::cell::OnceCell::new(),
                    forum_topic_reopened: std::cell::OnceCell::new(),
                    general_forum_topic_hidden: std::cell::OnceCell::new(),
                    general_forum_topic_unhidden: std::cell::OnceCell::new(),
                    giveaway_created: std::cell::OnceCell::new(),
                    giveaway: std::cell::OnceCell::new(),
                    giveaway_winners: std::cell::OnceCell::new(),
                    giveaway_completed: std::cell::OnceCell::new(),
                    managed_bot_created: std::cell::OnceCell::new(),
                    paid_message_price_changed: std::cell::OnceCell::new(),
                    paid_messages_waived: std::cell::OnceCell::new(),
                    poll_option_added: std::cell::OnceCell::new(),
                    poll_option_deleted: std::cell::OnceCell::new(),
                    suggested_post_approved: std::cell::OnceCell::new(),
                    suggested_post_approval_failed: std::cell::OnceCell::new(),
                    suggested_post_declined: std::cell::OnceCell::new(),
                    suggested_post_paid: std::cell::OnceCell::new(),
                    suggested_post_refunded: std::cell::OnceCell::new(),
                    ton_wallet_transfer: std::cell::OnceCell::new(),
                    video_chat_scheduled: std::cell::OnceCell::new(),
                    video_chat_started: std::cell::OnceCell::new(),
                    video_chat_ended: std::cell::OnceCell::new(),
                    video_chat_participants_invited: std::cell::OnceCell::new(),
                    web_app_data: std::cell::OnceCell::new(),
                    reply_markup: std::cell::OnceCell::new(),
                })
            }
            #[inline(never)]
            fn clone_field<T, F: FnOnce() -> T>(slot: &mut std::cell::OnceCell<T>, clone: F) {
                *slot = std::cell::OnceCell::from(clone());
            }
            #[inline(never)]
            #[expect(
                clippy::too_many_lines,
                reason = "Wide DTO clone fields are moved to the result after recursive cloning has returned"
            )]
            fn finish(mut self: Box<Self>) -> Box<Message> {
                Box::new(Message {
                    message_id: self
                        .message_id
                        .take()
                        .expect("every cloned field is initialized"),
                    message_thread_id: self
                        .message_thread_id
                        .take()
                        .expect("every cloned field is initialized"),
                    direct_messages_topic: self
                        .direct_messages_topic
                        .take()
                        .expect("every cloned field is initialized"),
                    from: self.from.take().expect("every cloned field is initialized"),
                    sender_chat: self
                        .sender_chat
                        .take()
                        .expect("every cloned field is initialized"),
                    sender_boost_count: self
                        .sender_boost_count
                        .take()
                        .expect("every cloned field is initialized"),
                    sender_business_bot: self
                        .sender_business_bot
                        .take()
                        .expect("every cloned field is initialized"),
                    sender_tag: self
                        .sender_tag
                        .take()
                        .expect("every cloned field is initialized"),
                    receiver_user: self
                        .receiver_user
                        .take()
                        .expect("every cloned field is initialized"),
                    ephemeral_message_id: self
                        .ephemeral_message_id
                        .take()
                        .expect("every cloned field is initialized"),
                    date: self.date.take().expect("every cloned field is initialized"),
                    guest_query_id: self
                        .guest_query_id
                        .take()
                        .expect("every cloned field is initialized"),
                    business_connection_id: self
                        .business_connection_id
                        .take()
                        .expect("every cloned field is initialized"),
                    chat: self.chat.take().expect("every cloned field is initialized"),
                    forward_origin: self
                        .forward_origin
                        .take()
                        .expect("every cloned field is initialized"),
                    is_topic_message: self
                        .is_topic_message
                        .take()
                        .expect("every cloned field is initialized"),
                    is_automatic_forward: self
                        .is_automatic_forward
                        .take()
                        .expect("every cloned field is initialized"),
                    reply_to_message: self
                        .reply_to_message
                        .take()
                        .expect("every cloned field is initialized"),
                    external_reply: self
                        .external_reply
                        .take()
                        .expect("every cloned field is initialized"),
                    quote: self
                        .quote
                        .take()
                        .expect("every cloned field is initialized"),
                    reply_to_story: self
                        .reply_to_story
                        .take()
                        .expect("every cloned field is initialized"),
                    reply_to_checklist_task_id: self
                        .reply_to_checklist_task_id
                        .take()
                        .expect("every cloned field is initialized"),
                    reply_to_poll_option_id: self
                        .reply_to_poll_option_id
                        .take()
                        .expect("every cloned field is initialized"),
                    via_bot: self
                        .via_bot
                        .take()
                        .expect("every cloned field is initialized"),
                    guest_bot_caller_user: self
                        .guest_bot_caller_user
                        .take()
                        .expect("every cloned field is initialized"),
                    guest_bot_caller_chat: self
                        .guest_bot_caller_chat
                        .take()
                        .expect("every cloned field is initialized"),
                    edit_date: self
                        .edit_date
                        .take()
                        .expect("every cloned field is initialized"),
                    has_protected_content: self
                        .has_protected_content
                        .take()
                        .expect("every cloned field is initialized"),
                    is_from_offline: self
                        .is_from_offline
                        .take()
                        .expect("every cloned field is initialized"),
                    is_paid_post: self
                        .is_paid_post
                        .take()
                        .expect("every cloned field is initialized"),
                    media_group_id: self
                        .media_group_id
                        .take()
                        .expect("every cloned field is initialized"),
                    author_signature: self
                        .author_signature
                        .take()
                        .expect("every cloned field is initialized"),
                    paid_star_count: self
                        .paid_star_count
                        .take()
                        .expect("every cloned field is initialized"),
                    text: self.text.take().expect("every cloned field is initialized"),
                    entities: self
                        .entities
                        .take()
                        .expect("every cloned field is initialized"),
                    link_preview_options: self
                        .link_preview_options
                        .take()
                        .expect("every cloned field is initialized"),
                    suggested_post_info: self
                        .suggested_post_info
                        .take()
                        .expect("every cloned field is initialized"),
                    effect_id: self
                        .effect_id
                        .take()
                        .expect("every cloned field is initialized"),
                    rich_message: self
                        .rich_message
                        .take()
                        .expect("every cloned field is initialized"),
                    animation: self
                        .animation
                        .take()
                        .expect("every cloned field is initialized"),
                    audio: self
                        .audio
                        .take()
                        .expect("every cloned field is initialized"),
                    document: self
                        .document
                        .take()
                        .expect("every cloned field is initialized"),
                    live_photo: self
                        .live_photo
                        .take()
                        .expect("every cloned field is initialized"),
                    paid_media: self
                        .paid_media
                        .take()
                        .expect("every cloned field is initialized"),
                    photo: self
                        .photo
                        .take()
                        .expect("every cloned field is initialized"),
                    sticker: self
                        .sticker
                        .take()
                        .expect("every cloned field is initialized"),
                    story: self
                        .story
                        .take()
                        .expect("every cloned field is initialized"),
                    video: self
                        .video
                        .take()
                        .expect("every cloned field is initialized"),
                    video_note: self
                        .video_note
                        .take()
                        .expect("every cloned field is initialized"),
                    voice: self
                        .voice
                        .take()
                        .expect("every cloned field is initialized"),
                    widget: self
                        .widget
                        .take()
                        .expect("every cloned field is initialized"),
                    caption: self
                        .caption
                        .take()
                        .expect("every cloned field is initialized"),
                    caption_entities: self
                        .caption_entities
                        .take()
                        .expect("every cloned field is initialized"),
                    show_caption_above_media: self
                        .show_caption_above_media
                        .take()
                        .expect("every cloned field is initialized"),
                    has_media_spoiler: self
                        .has_media_spoiler
                        .take()
                        .expect("every cloned field is initialized"),
                    checklist: self
                        .checklist
                        .take()
                        .expect("every cloned field is initialized"),
                    contact: self
                        .contact
                        .take()
                        .expect("every cloned field is initialized"),
                    dice: self.dice.take().expect("every cloned field is initialized"),
                    game: self.game.take().expect("every cloned field is initialized"),
                    poll: self.poll.take().expect("every cloned field is initialized"),
                    venue: self
                        .venue
                        .take()
                        .expect("every cloned field is initialized"),
                    location: self
                        .location
                        .take()
                        .expect("every cloned field is initialized"),
                    new_chat_members: self
                        .new_chat_members
                        .take()
                        .expect("every cloned field is initialized"),
                    left_chat_member: self
                        .left_chat_member
                        .take()
                        .expect("every cloned field is initialized"),
                    chat_owner_left: self
                        .chat_owner_left
                        .take()
                        .expect("every cloned field is initialized"),
                    chat_owner_changed: self
                        .chat_owner_changed
                        .take()
                        .expect("every cloned field is initialized"),
                    new_chat_title: self
                        .new_chat_title
                        .take()
                        .expect("every cloned field is initialized"),
                    new_chat_photo: self
                        .new_chat_photo
                        .take()
                        .expect("every cloned field is initialized"),
                    delete_chat_photo: self
                        .delete_chat_photo
                        .take()
                        .expect("every cloned field is initialized"),
                    group_chat_created: self
                        .group_chat_created
                        .take()
                        .expect("every cloned field is initialized"),
                    supergroup_chat_created: self
                        .supergroup_chat_created
                        .take()
                        .expect("every cloned field is initialized"),
                    channel_chat_created: self
                        .channel_chat_created
                        .take()
                        .expect("every cloned field is initialized"),
                    message_auto_delete_timer_changed: self
                        .message_auto_delete_timer_changed
                        .take()
                        .expect("every cloned field is initialized"),
                    migrate_to_chat_id: self
                        .migrate_to_chat_id
                        .take()
                        .expect("every cloned field is initialized"),
                    migrate_from_chat_id: self
                        .migrate_from_chat_id
                        .take()
                        .expect("every cloned field is initialized"),
                    pinned_message: self
                        .pinned_message
                        .take()
                        .expect("every cloned field is initialized"),
                    invoice: self
                        .invoice
                        .take()
                        .expect("every cloned field is initialized"),
                    successful_payment: self
                        .successful_payment
                        .take()
                        .expect("every cloned field is initialized"),
                    refunded_payment: self
                        .refunded_payment
                        .take()
                        .expect("every cloned field is initialized"),
                    users_shared: self
                        .users_shared
                        .take()
                        .expect("every cloned field is initialized"),
                    chat_shared: self
                        .chat_shared
                        .take()
                        .expect("every cloned field is initialized"),
                    gift: self.gift.take().expect("every cloned field is initialized"),
                    unique_gift: self
                        .unique_gift
                        .take()
                        .expect("every cloned field is initialized"),
                    gift_upgrade_sent: self
                        .gift_upgrade_sent
                        .take()
                        .expect("every cloned field is initialized"),
                    connected_website: self
                        .connected_website
                        .take()
                        .expect("every cloned field is initialized"),
                    write_access_allowed: self
                        .write_access_allowed
                        .take()
                        .expect("every cloned field is initialized"),
                    passport_data: self
                        .passport_data
                        .take()
                        .expect("every cloned field is initialized"),
                    proximity_alert_triggered: self
                        .proximity_alert_triggered
                        .take()
                        .expect("every cloned field is initialized"),
                    boost_added: self
                        .boost_added
                        .take()
                        .expect("every cloned field is initialized"),
                    chat_background_set: self
                        .chat_background_set
                        .take()
                        .expect("every cloned field is initialized"),
                    checklist_tasks_done: self
                        .checklist_tasks_done
                        .take()
                        .expect("every cloned field is initialized"),
                    checklist_tasks_added: self
                        .checklist_tasks_added
                        .take()
                        .expect("every cloned field is initialized"),
                    community_chat_added: self
                        .community_chat_added
                        .take()
                        .expect("every cloned field is initialized"),
                    community_chat_joined: self
                        .community_chat_joined
                        .take()
                        .expect("every cloned field is initialized"),
                    community_chat_removed: self
                        .community_chat_removed
                        .take()
                        .expect("every cloned field is initialized"),
                    direct_message_price_changed: self
                        .direct_message_price_changed
                        .take()
                        .expect("every cloned field is initialized"),
                    forum_topic_created: self
                        .forum_topic_created
                        .take()
                        .expect("every cloned field is initialized"),
                    forum_topic_edited: self
                        .forum_topic_edited
                        .take()
                        .expect("every cloned field is initialized"),
                    forum_topic_closed: self
                        .forum_topic_closed
                        .take()
                        .expect("every cloned field is initialized"),
                    forum_topic_reopened: self
                        .forum_topic_reopened
                        .take()
                        .expect("every cloned field is initialized"),
                    general_forum_topic_hidden: self
                        .general_forum_topic_hidden
                        .take()
                        .expect("every cloned field is initialized"),
                    general_forum_topic_unhidden: self
                        .general_forum_topic_unhidden
                        .take()
                        .expect("every cloned field is initialized"),
                    giveaway_created: self
                        .giveaway_created
                        .take()
                        .expect("every cloned field is initialized"),
                    giveaway: self
                        .giveaway
                        .take()
                        .expect("every cloned field is initialized"),
                    giveaway_winners: self
                        .giveaway_winners
                        .take()
                        .expect("every cloned field is initialized"),
                    giveaway_completed: self
                        .giveaway_completed
                        .take()
                        .expect("every cloned field is initialized"),
                    managed_bot_created: self
                        .managed_bot_created
                        .take()
                        .expect("every cloned field is initialized"),
                    paid_message_price_changed: self
                        .paid_message_price_changed
                        .take()
                        .expect("every cloned field is initialized"),
                    paid_messages_waived: self
                        .paid_messages_waived
                        .take()
                        .expect("every cloned field is initialized"),
                    poll_option_added: self
                        .poll_option_added
                        .take()
                        .expect("every cloned field is initialized"),
                    poll_option_deleted: self
                        .poll_option_deleted
                        .take()
                        .expect("every cloned field is initialized"),
                    suggested_post_approved: self
                        .suggested_post_approved
                        .take()
                        .expect("every cloned field is initialized"),
                    suggested_post_approval_failed: self
                        .suggested_post_approval_failed
                        .take()
                        .expect("every cloned field is initialized"),
                    suggested_post_declined: self
                        .suggested_post_declined
                        .take()
                        .expect("every cloned field is initialized"),
                    suggested_post_paid: self
                        .suggested_post_paid
                        .take()
                        .expect("every cloned field is initialized"),
                    suggested_post_refunded: self
                        .suggested_post_refunded
                        .take()
                        .expect("every cloned field is initialized"),
                    ton_wallet_transfer: self
                        .ton_wallet_transfer
                        .take()
                        .expect("every cloned field is initialized"),
                    video_chat_scheduled: self
                        .video_chat_scheduled
                        .take()
                        .expect("every cloned field is initialized"),
                    video_chat_started: self
                        .video_chat_started
                        .take()
                        .expect("every cloned field is initialized"),
                    video_chat_ended: self
                        .video_chat_ended
                        .take()
                        .expect("every cloned field is initialized"),
                    video_chat_participants_invited: self
                        .video_chat_participants_invited
                        .take()
                        .expect("every cloned field is initialized"),
                    web_app_data: self
                        .web_app_data
                        .take()
                        .expect("every cloned field is initialized"),
                    reply_markup: self
                        .reply_markup
                        .take()
                        .expect("every cloned field is initialized"),
                })
            }
        }
        let mut fields = Fields::new();
        Fields::clone_field(&mut fields.message_id, || self.message_id);
        Fields::clone_field(&mut fields.message_thread_id, || self.message_thread_id);
        Fields::clone_field(&mut fields.direct_messages_topic, || {
            std::clone::Clone::clone(&self.direct_messages_topic)
        });
        Fields::clone_field(&mut fields.from, || std::clone::Clone::clone(&self.from));
        Fields::clone_field(&mut fields.sender_chat, || {
            std::clone::Clone::clone(&self.sender_chat)
        });
        Fields::clone_field(&mut fields.sender_boost_count, || self.sender_boost_count);
        Fields::clone_field(&mut fields.sender_business_bot, || {
            std::clone::Clone::clone(&self.sender_business_bot)
        });
        Fields::clone_field(&mut fields.sender_tag, || {
            std::clone::Clone::clone(&self.sender_tag)
        });
        Fields::clone_field(&mut fields.receiver_user, || {
            std::clone::Clone::clone(&self.receiver_user)
        });
        Fields::clone_field(&mut fields.ephemeral_message_id, || {
            self.ephemeral_message_id
        });
        Fields::clone_field(&mut fields.date, || self.date);
        Fields::clone_field(&mut fields.guest_query_id, || {
            std::clone::Clone::clone(&self.guest_query_id)
        });
        Fields::clone_field(&mut fields.business_connection_id, || {
            std::clone::Clone::clone(&self.business_connection_id)
        });
        Fields::clone_field(&mut fields.chat, || std::clone::Clone::clone(&self.chat));
        Fields::clone_field(&mut fields.forward_origin, || {
            std::clone::Clone::clone(&self.forward_origin)
        });
        Fields::clone_field(&mut fields.is_topic_message, || self.is_topic_message);
        Fields::clone_field(&mut fields.is_automatic_forward, || {
            self.is_automatic_forward
        });
        Fields::clone_field(&mut fields.reply_to_message, || {
            self.reply_to_message
                .as_deref()
                .map(crate::Message::clone_boxed)
        });
        Fields::clone_field(&mut fields.external_reply, || {
            std::clone::Clone::clone(&self.external_reply)
        });
        Fields::clone_field(&mut fields.quote, || std::clone::Clone::clone(&self.quote));
        Fields::clone_field(&mut fields.reply_to_story, || {
            std::clone::Clone::clone(&self.reply_to_story)
        });
        Fields::clone_field(&mut fields.reply_to_checklist_task_id, || {
            self.reply_to_checklist_task_id
        });
        Fields::clone_field(&mut fields.reply_to_poll_option_id, || {
            std::clone::Clone::clone(&self.reply_to_poll_option_id)
        });
        Fields::clone_field(&mut fields.via_bot, || {
            std::clone::Clone::clone(&self.via_bot)
        });
        Fields::clone_field(&mut fields.guest_bot_caller_user, || {
            std::clone::Clone::clone(&self.guest_bot_caller_user)
        });
        Fields::clone_field(&mut fields.guest_bot_caller_chat, || {
            std::clone::Clone::clone(&self.guest_bot_caller_chat)
        });
        Fields::clone_field(&mut fields.edit_date, || self.edit_date);
        Fields::clone_field(&mut fields.has_protected_content, || {
            self.has_protected_content
        });
        Fields::clone_field(&mut fields.is_from_offline, || self.is_from_offline);
        Fields::clone_field(&mut fields.is_paid_post, || self.is_paid_post);
        Fields::clone_field(&mut fields.media_group_id, || {
            std::clone::Clone::clone(&self.media_group_id)
        });
        Fields::clone_field(&mut fields.author_signature, || {
            std::clone::Clone::clone(&self.author_signature)
        });
        Fields::clone_field(&mut fields.paid_star_count, || self.paid_star_count);
        Fields::clone_field(&mut fields.text, || std::clone::Clone::clone(&self.text));
        Fields::clone_field(&mut fields.entities, || {
            std::clone::Clone::clone(&self.entities)
        });
        Fields::clone_field(&mut fields.link_preview_options, || {
            std::clone::Clone::clone(&self.link_preview_options)
        });
        Fields::clone_field(&mut fields.suggested_post_info, || {
            std::clone::Clone::clone(&self.suggested_post_info)
        });
        Fields::clone_field(&mut fields.effect_id, || {
            std::clone::Clone::clone(&self.effect_id)
        });
        Fields::clone_field(&mut fields.rich_message, || {
            std::clone::Clone::clone(&self.rich_message)
        });
        Fields::clone_field(&mut fields.animation, || {
            std::clone::Clone::clone(&self.animation)
        });
        Fields::clone_field(&mut fields.audio, || std::clone::Clone::clone(&self.audio));
        Fields::clone_field(&mut fields.document, || {
            std::clone::Clone::clone(&self.document)
        });
        Fields::clone_field(&mut fields.live_photo, || {
            std::clone::Clone::clone(&self.live_photo)
        });
        Fields::clone_field(&mut fields.paid_media, || {
            std::clone::Clone::clone(&self.paid_media)
        });
        Fields::clone_field(&mut fields.photo, || std::clone::Clone::clone(&self.photo));
        Fields::clone_field(&mut fields.sticker, || {
            std::clone::Clone::clone(&self.sticker)
        });
        Fields::clone_field(&mut fields.story, || std::clone::Clone::clone(&self.story));
        Fields::clone_field(&mut fields.video, || std::clone::Clone::clone(&self.video));
        Fields::clone_field(&mut fields.video_note, || {
            std::clone::Clone::clone(&self.video_note)
        });
        Fields::clone_field(&mut fields.voice, || std::clone::Clone::clone(&self.voice));
        Fields::clone_field(&mut fields.widget, || {
            std::clone::Clone::clone(&self.widget)
        });
        Fields::clone_field(&mut fields.caption, || {
            std::clone::Clone::clone(&self.caption)
        });
        Fields::clone_field(&mut fields.caption_entities, || {
            std::clone::Clone::clone(&self.caption_entities)
        });
        Fields::clone_field(&mut fields.show_caption_above_media, || {
            self.show_caption_above_media
        });
        Fields::clone_field(&mut fields.has_media_spoiler, || self.has_media_spoiler);
        Fields::clone_field(&mut fields.checklist, || {
            std::clone::Clone::clone(&self.checklist)
        });
        Fields::clone_field(&mut fields.contact, || {
            std::clone::Clone::clone(&self.contact)
        });
        Fields::clone_field(&mut fields.dice, || std::clone::Clone::clone(&self.dice));
        Fields::clone_field(&mut fields.game, || std::clone::Clone::clone(&self.game));
        Fields::clone_field(&mut fields.poll, || std::clone::Clone::clone(&self.poll));
        Fields::clone_field(&mut fields.venue, || std::clone::Clone::clone(&self.venue));
        Fields::clone_field(&mut fields.location, || {
            std::clone::Clone::clone(&self.location)
        });
        Fields::clone_field(&mut fields.new_chat_members, || {
            std::clone::Clone::clone(&self.new_chat_members)
        });
        Fields::clone_field(&mut fields.left_chat_member, || {
            std::clone::Clone::clone(&self.left_chat_member)
        });
        Fields::clone_field(&mut fields.chat_owner_left, || {
            std::clone::Clone::clone(&self.chat_owner_left)
        });
        Fields::clone_field(&mut fields.chat_owner_changed, || {
            std::clone::Clone::clone(&self.chat_owner_changed)
        });
        Fields::clone_field(&mut fields.new_chat_title, || {
            std::clone::Clone::clone(&self.new_chat_title)
        });
        Fields::clone_field(&mut fields.new_chat_photo, || {
            std::clone::Clone::clone(&self.new_chat_photo)
        });
        Fields::clone_field(&mut fields.delete_chat_photo, || self.delete_chat_photo);
        Fields::clone_field(&mut fields.group_chat_created, || self.group_chat_created);
        Fields::clone_field(&mut fields.supergroup_chat_created, || {
            self.supergroup_chat_created
        });
        Fields::clone_field(&mut fields.channel_chat_created, || {
            self.channel_chat_created
        });
        Fields::clone_field(&mut fields.message_auto_delete_timer_changed, || {
            std::clone::Clone::clone(&self.message_auto_delete_timer_changed)
        });
        Fields::clone_field(&mut fields.migrate_to_chat_id, || self.migrate_to_chat_id);
        Fields::clone_field(&mut fields.migrate_from_chat_id, || {
            self.migrate_from_chat_id
        });
        Fields::clone_field(&mut fields.pinned_message, || {
            std::clone::Clone::clone(&self.pinned_message)
        });
        Fields::clone_field(&mut fields.invoice, || {
            std::clone::Clone::clone(&self.invoice)
        });
        Fields::clone_field(&mut fields.successful_payment, || {
            std::clone::Clone::clone(&self.successful_payment)
        });
        Fields::clone_field(&mut fields.refunded_payment, || {
            std::clone::Clone::clone(&self.refunded_payment)
        });
        Fields::clone_field(&mut fields.users_shared, || {
            std::clone::Clone::clone(&self.users_shared)
        });
        Fields::clone_field(&mut fields.chat_shared, || {
            std::clone::Clone::clone(&self.chat_shared)
        });
        Fields::clone_field(&mut fields.gift, || std::clone::Clone::clone(&self.gift));
        Fields::clone_field(&mut fields.unique_gift, || {
            std::clone::Clone::clone(&self.unique_gift)
        });
        Fields::clone_field(&mut fields.gift_upgrade_sent, || {
            std::clone::Clone::clone(&self.gift_upgrade_sent)
        });
        Fields::clone_field(&mut fields.connected_website, || {
            std::clone::Clone::clone(&self.connected_website)
        });
        Fields::clone_field(&mut fields.write_access_allowed, || {
            std::clone::Clone::clone(&self.write_access_allowed)
        });
        Fields::clone_field(&mut fields.passport_data, || {
            std::clone::Clone::clone(&self.passport_data)
        });
        Fields::clone_field(&mut fields.proximity_alert_triggered, || {
            std::clone::Clone::clone(&self.proximity_alert_triggered)
        });
        Fields::clone_field(&mut fields.boost_added, || {
            std::clone::Clone::clone(&self.boost_added)
        });
        Fields::clone_field(&mut fields.chat_background_set, || {
            std::clone::Clone::clone(&self.chat_background_set)
        });
        Fields::clone_field(&mut fields.checklist_tasks_done, || {
            std::clone::Clone::clone(&self.checklist_tasks_done)
        });
        Fields::clone_field(&mut fields.checklist_tasks_added, || {
            std::clone::Clone::clone(&self.checklist_tasks_added)
        });
        Fields::clone_field(&mut fields.community_chat_added, || {
            std::clone::Clone::clone(&self.community_chat_added)
        });
        Fields::clone_field(&mut fields.community_chat_joined, || {
            std::clone::Clone::clone(&self.community_chat_joined)
        });
        Fields::clone_field(&mut fields.community_chat_removed, || {
            std::clone::Clone::clone(&self.community_chat_removed)
        });
        Fields::clone_field(&mut fields.direct_message_price_changed, || {
            std::clone::Clone::clone(&self.direct_message_price_changed)
        });
        Fields::clone_field(&mut fields.forum_topic_created, || {
            std::clone::Clone::clone(&self.forum_topic_created)
        });
        Fields::clone_field(&mut fields.forum_topic_edited, || {
            std::clone::Clone::clone(&self.forum_topic_edited)
        });
        Fields::clone_field(&mut fields.forum_topic_closed, || {
            std::clone::Clone::clone(&self.forum_topic_closed)
        });
        Fields::clone_field(&mut fields.forum_topic_reopened, || {
            std::clone::Clone::clone(&self.forum_topic_reopened)
        });
        Fields::clone_field(&mut fields.general_forum_topic_hidden, || {
            std::clone::Clone::clone(&self.general_forum_topic_hidden)
        });
        Fields::clone_field(&mut fields.general_forum_topic_unhidden, || {
            std::clone::Clone::clone(&self.general_forum_topic_unhidden)
        });
        Fields::clone_field(&mut fields.giveaway_created, || {
            std::clone::Clone::clone(&self.giveaway_created)
        });
        Fields::clone_field(&mut fields.giveaway, || {
            std::clone::Clone::clone(&self.giveaway)
        });
        Fields::clone_field(&mut fields.giveaway_winners, || {
            std::clone::Clone::clone(&self.giveaway_winners)
        });
        Fields::clone_field(&mut fields.giveaway_completed, || {
            std::clone::Clone::clone(&self.giveaway_completed)
        });
        Fields::clone_field(&mut fields.managed_bot_created, || {
            std::clone::Clone::clone(&self.managed_bot_created)
        });
        Fields::clone_field(&mut fields.paid_message_price_changed, || {
            std::clone::Clone::clone(&self.paid_message_price_changed)
        });
        Fields::clone_field(&mut fields.paid_messages_waived, || {
            std::clone::Clone::clone(&self.paid_messages_waived)
        });
        Fields::clone_field(&mut fields.poll_option_added, || {
            std::clone::Clone::clone(&self.poll_option_added)
        });
        Fields::clone_field(&mut fields.poll_option_deleted, || {
            std::clone::Clone::clone(&self.poll_option_deleted)
        });
        Fields::clone_field(&mut fields.suggested_post_approved, || {
            std::clone::Clone::clone(&self.suggested_post_approved)
        });
        Fields::clone_field(&mut fields.suggested_post_approval_failed, || {
            std::clone::Clone::clone(&self.suggested_post_approval_failed)
        });
        Fields::clone_field(&mut fields.suggested_post_declined, || {
            std::clone::Clone::clone(&self.suggested_post_declined)
        });
        Fields::clone_field(&mut fields.suggested_post_paid, || {
            std::clone::Clone::clone(&self.suggested_post_paid)
        });
        Fields::clone_field(&mut fields.suggested_post_refunded, || {
            std::clone::Clone::clone(&self.suggested_post_refunded)
        });
        Fields::clone_field(&mut fields.ton_wallet_transfer, || {
            std::clone::Clone::clone(&self.ton_wallet_transfer)
        });
        Fields::clone_field(&mut fields.video_chat_scheduled, || {
            std::clone::Clone::clone(&self.video_chat_scheduled)
        });
        Fields::clone_field(&mut fields.video_chat_started, || {
            std::clone::Clone::clone(&self.video_chat_started)
        });
        Fields::clone_field(&mut fields.video_chat_ended, || {
            std::clone::Clone::clone(&self.video_chat_ended)
        });
        Fields::clone_field(&mut fields.video_chat_participants_invited, || {
            std::clone::Clone::clone(&self.video_chat_participants_invited)
        });
        Fields::clone_field(&mut fields.web_app_data, || {
            std::clone::Clone::clone(&self.web_app_data)
        });
        Fields::clone_field(&mut fields.reply_markup, || {
            std::clone::Clone::clone(&self.reply_markup)
        });
        fields.finish()
    }
}
/// This object represents a service message about a change in auto-delete timer settings.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#messageautodeletetimerchanged)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct MessageAutoDeleteTimerChanged {
    /// New auto-delete time for messages in the chat; in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageautodeletetimerchanged)
    pub message_auto_delete_time: i64,
}
/// This object represents a message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#message)
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum MessageContent<'a> {
    /// _Optional_. For text messages, the actual UTF-8 text of the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Text(&'a str),
    /// _Optional_. Message is a rich formatted message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    RichMessage(&'a crate::RichMessage),
    /// _Optional_. Message is an animation, information about the animation. For backward compatibility, when this field is set, the _document_ field will also be set.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Animation(&'a crate::Animation),
    /// _Optional_. Message is an audio file, information about the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Audio(&'a crate::Audio),
    /// _Optional_. Message is a general file, information about the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Document(&'a crate::Document),
    /// _Optional_. Message is a live photo, information about the live photo. For backward compatibility, when this field is set, the _photo_ field will also be set.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    LivePhoto(&'a crate::LivePhoto),
    /// _Optional_. Message contains paid media; information about the paid media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    PaidMedia(&'a crate::PaidMediaInfo),
    /// _Optional_. Message is a photo, available sizes of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Photo(&'a [crate::PhotoSize]),
    /// _Optional_. Message is a sticker, information about the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Sticker(&'a crate::Sticker),
    /// _Optional_. Message is a forwarded story
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Story(&'a crate::Story),
    /// _Optional_. Message is a video, information about the video
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Video(&'a crate::Video),
    /// _Optional_. Message is a [video note](https://telegram.org/blog/video-messages-and-telescope), information about the video message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    VideoNote(&'a crate::VideoNote),
    /// _Optional_. Message is a voice message, information about the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Voice(&'a crate::Voice),
    /// _Optional_. Message is a checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Checklist(&'a crate::Checklist),
    /// _Optional_. Message is a shared contact, information about the contact
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Contact(&'a crate::Contact),
    /// _Optional_. Message is a dice with random value
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Dice(&'a crate::Dice),
    /// _Optional_. Message is a game, information about the game. [More about games »](https://core.telegram.org/bots/api#games)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Game(&'a crate::Game),
    /// _Optional_. Message is a native poll, information about the poll
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Poll(&'a crate::Poll),
    /// _Optional_. Message is a venue, information about the venue. For backward compatibility, when this field is set, the _location_ field will also be set.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Venue(&'a crate::Venue),
    /// _Optional_. Message is a shared location, information about the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Location(&'a crate::Location),
    /// _Optional_. New members that were added to the group or supergroup and information about them (the bot itself may be one of these members)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    NewChatMembers(&'a [crate::User]),
    /// _Optional_. A member was removed from the group, information about them (this member may be the bot itself)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    LeftChatMember(&'a crate::User),
    /// _Optional_. Service message: chat owner has left
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    ChatOwnerLeft(&'a crate::ChatOwnerLeft),
    /// _Optional_. Service message: chat owner has changed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    ChatOwnerChanged(&'a crate::ChatOwnerChanged),
    /// _Optional_. A chat title was changed to this value
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    NewChatTitle(&'a str),
    /// _Optional_. A chat photo was changed to this value
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    NewChatPhoto(&'a [crate::PhotoSize]),
    /// _Optional_. Service message: the chat photo was deleted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    DeleteChatPhoto,
    /// _Optional_. Service message: the group has been created
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    GroupChatCreated,
    /// _Optional_. Service message: the supergroup has been created. This field can't be received in a message coming through updates, because a bot can't be a member of a supergroup when it is created. It can only be found in `reply_to_message` if someone replies to the very first message in a directly created supergroup.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    SupergroupChatCreated,
    /// _Optional_. Service message: the channel has been created. This field can't be received in a message coming through updates, because a bot can't be a member of a channel when it is created. It can only be found in `reply_to_message` if someone replies to the very first message in a channel.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    ChannelChatCreated,
    /// _Optional_. Service message: auto-delete timer settings changed in the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    MessageAutoDeleteTimerChanged(&'a crate::MessageAutoDeleteTimerChanged),
    /// _Optional_. The group has been migrated to a supergroup with the specified identifier. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    MigrateToChatId(&'a crate::ChatId),
    /// _Optional_. The supergroup has been migrated from a group with the specified identifier. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    MigrateFromChatId(&'a crate::ChatId),
    /// _Optional_. Specified message was pinned. Note that the [Message](https://core.telegram.org/bots/api#message) object in this field will not contain further _`reply_to_message`_ fields even if it itself is a reply.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    PinnedMessage(&'a crate::MaybeInaccessibleMessage),
    /// _Optional_. Message is an invoice for a [payment](https://core.telegram.org/bots/api#payments), information about the invoice. [More about payments »](https://core.telegram.org/bots/api#payments)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Invoice(&'a crate::Invoice),
    /// _Optional_. Message is a service message about a successful payment, information about the payment. [More about payments »](https://core.telegram.org/bots/api#payments)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    SuccessfulPayment(&'a crate::SuccessfulPayment),
    /// _Optional_. Message is a service message about a refunded payment, information about the payment. [More about payments »](https://core.telegram.org/bots/api#payments)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    RefundedPayment(&'a crate::RefundedPayment),
    /// _Optional_. Service message: users were shared with the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    UsersShared(&'a crate::UsersShared),
    /// _Optional_. Service message: a chat was shared with the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    ChatShared(&'a crate::ChatShared),
    /// _Optional_. Service message: a regular gift was sent or received
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Gift(&'a crate::GiftInfo),
    /// _Optional_. Service message: a unique gift was sent or received
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    UniqueGift(&'a crate::UniqueGiftInfo),
    /// _Optional_. Service message: upgrade of a gift was purchased after the gift was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    GiftUpgradeSent(&'a crate::GiftInfo),
    /// _Optional_. The domain name of the website on which the user has logged in. [More about Telegram Login »](https://core.telegram.org/widgets/login)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    ConnectedWebsite(&'a str),
    /// _Optional_. Service message: the user allowed the bot to write messages after adding it to the attachment or side menu, launching a Web App from a link, or accepting an explicit request from a Web App sent by the method [requestWriteAccess](https://core.telegram.org/bots/webapps#initializing-mini-apps), or the user was invited to the private chat with the bot by the owner of the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    WriteAccessAllowed(&'a crate::WriteAccessAllowed),
    /// _Optional_. Telegram Passport data
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    PassportData(&'a crate::PassportData),
    /// _Optional_. Service message: a user in the chat triggered another user's proximity alert while sharing Live Location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    ProximityAlertTriggered(&'a crate::ProximityAlertTriggered),
    /// _Optional_. Service message: user boosted the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    BoostAdded(&'a crate::ChatBoostAdded),
    /// _Optional_. Service message: chat background set
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    ChatBackgroundSet(&'a crate::ChatBackground),
    /// _Optional_. Service message: some tasks in a checklist were marked as done or not done
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    ChecklistTasksDone(&'a crate::ChecklistTasksDone),
    /// _Optional_. Service message: tasks were added to a checklist
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    ChecklistTasksAdded(&'a crate::ChecklistTasksAdded),
    /// _Optional_. Service message: chat or bot added to a [Community](https://core.telegram.org/bots/api#community)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    CommunityChatAdded(&'a crate::CommunityChatAdded),
    /// _Optional_. Service message: chat was joined by a user from a [Community](https://core.telegram.org/bots/api#community)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    CommunityChatJoined(&'a crate::CommunityChatJoined),
    /// _Optional_. Service message: chat or bot removed from a [Community](https://core.telegram.org/bots/api#community)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    CommunityChatRemoved(&'a crate::CommunityChatRemoved),
    /// _Optional_. Service message: the price for paid messages in the corresponding direct messages chat of a channel has changed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    DirectMessagePriceChanged(&'a crate::DirectMessagePriceChanged),
    /// _Optional_. Service message: forum topic created
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    ForumTopicCreated(&'a crate::ForumTopicCreated),
    /// _Optional_. Service message: forum topic edited
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    ForumTopicEdited(&'a crate::ForumTopicEdited),
    /// _Optional_. Service message: forum topic closed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    ForumTopicClosed(&'a crate::ForumTopicClosed),
    /// _Optional_. Service message: forum topic reopened
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    ForumTopicReopened(&'a crate::ForumTopicReopened),
    /// _Optional_. Service message: the 'General' forum topic hidden
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    GeneralForumTopicHidden(&'a crate::GeneralForumTopicHidden),
    /// _Optional_. Service message: the 'General' forum topic unhidden
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    GeneralForumTopicUnhidden(&'a crate::GeneralForumTopicUnhidden),
    /// _Optional_. Service message: a scheduled giveaway was created
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    GiveawayCreated(&'a crate::GiveawayCreated),
    /// _Optional_. The message is a scheduled giveaway message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Giveaway(&'a crate::Giveaway),
    /// _Optional_. A giveaway with public winners was completed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    GiveawayWinners(&'a crate::GiveawayWinners),
    /// _Optional_. Service message: a giveaway without public winners was completed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    GiveawayCompleted(&'a crate::GiveawayCompleted),
    /// _Optional_. Service message: user created a bot that will be managed by the current bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    ManagedBotCreated(&'a crate::ManagedBotCreated),
    /// _Optional_. Service message: the price for paid messages has changed in the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    PaidMessagePriceChanged(&'a crate::PaidMessagePriceChanged),
    /// _Optional_. Service message: answer option was added to a poll
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    PollOptionAdded(&'a crate::PollOptionAdded),
    /// _Optional_. Service message: answer option was deleted from a poll
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    PollOptionDeleted(&'a crate::PollOptionDeleted),
    /// _Optional_. Service message: a suggested post was approved
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    SuggestedPostApproved(&'a crate::SuggestedPostApproved),
    /// _Optional_. Service message: approval of a suggested post has failed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    SuggestedPostApprovalFailed(&'a crate::SuggestedPostApprovalFailed),
    /// _Optional_. Service message: a suggested post was declined
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    SuggestedPostDeclined(&'a crate::SuggestedPostDeclined),
    /// _Optional_. Service message: payment for a suggested post was received
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    SuggestedPostPaid(&'a crate::SuggestedPostPaid),
    /// _Optional_. Service message: payment for a suggested post was refunded
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    SuggestedPostRefunded(&'a crate::SuggestedPostRefunded),
    /// _Optional_. Service message: video chat scheduled
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    VideoChatScheduled(&'a crate::VideoChatScheduled),
    /// _Optional_. Service message: video chat started
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    VideoChatStarted(&'a crate::VideoChatStarted),
    /// _Optional_. Service message: video chat ended
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    VideoChatEnded(&'a crate::VideoChatEnded),
    /// _Optional_. Service message: new participants invited to a video chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    VideoChatParticipantsInvited(&'a crate::VideoChatParticipantsInvited),
    /// _Optional_. Service message: data sent by a Web App
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    WebAppData(&'a crate::WebAppData),
    /// _Optional_. Message is an HTML widget, information about the widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    Widget(&'a crate::Widget),
    /// _Optional_. Service message: a transfer with a TON wallet
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    TonWalletTransfer(&'a crate::TonWalletTransfer),
    /// _Optional_. Service message: the sender of the message used a link of the other user, which allows sending messages to the user without paying Telegram Stars
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    PaidMessagesWaived(&'a crate::PaidMessagesWaived),
    Unknown(&'a crate::Message),
}
type MessageContentSelector = for<'a> fn(&'a crate::Message) -> Option<crate::MessageContent<'a>>;
impl crate::Message {
    const CONTENT_SELECTORS: &'static [(crate::ContentType, MessageContentSelector)] = &[
        (crate::ContentType::Text, |message| {
            message
                .text
                .as_ref()
                .map(|value| crate::MessageContent::Text(value.as_ref()))
        }),
        (crate::ContentType::RichMessage, |message| {
            message
                .rich_message
                .as_ref()
                .map(crate::MessageContent::RichMessage)
        }),
        (crate::ContentType::Animation, |message| {
            message
                .animation
                .as_ref()
                .map(crate::MessageContent::Animation)
        }),
        (crate::ContentType::Audio, |message| {
            message.audio.as_ref().map(crate::MessageContent::Audio)
        }),
        (crate::ContentType::Document, |message| {
            message
                .document
                .as_ref()
                .map(crate::MessageContent::Document)
        }),
        (crate::ContentType::LivePhoto, |message| {
            message
                .live_photo
                .as_ref()
                .map(crate::MessageContent::LivePhoto)
        }),
        (crate::ContentType::PaidMedia, |message| {
            message
                .paid_media
                .as_ref()
                .map(crate::MessageContent::PaidMedia)
        }),
        (crate::ContentType::Photo, |message| {
            (!message.photo.is_empty()).then_some(crate::MessageContent::Photo(&message.photo))
        }),
        (crate::ContentType::Sticker, |message| {
            message.sticker.as_ref().map(crate::MessageContent::Sticker)
        }),
        (crate::ContentType::Story, |message| {
            message.story.as_ref().map(crate::MessageContent::Story)
        }),
        (crate::ContentType::Video, |message| {
            message.video.as_ref().map(crate::MessageContent::Video)
        }),
        (crate::ContentType::VideoNote, |message| {
            message
                .video_note
                .as_ref()
                .map(crate::MessageContent::VideoNote)
        }),
        (crate::ContentType::Voice, |message| {
            message.voice.as_ref().map(crate::MessageContent::Voice)
        }),
        (crate::ContentType::Checklist, |message| {
            message
                .checklist
                .as_ref()
                .map(crate::MessageContent::Checklist)
        }),
        (crate::ContentType::Contact, |message| {
            message.contact.as_ref().map(crate::MessageContent::Contact)
        }),
        (crate::ContentType::Dice, |message| {
            message.dice.as_ref().map(crate::MessageContent::Dice)
        }),
        (crate::ContentType::Game, |message| {
            message.game.as_ref().map(crate::MessageContent::Game)
        }),
        (crate::ContentType::Poll, |message| {
            message.poll.as_ref().map(crate::MessageContent::Poll)
        }),
        (crate::ContentType::Venue, |message| {
            message.venue.as_ref().map(crate::MessageContent::Venue)
        }),
        (crate::ContentType::Location, |message| {
            message
                .location
                .as_ref()
                .map(crate::MessageContent::Location)
        }),
        (crate::ContentType::NewChatMembers, |message| {
            (!message.new_chat_members.is_empty()).then_some(crate::MessageContent::NewChatMembers(
                &message.new_chat_members,
            ))
        }),
        (crate::ContentType::LeftChatMember, |message| {
            message
                .left_chat_member
                .as_ref()
                .map(crate::MessageContent::LeftChatMember)
        }),
        (crate::ContentType::ChatOwnerLeft, |message| {
            message
                .chat_owner_left
                .as_ref()
                .map(crate::MessageContent::ChatOwnerLeft)
        }),
        (crate::ContentType::ChatOwnerChanged, |message| {
            message
                .chat_owner_changed
                .as_ref()
                .map(crate::MessageContent::ChatOwnerChanged)
        }),
        (crate::ContentType::NewChatTitle, |message| {
            message
                .new_chat_title
                .as_ref()
                .map(|value| crate::MessageContent::NewChatTitle(value.as_ref()))
        }),
        (crate::ContentType::NewChatPhoto, |message| {
            (!message.new_chat_photo.is_empty())
                .then_some(crate::MessageContent::NewChatPhoto(&message.new_chat_photo))
        }),
        (crate::ContentType::DeleteChatPhoto, |message| {
            message
                .delete_chat_photo
                .then_some(crate::MessageContent::DeleteChatPhoto)
        }),
        (crate::ContentType::GroupChatCreated, |message| {
            message
                .group_chat_created
                .then_some(crate::MessageContent::GroupChatCreated)
        }),
        (crate::ContentType::SupergroupChatCreated, |message| {
            message
                .supergroup_chat_created
                .then_some(crate::MessageContent::SupergroupChatCreated)
        }),
        (crate::ContentType::ChannelChatCreated, |message| {
            message
                .channel_chat_created
                .then_some(crate::MessageContent::ChannelChatCreated)
        }),
        (
            crate::ContentType::MessageAutoDeleteTimerChanged,
            |message| {
                message
                    .message_auto_delete_timer_changed
                    .as_ref()
                    .map(crate::MessageContent::MessageAutoDeleteTimerChanged)
            },
        ),
        (crate::ContentType::MigrateToChatId, |message| {
            message
                .migrate_to_chat_id
                .as_ref()
                .map(crate::MessageContent::MigrateToChatId)
        }),
        (crate::ContentType::MigrateFromChatId, |message| {
            message
                .migrate_from_chat_id
                .as_ref()
                .map(crate::MessageContent::MigrateFromChatId)
        }),
        (crate::ContentType::PinnedMessage, |message| {
            message
                .pinned_message
                .as_deref()
                .map(crate::MessageContent::PinnedMessage)
        }),
        (crate::ContentType::Invoice, |message| {
            message.invoice.as_ref().map(crate::MessageContent::Invoice)
        }),
        (crate::ContentType::SuccessfulPayment, |message| {
            message
                .successful_payment
                .as_ref()
                .map(crate::MessageContent::SuccessfulPayment)
        }),
        (crate::ContentType::RefundedPayment, |message| {
            message
                .refunded_payment
                .as_ref()
                .map(crate::MessageContent::RefundedPayment)
        }),
        (crate::ContentType::UsersShared, |message| {
            message
                .users_shared
                .as_ref()
                .map(crate::MessageContent::UsersShared)
        }),
        (crate::ContentType::ChatShared, |message| {
            message
                .chat_shared
                .as_ref()
                .map(crate::MessageContent::ChatShared)
        }),
        (crate::ContentType::Gift, |message| {
            message.gift.as_ref().map(crate::MessageContent::Gift)
        }),
        (crate::ContentType::UniqueGift, |message| {
            message
                .unique_gift
                .as_ref()
                .map(crate::MessageContent::UniqueGift)
        }),
        (crate::ContentType::GiftUpgradeSent, |message| {
            message
                .gift_upgrade_sent
                .as_ref()
                .map(crate::MessageContent::GiftUpgradeSent)
        }),
        (crate::ContentType::ConnectedWebsite, |message| {
            message
                .connected_website
                .as_ref()
                .map(|value| crate::MessageContent::ConnectedWebsite(value.as_ref()))
        }),
        (crate::ContentType::WriteAccessAllowed, |message| {
            message
                .write_access_allowed
                .as_ref()
                .map(crate::MessageContent::WriteAccessAllowed)
        }),
        (crate::ContentType::PassportData, |message| {
            message
                .passport_data
                .as_ref()
                .map(crate::MessageContent::PassportData)
        }),
        (crate::ContentType::ProximityAlertTriggered, |message| {
            message
                .proximity_alert_triggered
                .as_ref()
                .map(crate::MessageContent::ProximityAlertTriggered)
        }),
        (crate::ContentType::BoostAdded, |message| {
            message
                .boost_added
                .as_ref()
                .map(crate::MessageContent::BoostAdded)
        }),
        (crate::ContentType::ChatBackgroundSet, |message| {
            message
                .chat_background_set
                .as_ref()
                .map(crate::MessageContent::ChatBackgroundSet)
        }),
        (crate::ContentType::ChecklistTasksDone, |message| {
            message
                .checklist_tasks_done
                .as_deref()
                .map(crate::MessageContent::ChecklistTasksDone)
        }),
        (crate::ContentType::ChecklistTasksAdded, |message| {
            message
                .checklist_tasks_added
                .as_deref()
                .map(crate::MessageContent::ChecklistTasksAdded)
        }),
        (crate::ContentType::CommunityChatAdded, |message| {
            message
                .community_chat_added
                .as_ref()
                .map(crate::MessageContent::CommunityChatAdded)
        }),
        (crate::ContentType::CommunityChatJoined, |message| {
            message
                .community_chat_joined
                .as_ref()
                .map(crate::MessageContent::CommunityChatJoined)
        }),
        (crate::ContentType::CommunityChatRemoved, |message| {
            message
                .community_chat_removed
                .as_ref()
                .map(crate::MessageContent::CommunityChatRemoved)
        }),
        (crate::ContentType::DirectMessagePriceChanged, |message| {
            message
                .direct_message_price_changed
                .as_ref()
                .map(crate::MessageContent::DirectMessagePriceChanged)
        }),
        (crate::ContentType::ForumTopicCreated, |message| {
            message
                .forum_topic_created
                .as_ref()
                .map(crate::MessageContent::ForumTopicCreated)
        }),
        (crate::ContentType::ForumTopicEdited, |message| {
            message
                .forum_topic_edited
                .as_ref()
                .map(crate::MessageContent::ForumTopicEdited)
        }),
        (crate::ContentType::ForumTopicClosed, |message| {
            message
                .forum_topic_closed
                .as_ref()
                .map(crate::MessageContent::ForumTopicClosed)
        }),
        (crate::ContentType::ForumTopicReopened, |message| {
            message
                .forum_topic_reopened
                .as_ref()
                .map(crate::MessageContent::ForumTopicReopened)
        }),
        (crate::ContentType::GeneralForumTopicHidden, |message| {
            message
                .general_forum_topic_hidden
                .as_ref()
                .map(crate::MessageContent::GeneralForumTopicHidden)
        }),
        (crate::ContentType::GeneralForumTopicUnhidden, |message| {
            message
                .general_forum_topic_unhidden
                .as_ref()
                .map(crate::MessageContent::GeneralForumTopicUnhidden)
        }),
        (crate::ContentType::GiveawayCreated, |message| {
            message
                .giveaway_created
                .as_ref()
                .map(crate::MessageContent::GiveawayCreated)
        }),
        (crate::ContentType::Giveaway, |message| {
            message
                .giveaway
                .as_ref()
                .map(crate::MessageContent::Giveaway)
        }),
        (crate::ContentType::GiveawayWinners, |message| {
            message
                .giveaway_winners
                .as_ref()
                .map(crate::MessageContent::GiveawayWinners)
        }),
        (crate::ContentType::GiveawayCompleted, |message| {
            message
                .giveaway_completed
                .as_deref()
                .map(crate::MessageContent::GiveawayCompleted)
        }),
        (crate::ContentType::ManagedBotCreated, |message| {
            message
                .managed_bot_created
                .as_ref()
                .map(crate::MessageContent::ManagedBotCreated)
        }),
        (crate::ContentType::PaidMessagePriceChanged, |message| {
            message
                .paid_message_price_changed
                .as_ref()
                .map(crate::MessageContent::PaidMessagePriceChanged)
        }),
        (crate::ContentType::PollOptionAdded, |message| {
            message
                .poll_option_added
                .as_deref()
                .map(crate::MessageContent::PollOptionAdded)
        }),
        (crate::ContentType::PollOptionDeleted, |message| {
            message
                .poll_option_deleted
                .as_deref()
                .map(crate::MessageContent::PollOptionDeleted)
        }),
        (crate::ContentType::SuggestedPostApproved, |message| {
            message
                .suggested_post_approved
                .as_deref()
                .map(crate::MessageContent::SuggestedPostApproved)
        }),
        (crate::ContentType::SuggestedPostApprovalFailed, |message| {
            message
                .suggested_post_approval_failed
                .as_deref()
                .map(crate::MessageContent::SuggestedPostApprovalFailed)
        }),
        (crate::ContentType::SuggestedPostDeclined, |message| {
            message
                .suggested_post_declined
                .as_deref()
                .map(crate::MessageContent::SuggestedPostDeclined)
        }),
        (crate::ContentType::SuggestedPostPaid, |message| {
            message
                .suggested_post_paid
                .as_deref()
                .map(crate::MessageContent::SuggestedPostPaid)
        }),
        (crate::ContentType::SuggestedPostRefunded, |message| {
            message
                .suggested_post_refunded
                .as_deref()
                .map(crate::MessageContent::SuggestedPostRefunded)
        }),
        (crate::ContentType::VideoChatScheduled, |message| {
            message
                .video_chat_scheduled
                .as_ref()
                .map(crate::MessageContent::VideoChatScheduled)
        }),
        (crate::ContentType::VideoChatStarted, |message| {
            message
                .video_chat_started
                .as_ref()
                .map(crate::MessageContent::VideoChatStarted)
        }),
        (crate::ContentType::VideoChatEnded, |message| {
            message
                .video_chat_ended
                .as_ref()
                .map(crate::MessageContent::VideoChatEnded)
        }),
        (
            crate::ContentType::VideoChatParticipantsInvited,
            |message| {
                message
                    .video_chat_participants_invited
                    .as_ref()
                    .map(crate::MessageContent::VideoChatParticipantsInvited)
            },
        ),
        (crate::ContentType::WebAppData, |message| {
            message
                .web_app_data
                .as_ref()
                .map(crate::MessageContent::WebAppData)
        }),
        (crate::ContentType::Widget, |message| {
            message.widget.as_ref().map(crate::MessageContent::Widget)
        }),
        (crate::ContentType::TonWalletTransfer, |message| {
            message
                .ton_wallet_transfer
                .as_ref()
                .map(crate::MessageContent::TonWalletTransfer)
        }),
        (crate::ContentType::PaidMessagesWaived, |message| {
            message
                .paid_messages_waived
                .as_ref()
                .map(crate::MessageContent::PaidMessagesWaived)
        }),
    ];
    /// Borrowed view of the first content field the message carries, or _Unknown_ for content this Bot API version does not describe.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn content(&self) -> crate::MessageContent<'_> {
        Self::CONTENT_SELECTORS
            .iter()
            .find_map(|(_, select)| select(self))
            .unwrap_or(crate::MessageContent::Unknown(self))
    }
    /// Kind of the first content field the message carries, or _Unknown_ for content this Bot API version does not describe.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#message)
    #[must_use]
    pub fn content_type(&self) -> crate::ContentType {
        Self::CONTENT_SELECTORS
            .iter()
            .find_map(|(kind, select)| select(self).map(|_| *kind))
            .unwrap_or(crate::ContentType::Unknown)
    }
}
/// This object represents one special entity in a text message. For example, hashtags, usernames, `URLs`, etc.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct MessageEntity {
    /// Type of the entity. Currently, can be “mention” (`@username`), “hashtag” (`#hashtag` or `#hashtag@chatusername`), “cashtag” (`$USD` or `$USD@chatusername`), “`bot_command`” (`/start@jobs_bot`), “url” (`https://telegram.org`), “email” (`do-not-reply@telegram.org`), “`phone_number`” (`+1-212-555-0123`), “`bank_card_number`” (bank card number), “`ton_address`” (address in the TON blockchain), “bold” (**bold text**), “italic” (_italic text_), “underline” (underlined text), “strikethrough” (strikethrough text), “spoiler” (spoiler message), “blockquote” (block quotation), “`expandable_blockquote`” (collapsed-by-default block quotation), “code” (monowidth string), “pre” (monowidth block), “`text_link`” (for clickable text `URLs`), “`text_mention`” (for users [without usernames](https://telegram.org/blog/edit#new-mentions)), “`custom_emoji`” (for inline custom emoji stickers), or “`date_time`” (for formatted date and time).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[serde(rename = "type")]
    pub kind: crate::MessageEntityType,
    /// Offset in [UTF-16 code units](https://core.telegram.org/api/entities#entity-length) to the start of the entity
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    pub offset: i64,
    /// Length of the entity in [UTF-16 code units](https://core.telegram.org/api/entities#entity-length)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    pub length: i64,
    /// _Optional_. For “`text_link`” only, URL that will be opened after the user taps on the text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// _Optional_. For “`text_mention`” only, the mentioned user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<crate::User>,
    /// _Optional_. For “pre” only, the programming language of the entity text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// _Optional_. For “`custom_emoji`” only, unique identifier of the custom emoji. Use [getCustomEmojiStickers](https://core.telegram.org/bots/api#getcustomemojistickers) to get full information about the sticker.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_emoji_id: Option<String>,
    /// _Optional_. For “`date_time`” only, the Unix time associated with the entity
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unix_time: Option<crate::UnixTime>,
    /// _Optional_. For “`date_time`” only, the string that defines the formatting of the date and time. See [date-time entity formatting](https://core.telegram.org/bots/api#date-time-entity-formatting) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_time_format: Option<String>,
}
impl MessageEntity {
    /// This object represents one special entity in a text message. For example, hashtags, usernames, `URLs`, etc.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[must_use]
    pub fn new(
        kind: impl Into<crate::MessageEntityType>,
        offset: impl Into<i64>,
        length: impl Into<i64>,
    ) -> Self {
        Self {
            kind: kind.into(),
            offset: offset.into(),
            length: length.into(),
            url: None,
            user: None,
            language: None,
            custom_emoji_id: None,
            unix_time: None,
            date_time_format: None,
        }
    }
    /// Type of the entity. Currently, can be “mention” (`@username`), “hashtag” (`#hashtag` or `#hashtag@chatusername`), “cashtag” (`$USD` or `$USD@chatusername`), “`bot_command`” (`/start@jobs_bot`), “url” (`https://telegram.org`), “email” (`do-not-reply@telegram.org`), “`phone_number`” (`+1-212-555-0123`), “`bank_card_number`” (bank card number), “`ton_address`” (address in the TON blockchain), “bold” (**bold text**), “italic” (_italic text_), “underline” (underlined text), “strikethrough” (strikethrough text), “spoiler” (spoiler message), “blockquote” (block quotation), “`expandable_blockquote`” (collapsed-by-default block quotation), “code” (monowidth string), “pre” (monowidth block), “`text_link`” (for clickable text `URLs`), “`text_mention`” (for users [without usernames](https://telegram.org/blog/edit#new-mentions)), “`custom_emoji`” (for inline custom emoji stickers), or “`date_time`” (for formatted date and time).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[must_use]
    pub fn kind(mut self, value: impl Into<crate::MessageEntityType>) -> Self {
        self.kind = value.into();
        self
    }
    /// Offset in [UTF-16 code units](https://core.telegram.org/api/entities#entity-length) to the start of the entity
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[must_use]
    pub fn offset(mut self, value: impl Into<i64>) -> Self {
        self.offset = value.into();
        self
    }
    /// Length of the entity in [UTF-16 code units](https://core.telegram.org/api/entities#entity-length)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[must_use]
    pub fn length(mut self, value: impl Into<i64>) -> Self {
        self.length = value.into();
        self
    }
    /// _Optional_. For “`text_link`” only, URL that will be opened after the user taps on the text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }
    /// _Optional_. For “`text_mention`” only, the mentioned user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[must_use]
    pub fn user(mut self, value: impl Into<crate::User>) -> Self {
        self.user = Some(value.into());
        self
    }
    /// _Optional_. For “pre” only, the programming language of the entity text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[must_use]
    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }
    /// _Optional_. For “`custom_emoji`” only, unique identifier of the custom emoji. Use [getCustomEmojiStickers](https://core.telegram.org/bots/api#getcustomemojistickers) to get full information about the sticker.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[must_use]
    pub fn custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.custom_emoji_id = Some(value.into());
        self
    }
    /// _Optional_. For “`date_time`” only, the Unix time associated with the entity
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[must_use]
    pub fn unix_time(mut self, value: impl Into<crate::UnixTime>) -> Self {
        self.unix_time = Some(value.into());
        self
    }
    /// _Optional_. For “`date_time`” only, the string that defines the formatting of the date and time. See [date-time entity formatting](https://core.telegram.org/bots/api#date-time-entity-formatting) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
    #[must_use]
    pub fn date_time_format(mut self, value: impl Into<String>) -> Self {
        self.date_time_format = Some(value.into());
        self
    }
}
/// Type of the entity. Currently, can be “mention” (`@username`), “hashtag” (`#hashtag` or `#hashtag@chatusername`), “cashtag” (`$USD` or `$USD@chatusername`), “`bot_command`” (`/start@jobs_bot`), “url” (`https://telegram.org`), “email” (`do-not-reply@telegram.org`), “`phone_number`” (`+1-212-555-0123`), “`bank_card_number`” (bank card number), “`ton_address`” (address in the TON blockchain), “bold” (**bold text**), “italic” (_italic text_), “underline” (underlined text), “strikethrough” (strikethrough text), “spoiler” (spoiler message), “blockquote” (block quotation), “`expandable_blockquote`” (collapsed-by-default block quotation), “code” (monowidth string), “pre” (monowidth block), “`text_link`” (for clickable text `URLs`), “`text_mention`” (for users [without usernames](https://telegram.org/blog/edit#new-mentions)), “`custom_emoji`” (for inline custom emoji stickers), or “`date_time`” (for formatted date and time).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#messageentity)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MessageEntityType {
    BankCardNumber,
    Blockquote,
    Bold,
    BotCommand,
    Cashtag,
    Code,
    CustomEmoji,
    DateTime,
    Email,
    ExpandableBlockquote,
    Hashtag,
    Italic,
    Mention,
    PhoneNumber,
    Pre,
    Spoiler,
    Strikethrough,
    TextLink,
    TextMention,
    TonAddress,
    Underline,
    Url,
    Unknown(String),
}
impl AsRef<str> for MessageEntityType {
    fn as_ref(&self) -> &str {
        match self {
            Self::BankCardNumber => "bank_card_number",
            Self::Blockquote => "blockquote",
            Self::Bold => "bold",
            Self::BotCommand => "bot_command",
            Self::Cashtag => "cashtag",
            Self::Code => "code",
            Self::CustomEmoji => "custom_emoji",
            Self::DateTime => "date_time",
            Self::Email => "email",
            Self::ExpandableBlockquote => "expandable_blockquote",
            Self::Hashtag => "hashtag",
            Self::Italic => "italic",
            Self::Mention => "mention",
            Self::PhoneNumber => "phone_number",
            Self::Pre => "pre",
            Self::Spoiler => "spoiler",
            Self::Strikethrough => "strikethrough",
            Self::TextLink => "text_link",
            Self::TextMention => "text_mention",
            Self::TonAddress => "ton_address",
            Self::Underline => "underline",
            Self::Url => "url",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for MessageEntityType {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for MessageEntityType {
    fn from(value: &str) -> Self {
        match value {
            "bank_card_number" => Self::BankCardNumber,
            "blockquote" => Self::Blockquote,
            "bold" => Self::Bold,
            "bot_command" => Self::BotCommand,
            "cashtag" => Self::Cashtag,
            "code" => Self::Code,
            "custom_emoji" => Self::CustomEmoji,
            "date_time" => Self::DateTime,
            "email" => Self::Email,
            "expandable_blockquote" => Self::ExpandableBlockquote,
            "hashtag" => Self::Hashtag,
            "italic" => Self::Italic,
            "mention" => Self::Mention,
            "phone_number" => Self::PhoneNumber,
            "pre" => Self::Pre,
            "spoiler" => Self::Spoiler,
            "strikethrough" => Self::Strikethrough,
            "text_link" => Self::TextLink,
            "text_mention" => Self::TextMention,
            "ton_address" => Self::TonAddress,
            "underline" => Self::Underline,
            "url" => Self::Url,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for MessageEntityType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "bank_card_number" => Self::BankCardNumber,
            "blockquote" => Self::Blockquote,
            "bold" => Self::Bold,
            "bot_command" => Self::BotCommand,
            "cashtag" => Self::Cashtag,
            "code" => Self::Code,
            "custom_emoji" => Self::CustomEmoji,
            "date_time" => Self::DateTime,
            "email" => Self::Email,
            "expandable_blockquote" => Self::ExpandableBlockquote,
            "hashtag" => Self::Hashtag,
            "italic" => Self::Italic,
            "mention" => Self::Mention,
            "phone_number" => Self::PhoneNumber,
            "pre" => Self::Pre,
            "spoiler" => Self::Spoiler,
            "strikethrough" => Self::Strikethrough,
            "text_link" => Self::TextLink,
            "text_mention" => Self::TextMention,
            "ton_address" => Self::TonAddress,
            "underline" => Self::Underline,
            "url" => Self::Url,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for MessageEntityType {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for MessageEntityType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for MessageEntityType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// This object describes an update about a user stopping message generation.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#messagegenerationstopped)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct MessageGenerationStopped {
    /// Chat in which the message is generated
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagegenerationstopped)
    pub chat: crate::Chat,
    /// _Optional_. Unique identifier of the message thread in which the message is generated
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagegenerationstopped)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// Unique identifier of the message draft which was stopped
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagegenerationstopped)
    pub draft_id: i64,
}
/// This object represents a unique message identifier.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#messageid)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct MessageId {
    /// Unique message identifier. In specific instances (e.g., a message containing a video sent to a big chat), the server might automatically schedule a message instead of sending it immediately. In such cases, this field will be 0 and the relevant message will be unusable until it is actually sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageid)
    pub message_id: i64,
}
/// This object describes the origin of a message. It can be one of
///
/// - [MessageOriginUser](https://core.telegram.org/bots/api#messageoriginuser)
///  - [MessageOriginHiddenUser](https://core.telegram.org/bots/api#messageoriginhiddenuser)
///  - [MessageOriginChat](https://core.telegram.org/bots/api#messageoriginchat)
///  - [MessageOriginChannel](https://core.telegram.org/bots/api#messageoriginchannel)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#messageorigin)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum MessageOrigin {
    /// The message was originally sent by a known user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginuser)
    User(Box<crate::MessageOriginUser>),
    /// The message was originally sent by an unknown user.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginhiddenuser)
    HiddenUser(Box<crate::MessageOriginHiddenUser>),
    /// The message was originally sent on behalf of a chat to a group chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginchat)
    Chat(Box<crate::MessageOriginChat>),
    /// The message was originally sent to a channel chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginchannel)
    Channel(Box<crate::MessageOriginChannel>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for MessageOrigin {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl MessageOrigin {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("channel") => serde_json::from_value(value).map(Self::Channel),
            Some("chat") => serde_json::from_value(value).map(Self::Chat),
            Some("hidden_user") => serde_json::from_value(value).map(Self::HiddenUser),
            Some("user") => serde_json::from_value(value).map(Self::User),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::MessageOriginUser> for MessageOrigin {
    fn from(value: crate::MessageOriginUser) -> Self {
        Self::User(Box::new(value))
    }
}
impl From<crate::MessageOriginHiddenUser> for MessageOrigin {
    fn from(value: crate::MessageOriginHiddenUser) -> Self {
        Self::HiddenUser(Box::new(value))
    }
}
impl From<crate::MessageOriginChat> for MessageOrigin {
    fn from(value: crate::MessageOriginChat) -> Self {
        Self::Chat(Box::new(value))
    }
}
impl From<crate::MessageOriginChannel> for MessageOrigin {
    fn from(value: crate::MessageOriginChannel) -> Self {
        Self::Channel(Box::new(value))
    }
}
/// The message was originally sent to a channel chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginchannel)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct MessageOriginChannel {
    /// Type of the message origin, always “channel”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginchannel)
    #[serde(rename = "type")]
    pub kind: String,
    /// Date the message was sent originally in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginchannel)
    pub date: crate::UnixTime,
    /// Channel chat to which the message was originally sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginchannel)
    pub chat: crate::Chat,
    /// Unique message identifier inside the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginchannel)
    pub message_id: i64,
    /// _Optional_. Signature of the original post author
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginchannel)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_signature: Option<String>,
}
/// The message was originally sent on behalf of a chat to a group chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginchat)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct MessageOriginChat {
    /// Type of the message origin, always “chat”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginchat)
    #[serde(rename = "type")]
    pub kind: String,
    /// Date the message was sent originally in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginchat)
    pub date: crate::UnixTime,
    /// Chat that sent the message originally
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginchat)
    pub sender_chat: crate::Chat,
    /// _Optional_. For messages originally sent by an anonymous chat administrator, original message author signature
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_signature: Option<String>,
}
/// The message was originally sent by an unknown user.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginhiddenuser)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct MessageOriginHiddenUser {
    /// Type of the message origin, always “`hidden_user`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginhiddenuser)
    #[serde(rename = "type")]
    pub kind: String,
    /// Date the message was sent originally in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginhiddenuser)
    pub date: crate::UnixTime,
    /// Name of the user that sent the message originally
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginhiddenuser)
    pub sender_user_name: String,
}
/// The message was originally sent by a known user.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginuser)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct MessageOriginUser {
    /// Type of the message origin, always “user”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginuser)
    #[serde(rename = "type")]
    pub kind: String,
    /// Date the message was sent originally in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginuser)
    pub date: crate::UnixTime,
    /// User that sent the message originally
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messageoriginuser)
    pub sender_user: crate::User,
}
/// This object represents reaction changes on a message with anonymous reactions.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactioncountupdated)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct MessageReactionCountUpdated {
    /// The chat containing the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactioncountupdated)
    pub chat: crate::Chat,
    /// Unique message identifier inside the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactioncountupdated)
    pub message_id: i64,
    /// Date of the change in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactioncountupdated)
    pub date: crate::UnixTime,
    /// List of reactions that are present on the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactioncountupdated)
    #[serde(default)]
    pub reactions: Vec<crate::ReactionCount>,
}
/// This object represents a change of a reaction on a message performed by a user.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct MessageReactionUpdated {
    /// The chat containing the message the user reacted to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
    pub chat: crate::Chat,
    /// Unique identifier of the message inside the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
    pub message_id: i64,
    /// _Optional_. The user that changed the reaction, if the user isn't anonymous
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<crate::User>,
    /// _Optional_. The chat on behalf of which the reaction was changed, if the user is anonymous
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_chat: Option<crate::Chat>,
    /// Date of the change in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
    pub date: crate::UnixTime,
    /// Previous list of reaction types that were set by the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
    #[serde(default)]
    pub old_reaction: Vec<crate::ReactionType>,
    /// New list of reaction types that have been set by the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#messagereactionupdated)
    #[serde(default)]
    pub new_reaction: Vec<crate::ReactionType>,
}
/// This object describes a gift received and owned by a user or a chat. Currently, it can be one of
///
/// - [OwnedGiftRegular](https://core.telegram.org/bots/api#ownedgiftregular)
///  - [OwnedGiftUnique](https://core.telegram.org/bots/api#ownedgiftunique)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgift)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum OwnedGift {
    /// Describes a regular gift owned by a user or a chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    Regular(Box<crate::OwnedGiftRegular>),
    /// Describes a unique gift received and owned by a user or a chat.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftunique)
    Unique(Box<crate::OwnedGiftUnique>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for OwnedGift {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl OwnedGift {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("regular") => serde_json::from_value(value).map(Self::Regular),
            Some("unique") => serde_json::from_value(value).map(Self::Unique),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::OwnedGiftRegular> for OwnedGift {
    fn from(value: crate::OwnedGiftRegular) -> Self {
        Self::Regular(Box::new(value))
    }
}
impl From<crate::OwnedGiftUnique> for OwnedGift {
    fn from(value: crate::OwnedGiftUnique) -> Self {
        Self::Unique(Box::new(value))
    }
}
/// Describes a regular gift owned by a user or a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
#[expect(
    clippy::struct_excessive_bools,
    reason = "Bot API fields retain their specified boolean types"
)]
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct OwnedGiftRegular {
    /// Type of the gift, always “regular”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    #[serde(rename = "type")]
    pub kind: String,
    /// Information about the regular gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    pub gift: crate::Gift,
    /// _Optional_. Unique identifier of the gift for the bot; for gifts received on behalf of business accounts only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_gift_id: Option<String>,
    /// _Optional_. Sender of the gift if it is a known user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_user: Option<crate::User>,
    /// Date the gift was sent in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    pub send_date: crate::UnixTime,
    /// _Optional_. Text of the message that was added to the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// _Optional_. Special entities that appear in the text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entities: Vec<crate::MessageEntity>,
    /// _Optional_. _True_, if the sender and gift text are shown only to the gift receiver; otherwise, everyone will be able to see them
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_private: bool,
    /// _Optional_. _True_, if the gift is displayed on the account's profile page; for gifts received on behalf of business accounts only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_saved: bool,
    /// _Optional_. _True_, if the gift can be upgraded to a unique gift; for gifts received on behalf of business accounts only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_be_upgraded: bool,
    /// _Optional_. _True_, if the gift was refunded and isn't available anymore
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub was_refunded: bool,
    /// _Optional_. Number of Telegram Stars that can be claimed by the receiver instead of the gift; omitted if the gift cannot be converted to Telegram Stars; for gifts received on behalf of business accounts only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convert_star_count: Option<i64>,
    /// _Optional_. Number of Telegram Stars that were paid for the ability to upgrade the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prepaid_upgrade_star_count: Option<i64>,
    /// _Optional_. _True_, if the gift's upgrade was purchased after the gift was sent; for gifts received on behalf of business accounts only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_upgrade_separate: bool,
    /// _Optional_. Unique number reserved for this gift when upgraded. See the _number_ field in [UniqueGift](https://core.telegram.org/bots/api#uniquegift).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftregular)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift_number: Option<i64>,
}
/// Describes a unique gift received and owned by a user or a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftunique)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct OwnedGiftUnique {
    /// Type of the gift, always “unique”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftunique)
    #[serde(rename = "type")]
    pub kind: String,
    /// Information about the unique gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftunique)
    pub gift: crate::UniqueGift,
    /// _Optional_. Unique identifier of the received gift for the bot; for gifts received on behalf of business accounts only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftunique)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_gift_id: Option<String>,
    /// _Optional_. Sender of the gift if it is a known user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftunique)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_user: Option<crate::User>,
    /// Date the gift was sent in Unix time
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftunique)
    pub send_date: crate::UnixTime,
    /// _Optional_. _True_, if the gift is displayed on the account's profile page; for gifts received on behalf of business accounts only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftunique)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_saved: bool,
    /// _Optional_. _True_, if the gift can be transferred to another owner; for gifts received on behalf of business accounts only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftunique)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_be_transferred: bool,
    /// _Optional_. Number of Telegram Stars that must be paid to transfer the gift; omitted if the bot cannot transfer the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftunique)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transfer_star_count: Option<i64>,
    /// _Optional_. Point in time (Unix timestamp) when the gift can be transferred. If it is in the past, then the gift can be transferred now.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgiftunique)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_transfer_date: Option<crate::UnixTime>,
}
/// Contains the list of gifts received and owned by a user or a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgifts)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct OwnedGifts {
    /// The total number of gifts owned by the user or the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgifts)
    pub total_count: i64,
    /// The list of gifts
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgifts)
    #[serde(default)]
    pub gifts: Vec<crate::OwnedGift>,
    /// _Optional_. Offset for the next request. If empty, then there are no more results.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#ownedgifts)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<String>,
}
/// This object describes paid media. Currently, it can be one of
///
/// - [PaidMediaLivePhoto](https://core.telegram.org/bots/api#paidmedialivephoto)
///  - [PaidMediaPhoto](https://core.telegram.org/bots/api#paidmediaphoto)
///  - [PaidMediaPreview](https://core.telegram.org/bots/api#paidmediapreview)
///  - [PaidMediaVideo](https://core.telegram.org/bots/api#paidmediavideo)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#paidmedia)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum PaidMedia {
    /// The paid media is a [live photo](https://core.telegram.org/bots/api#livephoto).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmedialivephoto)
    LivePhoto(Box<crate::PaidMediaLivePhoto>),
    /// The paid media is a photo.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediaphoto)
    Photo(Box<crate::PaidMediaPhoto>),
    /// The paid media isn't available before the payment.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediapreview)
    Preview(Box<crate::PaidMediaPreview>),
    /// The paid media is a video.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediavideo)
    Video(Box<crate::PaidMediaVideo>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for PaidMedia {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl PaidMedia {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("live_photo") => serde_json::from_value(value).map(Self::LivePhoto),
            Some("photo") => serde_json::from_value(value).map(Self::Photo),
            Some("preview") => serde_json::from_value(value).map(Self::Preview),
            Some("video") => serde_json::from_value(value).map(Self::Video),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::PaidMediaLivePhoto> for PaidMedia {
    fn from(value: crate::PaidMediaLivePhoto) -> Self {
        Self::LivePhoto(Box::new(value))
    }
}
impl From<crate::PaidMediaPhoto> for PaidMedia {
    fn from(value: crate::PaidMediaPhoto) -> Self {
        Self::Photo(Box::new(value))
    }
}
impl From<crate::PaidMediaPreview> for PaidMedia {
    fn from(value: crate::PaidMediaPreview) -> Self {
        Self::Preview(Box::new(value))
    }
}
impl From<crate::PaidMediaVideo> for PaidMedia {
    fn from(value: crate::PaidMediaVideo) -> Self {
        Self::Video(Box::new(value))
    }
}
/// Describes the paid media added to a message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediainfo)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PaidMediaInfo {
    /// The number of Telegram Stars that must be paid to buy access to the media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediainfo)
    pub star_count: i64,
    /// Information about the paid media
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediainfo)
    #[serde(default)]
    pub paid_media: Vec<crate::PaidMedia>,
}
/// The paid media is a [live photo](https://core.telegram.org/bots/api#livephoto).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#paidmedialivephoto)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PaidMediaLivePhoto {
    /// Type of the paid media, always “`live_photo`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmedialivephoto)
    #[serde(rename = "type")]
    pub kind: String,
    /// The photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmedialivephoto)
    pub live_photo: crate::LivePhoto,
}
/// The paid media is a photo.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediaphoto)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PaidMediaPhoto {
    /// Type of the paid media, always “photo”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediaphoto)
    #[serde(rename = "type")]
    pub kind: String,
    /// The photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediaphoto)
    #[serde(default)]
    pub photo: Vec<crate::PhotoSize>,
}
/// The paid media isn't available before the payment.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediapreview)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PaidMediaPreview {
    /// Type of the paid media, always “preview”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediapreview)
    #[serde(rename = "type")]
    pub kind: String,
    /// _Optional_. Media width as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediapreview)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// _Optional_. Media height as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediapreview)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// _Optional_. Duration of the media in seconds as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediapreview)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
}
/// The paid media is a video.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediavideo)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PaidMediaVideo {
    /// Type of the paid media, always “video”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediavideo)
    #[serde(rename = "type")]
    pub kind: String,
    /// The video
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmediavideo)
    pub video: crate::Video,
}
/// Describes a service message about a change in the price of paid messages within a chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#paidmessagepricechanged)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PaidMessagePriceChanged {
    /// The new number of Telegram Stars that must be paid by non-administrator users of the supergroup chat for each sent message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#paidmessagepricechanged)
    pub paid_message_star_count: i64,
}
/// Describes a service message about the sender of the message using a link of the other user, which allows sending messages to the user without paying Telegram Stars. Currently holds no information.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#paidmessageswaived)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PaidMessagesWaived {}
/// This object represents one size of a photo or a [file](https://core.telegram.org/bots/api#document) / [sticker](https://core.telegram.org/bots/api#sticker) thumbnail.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#photosize)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PhotoSize {
    /// Identifier for this file, which can be used to download or reuse the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#photosize)
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots. Can't be used to download or reuse the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#photosize)
    pub file_unique_id: String,
    /// Photo width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#photosize)
    pub width: i64,
    /// Photo height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#photosize)
    pub height: i64,
    /// _Optional_. File size in bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#photosize)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}
/// This object contains information about a poll.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
#[expect(
    clippy::struct_excessive_bools,
    reason = "Bot API fields retain their specified boolean types"
)]
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Poll {
    /// Unique poll identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    pub id: String,
    /// Poll question, 1-300 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    pub question: String,
    /// _Optional_. Special entities that appear in the _question_. Currently, only custom emoji entities are allowed in poll questions
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub question_entities: Vec<crate::MessageEntity>,
    /// List of poll options
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[serde(default)]
    pub options: Vec<crate::PollOption>,
    /// Total number of users that voted in the poll
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    pub total_voter_count: i64,
    /// _True_, if the poll is closed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    pub is_closed: bool,
    /// _True_, if the poll is anonymous
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    pub is_anonymous: bool,
    /// Poll type, currently can be “regular” or “quiz”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[serde(rename = "type")]
    pub kind: crate::PollType,
    /// _True_, if the poll allows multiple answers
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    pub allows_multiple_answers: bool,
    /// _True_, if the poll allows changing the chosen answer options
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    pub allows_revoting: bool,
    /// _True_, if voting is limited to users who have been members of the chat where the poll was originally sent for more than 24 hours
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    pub members_only: bool,
    /// _Optional_. A list of two-letter [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) country codes indicating the countries from which users can vote in the poll. The country code “FT” is used for users with anonymous numbers. If omitted, then users from any country can participate in the poll.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub country_codes: Vec<String>,
    /// _Optional_. Array of 0-based identifiers of the correct answer options. Available only for polls in quiz mode which are closed or were sent (not forwarded) by the bot or to the private chat with the bot.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub correct_option_ids: Vec<i64>,
    /// _Optional_. Text that is shown when a user chooses an incorrect answer or taps on the lamp icon in a quiz-style poll, 0-200 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
    /// _Optional_. Special entities like usernames, `URLs`, bot commands, etc. that appear in the _explanation_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub explanation_entities: Vec<crate::MessageEntity>,
    /// _Optional_. Media added to the quiz explanation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explanation_media: Option<crate::PollMedia>,
    /// _Optional_. Amount of time in seconds the poll will be active after creation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_period: Option<i64>,
    /// _Optional_. Point in time (Unix timestamp) when the poll will be automatically closed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub close_date: Option<crate::UnixTime>,
    /// _Optional_. Description of the poll; for polls inside the [Message](https://core.telegram.org/bots/api#message) object only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// _Optional_. Special entities like usernames, `URLs`, bot commands, etc. that appear in the description
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub description_entities: Vec<crate::MessageEntity>,
    /// _Optional_. Media added to the poll description; for polls inside the [Message](https://core.telegram.org/bots/api#message) object only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<crate::PollMedia>,
}
/// This object represents an answer of a user in a non-anonymous poll.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#pollanswer)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PollAnswer {
    /// Unique poll identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollanswer)
    pub poll_id: String,
    /// _Optional_. The chat that changed the answer to the poll, if the voter is anonymous
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollanswer)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voter_chat: Option<crate::Chat>,
    /// _Optional_. The user that changed the answer to the poll, if the voter isn't anonymous
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollanswer)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<crate::User>,
    /// 0-based identifiers of chosen answer options. May be empty if the vote was retracted.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollanswer)
    #[serde(default)]
    pub option_ids: Vec<i64>,
    /// Persistent identifiers of the chosen answer options. May be empty if the vote was retracted.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollanswer)
    #[serde(default)]
    pub option_persistent_ids: Vec<String>,
}
/// At most **one** of the optional fields can be present in any given object.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#pollmedia)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PollMedia {
    /// _Optional_. Media is an animation, information about the animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollmedia)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<crate::Animation>,
    /// _Optional_. Media is an audio file, information about the file; currently, can't be received in a poll option
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollmedia)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<crate::Audio>,
    /// _Optional_. Media is a general file, information about the file; currently, can't be received in a poll option
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollmedia)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<crate::Document>,
    /// _Optional_. The HTTP link attached to the poll option
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollmedia)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<crate::Link>,
    /// _Optional_. Media is a live photo, information about the live photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollmedia)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_photo: Option<crate::LivePhoto>,
    /// _Optional_. Media is a shared location, information about the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollmedia)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<crate::Location>,
    /// _Optional_. Media is a photo, available sizes of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollmedia)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub photo: Vec<crate::PhotoSize>,
    /// _Optional_. Media is a sticker, information about the sticker; currently, for poll options only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollmedia)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker: Option<crate::Sticker>,
    /// _Optional_. Media is a venue, information about the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollmedia)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venue: Option<crate::Venue>,
    /// _Optional_. Media is a video, information about the video
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pollmedia)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<crate::Video>,
}
/// This object contains information about one answer option in a poll.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#polloption)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PollOption {
    /// Unique identifier of the option, persistent on option addition and deletion
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloption)
    pub persistent_id: String,
    /// Option text, 1-100 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloption)
    pub text: String,
    /// _Optional_. Special entities that appear in the option _text_. Currently, only custom emoji entities are allowed in poll option texts
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloption)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub text_entities: Vec<crate::MessageEntity>,
    /// _Optional_. Media added to the poll option
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloption)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<crate::PollMedia>,
    /// Number of users who voted for this option; may be 0 if unknown
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloption)
    pub voter_count: i64,
    /// _Optional_. User who added the option; omitted if the option wasn't added by a user after poll creation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloption)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_by_user: Option<crate::User>,
    /// _Optional_. Chat that added the option; omitted if the option wasn't added by a chat after poll creation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloption)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_by_chat: Option<crate::Chat>,
    /// _Optional_. Point in time (Unix timestamp) when the option was added; omitted if the option existed in the original poll
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloption)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addition_date: Option<crate::UnixTime>,
}
/// Describes a service message about an option added to a poll.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#polloptionadded)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PollOptionAdded {
    /// _Optional_. Message containing the poll to which the option was added, if known. Note that the [Message](https://core.telegram.org/bots/api#message) object in this field will not contain the _`reply_to_message`_ field even if it itself is a reply.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloptionadded)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_message: Option<Box<crate::MaybeInaccessibleMessage>>,
    /// Unique identifier of the added option
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloptionadded)
    pub option_persistent_id: String,
    /// Option text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloptionadded)
    pub option_text: String,
    /// _Optional_. Special entities that appear in the _`option_text`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloptionadded)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub option_text_entities: Vec<crate::MessageEntity>,
}
/// Describes a service message about an option deleted from a poll.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#polloptiondeleted)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PollOptionDeleted {
    /// _Optional_. Message containing the poll from which the option was deleted, if known. Note that the [Message](https://core.telegram.org/bots/api#message) object in this field will not contain the _`reply_to_message`_ field even if it itself is a reply.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloptiondeleted)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_message: Option<Box<crate::MaybeInaccessibleMessage>>,
    /// Unique identifier of the deleted option
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloptiondeleted)
    pub option_persistent_id: String,
    /// Option text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloptiondeleted)
    pub option_text: String,
    /// _Optional_. Special entities that appear in the _`option_text`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#polloptiondeleted)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub option_text_entities: Vec<crate::MessageEntity>,
}
/// Poll type, currently can be “regular” or “quiz”
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#poll)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PollType {
    Quiz,
    Regular,
    Unknown(String),
}
impl AsRef<str> for PollType {
    fn as_ref(&self) -> &str {
        match self {
            Self::Quiz => "quiz",
            Self::Regular => "regular",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for PollType {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for PollType {
    fn from(value: &str) -> Self {
        match value {
            "quiz" => Self::Quiz,
            "regular" => Self::Regular,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for PollType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "quiz" => Self::Quiz,
            "regular" => Self::Regular,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for PollType {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for PollType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for PollType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// Describes an inline message to be sent by a user of a Mini App.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#preparedinlinemessage)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PreparedInlineMessage {
    /// Unique identifier of the prepared message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#preparedinlinemessage)
    pub id: String,
    /// Expiration date of the prepared message, in Unix time. Expired prepared messages can no longer be used.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#preparedinlinemessage)
    pub expiration_date: crate::UnixTime,
}
/// Describes a keyboard button to be used by a user of a Mini App.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#preparedkeyboardbutton)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PreparedKeyboardButton {
    /// Unique identifier of the keyboard button
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#preparedkeyboardbutton)
    pub id: String,
}
/// This object represents the content of a service message, sent whenever a user in the chat triggers a proximity alert set by another user.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#proximityalerttriggered)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ProximityAlertTriggered {
    /// User that triggered the alert
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#proximityalerttriggered)
    pub traveler: crate::User,
    /// User that set the alert
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#proximityalerttriggered)
    pub watcher: crate::User,
    /// The distance between the users
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#proximityalerttriggered)
    pub distance: i64,
}
/// Represents a reaction added to a message along with the number of times it was added.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#reactioncount)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ReactionCount {
    /// Type of the reaction
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reactioncount)
    #[serde(rename = "type")]
    pub kind: crate::ReactionType,
    /// Number of times the reaction was added
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reactioncount)
    pub total_count: i64,
}
/// This object describes the type of a reaction. Currently, it can be one of
///
/// - [ReactionTypeEmoji](https://core.telegram.org/bots/api#reactiontypeemoji)
///  - [ReactionTypeCustomEmoji](https://core.telegram.org/bots/api#reactiontypecustomemoji)
///  - [ReactionTypePaid](https://core.telegram.org/bots/api#reactiontypepaid)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontype)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ReactionType {
    /// The reaction is based on an emoji.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypeemoji)
    Emoji(Box<crate::ReactionTypeEmoji>),
    /// The reaction is based on a custom emoji.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypecustomemoji)
    CustomEmoji(Box<crate::ReactionTypeCustomEmoji>),
    /// The reaction is paid.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypepaid)
    Paid(Box<crate::ReactionTypePaid>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for ReactionType {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl ReactionType {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("custom_emoji") => serde_json::from_value(value).map(Self::CustomEmoji),
            Some("emoji") => serde_json::from_value(value).map(Self::Emoji),
            Some("paid") => serde_json::from_value(value).map(Self::Paid),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::ReactionTypeEmoji> for ReactionType {
    fn from(value: crate::ReactionTypeEmoji) -> Self {
        Self::Emoji(Box::new(value))
    }
}
impl From<crate::ReactionTypeCustomEmoji> for ReactionType {
    fn from(value: crate::ReactionTypeCustomEmoji) -> Self {
        Self::CustomEmoji(Box::new(value))
    }
}
impl From<crate::ReactionTypePaid> for ReactionType {
    fn from(value: crate::ReactionTypePaid) -> Self {
        Self::Paid(Box::new(value))
    }
}
/// The reaction is based on a custom emoji.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypecustomemoji)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ReactionTypeCustomEmoji {
    /// Type of the reaction, always “`custom_emoji`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypecustomemoji)
    #[serde(rename = "type")]
    pub kind: String,
    /// Custom emoji identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypecustomemoji)
    pub custom_emoji_id: String,
}
impl ReactionTypeCustomEmoji {
    /// The reaction is based on a custom emoji.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypecustomemoji)
    #[must_use]
    pub fn new(custom_emoji_id: impl Into<String>) -> Self {
        Self {
            kind: ("custom_emoji").into(),
            custom_emoji_id: custom_emoji_id.into(),
        }
    }
    /// Custom emoji identifier
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypecustomemoji)
    #[must_use]
    pub fn custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.custom_emoji_id = value.into();
        self
    }
}
/// The reaction is based on an emoji.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypeemoji)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ReactionTypeEmoji {
    /// Type of the reaction, always “emoji”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypeemoji)
    #[serde(rename = "type")]
    pub kind: String,
    /// Reaction emoji. Currently, it can be one of "❤", "👍", "👎", "🔥", "🥰", "👏", "😁", "🤔", "🤯", "😱", "🤬", "😢", "🎉", "🤩", "🤮", "💩", "🙏", "👌", "🕊", "🤡", "🥱", "🥴", "😍", "🐳", "❤‍🔥", "🌚", "🌭", "💯", "🤣", "⚡", "🍌", "🏆", "💔", "🤨", "😐", "🍓", "🍾", "💋", "🖕", "😈", "😴", "😭", "🤓", "👻", "👨‍💻", "👀", "🎃", "🙈", "😇", "😨", "🤝", "✍", "🤗", "🫡", "🎅", "🎄", "☃", "💅", "🤪", "🗿", "🆒", "💘", "🙉", "🦄", "😘", "💊", "🙊", "😎", "👾", "🤷‍♂", "🤷", "🤷‍♀", "😡".
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypeemoji)
    pub emoji: crate::ReactionTypeEmojiEmoji,
}
impl ReactionTypeEmoji {
    /// The reaction is based on an emoji.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypeemoji)
    #[must_use]
    pub fn new(emoji: impl Into<crate::ReactionTypeEmojiEmoji>) -> Self {
        Self {
            kind: ("emoji").into(),
            emoji: emoji.into(),
        }
    }
    /// Reaction emoji. Currently, it can be one of "❤", "👍", "👎", "🔥", "🥰", "👏", "😁", "🤔", "🤯", "😱", "🤬", "😢", "🎉", "🤩", "🤮", "💩", "🙏", "👌", "🕊", "🤡", "🥱", "🥴", "😍", "🐳", "❤‍🔥", "🌚", "🌭", "💯", "🤣", "⚡", "🍌", "🏆", "💔", "🤨", "😐", "🍓", "🍾", "💋", "🖕", "😈", "😴", "😭", "🤓", "👻", "👨‍💻", "👀", "🎃", "🙈", "😇", "😨", "🤝", "✍", "🤗", "🫡", "🎅", "🎄", "☃", "💅", "🤪", "🗿", "🆒", "💘", "🙉", "🦄", "😘", "💊", "🙊", "😎", "👾", "🤷‍♂", "🤷", "🤷‍♀", "😡".
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypeemoji)
    #[must_use]
    pub fn emoji(mut self, value: impl Into<crate::ReactionTypeEmojiEmoji>) -> Self {
        self.emoji = value.into();
        self
    }
}
/// Reaction emoji. Currently, it can be one of "❤", "👍", "👎", "🔥", "🥰", "👏", "😁", "🤔", "🤯", "😱", "🤬", "😢", "🎉", "🤩", "🤮", "💩", "🙏", "👌", "🕊", "🤡", "🥱", "🥴", "😍", "🐳", "❤‍🔥", "🌚", "🌭", "💯", "🤣", "⚡", "🍌", "🏆", "💔", "🤨", "😐", "🍓", "🍾", "💋", "🖕", "😈", "😴", "😭", "🤓", "👻", "👨‍💻", "👀", "🎃", "🙈", "😇", "😨", "🤝", "✍", "🤗", "🫡", "🎅", "🎄", "☃", "💅", "🤪", "🗿", "🆒", "💘", "🙉", "🦄", "😘", "💊", "🙊", "😎", "👾", "🤷‍♂", "🤷", "🤷‍♀", "😡".
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypeemoji)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ReactionTypeEmojiEmoji {
    ValueU2603,
    ValueU26A1,
    ValueU270D,
    ValueU2764,
    ValueU2764U200DU1F525,
    ValueU1F192,
    ValueU1F31A,
    ValueU1F32D,
    ValueU1F34C,
    ValueU1F353,
    ValueU1F37E,
    ValueU1F383,
    ValueU1F384,
    ValueU1F385,
    ValueU1F389,
    ValueU1F3C6,
    ValueU1F433,
    ValueU1F440,
    ValueU1F44C,
    ValueU1F44D,
    ValueU1F44E,
    ValueU1F44F,
    ValueU1F468U200DU1F4BB,
    ValueU1F47B,
    ValueU1F47E,
    ValueU1F485,
    ValueU1F48A,
    ValueU1F48B,
    ValueU1F494,
    ValueU1F498,
    ValueU1F4A9,
    ValueU1F4AF,
    ValueU1F525,
    ValueU1F54A,
    ValueU1F595,
    ValueU1F5FF,
    ValueU1F601,
    ValueU1F607,
    ValueU1F608,
    ValueU1F60D,
    ValueU1F60E,
    ValueU1F610,
    ValueU1F618,
    ValueU1F621,
    ValueU1F622,
    ValueU1F628,
    ValueU1F62D,
    ValueU1F631,
    ValueU1F634,
    ValueU1F648,
    ValueU1F649,
    ValueU1F64A,
    ValueU1F64F,
    ValueU1F913,
    ValueU1F914,
    ValueU1F917,
    ValueU1F91D,
    ValueU1F921,
    ValueU1F923,
    ValueU1F928,
    ValueU1F929,
    ValueU1F92A,
    ValueU1F92C,
    ValueU1F92E,
    ValueU1F92F,
    ValueU1F937,
    ValueU1F937U200DU2640,
    ValueU1F937U200DU2642,
    ValueU1F970,
    ValueU1F971,
    ValueU1F974,
    ValueU1F984,
    ValueU1FAE1,
    Unknown(String),
}
impl AsRef<str> for ReactionTypeEmojiEmoji {
    fn as_ref(&self) -> &str {
        match self {
            Self::ValueU2603 => "☃",
            Self::ValueU26A1 => "⚡",
            Self::ValueU270D => "✍",
            Self::ValueU2764 => "❤",
            Self::ValueU2764U200DU1F525 => "❤\u{200d}🔥",
            Self::ValueU1F192 => "🆒",
            Self::ValueU1F31A => "🌚",
            Self::ValueU1F32D => "🌭",
            Self::ValueU1F34C => "🍌",
            Self::ValueU1F353 => "🍓",
            Self::ValueU1F37E => "🍾",
            Self::ValueU1F383 => "🎃",
            Self::ValueU1F384 => "🎄",
            Self::ValueU1F385 => "🎅",
            Self::ValueU1F389 => "🎉",
            Self::ValueU1F3C6 => "🏆",
            Self::ValueU1F433 => "🐳",
            Self::ValueU1F440 => "👀",
            Self::ValueU1F44C => "👌",
            Self::ValueU1F44D => "👍",
            Self::ValueU1F44E => "👎",
            Self::ValueU1F44F => "👏",
            Self::ValueU1F468U200DU1F4BB => "👨\u{200d}💻",
            Self::ValueU1F47B => "👻",
            Self::ValueU1F47E => "👾",
            Self::ValueU1F485 => "💅",
            Self::ValueU1F48A => "💊",
            Self::ValueU1F48B => "💋",
            Self::ValueU1F494 => "💔",
            Self::ValueU1F498 => "💘",
            Self::ValueU1F4A9 => "💩",
            Self::ValueU1F4AF => "💯",
            Self::ValueU1F525 => "🔥",
            Self::ValueU1F54A => "🕊",
            Self::ValueU1F595 => "🖕",
            Self::ValueU1F5FF => "🗿",
            Self::ValueU1F601 => "😁",
            Self::ValueU1F607 => "😇",
            Self::ValueU1F608 => "😈",
            Self::ValueU1F60D => "😍",
            Self::ValueU1F60E => "😎",
            Self::ValueU1F610 => "😐",
            Self::ValueU1F618 => "😘",
            Self::ValueU1F621 => "😡",
            Self::ValueU1F622 => "😢",
            Self::ValueU1F628 => "😨",
            Self::ValueU1F62D => "😭",
            Self::ValueU1F631 => "😱",
            Self::ValueU1F634 => "😴",
            Self::ValueU1F648 => "🙈",
            Self::ValueU1F649 => "🙉",
            Self::ValueU1F64A => "🙊",
            Self::ValueU1F64F => "🙏",
            Self::ValueU1F913 => "🤓",
            Self::ValueU1F914 => "🤔",
            Self::ValueU1F917 => "🤗",
            Self::ValueU1F91D => "🤝",
            Self::ValueU1F921 => "🤡",
            Self::ValueU1F923 => "🤣",
            Self::ValueU1F928 => "🤨",
            Self::ValueU1F929 => "🤩",
            Self::ValueU1F92A => "🤪",
            Self::ValueU1F92C => "🤬",
            Self::ValueU1F92E => "🤮",
            Self::ValueU1F92F => "🤯",
            Self::ValueU1F937 => "🤷",
            Self::ValueU1F937U200DU2640 => "🤷\u{200d}♀",
            Self::ValueU1F937U200DU2642 => "🤷\u{200d}♂",
            Self::ValueU1F970 => "🥰",
            Self::ValueU1F971 => "🥱",
            Self::ValueU1F974 => "🥴",
            Self::ValueU1F984 => "🦄",
            Self::ValueU1FAE1 => "🫡",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for ReactionTypeEmojiEmoji {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for ReactionTypeEmojiEmoji {
    fn from(value: &str) -> Self {
        match value {
            "☃" => Self::ValueU2603,
            "⚡" => Self::ValueU26A1,
            "✍" => Self::ValueU270D,
            "❤" => Self::ValueU2764,
            "❤\u{200d}🔥" => Self::ValueU2764U200DU1F525,
            "🆒" => Self::ValueU1F192,
            "🌚" => Self::ValueU1F31A,
            "🌭" => Self::ValueU1F32D,
            "🍌" => Self::ValueU1F34C,
            "🍓" => Self::ValueU1F353,
            "🍾" => Self::ValueU1F37E,
            "🎃" => Self::ValueU1F383,
            "🎄" => Self::ValueU1F384,
            "🎅" => Self::ValueU1F385,
            "🎉" => Self::ValueU1F389,
            "🏆" => Self::ValueU1F3C6,
            "🐳" => Self::ValueU1F433,
            "👀" => Self::ValueU1F440,
            "👌" => Self::ValueU1F44C,
            "👍" => Self::ValueU1F44D,
            "👎" => Self::ValueU1F44E,
            "👏" => Self::ValueU1F44F,
            "👨\u{200d}💻" => Self::ValueU1F468U200DU1F4BB,
            "👻" => Self::ValueU1F47B,
            "👾" => Self::ValueU1F47E,
            "💅" => Self::ValueU1F485,
            "💊" => Self::ValueU1F48A,
            "💋" => Self::ValueU1F48B,
            "💔" => Self::ValueU1F494,
            "💘" => Self::ValueU1F498,
            "💩" => Self::ValueU1F4A9,
            "💯" => Self::ValueU1F4AF,
            "🔥" => Self::ValueU1F525,
            "🕊" => Self::ValueU1F54A,
            "🖕" => Self::ValueU1F595,
            "🗿" => Self::ValueU1F5FF,
            "😁" => Self::ValueU1F601,
            "😇" => Self::ValueU1F607,
            "😈" => Self::ValueU1F608,
            "😍" => Self::ValueU1F60D,
            "😎" => Self::ValueU1F60E,
            "😐" => Self::ValueU1F610,
            "😘" => Self::ValueU1F618,
            "😡" => Self::ValueU1F621,
            "😢" => Self::ValueU1F622,
            "😨" => Self::ValueU1F628,
            "😭" => Self::ValueU1F62D,
            "😱" => Self::ValueU1F631,
            "😴" => Self::ValueU1F634,
            "🙈" => Self::ValueU1F648,
            "🙉" => Self::ValueU1F649,
            "🙊" => Self::ValueU1F64A,
            "🙏" => Self::ValueU1F64F,
            "🤓" => Self::ValueU1F913,
            "🤔" => Self::ValueU1F914,
            "🤗" => Self::ValueU1F917,
            "🤝" => Self::ValueU1F91D,
            "🤡" => Self::ValueU1F921,
            "🤣" => Self::ValueU1F923,
            "🤨" => Self::ValueU1F928,
            "🤩" => Self::ValueU1F929,
            "🤪" => Self::ValueU1F92A,
            "🤬" => Self::ValueU1F92C,
            "🤮" => Self::ValueU1F92E,
            "🤯" => Self::ValueU1F92F,
            "🤷" => Self::ValueU1F937,
            "🤷\u{200d}♀" => Self::ValueU1F937U200DU2640,
            "🤷\u{200d}♂" => Self::ValueU1F937U200DU2642,
            "🥰" => Self::ValueU1F970,
            "🥱" => Self::ValueU1F971,
            "🥴" => Self::ValueU1F974,
            "🦄" => Self::ValueU1F984,
            "🫡" => Self::ValueU1FAE1,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for ReactionTypeEmojiEmoji {
    fn from(value: String) -> Self {
        match value.as_str() {
            "☃" => Self::ValueU2603,
            "⚡" => Self::ValueU26A1,
            "✍" => Self::ValueU270D,
            "❤" => Self::ValueU2764,
            "❤\u{200d}🔥" => Self::ValueU2764U200DU1F525,
            "🆒" => Self::ValueU1F192,
            "🌚" => Self::ValueU1F31A,
            "🌭" => Self::ValueU1F32D,
            "🍌" => Self::ValueU1F34C,
            "🍓" => Self::ValueU1F353,
            "🍾" => Self::ValueU1F37E,
            "🎃" => Self::ValueU1F383,
            "🎄" => Self::ValueU1F384,
            "🎅" => Self::ValueU1F385,
            "🎉" => Self::ValueU1F389,
            "🏆" => Self::ValueU1F3C6,
            "🐳" => Self::ValueU1F433,
            "👀" => Self::ValueU1F440,
            "👌" => Self::ValueU1F44C,
            "👍" => Self::ValueU1F44D,
            "👎" => Self::ValueU1F44E,
            "👏" => Self::ValueU1F44F,
            "👨\u{200d}💻" => Self::ValueU1F468U200DU1F4BB,
            "👻" => Self::ValueU1F47B,
            "👾" => Self::ValueU1F47E,
            "💅" => Self::ValueU1F485,
            "💊" => Self::ValueU1F48A,
            "💋" => Self::ValueU1F48B,
            "💔" => Self::ValueU1F494,
            "💘" => Self::ValueU1F498,
            "💩" => Self::ValueU1F4A9,
            "💯" => Self::ValueU1F4AF,
            "🔥" => Self::ValueU1F525,
            "🕊" => Self::ValueU1F54A,
            "🖕" => Self::ValueU1F595,
            "🗿" => Self::ValueU1F5FF,
            "😁" => Self::ValueU1F601,
            "😇" => Self::ValueU1F607,
            "😈" => Self::ValueU1F608,
            "😍" => Self::ValueU1F60D,
            "😎" => Self::ValueU1F60E,
            "😐" => Self::ValueU1F610,
            "😘" => Self::ValueU1F618,
            "😡" => Self::ValueU1F621,
            "😢" => Self::ValueU1F622,
            "😨" => Self::ValueU1F628,
            "😭" => Self::ValueU1F62D,
            "😱" => Self::ValueU1F631,
            "😴" => Self::ValueU1F634,
            "🙈" => Self::ValueU1F648,
            "🙉" => Self::ValueU1F649,
            "🙊" => Self::ValueU1F64A,
            "🙏" => Self::ValueU1F64F,
            "🤓" => Self::ValueU1F913,
            "🤔" => Self::ValueU1F914,
            "🤗" => Self::ValueU1F917,
            "🤝" => Self::ValueU1F91D,
            "🤡" => Self::ValueU1F921,
            "🤣" => Self::ValueU1F923,
            "🤨" => Self::ValueU1F928,
            "🤩" => Self::ValueU1F929,
            "🤪" => Self::ValueU1F92A,
            "🤬" => Self::ValueU1F92C,
            "🤮" => Self::ValueU1F92E,
            "🤯" => Self::ValueU1F92F,
            "🤷" => Self::ValueU1F937,
            "🤷\u{200d}♀" => Self::ValueU1F937U200DU2640,
            "🤷\u{200d}♂" => Self::ValueU1F937U200DU2642,
            "🥰" => Self::ValueU1F970,
            "🥱" => Self::ValueU1F971,
            "🥴" => Self::ValueU1F974,
            "🦄" => Self::ValueU1F984,
            "🫡" => Self::ValueU1FAE1,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for ReactionTypeEmojiEmoji {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for ReactionTypeEmojiEmoji {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for ReactionTypeEmojiEmoji {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// The reaction is paid.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypepaid)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ReactionTypePaid {
    /// Type of the reaction, always “paid”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypepaid)
    #[serde(rename = "type")]
    pub kind: String,
}
impl ReactionTypePaid {
    /// The reaction is paid.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reactiontypepaid)
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: ("paid").into(),
        }
    }
}
impl Default for ReactionTypePaid {
    fn default() -> Self {
        Self::new()
    }
}
/// This object represents a [custom keyboard](https://core.telegram.org/bots/features#keyboards) with reply options (see [Introduction to bots](https://core.telegram.org/bots/features#keyboards) for details and examples). Not supported in channels and for messages sent on behalf of a business account.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ReplyKeyboardMarkup {
    /// Array of button rows, each represented by an Array of [KeyboardButton](https://core.telegram.org/bots/api#keyboardbutton) objects
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
    pub keyboard: Vec<Vec<crate::KeyboardButton>>,
    /// _Optional_. Requests clients to always show the keyboard when the regular keyboard is hidden. Defaults to _False_, in which case the custom keyboard can be hidden and opened with a keyboard icon.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_persistent: Option<bool>,
    /// _Optional_. Requests clients to resize the keyboard vertically for optimal fit (e.g., make the keyboard smaller if there are just two rows of buttons). Defaults to _False_, in which case the custom keyboard is always of the same height as the app's standard keyboard.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resize_keyboard: Option<bool>,
    /// _Optional_. Requests clients to hide the keyboard as soon as it's been used. The keyboard will still be available, but clients will automatically display the usual letter-keyboard in the chat - the user can press a special button in the input field to see the custom keyboard again. Defaults to _False_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub one_time_keyboard: Option<bool>,
    /// _Optional_. The placeholder to be shown in the input field when the keyboard is active; 1-64 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_field_placeholder: Option<String>,
    /// _Optional_. Use this parameter if you want to show the keyboard to specific users only. Targets: 1) users that are @mentioned in the _text_ of the [Message](https://core.telegram.org/bots/api#message) object; 2) if the bot's message is a reply to a message in the same chat and forum topic, sender of the original message.
    ///
    /// _Example:_ A user requests to change the bot's language, and the bot replies to the request with a keyboard to select the new language. Other users in the group don't see the keyboard.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selective: Option<bool>,
    /// _Optional_. Pass _True_ if the reply interface must be shown to the user, as if they had manually selected the bot's message and tapped 'Reply'
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub force_reply: Option<bool>,
}
impl ReplyKeyboardMarkup {
    /// This object represents a [custom keyboard](https://core.telegram.org/bots/features#keyboards) with reply options (see [Introduction to bots](https://core.telegram.org/bots/features#keyboards) for details and examples). Not supported in channels and for messages sent on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
    #[must_use]
    pub fn new(
        keyboard: impl IntoIterator<Item = impl IntoIterator<Item = impl Into<crate::KeyboardButton>>>,
    ) -> Self {
        Self {
            keyboard: keyboard
                .into_iter()
                .map(|item| item.into_iter().map(Into::into).collect())
                .collect(),
            is_persistent: None,
            resize_keyboard: None,
            one_time_keyboard: None,
            input_field_placeholder: None,
            selective: None,
            force_reply: None,
        }
    }
    /// Array of button rows, each represented by an Array of [KeyboardButton](https://core.telegram.org/bots/api#keyboardbutton) objects
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
    #[must_use]
    pub fn keyboard(
        mut self,
        value: impl IntoIterator<Item = impl IntoIterator<Item = impl Into<crate::KeyboardButton>>>,
    ) -> Self {
        self.keyboard = value
            .into_iter()
            .map(|item| item.into_iter().map(Into::into).collect())
            .collect();
        self
    }
    /// _Optional_. Requests clients to always show the keyboard when the regular keyboard is hidden. Defaults to _False_, in which case the custom keyboard can be hidden and opened with a keyboard icon.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
    #[must_use]
    pub fn is_persistent(mut self, value: impl Into<bool>) -> Self {
        self.is_persistent = Some(value.into());
        self
    }
    /// _Optional_. Requests clients to resize the keyboard vertically for optimal fit (e.g., make the keyboard smaller if there are just two rows of buttons). Defaults to _False_, in which case the custom keyboard is always of the same height as the app's standard keyboard.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
    #[must_use]
    pub fn resize_keyboard(mut self, value: impl Into<bool>) -> Self {
        self.resize_keyboard = Some(value.into());
        self
    }
    /// _Optional_. Requests clients to hide the keyboard as soon as it's been used. The keyboard will still be available, but clients will automatically display the usual letter-keyboard in the chat - the user can press a special button in the input field to see the custom keyboard again. Defaults to _False_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
    #[must_use]
    pub fn one_time_keyboard(mut self, value: impl Into<bool>) -> Self {
        self.one_time_keyboard = Some(value.into());
        self
    }
    /// _Optional_. The placeholder to be shown in the input field when the keyboard is active; 1-64 characters
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
    #[must_use]
    pub fn input_field_placeholder(mut self, value: impl Into<String>) -> Self {
        self.input_field_placeholder = Some(value.into());
        self
    }
    /// _Optional_. Use this parameter if you want to show the keyboard to specific users only. Targets: 1) users that are @mentioned in the _text_ of the [Message](https://core.telegram.org/bots/api#message) object; 2) if the bot's message is a reply to a message in the same chat and forum topic, sender of the original message.
    ///
    /// _Example:_ A user requests to change the bot's language, and the bot replies to the request with a keyboard to select the new language. Other users in the group don't see the keyboard.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
    #[must_use]
    pub fn selective(mut self, value: impl Into<bool>) -> Self {
        self.selective = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the reply interface must be shown to the user, as if they had manually selected the bot's message and tapped 'Reply'
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardmarkup)
    #[must_use]
    pub fn force_reply(mut self, value: impl Into<bool>) -> Self {
        self.force_reply = Some(value.into());
        self
    }
}
/// Upon receiving a message with this object, Telegram clients will remove the current custom keyboard and display the default letter-keyboard. By default, custom keyboards are displayed until a new keyboard is sent by a bot. An exception is made for one-time keyboards that are hidden immediately after the user presses a button (see [ReplyKeyboardMarkup](https://core.telegram.org/bots/api#replykeyboardmarkup)). Not supported in channels and for messages sent on behalf of a business account.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardremove)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ReplyKeyboardRemove {
    /// Requests clients to remove the custom keyboard (the user will not be able to summon this keyboard; if you want to hide the keyboard from sight but keep it accessible, use _`one_time_keyboard`_ in [ReplyKeyboardMarkup](https://core.telegram.org/bots/api#replykeyboardmarkup))
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardremove)
    pub remove_keyboard: bool,
    /// _Optional_. Use this parameter if you want to remove the keyboard for specific users only. Targets: 1) users that are @mentioned in the _text_ of the [Message](https://core.telegram.org/bots/api#message) object; 2) if the bot's message is a reply to a message in the same chat and forum topic, sender of the original message.
    ///
    /// _Example:_ A user votes in a poll, and the bot returns a confirmation message in reply to the vote and removes the keyboard for that user, while still showing the keyboard with poll options to users who haven't voted yet.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardremove)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selective: Option<bool>,
}
impl ReplyKeyboardRemove {
    /// Upon receiving a message with this object, Telegram clients will remove the current custom keyboard and display the default letter-keyboard. By default, custom keyboards are displayed until a new keyboard is sent by a bot. An exception is made for one-time keyboards that are hidden immediately after the user presses a button (see [ReplyKeyboardMarkup](https://core.telegram.org/bots/api#replykeyboardmarkup)). Not supported in channels and for messages sent on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardremove)
    #[must_use]
    pub fn new() -> Self {
        Self {
            remove_keyboard: true,
            selective: None,
        }
    }
    /// Requests clients to remove the custom keyboard (the user will not be able to summon this keyboard; if you want to hide the keyboard from sight but keep it accessible, use _`one_time_keyboard`_ in [ReplyKeyboardMarkup](https://core.telegram.org/bots/api#replykeyboardmarkup))
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardremove)
    #[must_use]
    pub fn remove_keyboard(mut self, value: impl Into<bool>) -> Self {
        self.remove_keyboard = value.into();
        self
    }
    /// _Optional_. Use this parameter if you want to remove the keyboard for specific users only. Targets: 1) users that are @mentioned in the _text_ of the [Message](https://core.telegram.org/bots/api#message) object; 2) if the bot's message is a reply to a message in the same chat and forum topic, sender of the original message.
    ///
    /// _Example:_ A user votes in a poll, and the bot returns a confirmation message in reply to the vote and removes the keyboard for that user, while still showing the keyboard with poll options to users who haven't voted yet.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replykeyboardremove)
    #[must_use]
    pub fn selective(mut self, value: impl Into<bool>) -> Self {
        self.selective = Some(value.into());
        self
    }
}
impl Default for ReplyKeyboardRemove {
    fn default() -> Self {
        Self::new()
    }
}
/// Describes reply parameters for the message that is being sent.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct ReplyParameters {
    /// _Optional_. Identifier of the message that will be replied to in the current chat, or in the chat _`chat_id`_ if it is specified. Required if _`ephemeral_message_id`_ isn't specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// _Optional_. If the message to be replied to is from a different chat, unique identifier for the chat or username of the bot, supergroup, or channel in the format `@username`. Not supported for messages sent on behalf of a business account, messages from channel direct messages chats and ephemeral messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<crate::Recipient>,
    /// _Optional_. Identifier of the incoming ephemeral message that will be replied to in the current chat. A reply to an ephemeral message must itself be an ephemeral message. An ephemeral message may only be replied to within 15 seconds of being sent. Required if _`message_id`_ isn't specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_id: Option<i64>,
    /// _Optional_. Pass _True_ if the message should be sent even if the specified message to be replied to is not found. Always _False_ for replies in another chat or forum topic, and sent ephemeral messages. Always _True_ for messages sent on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_sending_without_reply: Option<bool>,
    /// _Optional_. Quoted part of the message to be replied to; 0-1024 characters after entities parsing. The quote must be an exact substring of the message to be replied to, including _bold_, _italic_, _underline_, _strikethrough_, _spoiler_, _`custom_emoji`_, and _`date_time`_ entities. The message will fail to send if the quote isn't found in the original message. Ignored for ephemeral messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
    /// _Optional_. Mode for parsing entities in the quote. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_parse_mode: Option<crate::ParseMode>,
    /// _Optional_. A JSON-serialized list of special entities that appear in the quote. It can be specified instead of _`quote_parse_mode`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_entities: Option<Vec<crate::MessageEntity>>,
    /// _Optional_. A JSON-serialized list of quoted parts of the [rich message](https://core.telegram.org/bots/api#richmessage) to be replied to. Must contain one element for each quoted text of the message in the order of their appearance. Each of the following is a separate quoted text: the text of a paragraph, a heading, a preformatted block, a footer, or a mathematical expression; the text and the credit of a block quotation or a pull quotation; the summary of a details block; the caption and each cell of a table; the text and the credit of a caption of a media block, a collage, a slideshow, or a map. Texts of blocks nested in lists, block quotations, details, collages, and slideshows are separate quoted texts too. The first and the last elements can contain only a part of the corresponding text; all other elements must contain the whole text. Formatting of the quoted parts must be kept, and rich texts must be nested in the same way as in the message received from the server. Mathematical expressions must be quoted entirely. Buttons in [RichBlockButtons](https://core.telegram.org/bots/api#richblockbuttons), anchors and dividers can't be quoted. Up to 32 quoted texts with a total length of up to 1024 characters can be specified. Only plain text, [RichTextBold](https://core.telegram.org/bots/api#richtextbold), [RichTextItalic](https://core.telegram.org/bots/api#richtextitalic), [RichTextUnderline](https://core.telegram.org/bots/api#richtextunderline), [RichTextStrikethrough](https://core.telegram.org/bots/api#richtextstrikethrough), [RichTextSpoiler](https://core.telegram.org/bots/api#richtextspoiler), [RichTextSubscript](https://core.telegram.org/bots/api#richtextsubscript), [RichTextSuperscript](https://core.telegram.org/bots/api#richtextsuperscript), [RichTextDateTime](https://core.telegram.org/bots/api#richtextdatetime), [RichTextCustomEmoji](https://core.telegram.org/bots/api#richtextcustomemoji), [RichTextMathematicalExpression](https://core.telegram.org/bots/api#richtextmathematicalexpression), and arrays of them are kept in the quote; other rich text types are replaced with their text. If non-empty, then _quote_, _`quote_parse_mode`_ and _`quote_entities`_ are ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_rich_texts: Option<Vec<crate::RichText>>,
    /// _Optional_. Position of the quote in the original message in UTF-16 code units. For quotes from rich messages, it is the position in the text formed by joining plain texts of all quotable texts of the message, separated by line feeds.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_position: Option<i64>,
    /// _Optional_. Identifier of the specific checklist task to be replied to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_task_id: Option<i64>,
    /// _Optional_. Persistent identifier of the specific poll option to be replied to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_option_id: Option<String>,
}
impl ReplyParameters {
    /// Describes reply parameters for the message that is being sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[must_use]
    pub fn new() -> Self {
        Self {
            message_id: None,
            chat_id: None,
            ephemeral_message_id: None,
            allow_sending_without_reply: None,
            quote: None,
            quote_parse_mode: None,
            quote_entities: None,
            quote_rich_texts: None,
            quote_position: None,
            checklist_task_id: None,
            poll_option_id: None,
        }
    }
    /// _Optional_. Identifier of the message that will be replied to in the current chat, or in the chat _`chat_id`_ if it is specified. Required if _`ephemeral_message_id`_ isn't specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[must_use]
    pub fn message_id(mut self, value: impl Into<i64>) -> Self {
        self.message_id = Some(value.into());
        self
    }
    /// _Optional_. If the message to be replied to is from a different chat, unique identifier for the chat or username of the bot, supergroup, or channel in the format `@username`. Not supported for messages sent on behalf of a business account, messages from channel direct messages chats and ephemeral messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[must_use]
    pub fn chat_id(mut self, value: impl Into<crate::Recipient>) -> Self {
        self.chat_id = Some(value.into());
        self
    }
    /// _Optional_. Identifier of the incoming ephemeral message that will be replied to in the current chat. A reply to an ephemeral message must itself be an ephemeral message. An ephemeral message may only be replied to within 15 seconds of being sent. Required if _`message_id`_ isn't specified.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[must_use]
    pub fn ephemeral_message_id(mut self, value: impl Into<i64>) -> Self {
        self.ephemeral_message_id = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the message should be sent even if the specified message to be replied to is not found. Always _False_ for replies in another chat or forum topic, and sent ephemeral messages. Always _True_ for messages sent on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[must_use]
    pub fn allow_sending_without_reply(mut self, value: impl Into<bool>) -> Self {
        self.allow_sending_without_reply = Some(value.into());
        self
    }
    /// _Optional_. Quoted part of the message to be replied to; 0-1024 characters after entities parsing. The quote must be an exact substring of the message to be replied to, including _bold_, _italic_, _underline_, _strikethrough_, _spoiler_, _`custom_emoji`_, and _`date_time`_ entities. The message will fail to send if the quote isn't found in the original message. Ignored for ephemeral messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[must_use]
    pub fn quote(mut self, value: impl Into<crate::FormattedText>) -> Self {
        let (text, parse_mode, entities) = value.into().into_parts();
        self.quote = Some(text);
        self.quote_parse_mode = parse_mode;
        self.quote_entities = entities;
        self
    }
    /// _Optional_. Mode for parsing entities in the quote. See [formatting options](https://core.telegram.org/bots/api#formatting-options) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[must_use]
    pub fn quote_parse_mode(mut self, value: impl Into<crate::ParseMode>) -> Self {
        self.quote_parse_mode = Some(value.into());
        self
    }
    /// _Optional_. A JSON-serialized list of special entities that appear in the quote. It can be specified instead of _`quote_parse_mode`_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[must_use]
    pub fn quote_entities(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::MessageEntity>>,
    ) -> Self {
        self.quote_entities = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. A JSON-serialized list of quoted parts of the [rich message](https://core.telegram.org/bots/api#richmessage) to be replied to. Must contain one element for each quoted text of the message in the order of their appearance. Each of the following is a separate quoted text: the text of a paragraph, a heading, a preformatted block, a footer, or a mathematical expression; the text and the credit of a block quotation or a pull quotation; the summary of a details block; the caption and each cell of a table; the text and the credit of a caption of a media block, a collage, a slideshow, or a map. Texts of blocks nested in lists, block quotations, details, collages, and slideshows are separate quoted texts too. The first and the last elements can contain only a part of the corresponding text; all other elements must contain the whole text. Formatting of the quoted parts must be kept, and rich texts must be nested in the same way as in the message received from the server. Mathematical expressions must be quoted entirely. Buttons in [RichBlockButtons](https://core.telegram.org/bots/api#richblockbuttons), anchors and dividers can't be quoted. Up to 32 quoted texts with a total length of up to 1024 characters can be specified. Only plain text, [RichTextBold](https://core.telegram.org/bots/api#richtextbold), [RichTextItalic](https://core.telegram.org/bots/api#richtextitalic), [RichTextUnderline](https://core.telegram.org/bots/api#richtextunderline), [RichTextStrikethrough](https://core.telegram.org/bots/api#richtextstrikethrough), [RichTextSpoiler](https://core.telegram.org/bots/api#richtextspoiler), [RichTextSubscript](https://core.telegram.org/bots/api#richtextsubscript), [RichTextSuperscript](https://core.telegram.org/bots/api#richtextsuperscript), [RichTextDateTime](https://core.telegram.org/bots/api#richtextdatetime), [RichTextCustomEmoji](https://core.telegram.org/bots/api#richtextcustomemoji), [RichTextMathematicalExpression](https://core.telegram.org/bots/api#richtextmathematicalexpression), and arrays of them are kept in the quote; other rich text types are replaced with their text. If non-empty, then _quote_, _`quote_parse_mode`_ and _`quote_entities`_ are ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[must_use]
    pub fn quote_rich_texts(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::RichText>>,
    ) -> Self {
        self.quote_rich_texts = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Position of the quote in the original message in UTF-16 code units. For quotes from rich messages, it is the position in the text formed by joining plain texts of all quotable texts of the message, separated by line feeds.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[must_use]
    pub fn quote_position(mut self, value: impl Into<i64>) -> Self {
        self.quote_position = Some(value.into());
        self
    }
    /// _Optional_. Identifier of the specific checklist task to be replied to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[must_use]
    pub fn checklist_task_id(mut self, value: impl Into<i64>) -> Self {
        self.checklist_task_id = Some(value.into());
        self
    }
    /// _Optional_. Persistent identifier of the specific poll option to be replied to
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replyparameters)
    #[must_use]
    pub fn poll_option_id(mut self, value: impl Into<String>) -> Self {
        self.poll_option_id = Some(value.into());
        self
    }
}
impl Default for ReplyParameters {
    fn default() -> Self {
        Self::new()
    }
}
/// Describes an inline message sent by a guest bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#sentguestmessage)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct SentGuestMessage {
    /// Identifier of the sent inline message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sentguestmessage)
    pub inline_message_id: String,
}
/// Describes an inline message sent by a [Web App](https://core.telegram.org/bots/webapps) on behalf of a user.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#sentwebappmessage)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct SentWebAppMessage {
    /// _Optional_. Identifier of the sent inline message. Available only if there is an [inline keyboard](https://core.telegram.org/bots/api#inlinekeyboardmarkup) attached to the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sentwebappmessage)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
}
/// This object contains information about a user that was shared with the bot using a [KeyboardButtonRequestUsers](https://core.telegram.org/bots/api#keyboardbuttonrequestusers) button.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#shareduser)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct SharedUser {
    /// Identifier of the shared user. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so 64-bit integers or double-precision float types are safe for storing these identifiers. The bot may not have access to the user and could be unable to use this identifier, unless the user is already known to the bot by some other means.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shareduser)
    pub user_id: crate::UserId,
    /// _Optional_. First name of the user, if the name was requested by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shareduser)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// _Optional_. Last name of the user, if the name was requested by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shareduser)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// _Optional_. Username of the user, if the username was requested by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shareduser)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// _Optional_. Available sizes of the chat photo, if the photo was requested by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#shareduser)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub photo: Vec<crate::PhotoSize>,
}
/// This object represents an incoming query from a forwarded message with a shared widget created by the bot. Use [answerWidgetQuery](https://core.telegram.org/bots/api#answerwidgetquery) to answer the query. Each user can send at most 5 queries per 5 seconds to the bot from all its widgets.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#sharedwidgetquery)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct SharedWidgetQuery {
    /// Unique identifier for this query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sharedwidgetquery)
    pub id: String,
    /// Sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sharedwidgetquery)
    pub from: crate::User,
    /// Type of the query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sharedwidgetquery)
    #[serde(rename = "type")]
    pub kind: crate::WidgetQueryType,
    /// Data of the query, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sharedwidgetquery)
    pub data: String,
    /// Unique identifier of the shared widget, which sent the query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sharedwidgetquery)
    pub widget_id: String,
}
/// Describes an amount of Telegram Stars.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#staramount)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct StarAmount {
    /// Integer amount of Telegram Stars, rounded to 0; can be negative
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#staramount)
    pub amount: i64,
    /// _Optional_. The number of 1/1000000000 shares of Telegram Stars; from -999999999 to 999999999; can be negative if and only if _amount_ is non-positive
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#staramount)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nanostar_amount: Option<i64>,
}
/// This object represents a story.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#story)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Story {
    /// Chat that posted the story
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#story)
    pub chat: crate::Chat,
    /// Unique identifier for the story in the chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#story)
    pub id: i64,
}
/// Describes a clickable area on a story media.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#storyarea)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct StoryArea {
    /// Position of the area
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyarea)
    pub position: crate::AreaPosition,
    /// Type of the area
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyarea)
    #[serde(rename = "type")]
    pub kind: crate::StoryAreaType,
}
impl StoryArea {
    /// Describes a clickable area on a story media.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyarea)
    #[must_use]
    pub fn new(
        position: impl Into<crate::AreaPosition>,
        kind: impl Into<crate::StoryAreaType>,
    ) -> Self {
        Self {
            position: position.into(),
            kind: kind.into(),
        }
    }
    /// Position of the area
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyarea)
    #[must_use]
    pub fn position(mut self, value: impl Into<crate::AreaPosition>) -> Self {
        self.position = value.into();
        self
    }
    /// Type of the area
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyarea)
    #[must_use]
    pub fn kind(mut self, value: impl Into<crate::StoryAreaType>) -> Self {
        self.kind = value.into();
        self
    }
}
/// Describes the type of a clickable area on a story. Currently, it can be one of
///
/// - [StoryAreaTypeLocation](https://core.telegram.org/bots/api#storyareatypelocation)
///  - [StoryAreaTypeSuggestedReaction](https://core.telegram.org/bots/api#storyareatypesuggestedreaction)
///  - [StoryAreaTypeLink](https://core.telegram.org/bots/api#storyareatypelink)
///  - [StoryAreaTypeWeather](https://core.telegram.org/bots/api#storyareatypeweather)
///  - [StoryAreaTypeUniqueGift](https://core.telegram.org/bots/api#storyareatypeuniquegift)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatype)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum StoryAreaType {
    /// Describes a story area pointing to a location. Currently, a story can have up to 10 location areas.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelocation)
    Location(Box<crate::StoryAreaTypeLocation>),
    /// Describes a story area pointing to a suggested reaction. Currently, a story can have up to 5 suggested reaction areas.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypesuggestedreaction)
    SuggestedReaction(Box<crate::StoryAreaTypeSuggestedReaction>),
    /// Describes a story area pointing to an HTTP or tg:// link. Currently, a story can have up to 3 link areas.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelink)
    Link(Box<crate::StoryAreaTypeLink>),
    /// Describes a story area containing weather information. Currently, a story can have up to 3 weather areas.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeweather)
    Weather(Box<crate::StoryAreaTypeWeather>),
    /// Describes a story area pointing to a unique gift. Currently, a story can have at most 1 unique gift area.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeuniquegift)
    UniqueGift(Box<crate::StoryAreaTypeUniqueGift>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for StoryAreaType {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl StoryAreaType {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("link") => serde_json::from_value(value).map(Self::Link),
            Some("location") => serde_json::from_value(value).map(Self::Location),
            Some("suggested_reaction") => {
                serde_json::from_value(value).map(Self::SuggestedReaction)
            }
            Some("unique_gift") => serde_json::from_value(value).map(Self::UniqueGift),
            Some("weather") => serde_json::from_value(value).map(Self::Weather),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::StoryAreaTypeLocation> for StoryAreaType {
    fn from(value: crate::StoryAreaTypeLocation) -> Self {
        Self::Location(Box::new(value))
    }
}
impl From<crate::StoryAreaTypeSuggestedReaction> for StoryAreaType {
    fn from(value: crate::StoryAreaTypeSuggestedReaction) -> Self {
        Self::SuggestedReaction(Box::new(value))
    }
}
impl From<crate::StoryAreaTypeLink> for StoryAreaType {
    fn from(value: crate::StoryAreaTypeLink) -> Self {
        Self::Link(Box::new(value))
    }
}
impl From<crate::StoryAreaTypeWeather> for StoryAreaType {
    fn from(value: crate::StoryAreaTypeWeather) -> Self {
        Self::Weather(Box::new(value))
    }
}
impl From<crate::StoryAreaTypeUniqueGift> for StoryAreaType {
    fn from(value: crate::StoryAreaTypeUniqueGift) -> Self {
        Self::UniqueGift(Box::new(value))
    }
}
/// Describes a story area pointing to an HTTP or tg:// link. Currently, a story can have up to 3 link areas.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelink)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct StoryAreaTypeLink {
    /// Type of the area, always “link”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelink)
    #[serde(rename = "type")]
    pub kind: String,
    /// HTTP or tg:// URL to be opened when the area is clicked
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelink)
    pub url: String,
}
impl StoryAreaTypeLink {
    /// Describes a story area pointing to an HTTP or tg:// link. Currently, a story can have up to 3 link areas.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelink)
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            kind: ("link").into(),
            url: url.into(),
        }
    }
    /// HTTP or tg:// URL to be opened when the area is clicked
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelink)
    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = value.into();
        self
    }
}
/// Describes a story area pointing to a location. Currently, a story can have up to 10 location areas.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelocation)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct StoryAreaTypeLocation {
    /// Type of the area, always “location”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelocation)
    #[serde(rename = "type")]
    pub kind: String,
    /// Location latitude in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelocation)
    pub latitude: f64,
    /// Location longitude in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelocation)
    pub longitude: f64,
    /// _Optional_. Address of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelocation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<crate::LocationAddress>,
}
impl StoryAreaTypeLocation {
    /// Describes a story area pointing to a location. Currently, a story can have up to 10 location areas.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelocation)
    #[must_use]
    pub fn new(latitude: impl Into<f64>, longitude: impl Into<f64>) -> Self {
        Self {
            kind: ("location").into(),
            latitude: latitude.into(),
            longitude: longitude.into(),
            address: None,
        }
    }
    /// Location latitude in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelocation)
    #[must_use]
    pub fn latitude(mut self, value: impl Into<f64>) -> Self {
        self.latitude = value.into();
        self
    }
    /// Location longitude in degrees
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelocation)
    #[must_use]
    pub fn longitude(mut self, value: impl Into<f64>) -> Self {
        self.longitude = value.into();
        self
    }
    /// _Optional_. Address of the location
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypelocation)
    #[must_use]
    pub fn address(mut self, value: impl Into<crate::LocationAddress>) -> Self {
        self.address = Some(value.into());
        self
    }
}
/// Describes a story area pointing to a suggested reaction. Currently, a story can have up to 5 suggested reaction areas.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypesuggestedreaction)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct StoryAreaTypeSuggestedReaction {
    /// Type of the area, always “`suggested_reaction`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypesuggestedreaction)
    #[serde(rename = "type")]
    pub kind: String,
    /// Type of the reaction
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypesuggestedreaction)
    pub reaction_type: crate::ReactionType,
    /// _Optional_. Pass _True_ if the reaction area has a dark background
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypesuggestedreaction)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_dark: Option<bool>,
    /// _Optional_. Pass _True_ if the reaction area corner is flipped
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypesuggestedreaction)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_flipped: Option<bool>,
}
impl StoryAreaTypeSuggestedReaction {
    /// Describes a story area pointing to a suggested reaction. Currently, a story can have up to 5 suggested reaction areas.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypesuggestedreaction)
    #[must_use]
    pub fn new(reaction_type: impl Into<crate::ReactionType>) -> Self {
        Self {
            kind: ("suggested_reaction").into(),
            reaction_type: reaction_type.into(),
            is_dark: None,
            is_flipped: None,
        }
    }
    /// Type of the reaction
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypesuggestedreaction)
    #[must_use]
    pub fn reaction_type(mut self, value: impl Into<crate::ReactionType>) -> Self {
        self.reaction_type = value.into();
        self
    }
    /// _Optional_. Pass _True_ if the reaction area has a dark background
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypesuggestedreaction)
    #[must_use]
    pub fn is_dark(mut self, value: impl Into<bool>) -> Self {
        self.is_dark = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the reaction area corner is flipped
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypesuggestedreaction)
    #[must_use]
    pub fn is_flipped(mut self, value: impl Into<bool>) -> Self {
        self.is_flipped = Some(value.into());
        self
    }
}
/// Describes a story area pointing to a unique gift. Currently, a story can have at most 1 unique gift area.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeuniquegift)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct StoryAreaTypeUniqueGift {
    /// Type of the area, always “`unique_gift`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeuniquegift)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique name of the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeuniquegift)
    pub name: String,
}
impl StoryAreaTypeUniqueGift {
    /// Describes a story area pointing to a unique gift. Currently, a story can have at most 1 unique gift area.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeuniquegift)
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            kind: ("unique_gift").into(),
            name: name.into(),
        }
    }
    /// Unique name of the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeuniquegift)
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self
    }
}
/// Describes a story area containing weather information. Currently, a story can have up to 3 weather areas.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeweather)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct StoryAreaTypeWeather {
    /// Type of the area, always “weather”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeweather)
    #[serde(rename = "type")]
    pub kind: String,
    /// Temperature, in degrees Celsius
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeweather)
    pub temperature: f64,
    /// Emoji representing the weather
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeweather)
    pub emoji: String,
    /// A color of the area background in the ARGB format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeweather)
    pub background_color: i64,
}
impl StoryAreaTypeWeather {
    /// Describes a story area containing weather information. Currently, a story can have up to 3 weather areas.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeweather)
    #[must_use]
    pub fn new(
        temperature: impl Into<f64>,
        emoji: impl Into<String>,
        background_color: impl Into<i64>,
    ) -> Self {
        Self {
            kind: ("weather").into(),
            temperature: temperature.into(),
            emoji: emoji.into(),
            background_color: background_color.into(),
        }
    }
    /// Temperature, in degrees Celsius
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeweather)
    #[must_use]
    pub fn temperature(mut self, value: impl Into<f64>) -> Self {
        self.temperature = value.into();
        self
    }
    /// Emoji representing the weather
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeweather)
    #[must_use]
    pub fn emoji(mut self, value: impl Into<String>) -> Self {
        self.emoji = value.into();
        self
    }
    /// A color of the area background in the ARGB format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#storyareatypeweather)
    #[must_use]
    pub fn background_color(mut self, value: impl Into<i64>) -> Self {
        self.background_color = value.into();
        self
    }
}
/// Describes a service message about the failed approval of a suggested post. Currently, only caused by insufficient user funds at the time of approval.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostapprovalfailed)
#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct SuggestedPostApprovalFailed {
    /// _Optional_. Message containing the suggested post whose approval has failed. Note that the [Message](https://core.telegram.org/bots/api#message) object in this field will not contain the _`reply_to_message`_ field even if it itself is a reply.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostapprovalfailed)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "crate::Message::deserialize_optional_boxed")]
    pub suggested_post_message: Option<Box<crate::Message>>,
    /// Expected price of the post
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostapprovalfailed)
    pub price: crate::SuggestedPostPrice,
}
impl Clone for SuggestedPostApprovalFailed {
    fn clone(&self) -> Self {
        Self {
            suggested_post_message: self
                .suggested_post_message
                .as_deref()
                .map(crate::Message::clone_boxed),
            price: std::clone::Clone::clone(&self.price),
        }
    }
}
/// Describes a service message about the approval of a suggested post.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostapproved)
#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct SuggestedPostApproved {
    /// _Optional_. Message containing the suggested post. Note that the [Message](https://core.telegram.org/bots/api#message) object in this field will not contain the _`reply_to_message`_ field even if it itself is a reply.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostapproved)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "crate::Message::deserialize_optional_boxed")]
    pub suggested_post_message: Option<Box<crate::Message>>,
    /// _Optional_. Amount paid for the post
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostapproved)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<crate::SuggestedPostPrice>,
    /// Date when the post will be published
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostapproved)
    pub send_date: crate::UnixTime,
}
impl Clone for SuggestedPostApproved {
    fn clone(&self) -> Self {
        Self {
            suggested_post_message: self
                .suggested_post_message
                .as_deref()
                .map(crate::Message::clone_boxed),
            price: std::clone::Clone::clone(&self.price),
            send_date: self.send_date,
        }
    }
}
/// Describes a service message about the rejection of a suggested post.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostdeclined)
#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct SuggestedPostDeclined {
    /// _Optional_. Message containing the suggested post. Note that the [Message](https://core.telegram.org/bots/api#message) object in this field will not contain the _`reply_to_message`_ field even if it itself is a reply.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostdeclined)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "crate::Message::deserialize_optional_boxed")]
    pub suggested_post_message: Option<Box<crate::Message>>,
    /// _Optional_. Comment with which the post was declined
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostdeclined)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}
impl Clone for SuggestedPostDeclined {
    fn clone(&self) -> Self {
        Self {
            suggested_post_message: self
                .suggested_post_message
                .as_deref()
                .map(crate::Message::clone_boxed),
            comment: std::clone::Clone::clone(&self.comment),
        }
    }
}
/// Contains information about a suggested post.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostinfo)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct SuggestedPostInfo {
    /// State of the suggested post. Currently, it can be one of “pending”, “approved”, “declined”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostinfo)
    pub state: crate::SuggestedPostInfoState,
    /// _Optional_. Proposed price of the post. If the field is omitted, then the post is unpaid.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<crate::SuggestedPostPrice>,
    /// _Optional_. Proposed send date of the post. If the field is omitted, then the post can be published at any time within 30 days at the sole discretion of the user or administrator who approves it.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_date: Option<crate::UnixTime>,
}
/// State of the suggested post. Currently, it can be one of “pending”, “approved”, “declined”.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostinfo)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SuggestedPostInfoState {
    Approved,
    Declined,
    Pending,
    Unknown(String),
}
impl AsRef<str> for SuggestedPostInfoState {
    fn as_ref(&self) -> &str {
        match self {
            Self::Approved => "approved",
            Self::Declined => "declined",
            Self::Pending => "pending",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for SuggestedPostInfoState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for SuggestedPostInfoState {
    fn from(value: &str) -> Self {
        match value {
            "approved" => Self::Approved,
            "declined" => Self::Declined,
            "pending" => Self::Pending,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for SuggestedPostInfoState {
    fn from(value: String) -> Self {
        match value.as_str() {
            "approved" => Self::Approved,
            "declined" => Self::Declined,
            "pending" => Self::Pending,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for SuggestedPostInfoState {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for SuggestedPostInfoState {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for SuggestedPostInfoState {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// Describes a service message about a successful payment for a suggested post.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostpaid)
#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct SuggestedPostPaid {
    /// _Optional_. Message containing the suggested post. Note that the [Message](https://core.telegram.org/bots/api#message) object in this field will not contain the _`reply_to_message`_ field even if it itself is a reply.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostpaid)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "crate::Message::deserialize_optional_boxed")]
    pub suggested_post_message: Option<Box<crate::Message>>,
    /// Currency in which the payment was made. Currently, one of “XTR” for Telegram Stars or “TON” for TON grams.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostpaid)
    pub currency: crate::SuggestedPostPaidCurrency,
    /// _Optional_. The amount of the currency that was received by the channel in nanograms; for payments in TON grams only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostpaid)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    /// _Optional_. The amount of Telegram Stars that was received by the channel; for payments in Telegram Stars only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostpaid)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub star_amount: Option<crate::StarAmount>,
}
impl Clone for SuggestedPostPaid {
    fn clone(&self) -> Self {
        Self {
            suggested_post_message: self
                .suggested_post_message
                .as_deref()
                .map(crate::Message::clone_boxed),
            currency: std::clone::Clone::clone(&self.currency),
            amount: self.amount,
            star_amount: std::clone::Clone::clone(&self.star_amount),
        }
    }
}
/// Currency in which the payment was made. Currently, one of “XTR” for Telegram Stars or “TON” for TON grams.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostpaid)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SuggestedPostPaidCurrency {
    Ton,
    Xtr,
    Unknown(String),
}
impl AsRef<str> for SuggestedPostPaidCurrency {
    fn as_ref(&self) -> &str {
        match self {
            Self::Ton => "TON",
            Self::Xtr => "XTR",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for SuggestedPostPaidCurrency {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for SuggestedPostPaidCurrency {
    fn from(value: &str) -> Self {
        match value {
            "TON" => Self::Ton,
            "XTR" => Self::Xtr,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for SuggestedPostPaidCurrency {
    fn from(value: String) -> Self {
        match value.as_str() {
            "TON" => Self::Ton,
            "XTR" => Self::Xtr,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for SuggestedPostPaidCurrency {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for SuggestedPostPaidCurrency {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for SuggestedPostPaidCurrency {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// Contains parameters of a post that is being suggested by the bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostparameters)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct SuggestedPostParameters {
    /// _Optional_. Proposed price for the post. If the field is omitted, then the post is unpaid.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<crate::SuggestedPostPrice>,
    /// _Optional_. Proposed send date of the post. If specified, then the date must be between 300 seconds and 2678400 seconds (30 days) in the future. If the field is omitted, then the post can be published at any time within 30 days at the sole discretion of the user who approves it.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostparameters)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_date: Option<crate::UnixTime>,
}
impl SuggestedPostParameters {
    /// Contains parameters of a post that is being suggested by the bot.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostparameters)
    #[must_use]
    pub fn new() -> Self {
        Self {
            price: None,
            send_date: None,
        }
    }
    /// _Optional_. Proposed price for the post. If the field is omitted, then the post is unpaid.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostparameters)
    #[must_use]
    pub fn price(mut self, value: impl Into<crate::SuggestedPostPrice>) -> Self {
        self.price = Some(value.into());
        self
    }
    /// _Optional_. Proposed send date of the post. If specified, then the date must be between 300 seconds and 2678400 seconds (30 days) in the future. If the field is omitted, then the post can be published at any time within 30 days at the sole discretion of the user who approves it.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostparameters)
    #[must_use]
    pub fn send_date(mut self, value: impl Into<crate::UnixTime>) -> Self {
        self.send_date = Some(value.into());
        self
    }
}
impl Default for SuggestedPostParameters {
    fn default() -> Self {
        Self::new()
    }
}
/// Describes the price of a suggested post.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostprice)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct SuggestedPostPrice {
    /// Currency in which the post will be paid. Currently, must be one of “XTR” for Telegram Stars or “TON” for TON grams.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostprice)
    pub currency: crate::SuggestedPostPaidCurrency,
    /// The amount of the currency that will be paid for the post in the _smallest units_ of the currency, i.e. Telegram Stars or nanograms. Currently, price in Telegram Stars must be between 5 and 100000, and price in nanograms must be between 10000000 and 10000000000000.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostprice)
    pub amount: i64,
}
impl SuggestedPostPrice {
    /// Describes the price of a suggested post.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostprice)
    #[must_use]
    pub fn new(
        currency: impl Into<crate::SuggestedPostPaidCurrency>,
        amount: impl Into<i64>,
    ) -> Self {
        Self {
            currency: currency.into(),
            amount: amount.into(),
        }
    }
    /// Currency in which the post will be paid. Currently, must be one of “XTR” for Telegram Stars or “TON” for TON grams.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostprice)
    #[must_use]
    pub fn currency(mut self, value: impl Into<crate::SuggestedPostPaidCurrency>) -> Self {
        self.currency = value.into();
        self
    }
    /// The amount of the currency that will be paid for the post in the _smallest units_ of the currency, i.e. Telegram Stars or nanograms. Currently, price in Telegram Stars must be between 5 and 100000, and price in nanograms must be between 10000000 and 10000000000000.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostprice)
    #[must_use]
    pub fn amount(mut self, value: impl Into<i64>) -> Self {
        self.amount = value.into();
        self
    }
}
/// Describes a service message about a payment refund for a suggested post.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostrefunded)
#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct SuggestedPostRefunded {
    /// _Optional_. Message containing the suggested post. Note that the [Message](https://core.telegram.org/bots/api#message) object in this field will not contain the _`reply_to_message`_ field even if it itself is a reply.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostrefunded)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "crate::Message::deserialize_optional_boxed")]
    pub suggested_post_message: Option<Box<crate::Message>>,
    /// Reason for the refund. Currently, one of “`post_deleted`” if the post was deleted within 24 hours of being posted or removed from scheduled messages without being posted, or “`payment_refunded`” if the payer refunded their payment.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostrefunded)
    pub reason: crate::SuggestedPostRefundedReason,
}
impl Clone for SuggestedPostRefunded {
    fn clone(&self) -> Self {
        Self {
            suggested_post_message: self
                .suggested_post_message
                .as_deref()
                .map(crate::Message::clone_boxed),
            reason: std::clone::Clone::clone(&self.reason),
        }
    }
}
/// Reason for the refund. Currently, one of “`post_deleted`” if the post was deleted within 24 hours of being posted or removed from scheduled messages without being posted, or “`payment_refunded`” if the payer refunded their payment.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#suggestedpostrefunded)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SuggestedPostRefundedReason {
    PaymentRefunded,
    PostDeleted,
    Unknown(String),
}
impl AsRef<str> for SuggestedPostRefundedReason {
    fn as_ref(&self) -> &str {
        match self {
            Self::PaymentRefunded => "payment_refunded",
            Self::PostDeleted => "post_deleted",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for SuggestedPostRefundedReason {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for SuggestedPostRefundedReason {
    fn from(value: &str) -> Self {
        match value {
            "payment_refunded" => Self::PaymentRefunded,
            "post_deleted" => Self::PostDeleted,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for SuggestedPostRefundedReason {
    fn from(value: String) -> Self {
        match value.as_str() {
            "payment_refunded" => Self::PaymentRefunded,
            "post_deleted" => Self::PostDeleted,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for SuggestedPostRefundedReason {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for SuggestedPostRefundedReason {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for SuggestedPostRefundedReason {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// This object represents an inline button that switches the current user to inline mode in a chosen chat, with an optional default inline query.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#switchinlinequerychosenchat)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct SwitchInlineQueryChosenChat {
    /// _Optional_. The default inline query to be inserted in the input field. If left empty, only the bot's username will be inserted.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#switchinlinequerychosenchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// _Optional_. _True_, if private chats with users can be chosen
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#switchinlinequerychosenchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_user_chats: Option<bool>,
    /// _Optional_. _True_, if private chats with bots can be chosen
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#switchinlinequerychosenchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_bot_chats: Option<bool>,
    /// _Optional_. _True_, if group and supergroup chats can be chosen
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#switchinlinequerychosenchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_group_chats: Option<bool>,
    /// _Optional_. _True_, if channel chats can be chosen
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#switchinlinequerychosenchat)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_channel_chats: Option<bool>,
}
impl SwitchInlineQueryChosenChat {
    /// This object represents an inline button that switches the current user to inline mode in a chosen chat, with an optional default inline query.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#switchinlinequerychosenchat)
    #[must_use]
    pub fn new() -> Self {
        Self {
            query: None,
            allow_user_chats: None,
            allow_bot_chats: None,
            allow_group_chats: None,
            allow_channel_chats: None,
        }
    }
    /// _Optional_. The default inline query to be inserted in the input field. If left empty, only the bot's username will be inserted.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#switchinlinequerychosenchat)
    #[must_use]
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }
    /// _Optional_. _True_, if private chats with users can be chosen
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#switchinlinequerychosenchat)
    #[must_use]
    pub fn allow_user_chats(mut self, value: impl Into<bool>) -> Self {
        self.allow_user_chats = Some(value.into());
        self
    }
    /// _Optional_. _True_, if private chats with bots can be chosen
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#switchinlinequerychosenchat)
    #[must_use]
    pub fn allow_bot_chats(mut self, value: impl Into<bool>) -> Self {
        self.allow_bot_chats = Some(value.into());
        self
    }
    /// _Optional_. _True_, if group and supergroup chats can be chosen
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#switchinlinequerychosenchat)
    #[must_use]
    pub fn allow_group_chats(mut self, value: impl Into<bool>) -> Self {
        self.allow_group_chats = Some(value.into());
        self
    }
    /// _Optional_. _True_, if channel chats can be chosen
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#switchinlinequerychosenchat)
    #[must_use]
    pub fn allow_channel_chats(mut self, value: impl Into<bool>) -> Self {
        self.allow_channel_chats = Some(value.into());
        self
    }
}
impl Default for SwitchInlineQueryChosenChat {
    fn default() -> Self {
        Self::new()
    }
}
/// This object contains information about the quoted part of a message that is replied to by the given message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#textquote)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct TextQuote {
    /// Text of the quoted part of a message that is replied to by the given message; may be empty if the quote was chosen from a rich message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#textquote)
    pub text: String,
    /// _Optional_. Special entities that appear in the quote. Currently, only _bold_, _italic_, _underline_, _strikethrough_, _spoiler_, _`custom_emoji`_, and _`date_time`_ entities are kept in quotes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#textquote)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entities: Vec<crate::MessageEntity>,
    /// _Optional_. Rich text of the quote if it was chosen from a [rich message](https://core.telegram.org/bots/api#richmessage). May contain only plain text, [RichTextBold](https://core.telegram.org/bots/api#richtextbold), [RichTextItalic](https://core.telegram.org/bots/api#richtextitalic), [RichTextUnderline](https://core.telegram.org/bots/api#richtextunderline), [RichTextStrikethrough](https://core.telegram.org/bots/api#richtextstrikethrough), [RichTextSpoiler](https://core.telegram.org/bots/api#richtextspoiler), [RichTextSubscript](https://core.telegram.org/bots/api#richtextsubscript), [RichTextSuperscript](https://core.telegram.org/bots/api#richtextsuperscript), [RichTextDateTime](https://core.telegram.org/bots/api#richtextdatetime), [RichTextCustomEmoji](https://core.telegram.org/bots/api#richtextcustomemoji), [RichTextMathematicalExpression](https://core.telegram.org/bots/api#richtextmathematicalexpression), and arrays of them.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#textquote)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rich_texts: Vec<crate::RichText>,
    /// Approximate quote position in the original message in UTF-16 code units as specified by the sender. For quotes from rich messages, it is the position in the text formed by joining plain texts of all quotable texts of the message, separated by line feeds.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#textquote)
    pub position: i64,
    /// _Optional_. _True_, if the quote was chosen manually by the message sender. Otherwise, the quote was added automatically by the server.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#textquote)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_manual: bool,
}
/// This object represents an NFT in the TON blockchain.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#tonnft)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct TonNft {
    /// Address of the NFT
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonnft)
    pub address: String,
    /// _Optional_. Address of the collection to which the NFT belongs; omitted if unknown
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonnft)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection_address: Option<String>,
    /// Index of the NFT among all `NFTs` from the collection as a decimal number
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonnft)
    pub index: String,
    /// Name of the NFT
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonnft)
    pub name: String,
    /// Description of the NFT
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonnft)
    pub description: String,
    /// _Optional_. Attributes of the NFT
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonnft)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attributes: Vec<crate::TonNftAttribute>,
    /// _Optional_. The unique gift corresponding to the NFT
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonnft)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<crate::UniqueGift>,
}
/// This object represents an attribute of an NFT in the TON blockchain.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#tonnftattribute)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct TonNftAttribute {
    /// Trait type of the attribute
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonnftattribute)
    pub trait_type: String,
    /// Value of the attribute
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonnftattribute)
    pub value: String,
}
/// This object describes a TON wallet card, which is shown on the profile page of a user to everyone.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#tonwalletcard)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct TonWalletCard {
    /// Address of the wallet
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonwalletcard)
    pub address: String,
    /// Balance of the wallet, in the _smallest units_ of the cryptocurrency, as a decimal number
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonwalletcard)
    pub amount: String,
    /// Stickers placed on the card
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonwalletcard)
    #[serde(default)]
    pub stickers: Vec<crate::TonWalletCardSticker>,
    /// _Optional_. Address of the NFT of one of the stickers, whose colors must be used for the card background; omitted if the default background must be used
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonwalletcard)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_nft_address: Option<String>,
}
/// This object describes a sticker on a TON wallet card.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#tonwalletcardsticker)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct TonWalletCardSticker {
    /// Position of the sticker on the card
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonwalletcardsticker)
    pub position: crate::AreaPosition,
    /// The NFT shown as the sticker
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonwalletcardsticker)
    pub nft: crate::TonNft,
}
/// Describes a service message about a transfer with a TON wallet.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#tonwallettransfer)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct TonWalletTransfer {
    /// Unique identifier of the transaction; may be empty if the transfer hasn't been sent yet
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonwallettransfer)
    pub transaction_id: String,
    /// Address of the transfer peer in the TON blockchain
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonwallettransfer)
    pub peer_address: String,
    /// The amount of transferred cryptocurrency, in the _smallest units_ of the cryptocurrency, as a decimal number; negative for outgoing transfers
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonwallettransfer)
    pub amount: String,
    /// _Optional_. Comment added to the transfer; omitted if the comment is encrypted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#tonwallettransfer)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}
/// This object describes a unique gift that was upgraded from a regular gift.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegift)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct UniqueGift {
    /// Identifier of the regular gift from which the gift was upgraded
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegift)
    pub gift_id: String,
    /// Human-readable name of the regular gift from which this unique gift was upgraded
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegift)
    pub base_name: String,
    /// Unique name of the gift. This name can be used in `https://t.me/nft/...` links and story areas.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegift)
    pub name: String,
    /// Unique number of the upgraded gift among gifts upgraded from the same regular gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegift)
    pub number: i64,
    /// Model of the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegift)
    pub model: crate::UniqueGiftModel,
    /// Symbol of the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegift)
    pub symbol: crate::UniqueGiftSymbol,
    /// Backdrop of the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegift)
    pub backdrop: crate::UniqueGiftBackdrop,
    /// _Optional_. _True_, if the original regular gift was exclusively purchasable by Telegram Premium subscribers
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegift)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_premium: bool,
    /// _Optional_. _True_, if the gift was used to craft another gift and isn't available anymore
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegift)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_burned: bool,
    /// _Optional_. _True_, if the gift is assigned from the TON blockchain and can't be resold or transferred in Telegram
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegift)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_from_blockchain: bool,
    /// _Optional_. The color scheme that can be used by the gift's owner for the chat's name, replies to messages and link previews; for business account gifts and gifts that are currently on sale only
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegift)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colors: Option<crate::UniqueGiftColors>,
    /// _Optional_. Information about the chat that published the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegift)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher_chat: Option<crate::Chat>,
}
/// This object describes the backdrop of a unique gift.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftbackdrop)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct UniqueGiftBackdrop {
    /// Name of the backdrop
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftbackdrop)
    pub name: String,
    /// Colors of the backdrop
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftbackdrop)
    pub colors: crate::UniqueGiftBackdropColors,
    /// The number of unique gifts that receive this backdrop for every 1000 gifts upgraded
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftbackdrop)
    pub rarity_per_mille: i64,
}
/// This object describes the colors of the backdrop of a unique gift.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftbackdropcolors)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct UniqueGiftBackdropColors {
    /// The color in the center of the backdrop in RGB format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftbackdropcolors)
    pub center_color: i64,
    /// The color on the edges of the backdrop in RGB format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftbackdropcolors)
    pub edge_color: i64,
    /// The color to be applied to the symbol in RGB format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftbackdropcolors)
    pub symbol_color: i64,
    /// The color for the text on the backdrop in RGB format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftbackdropcolors)
    pub text_color: i64,
}
/// This object contains information about the color scheme for a user's name, message replies and link previews based on a unique gift.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftcolors)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct UniqueGiftColors {
    /// Custom emoji identifier of the unique gift's model
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftcolors)
    pub model_custom_emoji_id: String,
    /// Custom emoji identifier of the unique gift's symbol
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftcolors)
    pub symbol_custom_emoji_id: String,
    /// Main color used in light themes; RGB format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftcolors)
    pub light_theme_main_color: i64,
    /// List of 1-3 additional colors used in light themes; RGB format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftcolors)
    #[serde(default)]
    pub light_theme_other_colors: Vec<i64>,
    /// Main color used in dark themes; RGB format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftcolors)
    pub dark_theme_main_color: i64,
    /// List of 1-3 additional colors used in dark themes; RGB format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftcolors)
    #[serde(default)]
    pub dark_theme_other_colors: Vec<i64>,
}
/// Describes a service message about a unique gift that was sent or received.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftinfo)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct UniqueGiftInfo {
    /// Information about the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftinfo)
    pub gift: crate::UniqueGift,
    /// Origin of the gift. Currently, either “upgrade” for gifts upgraded from regular gifts, “transfer” for gifts transferred from other users or channels, “resale” for gifts bought from other users, “`gifted_upgrade`” for upgrades purchased after the gift was sent, or “offer” for gifts bought or sold through gift purchase offers.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftinfo)
    pub origin: crate::UniqueGiftInfoOrigin,
    /// _Optional_. Text of the message that was added to the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// _Optional_. Special entities that appear in the text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftinfo)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entities: Vec<crate::MessageEntity>,
    /// _Optional_. _True_, if the sender and gift text are shown only to the gift receiver; otherwise, everyone will be able to see them
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftinfo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_private: bool,
    /// _Optional_. For gifts bought from other users, the currency in which the payment for the gift was done. Currently, one of “XTR” for Telegram Stars or “TON” for TON grams.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_resale_currency: Option<crate::SuggestedPostPaidCurrency>,
    /// _Optional_. For gifts bought from other users, the price paid for the gift in either Telegram Stars or nanograms
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_resale_amount: Option<i64>,
    /// _Optional_. Unique identifier of the received gift for the bot; only present for gifts received on behalf of business accounts
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_gift_id: Option<String>,
    /// _Optional_. Number of Telegram Stars that must be paid to transfer the gift; omitted if the bot cannot transfer the gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transfer_star_count: Option<i64>,
    /// _Optional_. Point in time (Unix timestamp) when the gift can be transferred. If it is in the past, then the gift can be transferred now.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftinfo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_transfer_date: Option<crate::UnixTime>,
}
/// Origin of the gift. Currently, either “upgrade” for gifts upgraded from regular gifts, “transfer” for gifts transferred from other users or channels, “resale” for gifts bought from other users, “`gifted_upgrade`” for upgrades purchased after the gift was sent, or “offer” for gifts bought or sold through gift purchase offers.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftinfo)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UniqueGiftInfoOrigin {
    GiftedUpgrade,
    Offer,
    Resale,
    Transfer,
    Upgrade,
    Unknown(String),
}
impl AsRef<str> for UniqueGiftInfoOrigin {
    fn as_ref(&self) -> &str {
        match self {
            Self::GiftedUpgrade => "gifted_upgrade",
            Self::Offer => "offer",
            Self::Resale => "resale",
            Self::Transfer => "transfer",
            Self::Upgrade => "upgrade",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for UniqueGiftInfoOrigin {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for UniqueGiftInfoOrigin {
    fn from(value: &str) -> Self {
        match value {
            "gifted_upgrade" => Self::GiftedUpgrade,
            "offer" => Self::Offer,
            "resale" => Self::Resale,
            "transfer" => Self::Transfer,
            "upgrade" => Self::Upgrade,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for UniqueGiftInfoOrigin {
    fn from(value: String) -> Self {
        match value.as_str() {
            "gifted_upgrade" => Self::GiftedUpgrade,
            "offer" => Self::Offer,
            "resale" => Self::Resale,
            "transfer" => Self::Transfer,
            "upgrade" => Self::Upgrade,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for UniqueGiftInfoOrigin {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for UniqueGiftInfoOrigin {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for UniqueGiftInfoOrigin {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// This object describes the model of a unique gift.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftmodel)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct UniqueGiftModel {
    /// Name of the model
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftmodel)
    pub name: String,
    /// The sticker that represents the unique gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftmodel)
    pub sticker: crate::Sticker,
    /// The number of unique gifts that receive this model for every 1000 gift upgrades. Always 0 for crafted gifts.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftmodel)
    pub rarity_per_mille: i64,
    /// _Optional_. Rarity of the model if it is a crafted model. Currently, can be “uncommon”, “rare”, “epic”, or “legendary”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftmodel)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rarity: Option<crate::UniqueGiftModelRarity>,
}
/// _Optional_. Rarity of the model if it is a crafted model. Currently, can be “uncommon”, “rare”, “epic”, or “legendary”.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftmodel)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UniqueGiftModelRarity {
    Epic,
    Legendary,
    Rare,
    Uncommon,
    Unknown(String),
}
impl AsRef<str> for UniqueGiftModelRarity {
    fn as_ref(&self) -> &str {
        match self {
            Self::Epic => "epic",
            Self::Legendary => "legendary",
            Self::Rare => "rare",
            Self::Uncommon => "uncommon",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for UniqueGiftModelRarity {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for UniqueGiftModelRarity {
    fn from(value: &str) -> Self {
        match value {
            "epic" => Self::Epic,
            "legendary" => Self::Legendary,
            "rare" => Self::Rare,
            "uncommon" => Self::Uncommon,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for UniqueGiftModelRarity {
    fn from(value: String) -> Self {
        match value.as_str() {
            "epic" => Self::Epic,
            "legendary" => Self::Legendary,
            "rare" => Self::Rare,
            "uncommon" => Self::Uncommon,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for UniqueGiftModelRarity {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for UniqueGiftModelRarity {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for UniqueGiftModelRarity {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// This object describes the symbol shown on the pattern of a unique gift.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftsymbol)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct UniqueGiftSymbol {
    /// Name of the symbol
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftsymbol)
    pub name: String,
    /// The sticker that represents the unique gift
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftsymbol)
    pub sticker: crate::Sticker,
    /// The number of unique gifts that receive this symbol for every 1000 gifts upgraded
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uniquegiftsymbol)
    pub rarity_per_mille: i64,
}
/// This object represents a Telegram user or bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#user)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct User {
    /// Unique identifier for this user or bot. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    pub id: crate::UserId,
    /// _True_, if this user is a bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    pub is_bot: bool,
    /// User's or bot's first name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    pub first_name: String,
    /// _Optional_. User's or bot's last name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// _Optional_. User's or bot's username
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// _Optional_. [IETF language tag](https://en.wikipedia.org/wiki/IETF_language_tag) of the user's language
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
    /// _Optional_. _True_, if this user is a Telegram Premium user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_premium: bool,
    /// _Optional_. _True_, if this user added the bot to the attachment menu
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub added_to_attachment_menu: bool,
    /// _Optional_. If non-empty, the list of all [active usernames](https://telegram.org/blog/topics-in-groups-collectible-usernames#collectible-usernames) of the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub active_usernames: Vec<String>,
    /// _True_, if the bot can be added to groups
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_join_groups: Option<bool>,
    /// _True_, if [privacy mode](https://core.telegram.org/bots/features#privacy-mode) is disabled for the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_read_all_group_messages: Option<bool>,
    /// _True_, if the bot supports guest queries from chats it is not a member of
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_guest_queries: Option<bool>,
    /// _True_, if the bot supports inline queries
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_inline_queries: Option<bool>,
    /// _Optional_. Placeholder for inline queries, which is shown in the input field after the bot's username; omitted if the default placeholder is used
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_query_placeholder: Option<String>,
    /// _True_, if the bot requests the location of the user with every inline query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_inline_query_location: Option<bool>,
    /// _True_, if the bot can be connected to a user account to manage it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_connect_to_business: Option<bool>,
    /// _True_, if the bot has a main Web App
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_main_web_app: Option<bool>,
    /// _True_, if the bot has forum topic mode enabled in private chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_topics_enabled: Option<bool>,
    /// _True_, if the bot allows users to create and delete topics in private chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allows_users_to_create_topics: Option<bool>,
    /// _True_, if topics in private chats with the bot are shown in a sidebar
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_topic_sidebar: Option<bool>,
    /// _True_, if other bots can be created to be controlled by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_manage_bots: Option<bool>,
    /// _True_, if the bot supports join request queries and can be assigned to process them
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supports_join_request_queries: Option<bool>,
}
impl User {
    /// This object represents a Telegram user or bot.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn new(
        id: impl Into<crate::UserId>,
        is_bot: impl Into<bool>,
        first_name: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            is_bot: is_bot.into(),
            first_name: first_name.into(),
            last_name: None,
            username: None,
            language_code: None,
            is_premium: false,
            added_to_attachment_menu: false,
            active_usernames: Vec::new(),
            can_join_groups: None,
            can_read_all_group_messages: None,
            supports_guest_queries: None,
            supports_inline_queries: None,
            inline_query_placeholder: None,
            needs_inline_query_location: None,
            can_connect_to_business: None,
            has_main_web_app: None,
            has_topics_enabled: None,
            allows_users_to_create_topics: None,
            has_topic_sidebar: None,
            can_manage_bots: None,
            supports_join_request_queries: None,
        }
    }
    /// Unique identifier for this user or bot. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision float type is safe for storing this identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn id(mut self, value: impl Into<crate::UserId>) -> Self {
        self.id = value.into();
        self
    }
    /// _True_, if this user is a bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn is_bot(mut self, value: impl Into<bool>) -> Self {
        self.is_bot = value.into();
        self
    }
    /// User's or bot's first name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = value.into();
        self
    }
    /// _Optional_. User's or bot's last name
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }
    /// _Optional_. User's or bot's username
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }
    /// _Optional_. [IETF language tag](https://en.wikipedia.org/wiki/IETF_language_tag) of the user's language
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
    /// _Optional_. _True_, if this user is a Telegram Premium user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn is_premium(mut self, value: impl Into<bool>) -> Self {
        self.is_premium = value.into();
        self
    }
    /// _Optional_. _True_, if this user added the bot to the attachment menu
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn added_to_attachment_menu(mut self, value: impl Into<bool>) -> Self {
        self.added_to_attachment_menu = value.into();
        self
    }
    /// _Optional_. If non-empty, the list of all [active usernames](https://telegram.org/blog/topics-in-groups-collectible-usernames#collectible-usernames) of the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn active_usernames(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.active_usernames = value.into_iter().map(Into::into).collect();
        self
    }
    /// _True_, if the bot can be added to groups
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn can_join_groups(mut self, value: impl Into<bool>) -> Self {
        self.can_join_groups = Some(value.into());
        self
    }
    /// _True_, if [privacy mode](https://core.telegram.org/bots/features#privacy-mode) is disabled for the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn can_read_all_group_messages(mut self, value: impl Into<bool>) -> Self {
        self.can_read_all_group_messages = Some(value.into());
        self
    }
    /// _True_, if the bot supports guest queries from chats it is not a member of
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn supports_guest_queries(mut self, value: impl Into<bool>) -> Self {
        self.supports_guest_queries = Some(value.into());
        self
    }
    /// _True_, if the bot supports inline queries
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn supports_inline_queries(mut self, value: impl Into<bool>) -> Self {
        self.supports_inline_queries = Some(value.into());
        self
    }
    /// _Optional_. Placeholder for inline queries, which is shown in the input field after the bot's username; omitted if the default placeholder is used
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn inline_query_placeholder(mut self, value: impl Into<String>) -> Self {
        self.inline_query_placeholder = Some(value.into());
        self
    }
    /// _True_, if the bot requests the location of the user with every inline query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn needs_inline_query_location(mut self, value: impl Into<bool>) -> Self {
        self.needs_inline_query_location = Some(value.into());
        self
    }
    /// _True_, if the bot can be connected to a user account to manage it
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn can_connect_to_business(mut self, value: impl Into<bool>) -> Self {
        self.can_connect_to_business = Some(value.into());
        self
    }
    /// _True_, if the bot has a main Web App
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn has_main_web_app(mut self, value: impl Into<bool>) -> Self {
        self.has_main_web_app = Some(value.into());
        self
    }
    /// _True_, if the bot has forum topic mode enabled in private chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn has_topics_enabled(mut self, value: impl Into<bool>) -> Self {
        self.has_topics_enabled = Some(value.into());
        self
    }
    /// _True_, if the bot allows users to create and delete topics in private chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn allows_users_to_create_topics(mut self, value: impl Into<bool>) -> Self {
        self.allows_users_to_create_topics = Some(value.into());
        self
    }
    /// _True_, if topics in private chats with the bot are shown in a sidebar
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn has_topic_sidebar(mut self, value: impl Into<bool>) -> Self {
        self.has_topic_sidebar = Some(value.into());
        self
    }
    /// _True_, if other bots can be created to be controlled by the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn can_manage_bots(mut self, value: impl Into<bool>) -> Self {
        self.can_manage_bots = Some(value.into());
        self
    }
    /// _True_, if the bot supports join request queries and can be assigned to process them
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#user)
    #[must_use]
    pub fn supports_join_request_queries(mut self, value: impl Into<bool>) -> Self {
        self.supports_join_request_queries = Some(value.into());
        self
    }
}
/// This object represents a list of boosts added to a chat by a user.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#userchatboosts)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct UserChatBoosts {
    /// The list of boosts added to the chat by the user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#userchatboosts)
    #[serde(default)]
    pub boosts: Vec<crate::ChatBoost>,
}
/// This object represents the audios displayed on a user's profile.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#userprofileaudios)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct UserProfileAudios {
    /// Total number of profile audios for the target user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#userprofileaudios)
    pub total_count: i64,
    /// Requested profile audios
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#userprofileaudios)
    #[serde(default)]
    pub audios: Vec<crate::Audio>,
}
/// This object represents a user's profile pictures.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#userprofilephotos)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct UserProfilePhotos {
    /// Total number of profile pictures the target user has
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#userprofilephotos)
    pub total_count: i64,
    /// Requested profile pictures (in up to 4 sizes each)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#userprofilephotos)
    #[serde(default)]
    pub photos: Vec<Vec<crate::PhotoSize>>,
}
/// This object describes the rating of a user based on their Telegram Star spending.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#userrating)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct UserRating {
    /// Current level of the user, indicating their reliability when purchasing digital goods and services. A higher level suggests a more trustworthy customer; a negative level is likely a reason for concern.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#userrating)
    pub level: i64,
    /// Numerical value of the user's rating; the higher the rating, the better
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#userrating)
    pub rating: i64,
    /// The rating value required to get the current level
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#userrating)
    pub current_level_rating: i64,
    /// _Optional_. The rating value required to get to the next level; omitted if the maximum level was reached
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#userrating)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_level_rating: Option<i64>,
}
/// This object contains information about the users whose identifiers were shared with the bot using a [KeyboardButtonRequestUsers](https://core.telegram.org/bots/api#keyboardbuttonrequestusers) button.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#usersshared)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct UsersShared {
    /// Identifier of the request
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#usersshared)
    pub request_id: i64,
    /// Information about users shared with the bot
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#usersshared)
    #[serde(default)]
    pub users: Vec<crate::SharedUser>,
}
/// This object represents a venue.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#venue)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Venue {
    /// Venue location. Can't be a live location.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#venue)
    pub location: crate::Location,
    /// Name of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#venue)
    pub title: String,
    /// Address of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#venue)
    pub address: String,
    /// _Optional_. Foursquare identifier of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#venue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_id: Option<String>,
    /// _Optional_. Foursquare type of the venue. (For example, “`arts_entertainment`/default”, “`arts_entertainment`/aquarium” or “food/icecream”.)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#venue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foursquare_type: Option<String>,
    /// _Optional_. Google Places identifier of the venue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#venue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_id: Option<String>,
    /// _Optional_. Google Places type of the venue. (See [supported types](https://developers.google.com/places/web-service/supported_types).)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#venue)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_place_type: Option<String>,
}
/// This object represents a video file.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#video)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Video {
    /// Identifier for this file, which can be used to download or reuse the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#video)
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots. Can't be used to download or reuse the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#video)
    pub file_unique_id: String,
    /// Video width as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#video)
    pub width: i64,
    /// Video height as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#video)
    pub height: i64,
    /// Duration of the video in seconds as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#video)
    pub duration: i64,
    /// _Optional_. Video thumbnail
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#video)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::PhotoSize>,
    /// _Optional_. Available sizes of the cover of the video in the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#video)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cover: Vec<crate::PhotoSize>,
    /// _Optional_. Timestamp in seconds from which the video will play in the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#video)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_timestamp: Option<i64>,
    /// _Optional_. List of available qualities of the video
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#video)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub qualities: Vec<crate::VideoQuality>,
    /// _Optional_. Original filename as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#video)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// _Optional_. MIME type of the file as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#video)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// _Optional_. File size in bytes. It can be bigger than 2^31 and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this value.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#video)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}
/// This object represents a service message about a video chat ended in the chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#videochatended)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct VideoChatEnded {
    /// Video chat duration in seconds
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#videochatended)
    pub duration: i64,
}
/// This object represents a service message about new members invited to a video chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#videochatparticipantsinvited)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct VideoChatParticipantsInvited {
    /// New members that were invited to the video chat
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#videochatparticipantsinvited)
    #[serde(default)]
    pub users: Vec<crate::User>,
}
/// This object represents a service message about a video chat scheduled in the chat.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#videochatscheduled)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct VideoChatScheduled {
    /// Point in time (Unix timestamp) when the video chat is supposed to be started by a chat administrator
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#videochatscheduled)
    pub start_date: crate::UnixTime,
}
/// This object represents a service message about a video chat started in the chat. Currently holds no information.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#videochatstarted)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct VideoChatStarted {}
/// This object represents a [video message](https://telegram.org/blog/video-messages-and-telescope).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#videonote)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct VideoNote {
    /// Identifier for this file, which can be used to download or reuse the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#videonote)
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots. Can't be used to download or reuse the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#videonote)
    pub file_unique_id: String,
    /// Video width and height (diameter of the video message) as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#videonote)
    pub length: i64,
    /// Duration of the video in seconds as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#videonote)
    pub duration: i64,
    /// _Optional_. Video thumbnail
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#videonote)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<crate::PhotoSize>,
    /// _Optional_. File size in bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#videonote)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}
/// This object represents a video file of a specific quality.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#videoquality)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct VideoQuality {
    /// Identifier for this file, which can be used to download or reuse the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#videoquality)
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots. Can't be used to download or reuse the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#videoquality)
    pub file_unique_id: String,
    /// Video width
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#videoquality)
    pub width: i64,
    /// Video height
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#videoquality)
    pub height: i64,
    /// Codec that was used to encode the video, for example, “h264”, “h265”, or “av01”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#videoquality)
    pub codec: String,
    /// _Optional_. File size in bytes. It can be bigger than 2^31 and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this value.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#videoquality)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}
/// This object represents a voice note.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#voice)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Voice {
    /// Identifier for this file, which can be used to download or reuse the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#voice)
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots. Can't be used to download or reuse the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#voice)
    pub file_unique_id: String,
    /// Duration of the audio in seconds as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#voice)
    pub duration: i64,
    /// _Optional_. MIME type of the file as defined by the sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#voice)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// _Optional_. File size in bytes. It can be bigger than 2^31 and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this value.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#voice)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}
/// Describes data sent from a [Web App](https://core.telegram.org/bots/webapps) to the bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#webappdata)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct WebAppData {
    /// The data. Be aware that a bad client can send arbitrary data in this field.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#webappdata)
    pub data: String,
    /// Text of the _`web_app`_ keyboard button from which the Web App was opened. Be aware that a bad client can send arbitrary data in this field.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#webappdata)
    pub button_text: String,
}
/// Describes a [Web App](https://core.telegram.org/bots/webapps).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#webappinfo)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct WebAppInfo {
    /// An HTTPS URL of a Web App to be opened with additional data as specified in [Initializing Web Apps](https://core.telegram.org/bots/webapps#initializing-mini-apps)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#webappinfo)
    pub url: String,
}
impl WebAppInfo {
    /// Describes a [Web App](https://core.telegram.org/bots/webapps).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#webappinfo)
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into() }
    }
    /// An HTTPS URL of a Web App to be opened with additional data as specified in [Initializing Web Apps](https://core.telegram.org/bots/webapps#initializing-mini-apps)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#webappinfo)
    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = value.into();
        self
    }
}
/// This object describes an [HTML widget](https://core.telegram.org/bots/widgets).
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#widget)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Widget {
    /// _Optional_. Unique identifier of the shared widget, which can be used to send the widget again using the method [sendSharedWidget](https://core.telegram.org/bots/api#sendsharedwidget); omitted if the widget isn't shared
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widget)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// _Optional_. Width of the widget in logical pixels; omitted if the widget must occupy the whole width of the message bubble
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widget)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// _Optional_. Height of the widget in logical pixels; omitted if the height of the widget isn't fixed
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widget)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// HTML code of the widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widget)
    pub html: String,
    /// _Optional_. Public data of the widget, which is available wherever the widget is shown. All messages with a shared widget have the same public data.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widget)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_data: Option<String>,
    /// _Optional_. Data of the widget, which is specific to the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widget)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_data: Option<String>,
}
/// This object represents an incoming query from a widget in a message sent by the bot or via the bot. Use [answerWidgetQuery](https://core.telegram.org/bots/api#answerwidgetquery) to answer the query. Each user can send at most 5 queries per 5 seconds to the bot from all its widgets.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct WidgetQuery {
    /// Unique identifier for this query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    pub id: String,
    /// Sender
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    pub from: crate::User,
    /// _Optional_. Chat with the message containing the widget; omitted if the widget is in an inline message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat: Option<crate::Chat>,
    /// _Optional_. Identifier of the message containing the widget; omitted if the widget is in an inline message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// _Optional_. Identifier of the inline message containing the widget
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// Global identifier, uniquely corresponding to the chat to which the message with the widget was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    pub chat_instance: String,
    /// _Optional_. For widgets in inline messages, type of the chat to which the message was sent. Can be either “sender” for a private chat with the inline query sender, “private”, “group”, “supergroup”, or “channel”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_type: Option<crate::InlineQueryChatType>,
    /// Type of the query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[serde(rename = "type")]
    pub kind: crate::WidgetQueryType,
    /// Data of the query, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    pub data: String,
    /// _Optional_. Unique identifier of the shared widget, which sent the query; omitted if the widget isn't shared
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquery)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widget_id: Option<String>,
}
/// This object describes the type of a query from a widget. Currently, it can be one of
///
/// - [WidgetQueryTypeData](https://core.telegram.org/bots/api#widgetquerytypedata)
///  - [WidgetQueryTypeSignData](https://core.telegram.org/bots/api#widgetquerytypesigndata)
///  - [WidgetQueryTypeSentTransaction](https://core.telegram.org/bots/api#widgetquerytypesenttransaction)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerytype)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum WidgetQueryType {
    /// The query contains data for the bot.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerytypedata)
    Data(Box<crate::WidgetQueryTypeData>),
    /// The query contains data signed by a TON wallet of the user who sent the query. The data is signed for the domain `bot<bot_id>`, where `<bot_id>` is the identifier of the bot.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerytypesigndata)
    SignData(Box<crate::WidgetQueryTypeSignData>),
    /// The query notifies the bot about a transaction sent from a TON wallet of the user who sent the query.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerytypesenttransaction)
    SentTransaction(Box<crate::WidgetQueryTypeSentTransaction>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for WidgetQueryType {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl WidgetQueryType {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("data") => serde_json::from_value(value).map(Self::Data),
            Some("sent_transaction") => serde_json::from_value(value).map(Self::SentTransaction),
            Some("sign_data") => serde_json::from_value(value).map(Self::SignData),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::WidgetQueryTypeData> for WidgetQueryType {
    fn from(value: crate::WidgetQueryTypeData) -> Self {
        Self::Data(Box::new(value))
    }
}
impl From<crate::WidgetQueryTypeSignData> for WidgetQueryType {
    fn from(value: crate::WidgetQueryTypeSignData) -> Self {
        Self::SignData(Box::new(value))
    }
}
impl From<crate::WidgetQueryTypeSentTransaction> for WidgetQueryType {
    fn from(value: crate::WidgetQueryTypeSentTransaction) -> Self {
        Self::SentTransaction(Box::new(value))
    }
}
/// The query contains data for the bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerytypedata)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct WidgetQueryTypeData {
    /// Type of the query, always “data”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerytypedata)
    #[serde(rename = "type")]
    pub kind: String,
    /// _Optional_. TON wallet card of the user who sent the query, if it was sent to the bot along with the query
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerytypedata)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wallet_card: Option<crate::TonWalletCard>,
}
/// The query notifies the bot about a transaction sent from a TON wallet of the user who sent the query.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerytypesenttransaction)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct WidgetQueryTypeSentTransaction {
    /// Type of the query, always “`sent_transaction`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerytypesenttransaction)
    #[serde(rename = "type")]
    pub kind: String,
    /// The wallet from which the transaction was sent
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerytypesenttransaction)
    pub wallet: crate::WidgetQueryWallet,
    /// Value of _`msg_hash`_ of the transaction
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerytypesenttransaction)
    pub msg_hash: String,
}
/// The query contains data signed by a TON wallet of the user who sent the query. The data is signed for the domain `bot<bot_id>`, where `<bot_id>` is the identifier of the bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerytypesigndata)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct WidgetQueryTypeSignData {
    /// Type of the query, always “`sign_data`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerytypesigndata)
    #[serde(rename = "type")]
    pub kind: String,
    /// The wallet that signed the data
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerytypesigndata)
    pub wallet: crate::WidgetQueryWallet,
    /// JSON-serialized signed data
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerytypesigndata)
    pub sign_data: String,
}
/// This object describes a TON wallet of the user, which is used in a query from a widget.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerywallet)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct WidgetQueryWallet {
    /// Address of the wallet
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerywallet)
    pub address: String,
    /// Balance of the wallet, in the _smallest units_ of the cryptocurrency, as a decimal number
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerywallet)
    pub amount: String,
    /// _Optional_. Hex-encoded public key of the wallet; omitted if unknown
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerywallet)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
    /// _Optional_. Base64-encoded serialized `StateInit` of the wallet contract; omitted if and only if _`public_key`_ is omitted
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#widgetquerywallet)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_init: Option<String>,
}
/// This object represents a service message about a user allowing a bot to write messages after adding it to the attachment menu, launching a Web App from a link, or accepting an explicit request from a Web App sent by the method [requestWriteAccess](https://core.telegram.org/bots/webapps#initializing-mini-apps), or about a user being invited to the private chat with the bot by the owner of the bot.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#writeaccessallowed)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct WriteAccessAllowed {
    /// _Optional_. _True_, if the access was granted after the user accepted an explicit request from a Web App sent by the method [requestWriteAccess](https://core.telegram.org/bots/webapps#initializing-mini-apps)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#writeaccessallowed)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_request: Option<bool>,
    /// _Optional_. Name of the Web App, if the access was granted when the Web App was launched from a link
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#writeaccessallowed)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app_name: Option<String>,
    /// _Optional_. _True_, if the access was granted when the bot was added to the attachment or side menu
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#writeaccessallowed)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_attachment_menu: Option<bool>,
    /// _Optional_. The owner of the bot, if the access was granted when the owner invited the user to the private chat with the bot. Bot owners can invite up to 10 users at once by pressing the link `https://t.me/botinvite/<bot_username>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#writeaccessallowed)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inviter: Option<crate::User>,
}
