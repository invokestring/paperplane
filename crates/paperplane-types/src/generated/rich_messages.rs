/// This object represents a block in a rich formatted message to be sent. Currently, it can be any of the following types:
///
/// - [InputRichBlockParagraph](https://core.telegram.org/bots/api#inputrichblockparagraph)
///  - [InputRichBlockSectionHeading](https://core.telegram.org/bots/api#inputrichblocksectionheading)
///  - [InputRichBlockPreformatted](https://core.telegram.org/bots/api#inputrichblockpreformatted)
///  - [InputRichBlockFooter](https://core.telegram.org/bots/api#inputrichblockfooter)
///  - [InputRichBlockDivider](https://core.telegram.org/bots/api#inputrichblockdivider)
///  - [InputRichBlockMathematicalExpression](https://core.telegram.org/bots/api#inputrichblockmathematicalexpression)
///  - [InputRichBlockAnchor](https://core.telegram.org/bots/api#inputrichblockanchor)
///  - [InputRichBlockList](https://core.telegram.org/bots/api#inputrichblocklist)
///  - [InputRichBlockBlockQuotation](https://core.telegram.org/bots/api#inputrichblockblockquotation)
///  - [InputRichBlockExpandableBlockQuotation](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
///  - [InputRichBlockPullQuotation](https://core.telegram.org/bots/api#inputrichblockpullquotation)
///  - [InputRichBlockCollage](https://core.telegram.org/bots/api#inputrichblockcollage)
///  - [InputRichBlockSlideshow](https://core.telegram.org/bots/api#inputrichblockslideshow)
///  - [InputRichBlockTable](https://core.telegram.org/bots/api#inputrichblocktable)
///  - [InputRichBlockDetails](https://core.telegram.org/bots/api#inputrichblockdetails)
///  - [InputRichBlockMap](https://core.telegram.org/bots/api#inputrichblockmap)
///  - [InputRichBlockButtons](https://core.telegram.org/bots/api#inputrichblockbuttons)
///  - [InputRichBlockAnimation](https://core.telegram.org/bots/api#inputrichblockanimation)
///  - [InputRichBlockAudio](https://core.telegram.org/bots/api#inputrichblockaudio)
///  - [InputRichBlockDocument](https://core.telegram.org/bots/api#inputrichblockdocument)
///  - [InputRichBlockPhoto](https://core.telegram.org/bots/api#inputrichblockphoto)
///  - [InputRichBlockVideo](https://core.telegram.org/bots/api#inputrichblockvideo)
///  - [InputRichBlockVoiceNote](https://core.telegram.org/bots/api#inputrichblockvoicenote)
///  - [InputRichBlockThinking](https://core.telegram.org/bots/api#inputrichblockthinking)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblock)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum InputRichBlock {
    /// A text paragraph, corresponding to the HTML tag `<p>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockparagraph)
    Paragraph(Box<crate::InputRichBlockParagraph>),
    /// A section heading, corresponding to the HTML tags `<h1>`, `<h2>`, `<h3>`, `<h4>`, `<h5>`, or `<h6>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocksectionheading)
    SectionHeading(Box<crate::InputRichBlockSectionHeading>),
    /// A preformatted text block, corresponding to the nested HTML tags `<pre>` and `<code>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpreformatted)
    Preformatted(Box<crate::InputRichBlockPreformatted>),
    /// A footer, corresponding to the HTML tag `<footer>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockfooter)
    Footer(Box<crate::InputRichBlockFooter>),
    /// A divider, corresponding to the HTML tag `<hr/>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdivider)
    Divider(Box<crate::InputRichBlockDivider>),
    /// A block with a mathematical expression in `LaTeX` format, corresponding to the custom HTML tag `<tg-math-block>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmathematicalexpression)
    MathematicalExpression(Box<crate::InputRichBlockMathematicalExpression>),
    /// A block with an anchor, corresponding to the HTML tag `<a>` with the attribute `name`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockanchor)
    Anchor(Box<crate::InputRichBlockAnchor>),
    /// A list of blocks, corresponding to the HTML tag `<ul>` or `<ol>` with multiple nested tags `<li>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklist)
    List(Box<crate::InputRichBlockList>),
    /// A block quotation, corresponding to the HTML tag `<blockquote>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockblockquotation)
    BlockQuotation(Box<crate::InputRichBlockBlockQuotation>),
    /// A block quotation, corresponding to the HTML tag `<blockquote>` with the custom attribute `"expandable"`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
    ExpandableBlockQuotation(Box<crate::InputRichBlockExpandableBlockQuotation>),
    /// A quotation with centered text, loosely corresponding to the HTML tag `<aside>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpullquotation)
    PullQuotation(Box<crate::InputRichBlockPullQuotation>),
    /// A collage, corresponding to the custom HTML tag `<tg-collage>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockcollage)
    Collage(Box<crate::InputRichBlockCollage>),
    /// A slideshow, corresponding to the custom HTML tag `<tg-slideshow>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockslideshow)
    Slideshow(Box<crate::InputRichBlockSlideshow>),
    /// A table, corresponding to the HTML tag `<table>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocktable)
    Table(Box<crate::InputRichBlockTable>),
    /// An expandable block for details disclosure, corresponding to the HTML tag `<details>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdetails)
    Details(Box<crate::InputRichBlockDetails>),
    /// A block with a map, corresponding to the custom HTML tag `<tg-map>`. The map's width and height must not exceed 10000 in total. The width and height ratio must be at most 20.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmap)
    Map(Box<crate::InputRichBlockMap>),
    /// A block containing a list of buttons that are shown in one row, corresponding to the custom HTML tag `<tg-button-row>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockbuttons)
    Buttons(Box<crate::InputRichBlockButtons>),
    /// A block with an animation, corresponding to the HTML tag `<video>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockanimation)
    Animation(Box<crate::InputRichBlockAnimation>),
    /// A block with a music file, corresponding to the HTML tag `<audio>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockaudio)
    Audio(Box<crate::InputRichBlockAudio>),
    /// A block with a general file, corresponding to the custom HTML tag `<tg-document>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdocument)
    Document(Box<crate::InputRichBlockDocument>),
    /// A block with a photo, corresponding to the HTML tag `<img>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockphoto)
    Photo(Box<crate::InputRichBlockPhoto>),
    /// A block with a video, corresponding to the HTML tag `<video>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvideo)
    Video(Box<crate::InputRichBlockVideo>),
    /// A block with a voice note, corresponding to the HTML tag `<audio>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvoicenote)
    VoiceNote(Box<crate::InputRichBlockVoiceNote>),
    /// A block with a “Thinking…” placeholder, corresponding to the custom HTML tag `<tg-thinking>`. The block may be used only in [sendRichMessageDraft](https://core.telegram.org/bots/api#sendrichmessagedraft); therefore, it can't be received in messages. See [https://t.me/addemoji/AIActions](https://t.me/addemoji/AIActions) for examples of custom emoji that are recommended for usage in the block.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockthinking)
    Thinking(Box<crate::InputRichBlockThinking>),
    /// A block quotation, corresponding to the HTML tag `<blockquote>` with the custom attribute `"expandable"`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
    ExpandableBlockQuotationWithBlocks(
        Box<crate::InputRichBlockExpandableBlockQuotationWithBlocks>,
    ),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for InputRichBlock {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl InputRichBlock {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("anchor") => serde_json::from_value(value).map(Self::Anchor),
            Some("animation") => serde_json::from_value(value).map(Self::Animation),
            Some("audio") => serde_json::from_value(value).map(Self::Audio),
            Some("blockquote") => serde_json::from_value(value).map(Self::BlockQuotation),
            Some("buttons") => serde_json::from_value(value).map(Self::Buttons),
            Some("collage") => serde_json::from_value(value).map(Self::Collage),
            Some("details") => serde_json::from_value(value).map(Self::Details),
            Some("divider") => serde_json::from_value(value).map(Self::Divider),
            Some("document") => serde_json::from_value(value).map(Self::Document),
            Some("expandable_blockquote") => Self::from_tag_9(value),
            Some("footer") => serde_json::from_value(value).map(Self::Footer),
            Some("heading") => serde_json::from_value(value).map(Self::SectionHeading),
            Some("list") => serde_json::from_value(value).map(Self::List),
            Some("map") => serde_json::from_value(value).map(Self::Map),
            Some("mathematical_expression") => {
                serde_json::from_value(value).map(Self::MathematicalExpression)
            }
            Some("paragraph") => serde_json::from_value(value).map(Self::Paragraph),
            Some("photo") => serde_json::from_value(value).map(Self::Photo),
            Some("pre") => serde_json::from_value(value).map(Self::Preformatted),
            Some("pullquote") => serde_json::from_value(value).map(Self::PullQuotation),
            Some("slideshow") => serde_json::from_value(value).map(Self::Slideshow),
            Some("table") => serde_json::from_value(value).map(Self::Table),
            Some("thinking") => serde_json::from_value(value).map(Self::Thinking),
            Some("video") => serde_json::from_value(value).map(Self::Video),
            Some("voice_note") => serde_json::from_value(value).map(Self::VoiceNote),
            _ => Ok(Self::Unknown(value)),
        }
    }
    fn from_tag_9(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        let signatures = [
            value.get("type").is_some() && value.get("text").is_some(),
            value.get("type").is_some() && value.get("blocks").is_some(),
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
            0usize => serde_json::from_value(value).map(Self::ExpandableBlockQuotation),
            1usize => serde_json::from_value(value).map(Self::ExpandableBlockQuotationWithBlocks),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::InputRichBlockParagraph> for InputRichBlock {
    fn from(value: crate::InputRichBlockParagraph) -> Self {
        Self::Paragraph(Box::new(value))
    }
}
impl From<crate::InputRichBlockSectionHeading> for InputRichBlock {
    fn from(value: crate::InputRichBlockSectionHeading) -> Self {
        Self::SectionHeading(Box::new(value))
    }
}
impl From<crate::InputRichBlockPreformatted> for InputRichBlock {
    fn from(value: crate::InputRichBlockPreformatted) -> Self {
        Self::Preformatted(Box::new(value))
    }
}
impl From<crate::InputRichBlockFooter> for InputRichBlock {
    fn from(value: crate::InputRichBlockFooter) -> Self {
        Self::Footer(Box::new(value))
    }
}
impl From<crate::InputRichBlockDivider> for InputRichBlock {
    fn from(value: crate::InputRichBlockDivider) -> Self {
        Self::Divider(Box::new(value))
    }
}
impl From<crate::InputRichBlockMathematicalExpression> for InputRichBlock {
    fn from(value: crate::InputRichBlockMathematicalExpression) -> Self {
        Self::MathematicalExpression(Box::new(value))
    }
}
impl From<crate::InputRichBlockAnchor> for InputRichBlock {
    fn from(value: crate::InputRichBlockAnchor) -> Self {
        Self::Anchor(Box::new(value))
    }
}
impl From<crate::InputRichBlockList> for InputRichBlock {
    fn from(value: crate::InputRichBlockList) -> Self {
        Self::List(Box::new(value))
    }
}
impl From<crate::InputRichBlockBlockQuotation> for InputRichBlock {
    fn from(value: crate::InputRichBlockBlockQuotation) -> Self {
        Self::BlockQuotation(Box::new(value))
    }
}
impl From<crate::InputRichBlockExpandableBlockQuotation> for InputRichBlock {
    fn from(value: crate::InputRichBlockExpandableBlockQuotation) -> Self {
        Self::ExpandableBlockQuotation(Box::new(value))
    }
}
impl From<crate::InputRichBlockPullQuotation> for InputRichBlock {
    fn from(value: crate::InputRichBlockPullQuotation) -> Self {
        Self::PullQuotation(Box::new(value))
    }
}
impl From<crate::InputRichBlockCollage> for InputRichBlock {
    fn from(value: crate::InputRichBlockCollage) -> Self {
        Self::Collage(Box::new(value))
    }
}
impl From<crate::InputRichBlockSlideshow> for InputRichBlock {
    fn from(value: crate::InputRichBlockSlideshow) -> Self {
        Self::Slideshow(Box::new(value))
    }
}
impl From<crate::InputRichBlockTable> for InputRichBlock {
    fn from(value: crate::InputRichBlockTable) -> Self {
        Self::Table(Box::new(value))
    }
}
impl From<crate::InputRichBlockDetails> for InputRichBlock {
    fn from(value: crate::InputRichBlockDetails) -> Self {
        Self::Details(Box::new(value))
    }
}
impl From<crate::InputRichBlockMap> for InputRichBlock {
    fn from(value: crate::InputRichBlockMap) -> Self {
        Self::Map(Box::new(value))
    }
}
impl From<crate::InputRichBlockButtons> for InputRichBlock {
    fn from(value: crate::InputRichBlockButtons) -> Self {
        Self::Buttons(Box::new(value))
    }
}
impl From<crate::InputRichBlockAnimation> for InputRichBlock {
    fn from(value: crate::InputRichBlockAnimation) -> Self {
        Self::Animation(Box::new(value))
    }
}
impl From<crate::InputRichBlockAudio> for InputRichBlock {
    fn from(value: crate::InputRichBlockAudio) -> Self {
        Self::Audio(Box::new(value))
    }
}
impl From<crate::InputRichBlockDocument> for InputRichBlock {
    fn from(value: crate::InputRichBlockDocument) -> Self {
        Self::Document(Box::new(value))
    }
}
impl From<crate::InputRichBlockPhoto> for InputRichBlock {
    fn from(value: crate::InputRichBlockPhoto) -> Self {
        Self::Photo(Box::new(value))
    }
}
impl From<crate::InputRichBlockVideo> for InputRichBlock {
    fn from(value: crate::InputRichBlockVideo) -> Self {
        Self::Video(Box::new(value))
    }
}
impl From<crate::InputRichBlockVoiceNote> for InputRichBlock {
    fn from(value: crate::InputRichBlockVoiceNote) -> Self {
        Self::VoiceNote(Box::new(value))
    }
}
impl From<crate::InputRichBlockThinking> for InputRichBlock {
    fn from(value: crate::InputRichBlockThinking) -> Self {
        Self::Thinking(Box::new(value))
    }
}
impl From<crate::InputRichBlockExpandableBlockQuotationWithBlocks> for InputRichBlock {
    fn from(value: crate::InputRichBlockExpandableBlockQuotationWithBlocks) -> Self {
        Self::ExpandableBlockQuotationWithBlocks(Box::new(value))
    }
}
/// A block with an anchor, corresponding to the HTML tag `<a>` with the attribute `name`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockanchor)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockAnchor {
    /// Type of the block, always “anchor”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockanchor)
    #[serde(rename = "type")]
    pub kind: String,
    /// The name of the anchor
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockanchor)
    pub name: String,
}
impl InputRichBlockAnchor {
    /// A block with an anchor, corresponding to the HTML tag `<a>` with the attribute `name`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockanchor)
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            kind: ("anchor").into(),
            name: name.into(),
        }
    }
    /// The name of the anchor
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockanchor)
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self
    }
}
/// A block with an animation, corresponding to the HTML tag `<video>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockanimation)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockAnimation {
    /// Type of the block, always “animation”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockanimation)
    #[serde(rename = "type")]
    pub kind: String,
    /// The animation. Caption is ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockanimation)
    pub animation: crate::InputMediaAnimation,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockanimation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
impl InputRichBlockAnimation {
    /// A block with an animation, corresponding to the HTML tag `<video>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockanimation)
    #[must_use]
    pub fn new(animation: impl Into<crate::InputMediaAnimation>) -> Self {
        Self {
            kind: ("animation").into(),
            animation: animation.into(),
            caption: None,
        }
    }
    /// The animation. Caption is ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockanimation)
    #[must_use]
    pub fn animation(mut self, value: impl Into<crate::InputMediaAnimation>) -> Self {
        self.animation = value.into();
        self
    }
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockanimation)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::RichBlockCaption>) -> Self {
        self.caption = Some(value.into());
        self
    }
}
/// A block with a music file, corresponding to the HTML tag `<audio>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockaudio)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockAudio {
    /// Type of the block, always “audio”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockaudio)
    #[serde(rename = "type")]
    pub kind: String,
    /// The audio. Caption is ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockaudio)
    pub audio: crate::InputMediaAudio,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
impl InputRichBlockAudio {
    /// A block with a music file, corresponding to the HTML tag `<audio>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockaudio)
    #[must_use]
    pub fn new(audio: impl Into<crate::InputMediaAudio>) -> Self {
        Self {
            kind: ("audio").into(),
            audio: audio.into(),
            caption: None,
        }
    }
    /// The audio. Caption is ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockaudio)
    #[must_use]
    pub fn audio(mut self, value: impl Into<crate::InputMediaAudio>) -> Self {
        self.audio = value.into();
        self
    }
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockaudio)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::RichBlockCaption>) -> Self {
        self.caption = Some(value.into());
        self
    }
}
/// A block quotation, corresponding to the HTML tag `<blockquote>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockblockquotation)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockBlockQuotation {
    /// Type of the block, always “blockquote”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockblockquotation)
    #[serde(rename = "type")]
    pub kind: String,
    /// Content of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockblockquotation)
    pub blocks: Vec<crate::InputRichBlock>,
    /// _Optional_. Credit of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockblockquotation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<crate::RichText>,
}
impl InputRichBlockBlockQuotation {
    /// A block quotation, corresponding to the HTML tag `<blockquote>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockblockquotation)
    #[must_use]
    pub fn new(blocks: impl IntoIterator<Item = impl Into<crate::InputRichBlock>>) -> Self {
        Self {
            kind: ("blockquote").into(),
            blocks: blocks.into_iter().map(Into::into).collect(),
            credit: None,
        }
    }
    /// Content of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockblockquotation)
    #[must_use]
    pub fn blocks(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::InputRichBlock>>,
    ) -> Self {
        self.blocks = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Credit of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockblockquotation)
    #[must_use]
    pub fn credit(mut self, value: impl Into<crate::RichText>) -> Self {
        self.credit = Some(value.into());
        self
    }
}
/// A block containing a list of buttons that are shown in one row, corresponding to the custom HTML tag `<tg-button-row>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockbuttons)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockButtons {
    /// Type of the block, always “buttons”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockbuttons)
    #[serde(rename = "type")]
    pub kind: String,
    /// List of 1-8 buttons to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockbuttons)
    pub buttons: Vec<crate::RichMessageButton>,
    /// _Optional_. Horizontal alignment of the buttons. Currently, must be one of “left”, “center”, or “right”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockbuttons)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<crate::InputRichBlockButtonsAlign>,
}
impl InputRichBlockButtons {
    /// A block containing a list of buttons that are shown in one row, corresponding to the custom HTML tag `<tg-button-row>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockbuttons)
    #[must_use]
    pub fn new(buttons: impl IntoIterator<Item = impl Into<crate::RichMessageButton>>) -> Self {
        Self {
            kind: ("buttons").into(),
            buttons: buttons.into_iter().map(Into::into).collect(),
            align: None,
        }
    }
    /// List of 1-8 buttons to send
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockbuttons)
    #[must_use]
    pub fn buttons(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::RichMessageButton>>,
    ) -> Self {
        self.buttons = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Horizontal alignment of the buttons. Currently, must be one of “left”, “center”, or “right”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockbuttons)
    #[must_use]
    pub fn align(mut self, value: impl Into<crate::InputRichBlockButtonsAlign>) -> Self {
        self.align = Some(value.into());
        self
    }
}
/// _Optional_. Horizontal alignment of the buttons. Currently, must be one of “left”, “center”, or “right”.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockbuttons)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InputRichBlockButtonsAlign {
    Center,
    Left,
    Right,
    Unknown(String),
}
impl AsRef<str> for InputRichBlockButtonsAlign {
    fn as_ref(&self) -> &str {
        match self {
            Self::Center => "center",
            Self::Left => "left",
            Self::Right => "right",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for InputRichBlockButtonsAlign {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for InputRichBlockButtonsAlign {
    fn from(value: &str) -> Self {
        match value {
            "center" => Self::Center,
            "left" => Self::Left,
            "right" => Self::Right,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for InputRichBlockButtonsAlign {
    fn from(value: String) -> Self {
        match value.as_str() {
            "center" => Self::Center,
            "left" => Self::Left,
            "right" => Self::Right,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for InputRichBlockButtonsAlign {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for InputRichBlockButtonsAlign {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for InputRichBlockButtonsAlign {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// A collage, corresponding to the custom HTML tag `<tg-collage>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockcollage)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockCollage {
    /// Type of the block, always “collage”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockcollage)
    #[serde(rename = "type")]
    pub kind: String,
    /// Elements of the collage
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockcollage)
    pub blocks: Vec<crate::InputRichBlock>,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockcollage)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
impl InputRichBlockCollage {
    /// A collage, corresponding to the custom HTML tag `<tg-collage>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockcollage)
    #[must_use]
    pub fn new(blocks: impl IntoIterator<Item = impl Into<crate::InputRichBlock>>) -> Self {
        Self {
            kind: ("collage").into(),
            blocks: blocks.into_iter().map(Into::into).collect(),
            caption: None,
        }
    }
    /// Elements of the collage
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockcollage)
    #[must_use]
    pub fn blocks(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::InputRichBlock>>,
    ) -> Self {
        self.blocks = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockcollage)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::RichBlockCaption>) -> Self {
        self.caption = Some(value.into());
        self
    }
}
/// An expandable block for details disclosure, corresponding to the HTML tag `<details>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdetails)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockDetails {
    /// Type of the block, always “details”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdetails)
    #[serde(rename = "type")]
    pub kind: String,
    /// Always shown summary of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdetails)
    pub summary: crate::RichText,
    /// Content of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdetails)
    pub blocks: Vec<crate::InputRichBlock>,
    /// _Optional_. Pass _True_ if the content of the block is visible by default
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdetails)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_open: Option<bool>,
}
impl InputRichBlockDetails {
    /// An expandable block for details disclosure, corresponding to the HTML tag `<details>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdetails)
    #[must_use]
    pub fn new(
        summary: impl Into<crate::RichText>,
        blocks: impl IntoIterator<Item = impl Into<crate::InputRichBlock>>,
    ) -> Self {
        Self {
            kind: ("details").into(),
            summary: summary.into(),
            blocks: blocks.into_iter().map(Into::into).collect(),
            is_open: None,
        }
    }
    /// Always shown summary of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdetails)
    #[must_use]
    pub fn summary(mut self, value: impl Into<crate::RichText>) -> Self {
        self.summary = value.into();
        self
    }
    /// Content of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdetails)
    #[must_use]
    pub fn blocks(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::InputRichBlock>>,
    ) -> Self {
        self.blocks = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Pass _True_ if the content of the block is visible by default
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdetails)
    #[must_use]
    pub fn is_open(mut self, value: impl Into<bool>) -> Self {
        self.is_open = Some(value.into());
        self
    }
}
/// A divider, corresponding to the HTML tag `<hr/>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdivider)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockDivider {
    /// Type of the block, always “divider”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdivider)
    #[serde(rename = "type")]
    pub kind: String,
}
impl InputRichBlockDivider {
    /// A divider, corresponding to the HTML tag `<hr/>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdivider)
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: ("divider").into(),
        }
    }
}
impl Default for InputRichBlockDivider {
    fn default() -> Self {
        Self::new()
    }
}
/// A block with a general file, corresponding to the custom HTML tag `<tg-document>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdocument)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockDocument {
    /// Type of the block, always “document”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdocument)
    #[serde(rename = "type")]
    pub kind: String,
    /// The document. Caption is ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdocument)
    pub document: crate::InputMediaDocument,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
impl InputRichBlockDocument {
    /// A block with a general file, corresponding to the custom HTML tag `<tg-document>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdocument)
    #[must_use]
    pub fn new(document: impl Into<crate::InputMediaDocument>) -> Self {
        Self {
            kind: ("document").into(),
            document: document.into(),
            caption: None,
        }
    }
    /// The document. Caption is ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdocument)
    #[must_use]
    pub fn document(mut self, value: impl Into<crate::InputMediaDocument>) -> Self {
        self.document = value.into();
        self
    }
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockdocument)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::RichBlockCaption>) -> Self {
        self.caption = Some(value.into());
        self
    }
}
/// A block quotation, corresponding to the HTML tag `<blockquote>` with the custom attribute `"expandable"`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(
    try_from = "crate::quotation::TextQuotation",
    into = "crate::InputRichBlockExpandableBlockQuotationWithBlocks"
)]
#[non_exhaustive]
pub struct InputRichBlockExpandableBlockQuotation {
    /// Type of the block, always “`expandable_blockquote`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
    #[serde(rename = "type")]
    pub kind: String,
    /// Content of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
    pub text: crate::RichText,
    /// _Optional_. Credit of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<crate::RichText>,
}
impl InputRichBlockExpandableBlockQuotation {
    /// A block quotation, corresponding to the HTML tag `<blockquote>` with the custom attribute `"expandable"`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
    #[must_use]
    pub fn new(text: impl Into<crate::RichText>) -> Self {
        Self {
            kind: ("expandable_blockquote").into(),
            text: text.into(),
            credit: None,
        }
    }
    /// Content of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
    #[must_use]
    pub fn text(mut self, value: impl Into<crate::RichText>) -> Self {
        self.text = value.into();
        self
    }
    /// _Optional_. Credit of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
    #[must_use]
    pub fn credit(mut self, value: impl Into<crate::RichText>) -> Self {
        self.credit = Some(value.into());
        self
    }
}
/// A block quotation, corresponding to the HTML tag `<blockquote>` with the custom attribute `"expandable"`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockExpandableBlockQuotationWithBlocks {
    /// Type of the block, always “`expandable_blockquote`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
    #[serde(rename = "type")]
    pub kind: String,
    /// Content of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
    pub blocks: Vec<crate::InputRichBlock>,
    /// _Optional_. Credit of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<crate::RichText>,
}
impl InputRichBlockExpandableBlockQuotationWithBlocks {
    /// A block quotation, corresponding to the HTML tag `<blockquote>` with the custom attribute `"expandable"`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
    #[must_use]
    pub fn new(blocks: impl IntoIterator<Item = impl Into<crate::InputRichBlock>>) -> Self {
        Self {
            kind: ("expandable_blockquote").into(),
            blocks: blocks.into_iter().map(Into::into).collect(),
            credit: None,
        }
    }
    /// Content of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
    #[must_use]
    pub fn blocks(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::InputRichBlock>>,
    ) -> Self {
        self.blocks = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Credit of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation)
    #[must_use]
    pub fn credit(mut self, value: impl Into<crate::RichText>) -> Self {
        self.credit = Some(value.into());
        self
    }
}
/// A footer, corresponding to the HTML tag `<footer>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockfooter)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockFooter {
    /// Type of the block, always “footer”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockfooter)
    #[serde(rename = "type")]
    pub kind: String,
    /// Text of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockfooter)
    pub text: crate::RichText,
}
impl InputRichBlockFooter {
    /// A footer, corresponding to the HTML tag `<footer>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockfooter)
    #[must_use]
    pub fn new(text: impl Into<crate::RichText>) -> Self {
        Self {
            kind: ("footer").into(),
            text: text.into(),
        }
    }
    /// Text of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockfooter)
    #[must_use]
    pub fn text(mut self, value: impl Into<crate::RichText>) -> Self {
        self.text = value.into();
        self
    }
}
/// A list of blocks, corresponding to the HTML tag `<ul>` or `<ol>` with multiple nested tags `<li>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklist)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockList {
    /// Type of the block, always “list”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklist)
    #[serde(rename = "type")]
    pub kind: String,
    /// Items of the list
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklist)
    pub items: Vec<crate::InputRichBlockListItem>,
}
impl InputRichBlockList {
    /// A list of blocks, corresponding to the HTML tag `<ul>` or `<ol>` with multiple nested tags `<li>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklist)
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = impl Into<crate::InputRichBlockListItem>>) -> Self {
        Self {
            kind: ("list").into(),
            items: items.into_iter().map(Into::into).collect(),
        }
    }
    /// Items of the list
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklist)
    #[must_use]
    pub fn items(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::InputRichBlockListItem>>,
    ) -> Self {
        self.items = value.into_iter().map(Into::into).collect();
        self
    }
}
/// An item of a list to be sent.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklistitem)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockListItem {
    /// The content of the item
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklistitem)
    pub blocks: Vec<crate::InputRichBlock>,
    /// _Optional_. Pass _True_ if the item has a checkbox
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklistitem)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_checkbox: Option<bool>,
    /// _Optional_. Pass _True_ if the item has a checked checkbox
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklistitem)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_checked: Option<bool>,
    /// _Optional_. For ordered lists, the numeric value of the item label
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklistitem)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<i64>,
    /// _Optional_. For ordered lists, the type of the item label; must be one of “a” for lowercase letters, “A” for uppercase letters, “i” for lowercase Roman numerals, “I” for uppercase Roman numerals, or “1” for decimal numbers
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklistitem)
    #[serde(rename = "type")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<crate::InputRichBlockListItemType>,
}
impl InputRichBlockListItem {
    /// An item of a list to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklistitem)
    #[must_use]
    pub fn new(blocks: impl IntoIterator<Item = impl Into<crate::InputRichBlock>>) -> Self {
        Self {
            blocks: blocks.into_iter().map(Into::into).collect(),
            has_checkbox: None,
            is_checked: None,
            value: None,
            kind: None,
        }
    }
    /// The content of the item
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklistitem)
    #[must_use]
    pub fn blocks(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::InputRichBlock>>,
    ) -> Self {
        self.blocks = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Pass _True_ if the item has a checkbox
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklistitem)
    #[must_use]
    pub fn has_checkbox(mut self, value: impl Into<bool>) -> Self {
        self.has_checkbox = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the item has a checked checkbox
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklistitem)
    #[must_use]
    pub fn is_checked(mut self, value: impl Into<bool>) -> Self {
        self.is_checked = Some(value.into());
        self
    }
    /// _Optional_. For ordered lists, the numeric value of the item label
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklistitem)
    #[must_use]
    pub fn value(mut self, value: impl Into<i64>) -> Self {
        self.value = Some(value.into());
        self
    }
    /// _Optional_. For ordered lists, the type of the item label; must be one of “a” for lowercase letters, “A” for uppercase letters, “i” for lowercase Roman numerals, “I” for uppercase Roman numerals, or “1” for decimal numbers
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklistitem)
    #[must_use]
    pub fn kind(mut self, value: impl Into<crate::InputRichBlockListItemType>) -> Self {
        self.kind = Some(value.into());
        self
    }
}
/// _Optional_. For ordered lists, the type of the item label; must be one of “a” for lowercase letters, “A” for uppercase letters, “i” for lowercase Roman numerals, “I” for uppercase Roman numerals, or “1” for decimal numbers
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocklistitem)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InputRichBlockListItemType {
    ValueU31,
    ValueU41,
    ValueU49,
    ValueU61,
    ValueU69,
    Unknown(String),
}
impl AsRef<str> for InputRichBlockListItemType {
    fn as_ref(&self) -> &str {
        match self {
            Self::ValueU31 => "1",
            Self::ValueU41 => "A",
            Self::ValueU49 => "I",
            Self::ValueU61 => "a",
            Self::ValueU69 => "i",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for InputRichBlockListItemType {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for InputRichBlockListItemType {
    fn from(value: &str) -> Self {
        match value {
            "1" => Self::ValueU31,
            "A" => Self::ValueU41,
            "I" => Self::ValueU49,
            "a" => Self::ValueU61,
            "i" => Self::ValueU69,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for InputRichBlockListItemType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "1" => Self::ValueU31,
            "A" => Self::ValueU41,
            "I" => Self::ValueU49,
            "a" => Self::ValueU61,
            "i" => Self::ValueU69,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for InputRichBlockListItemType {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for InputRichBlockListItemType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for InputRichBlockListItemType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// A block with a map, corresponding to the custom HTML tag `<tg-map>`. The map's width and height must not exceed 10000 in total. The width and height ratio must be at most 20.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmap)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockMap {
    /// Type of the block, always “map”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmap)
    #[serde(rename = "type")]
    pub kind: String,
    /// Location of the center of the map
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmap)
    pub location: crate::Location,
    /// _Optional_. Map zoom level; 0-24
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmap)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoom: Option<i64>,
    /// _Optional_. Map width; 0-10000
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmap)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// _Optional_. Map height; 0-10000
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmap)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmap)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
impl InputRichBlockMap {
    /// A block with a map, corresponding to the custom HTML tag `<tg-map>`. The map's width and height must not exceed 10000 in total. The width and height ratio must be at most 20.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmap)
    #[must_use]
    pub fn new(location: impl Into<crate::Location>) -> Self {
        Self {
            kind: ("map").into(),
            location: location.into(),
            zoom: None,
            width: None,
            height: None,
            caption: None,
        }
    }
    /// Location of the center of the map
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmap)
    #[must_use]
    pub fn location(mut self, value: impl Into<crate::Location>) -> Self {
        self.location = value.into();
        self
    }
    /// _Optional_. Map zoom level; 0-24
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmap)
    #[must_use]
    pub fn zoom(mut self, value: impl Into<i64>) -> Self {
        self.zoom = Some(value.into());
        self
    }
    /// _Optional_. Map width; 0-10000
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmap)
    #[must_use]
    pub fn width(mut self, value: impl Into<i64>) -> Self {
        self.width = Some(value.into());
        self
    }
    /// _Optional_. Map height; 0-10000
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmap)
    #[must_use]
    pub fn height(mut self, value: impl Into<i64>) -> Self {
        self.height = Some(value.into());
        self
    }
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmap)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::RichBlockCaption>) -> Self {
        self.caption = Some(value.into());
        self
    }
}
/// A block with a mathematical expression in `LaTeX` format, corresponding to the custom HTML tag `<tg-math-block>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmathematicalexpression)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockMathematicalExpression {
    /// Type of the block, always “`mathematical_expression`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmathematicalexpression)
    #[serde(rename = "type")]
    pub kind: String,
    /// The mathematical expression in `LaTeX` format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmathematicalexpression)
    pub expression: String,
}
impl InputRichBlockMathematicalExpression {
    /// A block with a mathematical expression in `LaTeX` format, corresponding to the custom HTML tag `<tg-math-block>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmathematicalexpression)
    #[must_use]
    pub fn new(expression: impl Into<String>) -> Self {
        Self {
            kind: ("mathematical_expression").into(),
            expression: expression.into(),
        }
    }
    /// The mathematical expression in `LaTeX` format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockmathematicalexpression)
    #[must_use]
    pub fn expression(mut self, value: impl Into<String>) -> Self {
        self.expression = value.into();
        self
    }
}
/// A text paragraph, corresponding to the HTML tag `<p>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockparagraph)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockParagraph {
    /// Type of the block, always “paragraph”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockparagraph)
    #[serde(rename = "type")]
    pub kind: String,
    /// Text of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockparagraph)
    pub text: crate::RichText,
}
impl InputRichBlockParagraph {
    /// A text paragraph, corresponding to the HTML tag `<p>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockparagraph)
    #[must_use]
    pub fn new(text: impl Into<crate::RichText>) -> Self {
        Self {
            kind: ("paragraph").into(),
            text: text.into(),
        }
    }
    /// Text of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockparagraph)
    #[must_use]
    pub fn text(mut self, value: impl Into<crate::RichText>) -> Self {
        self.text = value.into();
        self
    }
}
/// A block with a photo, corresponding to the HTML tag `<img>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockphoto)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockPhoto {
    /// Type of the block, always “photo”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockphoto)
    #[serde(rename = "type")]
    pub kind: String,
    /// The photo. Caption is ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockphoto)
    pub photo: crate::InputMediaPhoto,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
impl InputRichBlockPhoto {
    /// A block with a photo, corresponding to the HTML tag `<img>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockphoto)
    #[must_use]
    pub fn new(photo: impl Into<crate::InputMediaPhoto>) -> Self {
        Self {
            kind: ("photo").into(),
            photo: photo.into(),
            caption: None,
        }
    }
    /// The photo. Caption is ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockphoto)
    #[must_use]
    pub fn photo(mut self, value: impl Into<crate::InputMediaPhoto>) -> Self {
        self.photo = value.into();
        self
    }
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockphoto)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::RichBlockCaption>) -> Self {
        self.caption = Some(value.into());
        self
    }
}
/// A preformatted text block, corresponding to the nested HTML tags `<pre>` and `<code>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpreformatted)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockPreformatted {
    /// Type of the block, always “pre”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpreformatted)
    #[serde(rename = "type")]
    pub kind: String,
    /// Text of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpreformatted)
    pub text: crate::RichText,
    /// _Optional_. The programming language of the text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpreformatted)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}
impl InputRichBlockPreformatted {
    /// A preformatted text block, corresponding to the nested HTML tags `<pre>` and `<code>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpreformatted)
    #[must_use]
    pub fn new(text: impl Into<crate::RichText>) -> Self {
        Self {
            kind: ("pre").into(),
            text: text.into(),
            language: None,
        }
    }
    /// Text of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpreformatted)
    #[must_use]
    pub fn text(mut self, value: impl Into<crate::RichText>) -> Self {
        self.text = value.into();
        self
    }
    /// _Optional_. The programming language of the text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpreformatted)
    #[must_use]
    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }
}
/// A quotation with centered text, loosely corresponding to the HTML tag `<aside>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpullquotation)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockPullQuotation {
    /// Type of the block, always “pullquote”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpullquotation)
    #[serde(rename = "type")]
    pub kind: String,
    /// Text of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpullquotation)
    pub text: crate::RichText,
    /// _Optional_. Credit of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpullquotation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<crate::RichText>,
}
impl InputRichBlockPullQuotation {
    /// A quotation with centered text, loosely corresponding to the HTML tag `<aside>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpullquotation)
    #[must_use]
    pub fn new(text: impl Into<crate::RichText>) -> Self {
        Self {
            kind: ("pullquote").into(),
            text: text.into(),
            credit: None,
        }
    }
    /// Text of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpullquotation)
    #[must_use]
    pub fn text(mut self, value: impl Into<crate::RichText>) -> Self {
        self.text = value.into();
        self
    }
    /// _Optional_. Credit of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockpullquotation)
    #[must_use]
    pub fn credit(mut self, value: impl Into<crate::RichText>) -> Self {
        self.credit = Some(value.into());
        self
    }
}
/// A section heading, corresponding to the HTML tags `<h1>`, `<h2>`, `<h3>`, `<h4>`, `<h5>`, or `<h6>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocksectionheading)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockSectionHeading {
    /// Type of the block, always “heading”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocksectionheading)
    #[serde(rename = "type")]
    pub kind: String,
    /// Text of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocksectionheading)
    pub text: crate::RichText,
    /// Relative size of the text font; 1-6, 1 is the largest, 6 is the smallest
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocksectionheading)
    pub size: i64,
}
impl InputRichBlockSectionHeading {
    /// A section heading, corresponding to the HTML tags `<h1>`, `<h2>`, `<h3>`, `<h4>`, `<h5>`, or `<h6>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocksectionheading)
    #[must_use]
    pub fn new(text: impl Into<crate::RichText>, size: impl Into<i64>) -> Self {
        Self {
            kind: ("heading").into(),
            text: text.into(),
            size: size.into(),
        }
    }
    /// Text of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocksectionheading)
    #[must_use]
    pub fn text(mut self, value: impl Into<crate::RichText>) -> Self {
        self.text = value.into();
        self
    }
    /// Relative size of the text font; 1-6, 1 is the largest, 6 is the smallest
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocksectionheading)
    #[must_use]
    pub fn size(mut self, value: impl Into<i64>) -> Self {
        self.size = value.into();
        self
    }
}
/// A slideshow, corresponding to the custom HTML tag `<tg-slideshow>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockslideshow)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockSlideshow {
    /// Type of the block, always “slideshow”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockslideshow)
    #[serde(rename = "type")]
    pub kind: String,
    /// Elements of the slideshow
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockslideshow)
    pub blocks: Vec<crate::InputRichBlock>,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockslideshow)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
impl InputRichBlockSlideshow {
    /// A slideshow, corresponding to the custom HTML tag `<tg-slideshow>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockslideshow)
    #[must_use]
    pub fn new(blocks: impl IntoIterator<Item = impl Into<crate::InputRichBlock>>) -> Self {
        Self {
            kind: ("slideshow").into(),
            blocks: blocks.into_iter().map(Into::into).collect(),
            caption: None,
        }
    }
    /// Elements of the slideshow
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockslideshow)
    #[must_use]
    pub fn blocks(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::InputRichBlock>>,
    ) -> Self {
        self.blocks = value.into_iter().map(Into::into).collect();
        self
    }
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockslideshow)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::RichBlockCaption>) -> Self {
        self.caption = Some(value.into());
        self
    }
}
/// A table, corresponding to the HTML tag `<table>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocktable)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockTable {
    /// Type of the block, always “table”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocktable)
    #[serde(rename = "type")]
    pub kind: String,
    /// Cells of the table
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocktable)
    pub cells: Vec<Vec<crate::RichBlockTableCell>>,
    /// _Optional_. Pass _True_ if the table has borders
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocktable)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_bordered: Option<bool>,
    /// _Optional_. Pass _True_ if the table is striped
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocktable)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_striped: Option<bool>,
    /// _Optional_. Pass _True_ if table cells must have smaller indents
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocktable)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_compact: Option<bool>,
    /// _Optional_. Caption of the table
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocktable)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichText>,
}
impl InputRichBlockTable {
    /// A table, corresponding to the HTML tag `<table>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocktable)
    #[must_use]
    pub fn new(
        cells: impl IntoIterator<Item = impl IntoIterator<Item = impl Into<crate::RichBlockTableCell>>>,
    ) -> Self {
        Self {
            kind: ("table").into(),
            cells: cells
                .into_iter()
                .map(|item| item.into_iter().map(Into::into).collect())
                .collect(),
            is_bordered: None,
            is_striped: None,
            is_compact: None,
            caption: None,
        }
    }
    /// Cells of the table
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocktable)
    #[must_use]
    pub fn cells(
        mut self,
        value: impl IntoIterator<Item = impl IntoIterator<Item = impl Into<crate::RichBlockTableCell>>>,
    ) -> Self {
        self.cells = value
            .into_iter()
            .map(|item| item.into_iter().map(Into::into).collect())
            .collect();
        self
    }
    /// _Optional_. Pass _True_ if the table has borders
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocktable)
    #[must_use]
    pub fn is_bordered(mut self, value: impl Into<bool>) -> Self {
        self.is_bordered = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if the table is striped
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocktable)
    #[must_use]
    pub fn is_striped(mut self, value: impl Into<bool>) -> Self {
        self.is_striped = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ if table cells must have smaller indents
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocktable)
    #[must_use]
    pub fn is_compact(mut self, value: impl Into<bool>) -> Self {
        self.is_compact = Some(value.into());
        self
    }
    /// _Optional_. Caption of the table
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblocktable)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::RichText>) -> Self {
        self.caption = Some(value.into());
        self
    }
}
/// A block with a “Thinking…” placeholder, corresponding to the custom HTML tag `<tg-thinking>`. The block may be used only in [sendRichMessageDraft](https://core.telegram.org/bots/api#sendrichmessagedraft); therefore, it can't be received in messages. See [https://t.me/addemoji/AIActions](https://t.me/addemoji/AIActions) for examples of custom emoji that are recommended for usage in the block.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockthinking)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockThinking {
    /// Type of the block, always “thinking”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockthinking)
    #[serde(rename = "type")]
    pub kind: String,
    /// Text of the block. See [https://t.me/addemoji/AIActions](https://t.me/addemoji/AIActions) for examples of custom emoji that are recommended for usage in the block.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockthinking)
    pub text: crate::RichText,
}
impl InputRichBlockThinking {
    /// A block with a “Thinking…” placeholder, corresponding to the custom HTML tag `<tg-thinking>`. The block may be used only in [sendRichMessageDraft](https://core.telegram.org/bots/api#sendrichmessagedraft); therefore, it can't be received in messages. See [https://t.me/addemoji/AIActions](https://t.me/addemoji/AIActions) for examples of custom emoji that are recommended for usage in the block.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockthinking)
    #[must_use]
    pub fn new(text: impl Into<crate::RichText>) -> Self {
        Self {
            kind: ("thinking").into(),
            text: text.into(),
        }
    }
    /// Text of the block. See [https://t.me/addemoji/AIActions](https://t.me/addemoji/AIActions) for examples of custom emoji that are recommended for usage in the block.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockthinking)
    #[must_use]
    pub fn text(mut self, value: impl Into<crate::RichText>) -> Self {
        self.text = value.into();
        self
    }
}
/// A block with a video, corresponding to the HTML tag `<video>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvideo)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockVideo {
    /// Type of the block, always “video”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvideo)
    #[serde(rename = "type")]
    pub kind: String,
    /// The video. Caption is ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvideo)
    pub video: crate::InputMediaVideo,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
impl InputRichBlockVideo {
    /// A block with a video, corresponding to the HTML tag `<video>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvideo)
    #[must_use]
    pub fn new(video: impl Into<crate::InputMediaVideo>) -> Self {
        Self {
            kind: ("video").into(),
            video: video.into(),
            caption: None,
        }
    }
    /// The video. Caption is ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvideo)
    #[must_use]
    pub fn video(mut self, value: impl Into<crate::InputMediaVideo>) -> Self {
        self.video = value.into();
        self
    }
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvideo)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::RichBlockCaption>) -> Self {
        self.caption = Some(value.into());
        self
    }
}
/// A block with a voice note, corresponding to the HTML tag `<audio>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvoicenote)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockVoiceNote {
    /// Type of the block, always “`voice_note`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvoicenote)
    #[serde(rename = "type")]
    pub kind: String,
    /// The voice note. Caption is ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvoicenote)
    pub voice_note: crate::InputMediaVoiceNote,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvoicenote)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
impl InputRichBlockVoiceNote {
    /// A block with a voice note, corresponding to the HTML tag `<audio>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvoicenote)
    #[must_use]
    pub fn new(voice_note: impl Into<crate::InputMediaVoiceNote>) -> Self {
        Self {
            kind: ("voice_note").into(),
            voice_note: voice_note.into(),
            caption: None,
        }
    }
    /// The voice note. Caption is ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvoicenote)
    #[must_use]
    pub fn voice_note(mut self, value: impl Into<crate::InputMediaVoiceNote>) -> Self {
        self.voice_note = value.into();
        self
    }
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichblockvoicenote)
    #[must_use]
    pub fn caption(mut self, value: impl Into<crate::RichBlockCaption>) -> Self {
        self.caption = Some(value.into());
        self
    }
}
/// Describes a rich message to be sent. Exactly **one** of the fields _html_, _markdown_, or _blocks_ must be used.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessage)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichMessage {
    /// _Optional_. Content of the rich message to send described as a list of blocks
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessage)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocks: Option<Vec<crate::InputRichBlock>>,
    /// _Optional_. Content of the rich message to send described using HTML formatting. See [rich message formatting options](https://core.telegram.org/bots/api#rich-message-formatting-options) for more details. Use the _media_ field to specify the media used in the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessage)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// _Optional_. Content of the rich message to send described using Markdown formatting. See [rich message formatting options](https://core.telegram.org/bots/api#rich-message-formatting-options) for more details. Use the _media_ field to specify the media used in the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessage)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub markdown: Option<String>,
    /// _Optional_. List of media that are specified in the _markdown_ or _html_ fields using `tg://photo?id=`, `tg://video?id=`, `tg://document?id=`, and `tg://audio?id=` links
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessage)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<Vec<crate::InputRichMessageMedia>>,
    /// _Optional_. Pass _True_ if the rich message must be shown right-to-left
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessage)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_rtl: Option<bool>,
    /// _Optional_. Pass _True_ to skip automatic detection of entities (e.g., `URLs`, email addresses, username mentions, hashtags, cashtags, bot commands, or phone numbers) in the text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessage)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skip_entity_detection: Option<bool>,
}
impl InputRichMessage {
    /// Describes a rich message to be sent. Exactly **one** of the fields _html_, _markdown_, or _blocks_ must be used.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessage)
    #[must_use]
    pub fn new() -> Self {
        Self {
            blocks: None,
            html: None,
            markdown: None,
            media: None,
            is_rtl: None,
            skip_entity_detection: None,
        }
    }
    /// _Optional_. Content of the rich message to send described as a list of blocks
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessage)
    #[must_use]
    pub fn blocks(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::InputRichBlock>>,
    ) -> Self {
        self.blocks = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Content of the rich message to send described using HTML formatting. See [rich message formatting options](https://core.telegram.org/bots/api#rich-message-formatting-options) for more details. Use the _media_ field to specify the media used in the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessage)
    #[must_use]
    pub fn html(mut self, value: impl Into<String>) -> Self {
        self.html = Some(value.into());
        self
    }
    /// _Optional_. Content of the rich message to send described using Markdown formatting. See [rich message formatting options](https://core.telegram.org/bots/api#rich-message-formatting-options) for more details. Use the _media_ field to specify the media used in the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessage)
    #[must_use]
    pub fn markdown(mut self, value: impl Into<String>) -> Self {
        self.markdown = Some(value.into());
        self
    }
    /// _Optional_. List of media that are specified in the _markdown_ or _html_ fields using `tg://photo?id=`, `tg://video?id=`, `tg://document?id=`, and `tg://audio?id=` links
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessage)
    #[must_use]
    pub fn media(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::InputRichMessageMedia>>,
    ) -> Self {
        self.media = Some(value.into_iter().map(Into::into).collect());
        self
    }
    /// _Optional_. Pass _True_ if the rich message must be shown right-to-left
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessage)
    #[must_use]
    pub fn is_rtl(mut self, value: impl Into<bool>) -> Self {
        self.is_rtl = Some(value.into());
        self
    }
    /// _Optional_. Pass _True_ to skip automatic detection of entities (e.g., `URLs`, email addresses, username mentions, hashtags, cashtags, bot commands, or phone numbers) in the text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessage)
    #[must_use]
    pub fn skip_entity_detection(mut self, value: impl Into<bool>) -> Self {
        self.skip_entity_detection = Some(value.into());
        self
    }
}
impl Default for InputRichMessage {
    fn default() -> Self {
        Self::new()
    }
}
/// Describes a media element embedded in an outgoing rich message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessagemedia)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct InputRichMessageMedia {
    /// Unique identifier of the media used in a `tg://photo?id=`, `tg://video?id=`, `tg://document?id=`, or `tg://audio?id=` link. 1-64 characters, only `A-Z`, `a-z`, `0-9`, `_` and `-` are allowed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessagemedia)
    pub id: String,
    /// The media to be sent. Everything except the media itself and its properties is ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessagemedia)
    pub media: crate::InputRichMessageMediaMedia,
}
impl InputRichMessageMedia {
    /// Describes a media element embedded in an outgoing rich message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessagemedia)
    #[must_use]
    pub fn new(id: impl Into<String>, media: impl Into<crate::InputRichMessageMediaMedia>) -> Self {
        Self {
            id: id.into(),
            media: media.into(),
        }
    }
    /// Unique identifier of the media used in a `tg://photo?id=`, `tg://video?id=`, `tg://document?id=`, or `tg://audio?id=` link. 1-64 characters, only `A-Z`, `a-z`, `0-9`, `_` and `-` are allowed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessagemedia)
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = value.into();
        self
    }
    /// The media to be sent. Everything except the media itself and its properties is ignored.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessagemedia)
    #[must_use]
    pub fn media(mut self, value: impl Into<crate::InputRichMessageMediaMedia>) -> Self {
        self.media = value.into();
        self
    }
}
/// The media to be sent. Everything except the media itself and its properties is ignored.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#inputrichmessagemedia)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum InputRichMessageMediaMedia {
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
    /// Represents a photo to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediaphoto)
    InputMediaPhoto(Box<crate::InputMediaPhoto>),
    /// Represents a video to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavideo)
    InputMediaVideo(Box<crate::InputMediaVideo>),
    /// Represents a voice message file to be sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#inputmediavoicenote)
    InputMediaVoiceNote(Box<crate::InputMediaVoiceNote>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for InputRichMessageMediaMedia {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl InputRichMessageMediaMedia {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("animation") => serde_json::from_value(value).map(Self::InputMediaAnimation),
            Some("audio") => serde_json::from_value(value).map(Self::InputMediaAudio),
            Some("document") => serde_json::from_value(value).map(Self::InputMediaDocument),
            Some("photo") => serde_json::from_value(value).map(Self::InputMediaPhoto),
            Some("video") => serde_json::from_value(value).map(Self::InputMediaVideo),
            Some("voice_note") => serde_json::from_value(value).map(Self::InputMediaVoiceNote),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::InputMediaAnimation> for InputRichMessageMediaMedia {
    fn from(value: crate::InputMediaAnimation) -> Self {
        Self::InputMediaAnimation(Box::new(value))
    }
}
impl From<crate::InputMediaAudio> for InputRichMessageMediaMedia {
    fn from(value: crate::InputMediaAudio) -> Self {
        Self::InputMediaAudio(Box::new(value))
    }
}
impl From<crate::InputMediaDocument> for InputRichMessageMediaMedia {
    fn from(value: crate::InputMediaDocument) -> Self {
        Self::InputMediaDocument(Box::new(value))
    }
}
impl From<crate::InputMediaPhoto> for InputRichMessageMediaMedia {
    fn from(value: crate::InputMediaPhoto) -> Self {
        Self::InputMediaPhoto(Box::new(value))
    }
}
impl From<crate::InputMediaVideo> for InputRichMessageMediaMedia {
    fn from(value: crate::InputMediaVideo) -> Self {
        Self::InputMediaVideo(Box::new(value))
    }
}
impl From<crate::InputMediaVoiceNote> for InputRichMessageMediaMedia {
    fn from(value: crate::InputMediaVoiceNote) -> Self {
        Self::InputMediaVoiceNote(Box::new(value))
    }
}
/// This object represents a block in a rich formatted message. Currently, it can be any of the following types:
///
/// - [RichBlockParagraph](https://core.telegram.org/bots/api#richblockparagraph)
///  - [RichBlockSectionHeading](https://core.telegram.org/bots/api#richblocksectionheading)
///  - [RichBlockPreformatted](https://core.telegram.org/bots/api#richblockpreformatted)
///  - [RichBlockFooter](https://core.telegram.org/bots/api#richblockfooter)
///  - [RichBlockDivider](https://core.telegram.org/bots/api#richblockdivider)
///  - [RichBlockMathematicalExpression](https://core.telegram.org/bots/api#richblockmathematicalexpression)
///  - [RichBlockAnchor](https://core.telegram.org/bots/api#richblockanchor)
///  - [RichBlockList](https://core.telegram.org/bots/api#richblocklist)
///  - [RichBlockBlockQuotation](https://core.telegram.org/bots/api#richblockblockquotation)
///  - [RichBlockExpandableBlockQuotation](https://core.telegram.org/bots/api#richblockexpandableblockquotation)
///  - [RichBlockPullQuotation](https://core.telegram.org/bots/api#richblockpullquotation)
///  - [RichBlockCollage](https://core.telegram.org/bots/api#richblockcollage)
///  - [RichBlockSlideshow](https://core.telegram.org/bots/api#richblockslideshow)
///  - [RichBlockTable](https://core.telegram.org/bots/api#richblocktable)
///  - [RichBlockDetails](https://core.telegram.org/bots/api#richblockdetails)
///  - [RichBlockMap](https://core.telegram.org/bots/api#richblockmap)
///  - [RichBlockButtons](https://core.telegram.org/bots/api#richblockbuttons)
///  - [RichBlockAnimation](https://core.telegram.org/bots/api#richblockanimation)
///  - [RichBlockAudio](https://core.telegram.org/bots/api#richblockaudio)
///  - [RichBlockDocument](https://core.telegram.org/bots/api#richblockdocument)
///  - [RichBlockPhoto](https://core.telegram.org/bots/api#richblockphoto)
///  - [RichBlockVideo](https://core.telegram.org/bots/api#richblockvideo)
///  - [RichBlockVoiceNote](https://core.telegram.org/bots/api#richblockvoicenote)
///  - [RichBlockThinking](https://core.telegram.org/bots/api#richblockthinking)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblock)
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum RichBlock {
    /// A text paragraph, corresponding to the HTML tag `<p>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockparagraph)
    Paragraph(Box<crate::RichBlockParagraph>),
    /// A section heading, corresponding to the HTML tags `<h1>`, `<h2>`, `<h3>`, `<h4>`, `<h5>`, or `<h6>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocksectionheading)
    SectionHeading(Box<crate::RichBlockSectionHeading>),
    /// A preformatted text block, corresponding to the nested HTML tags `<pre>` and `<code>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockpreformatted)
    Preformatted(Box<crate::RichBlockPreformatted>),
    /// A footer, corresponding to the HTML tag `<footer>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockfooter)
    Footer(Box<crate::RichBlockFooter>),
    /// A divider, corresponding to the HTML tag `<hr/>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockdivider)
    Divider(Box<crate::RichBlockDivider>),
    /// A block with a mathematical expression in `LaTeX` format, corresponding to the custom HTML tag `<tg-math-block>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockmathematicalexpression)
    MathematicalExpression(Box<crate::RichBlockMathematicalExpression>),
    /// A block with an anchor, corresponding to the HTML tag `<a>` with the attribute `name`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockanchor)
    Anchor(Box<crate::RichBlockAnchor>),
    /// A list of blocks, corresponding to the HTML tag `<ul>` or `<ol>` with multiple nested tags `<li>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocklist)
    List(Box<crate::RichBlockList>),
    /// A block quotation, corresponding to the HTML tag `<blockquote>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockblockquotation)
    BlockQuotation(Box<crate::RichBlockBlockQuotation>),
    /// A block quotation, corresponding to the HTML tag `<blockquote>` with the custom attribute `"expandable"`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockexpandableblockquotation)
    ExpandableBlockQuotation(Box<crate::RichBlockExpandableBlockQuotation>),
    /// A quotation with centered text, loosely corresponding to the HTML tag `<aside>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockpullquotation)
    PullQuotation(Box<crate::RichBlockPullQuotation>),
    /// A collage, corresponding to the custom HTML tag `<tg-collage>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockcollage)
    Collage(Box<crate::RichBlockCollage>),
    /// A slideshow, corresponding to the custom HTML tag `<tg-slideshow>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockslideshow)
    Slideshow(Box<crate::RichBlockSlideshow>),
    /// A table, corresponding to the HTML tag `<table>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktable)
    Table(Box<crate::RichBlockTable>),
    /// An expandable block for details disclosure, corresponding to the HTML tag `<details>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockdetails)
    Details(Box<crate::RichBlockDetails>),
    /// A block with a map, corresponding to the custom HTML tag `<tg-map>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockmap)
    Map(Box<crate::RichBlockMap>),
    /// A block containing a list of buttons that are shown in one row, corresponding to the custom HTML tag `<tg-button-row>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockbuttons)
    Buttons(Box<crate::RichBlockButtons>),
    /// A block with an animation, corresponding to the HTML tag `<video>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockanimation)
    Animation(Box<crate::RichBlockAnimation>),
    /// A block with a music file, corresponding to the HTML tag `<audio>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockaudio)
    Audio(Box<crate::RichBlockAudio>),
    /// A block with a general file, corresponding to the custom HTML tag `<tg-document>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockdocument)
    Document(Box<crate::RichBlockDocument>),
    /// A block with a photo, corresponding to the HTML tag `<img>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockphoto)
    Photo(Box<crate::RichBlockPhoto>),
    /// A block with a video, corresponding to the HTML tag `<video>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockvideo)
    Video(Box<crate::RichBlockVideo>),
    /// A block with a voice note, corresponding to the HTML tag `<audio>`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockvoicenote)
    VoiceNote(Box<crate::RichBlockVoiceNote>),
    /// A block with a “Thinking…” placeholder, corresponding to the custom HTML tag `<tg-thinking>`. The block may be used only in [sendRichMessageDraft](https://core.telegram.org/bots/api#sendrichmessagedraft); therefore, it can't be received in messages. See [https://t.me/addemoji/AIActions](https://t.me/addemoji/AIActions) for examples of custom emoji that are recommended for usage in the block.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockthinking)
    Thinking(Box<crate::RichBlockThinking>),
    /// A block quotation, corresponding to the HTML tag `<blockquote>` with the custom attribute `"expandable"`.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockexpandableblockquotation)
    ExpandableBlockQuotationWithBlocks(Box<crate::RichBlockExpandableBlockQuotationWithBlocks>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for RichBlock {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl RichBlock {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("anchor") => serde_json::from_value(value).map(Self::Anchor),
            Some("animation") => serde_json::from_value(value).map(Self::Animation),
            Some("audio") => serde_json::from_value(value).map(Self::Audio),
            Some("blockquote") => serde_json::from_value(value).map(Self::BlockQuotation),
            Some("buttons") => serde_json::from_value(value).map(Self::Buttons),
            Some("collage") => serde_json::from_value(value).map(Self::Collage),
            Some("details") => serde_json::from_value(value).map(Self::Details),
            Some("divider") => serde_json::from_value(value).map(Self::Divider),
            Some("document") => serde_json::from_value(value).map(Self::Document),
            Some("expandable_blockquote") => Self::from_tag_9(value),
            Some("footer") => serde_json::from_value(value).map(Self::Footer),
            Some("heading") => serde_json::from_value(value).map(Self::SectionHeading),
            Some("list") => serde_json::from_value(value).map(Self::List),
            Some("map") => serde_json::from_value(value).map(Self::Map),
            Some("mathematical_expression") => {
                serde_json::from_value(value).map(Self::MathematicalExpression)
            }
            Some("paragraph") => serde_json::from_value(value).map(Self::Paragraph),
            Some("photo") => serde_json::from_value(value).map(Self::Photo),
            Some("pre") => serde_json::from_value(value).map(Self::Preformatted),
            Some("pullquote") => serde_json::from_value(value).map(Self::PullQuotation),
            Some("slideshow") => serde_json::from_value(value).map(Self::Slideshow),
            Some("table") => serde_json::from_value(value).map(Self::Table),
            Some("thinking") => serde_json::from_value(value).map(Self::Thinking),
            Some("video") => serde_json::from_value(value).map(Self::Video),
            Some("voice_note") => serde_json::from_value(value).map(Self::VoiceNote),
            _ => Ok(Self::Unknown(value)),
        }
    }
    fn from_tag_9(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        let signatures = [
            value.get("type").is_some() && value.get("text").is_some(),
            value.get("type").is_some() && value.get("blocks").is_some(),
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
            0usize => serde_json::from_value(value).map(Self::ExpandableBlockQuotation),
            1usize => serde_json::from_value(value).map(Self::ExpandableBlockQuotationWithBlocks),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::RichBlockParagraph> for RichBlock {
    fn from(value: crate::RichBlockParagraph) -> Self {
        Self::Paragraph(Box::new(value))
    }
}
impl From<crate::RichBlockSectionHeading> for RichBlock {
    fn from(value: crate::RichBlockSectionHeading) -> Self {
        Self::SectionHeading(Box::new(value))
    }
}
impl From<crate::RichBlockPreformatted> for RichBlock {
    fn from(value: crate::RichBlockPreformatted) -> Self {
        Self::Preformatted(Box::new(value))
    }
}
impl From<crate::RichBlockFooter> for RichBlock {
    fn from(value: crate::RichBlockFooter) -> Self {
        Self::Footer(Box::new(value))
    }
}
impl From<crate::RichBlockDivider> for RichBlock {
    fn from(value: crate::RichBlockDivider) -> Self {
        Self::Divider(Box::new(value))
    }
}
impl From<crate::RichBlockMathematicalExpression> for RichBlock {
    fn from(value: crate::RichBlockMathematicalExpression) -> Self {
        Self::MathematicalExpression(Box::new(value))
    }
}
impl From<crate::RichBlockAnchor> for RichBlock {
    fn from(value: crate::RichBlockAnchor) -> Self {
        Self::Anchor(Box::new(value))
    }
}
impl From<crate::RichBlockList> for RichBlock {
    fn from(value: crate::RichBlockList) -> Self {
        Self::List(Box::new(value))
    }
}
impl From<crate::RichBlockBlockQuotation> for RichBlock {
    fn from(value: crate::RichBlockBlockQuotation) -> Self {
        Self::BlockQuotation(Box::new(value))
    }
}
impl From<crate::RichBlockExpandableBlockQuotation> for RichBlock {
    fn from(value: crate::RichBlockExpandableBlockQuotation) -> Self {
        Self::ExpandableBlockQuotation(Box::new(value))
    }
}
impl From<crate::RichBlockPullQuotation> for RichBlock {
    fn from(value: crate::RichBlockPullQuotation) -> Self {
        Self::PullQuotation(Box::new(value))
    }
}
impl From<crate::RichBlockCollage> for RichBlock {
    fn from(value: crate::RichBlockCollage) -> Self {
        Self::Collage(Box::new(value))
    }
}
impl From<crate::RichBlockSlideshow> for RichBlock {
    fn from(value: crate::RichBlockSlideshow) -> Self {
        Self::Slideshow(Box::new(value))
    }
}
impl From<crate::RichBlockTable> for RichBlock {
    fn from(value: crate::RichBlockTable) -> Self {
        Self::Table(Box::new(value))
    }
}
impl From<crate::RichBlockDetails> for RichBlock {
    fn from(value: crate::RichBlockDetails) -> Self {
        Self::Details(Box::new(value))
    }
}
impl From<crate::RichBlockMap> for RichBlock {
    fn from(value: crate::RichBlockMap) -> Self {
        Self::Map(Box::new(value))
    }
}
impl From<crate::RichBlockButtons> for RichBlock {
    fn from(value: crate::RichBlockButtons) -> Self {
        Self::Buttons(Box::new(value))
    }
}
impl From<crate::RichBlockAnimation> for RichBlock {
    fn from(value: crate::RichBlockAnimation) -> Self {
        Self::Animation(Box::new(value))
    }
}
impl From<crate::RichBlockAudio> for RichBlock {
    fn from(value: crate::RichBlockAudio) -> Self {
        Self::Audio(Box::new(value))
    }
}
impl From<crate::RichBlockDocument> for RichBlock {
    fn from(value: crate::RichBlockDocument) -> Self {
        Self::Document(Box::new(value))
    }
}
impl From<crate::RichBlockPhoto> for RichBlock {
    fn from(value: crate::RichBlockPhoto) -> Self {
        Self::Photo(Box::new(value))
    }
}
impl From<crate::RichBlockVideo> for RichBlock {
    fn from(value: crate::RichBlockVideo) -> Self {
        Self::Video(Box::new(value))
    }
}
impl From<crate::RichBlockVoiceNote> for RichBlock {
    fn from(value: crate::RichBlockVoiceNote) -> Self {
        Self::VoiceNote(Box::new(value))
    }
}
impl From<crate::RichBlockThinking> for RichBlock {
    fn from(value: crate::RichBlockThinking) -> Self {
        Self::Thinking(Box::new(value))
    }
}
impl From<crate::RichBlockExpandableBlockQuotationWithBlocks> for RichBlock {
    fn from(value: crate::RichBlockExpandableBlockQuotationWithBlocks) -> Self {
        Self::ExpandableBlockQuotationWithBlocks(Box::new(value))
    }
}
/// A block with an anchor, corresponding to the HTML tag `<a>` with the attribute `name`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockanchor)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockAnchor {
    /// Type of the block, always “anchor”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockanchor)
    #[serde(rename = "type")]
    pub kind: String,
    /// The name of the anchor
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockanchor)
    pub name: String,
}
/// A block with an animation, corresponding to the HTML tag `<video>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockanimation)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockAnimation {
    /// Type of the block, always “animation”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockanimation)
    #[serde(rename = "type")]
    pub kind: String,
    /// The animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockanimation)
    pub animation: crate::Animation,
    /// _Optional_. _True_, if the media preview is covered by a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockanimation)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_spoiler: bool,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockanimation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
/// A block with a music file, corresponding to the HTML tag `<audio>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockaudio)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockAudio {
    /// Type of the block, always “audio”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockaudio)
    #[serde(rename = "type")]
    pub kind: String,
    /// The audio
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockaudio)
    pub audio: crate::Audio,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockaudio)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
/// A block quotation, corresponding to the HTML tag `<blockquote>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockblockquotation)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockBlockQuotation {
    /// Type of the block, always “blockquote”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockblockquotation)
    #[serde(rename = "type")]
    pub kind: String,
    /// Content of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockblockquotation)
    #[serde(default)]
    pub blocks: Vec<crate::RichBlock>,
    /// _Optional_. Credit of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockblockquotation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<crate::RichText>,
}
/// A block containing a list of buttons that are shown in one row, corresponding to the custom HTML tag `<tg-button-row>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockbuttons)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockButtons {
    /// Type of the block, always “buttons”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockbuttons)
    #[serde(rename = "type")]
    pub kind: String,
    /// The buttons
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockbuttons)
    #[serde(default)]
    pub buttons: Vec<crate::RichMessageButton>,
    /// _Optional_. Horizontal alignment of the buttons. Currently, must be one of “left”, “center”, or “right”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockbuttons)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<crate::InputRichBlockButtonsAlign>,
}
/// Caption of a rich formatted block.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockcaption)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockCaption {
    /// Block caption
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockcaption)
    pub text: crate::RichText,
    /// _Optional_. Block credit which corresponds to the HTML tag `<cite>`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockcaption)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<crate::RichText>,
}
impl RichBlockCaption {
    /// Caption of a rich formatted block.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockcaption)
    #[must_use]
    pub fn new(text: impl Into<crate::RichText>) -> Self {
        Self {
            text: text.into(),
            credit: None,
        }
    }
    /// Block caption
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockcaption)
    #[must_use]
    pub fn text(mut self, value: impl Into<crate::RichText>) -> Self {
        self.text = value.into();
        self
    }
    /// _Optional_. Block credit which corresponds to the HTML tag `<cite>`
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockcaption)
    #[must_use]
    pub fn credit(mut self, value: impl Into<crate::RichText>) -> Self {
        self.credit = Some(value.into());
        self
    }
}
/// A collage, corresponding to the custom HTML tag `<tg-collage>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockcollage)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockCollage {
    /// Type of the block, always “collage”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockcollage)
    #[serde(rename = "type")]
    pub kind: String,
    /// Elements of the collage
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockcollage)
    #[serde(default)]
    pub blocks: Vec<crate::RichBlock>,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockcollage)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
/// An expandable block for details disclosure, corresponding to the HTML tag `<details>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockdetails)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockDetails {
    /// Type of the block, always “details”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockdetails)
    #[serde(rename = "type")]
    pub kind: String,
    /// Always shown summary of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockdetails)
    pub summary: crate::RichText,
    /// Content of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockdetails)
    #[serde(default)]
    pub blocks: Vec<crate::RichBlock>,
    /// _Optional_. _True_, if the content of the block is visible by default
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockdetails)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_open: bool,
}
/// A divider, corresponding to the HTML tag `<hr/>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockdivider)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockDivider {
    /// Type of the block, always “divider”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockdivider)
    #[serde(rename = "type")]
    pub kind: String,
}
/// A block with a general file, corresponding to the custom HTML tag `<tg-document>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockdocument)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockDocument {
    /// Type of the block, always “document”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockdocument)
    #[serde(rename = "type")]
    pub kind: String,
    /// The document
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockdocument)
    pub document: crate::Document,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockdocument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
/// A block quotation, corresponding to the HTML tag `<blockquote>` with the custom attribute `"expandable"`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockexpandableblockquotation)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockExpandableBlockQuotation {
    /// Type of the block, always “`expandable_blockquote`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockexpandableblockquotation)
    #[serde(rename = "type")]
    pub kind: String,
    /// Content of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockexpandableblockquotation)
    pub text: crate::RichText,
    /// _Optional_. Credit of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockexpandableblockquotation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<crate::RichText>,
}
/// A block quotation, corresponding to the HTML tag `<blockquote>` with the custom attribute `"expandable"`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockexpandableblockquotation)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockExpandableBlockQuotationWithBlocks {
    /// Type of the block, always “`expandable_blockquote`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockexpandableblockquotation)
    #[serde(rename = "type")]
    pub kind: String,
    /// Content of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockexpandableblockquotation)
    #[serde(default)]
    pub blocks: Vec<crate::RichBlock>,
    /// _Optional_. Credit of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockexpandableblockquotation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<crate::RichText>,
}
/// A footer, corresponding to the HTML tag `<footer>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockfooter)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockFooter {
    /// Type of the block, always “footer”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockfooter)
    #[serde(rename = "type")]
    pub kind: String,
    /// Text of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockfooter)
    pub text: crate::RichText,
}
/// A list of blocks, corresponding to the HTML tag `<ul>` or `<ol>` with multiple nested tags `<li>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblocklist)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockList {
    /// Type of the block, always “list”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocklist)
    #[serde(rename = "type")]
    pub kind: String,
    /// Items of the list
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocklist)
    #[serde(default)]
    pub items: Vec<crate::RichBlockListItem>,
}
/// An item of a list.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblocklistitem)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockListItem {
    /// Label of the item
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocklistitem)
    pub label: String,
    /// The content of the item
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocklistitem)
    #[serde(default)]
    pub blocks: Vec<crate::RichBlock>,
    /// _Optional_. _True_, if the item has a checkbox
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocklistitem)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_checkbox: bool,
    /// _Optional_. _True_, if the item has a checked checkbox
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocklistitem)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_checked: bool,
    /// _Optional_. For ordered lists, the numeric value of the item label
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocklistitem)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<i64>,
    /// _Optional_. For ordered lists, the type of the item label; must be one of “a” for lowercase letters, “A” for uppercase letters, “i” for lowercase Roman numerals, “I” for uppercase Roman numerals, or “1” for decimal numbers
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocklistitem)
    #[serde(rename = "type")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<crate::InputRichBlockListItemType>,
}
/// A block with a map, corresponding to the custom HTML tag `<tg-map>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockmap)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockMap {
    /// Type of the block, always “map”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockmap)
    #[serde(rename = "type")]
    pub kind: String,
    /// Location of the center of the map
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockmap)
    pub location: crate::Location,
    /// Map zoom level
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockmap)
    pub zoom: i64,
    /// Expected width of the map
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockmap)
    pub width: i64,
    /// Expected height of the map
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockmap)
    pub height: i64,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockmap)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
/// A block with a mathematical expression in `LaTeX` format, corresponding to the custom HTML tag `<tg-math-block>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockmathematicalexpression)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockMathematicalExpression {
    /// Type of the block, always “`mathematical_expression`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockmathematicalexpression)
    #[serde(rename = "type")]
    pub kind: String,
    /// The mathematical expression in `LaTeX` format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockmathematicalexpression)
    pub expression: String,
}
/// A text paragraph, corresponding to the HTML tag `<p>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockparagraph)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockParagraph {
    /// Type of the block, always “paragraph”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockparagraph)
    #[serde(rename = "type")]
    pub kind: String,
    /// Text of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockparagraph)
    pub text: crate::RichText,
}
/// A block with a photo, corresponding to the HTML tag `<img>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockphoto)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockPhoto {
    /// Type of the block, always “photo”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockphoto)
    #[serde(rename = "type")]
    pub kind: String,
    /// Available sizes of the photo
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockphoto)
    #[serde(default)]
    pub photo: Vec<crate::PhotoSize>,
    /// _Optional_. _True_, if the media preview is covered by a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockphoto)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_spoiler: bool,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockphoto)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
/// A preformatted text block, corresponding to the nested HTML tags `<pre>` and `<code>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockpreformatted)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockPreformatted {
    /// Type of the block, always “pre”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockpreformatted)
    #[serde(rename = "type")]
    pub kind: String,
    /// Text of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockpreformatted)
    pub text: crate::RichText,
    /// _Optional_. The programming language of the text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockpreformatted)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}
/// A quotation with centered text, loosely corresponding to the HTML tag `<aside>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockpullquotation)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockPullQuotation {
    /// Type of the block, always “pullquote”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockpullquotation)
    #[serde(rename = "type")]
    pub kind: String,
    /// Text of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockpullquotation)
    pub text: crate::RichText,
    /// _Optional_. Credit of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockpullquotation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<crate::RichText>,
}
/// A section heading, corresponding to the HTML tags `<h1>`, `<h2>`, `<h3>`, `<h4>`, `<h5>`, or `<h6>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblocksectionheading)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockSectionHeading {
    /// Type of the block, always “heading”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocksectionheading)
    #[serde(rename = "type")]
    pub kind: String,
    /// Text of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocksectionheading)
    pub text: crate::RichText,
    /// Relative size of the text font; 1-6, 1 is the largest, 6 is the smallest
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocksectionheading)
    pub size: i64,
}
/// A slideshow, corresponding to the custom HTML tag `<tg-slideshow>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockslideshow)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockSlideshow {
    /// Type of the block, always “slideshow”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockslideshow)
    #[serde(rename = "type")]
    pub kind: String,
    /// Elements of the slideshow
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockslideshow)
    #[serde(default)]
    pub blocks: Vec<crate::RichBlock>,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockslideshow)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
/// A table, corresponding to the HTML tag `<table>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktable)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockTable {
    /// Type of the block, always “table”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktable)
    #[serde(rename = "type")]
    pub kind: String,
    /// Cells of the table
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktable)
    #[serde(default)]
    pub cells: Vec<Vec<crate::RichBlockTableCell>>,
    /// _Optional_. _True_, if the table has borders
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktable)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_bordered: bool,
    /// _Optional_. _True_, if the table is striped
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktable)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_striped: bool,
    /// _Optional_. _True_, if table cells have smaller indents
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktable)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_compact: bool,
    /// _Optional_. Caption of the table
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktable)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichText>,
}
/// Cell in a table.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktablecell)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockTableCell {
    /// _Optional_. Text in the cell. If omitted, then the cell is invisible.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktablecell)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<crate::RichText>,
    /// _Optional_. _True_, if the cell is a header cell
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktablecell)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_header: bool,
    /// _Optional_. The number of columns the cell spans if it is bigger than 1
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktablecell)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colspan: Option<i64>,
    /// _Optional_. The number of rows the cell spans if it is bigger than 1
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktablecell)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rowspan: Option<i64>,
    /// Horizontal cell content alignment. Currently, must be one of “left”, “center”, or “right”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktablecell)
    pub align: crate::InputRichBlockButtonsAlign,
    /// Vertical cell content alignment. Currently, must be one of “top”, “middle”, or “bottom”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktablecell)
    pub valign: crate::RichBlockTableCellValign,
}
impl RichBlockTableCell {
    /// Cell in a table.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktablecell)
    #[must_use]
    pub fn new(
        align: impl Into<crate::InputRichBlockButtonsAlign>,
        valign: impl Into<crate::RichBlockTableCellValign>,
    ) -> Self {
        Self {
            text: None,
            is_header: false,
            colspan: None,
            rowspan: None,
            align: align.into(),
            valign: valign.into(),
        }
    }
    /// _Optional_. Text in the cell. If omitted, then the cell is invisible.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktablecell)
    #[must_use]
    pub fn text(mut self, value: impl Into<crate::RichText>) -> Self {
        self.text = Some(value.into());
        self
    }
    /// _Optional_. _True_, if the cell is a header cell
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktablecell)
    #[must_use]
    pub fn is_header(mut self, value: impl Into<bool>) -> Self {
        self.is_header = value.into();
        self
    }
    /// _Optional_. The number of columns the cell spans if it is bigger than 1
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktablecell)
    #[must_use]
    pub fn colspan(mut self, value: impl Into<i64>) -> Self {
        self.colspan = Some(value.into());
        self
    }
    /// _Optional_. The number of rows the cell spans if it is bigger than 1
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktablecell)
    #[must_use]
    pub fn rowspan(mut self, value: impl Into<i64>) -> Self {
        self.rowspan = Some(value.into());
        self
    }
    /// Horizontal cell content alignment. Currently, must be one of “left”, “center”, or “right”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktablecell)
    #[must_use]
    pub fn align(mut self, value: impl Into<crate::InputRichBlockButtonsAlign>) -> Self {
        self.align = value.into();
        self
    }
    /// Vertical cell content alignment. Currently, must be one of “top”, “middle”, or “bottom”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktablecell)
    #[must_use]
    pub fn valign(mut self, value: impl Into<crate::RichBlockTableCellValign>) -> Self {
        self.valign = value.into();
        self
    }
}
/// Vertical cell content alignment. Currently, must be one of “top”, “middle”, or “bottom”.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblocktablecell)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RichBlockTableCellValign {
    Bottom,
    Middle,
    Top,
    Unknown(String),
}
impl AsRef<str> for RichBlockTableCellValign {
    fn as_ref(&self) -> &str {
        match self {
            Self::Bottom => "bottom",
            Self::Middle => "middle",
            Self::Top => "top",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for RichBlockTableCellValign {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for RichBlockTableCellValign {
    fn from(value: &str) -> Self {
        match value {
            "bottom" => Self::Bottom,
            "middle" => Self::Middle,
            "top" => Self::Top,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for RichBlockTableCellValign {
    fn from(value: String) -> Self {
        match value.as_str() {
            "bottom" => Self::Bottom,
            "middle" => Self::Middle,
            "top" => Self::Top,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for RichBlockTableCellValign {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for RichBlockTableCellValign {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for RichBlockTableCellValign {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// A block with a “Thinking…” placeholder, corresponding to the custom HTML tag `<tg-thinking>`. The block may be used only in [sendRichMessageDraft](https://core.telegram.org/bots/api#sendrichmessagedraft); therefore, it can't be received in messages. See [https://t.me/addemoji/AIActions](https://t.me/addemoji/AIActions) for examples of custom emoji that are recommended for usage in the block.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockthinking)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockThinking {
    /// Type of the block, always “thinking”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockthinking)
    #[serde(rename = "type")]
    pub kind: String,
    /// Text of the block. See [https://t.me/addemoji/AIActions](https://t.me/addemoji/AIActions) for examples of custom emoji that are recommended for usage in the block.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockthinking)
    pub text: crate::RichText,
}
/// A block with a video, corresponding to the HTML tag `<video>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockvideo)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockVideo {
    /// Type of the block, always “video”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockvideo)
    #[serde(rename = "type")]
    pub kind: String,
    /// The video
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockvideo)
    pub video: crate::Video,
    /// _Optional_. _True_, if the media preview is covered by a spoiler animation
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockvideo)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_spoiler: bool,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockvideo)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
/// A block with a voice note, corresponding to the HTML tag `<audio>`.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richblockvoicenote)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichBlockVoiceNote {
    /// Type of the block, always “`voice_note`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockvoicenote)
    #[serde(rename = "type")]
    pub kind: String,
    /// The voice note
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockvoicenote)
    pub voice_note: crate::Voice,
    /// _Optional_. Caption of the block
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richblockvoicenote)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::RichBlockCaption>,
}
/// Rich formatted message.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richmessage)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichMessage {
    /// Content of the message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessage)
    #[serde(default)]
    pub blocks: Vec<crate::RichBlock>,
    /// _Optional_. _True_, if the rich message must be shown right-to-left
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessage)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_rtl: Option<bool>,
}
/// This object represents a button in a [RichMessage](https://core.telegram.org/bots/api#richmessage). Exactly one of the fields other than _text_ and _style_ must be used to specify the type of the button.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichMessageButton {
    /// Text of the button. May contain only plain text, [RichTextCustomEmoji](https://core.telegram.org/bots/api#richtextcustomemoji) and [RichTextDateTime](https://core.telegram.org/bots/api#richtextdatetime) entities.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    pub text: Box<crate::RichText>,
    /// _Optional_. Style of the button. Must be one of “danger”, “success”, “primary”, or “link” (the button is shown as a regular link without borders). Apps may use theme-specific colors for the button background and text based on the style. The style “link” is allowed only for callback buttons.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<crate::RichMessageButtonStyle>,
    /// _Optional_. HTTP or tg:// URL to be opened when the button is pressed. Links `tg://user?id=<user_id>` can be used to mention a user by their identifier without using a username, if this is allowed by their privacy settings.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// _Optional_. Data to be sent in a [callback query](https://core.telegram.org/bots/api#callbackquery) to the bot when the button is pressed, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_data: Option<String>,
    /// _Optional_. Description of the [Web App](https://core.telegram.org/bots/webapps) that will be launched when the user presses the button. The Web App will be able to send an arbitrary message on behalf of the user using the method [answerWebAppQuery](https://core.telegram.org/bots/api#answerwebappquery). Available only in private chats between a user and the bot. Not supported for messages sent on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app: Option<crate::WebAppInfo>,
    /// _Optional_. An HTTPS URL used to automatically authorize the user. Can be used as a replacement for the [Telegram Login Widget](https://core.telegram.org/widgets/login). Not supported for ephemeral messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login_url: Option<crate::LoginUrl>,
    /// _Optional_. If set, pressing the button will prompt the user to select one of their chats, open that chat and insert the bot's username and the specified inline query in the input field. May be empty, in which case just the bot's username will be inserted. Not supported for messages sent in channel direct messages chats and on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query: Option<String>,
    /// _Optional_. If set, pressing the button will insert the bot's username and the specified inline query in the current chat's input field. May be empty, in which case only the bot's username will be inserted. Not supported in channels and for messages sent in channel direct messages chats and on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query_current_chat: Option<String>,
    /// _Optional_. If set, pressing the button will prompt the user to select one of their chats of the specified type, open that chat and insert the bot's username and the specified inline query in the input field. Not supported for messages sent in channel direct messages chats and on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch_inline_query_chosen_chat: Option<crate::SwitchInlineQueryChosenChat>,
    /// _Optional_. A button that copies the specified text to the clipboard
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_text: Option<crate::CopyTextButton>,
    /// _Optional_. If set, then the button is disabled and does nothing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled: Option<crate::DisabledButton>,
}
impl RichMessageButton {
    /// This object represents a button in a [RichMessage](https://core.telegram.org/bots/api#richmessage). Exactly one of the fields other than _text_ and _style_ must be used to specify the type of the button.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>) -> Self {
        Self {
            text: text.into(),
            style: None,
            url: None,
            callback_data: None,
            web_app: None,
            login_url: None,
            switch_inline_query: None,
            switch_inline_query_current_chat: None,
            switch_inline_query_chosen_chat: None,
            copy_text: None,
            disabled: None,
        }
    }
    /// Text of the button. May contain only plain text, [RichTextCustomEmoji](https://core.telegram.org/bots/api#richtextcustomemoji) and [RichTextDateTime](https://core.telegram.org/bots/api#richtextdatetime) entities.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
    /// _Optional_. Style of the button. Must be one of “danger”, “success”, “primary”, or “link” (the button is shown as a regular link without borders). Apps may use theme-specific colors for the button background and text based on the style. The style “link” is allowed only for callback buttons.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[must_use]
    pub fn style(mut self, value: impl Into<crate::RichMessageButtonStyle>) -> Self {
        self.style = Some(value.into());
        self
    }
    /// _Optional_. HTTP or tg:// URL to be opened when the button is pressed. Links `tg://user?id=<user_id>` can be used to mention a user by their identifier without using a username, if this is allowed by their privacy settings.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }
    /// _Optional_. Data to be sent in a [callback query](https://core.telegram.org/bots/api#callbackquery) to the bot when the button is pressed, 1-64 bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[must_use]
    pub fn callback_data(mut self, value: impl Into<String>) -> Self {
        self.callback_data = Some(value.into());
        self
    }
    /// _Optional_. Description of the [Web App](https://core.telegram.org/bots/webapps) that will be launched when the user presses the button. The Web App will be able to send an arbitrary message on behalf of the user using the method [answerWebAppQuery](https://core.telegram.org/bots/api#answerwebappquery). Available only in private chats between a user and the bot. Not supported for messages sent on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[must_use]
    pub fn web_app(mut self, value: impl Into<crate::WebAppInfo>) -> Self {
        self.web_app = Some(value.into());
        self
    }
    /// _Optional_. An HTTPS URL used to automatically authorize the user. Can be used as a replacement for the [Telegram Login Widget](https://core.telegram.org/widgets/login). Not supported for ephemeral messages.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[must_use]
    pub fn login_url(mut self, value: impl Into<crate::LoginUrl>) -> Self {
        self.login_url = Some(value.into());
        self
    }
    /// _Optional_. If set, pressing the button will prompt the user to select one of their chats, open that chat and insert the bot's username and the specified inline query in the input field. May be empty, in which case just the bot's username will be inserted. Not supported for messages sent in channel direct messages chats and on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[must_use]
    pub fn switch_inline_query(mut self, value: impl Into<String>) -> Self {
        self.switch_inline_query = Some(value.into());
        self
    }
    /// _Optional_. If set, pressing the button will insert the bot's username and the specified inline query in the current chat's input field. May be empty, in which case only the bot's username will be inserted. Not supported in channels and for messages sent in channel direct messages chats and on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[must_use]
    pub fn switch_inline_query_current_chat(mut self, value: impl Into<String>) -> Self {
        self.switch_inline_query_current_chat = Some(value.into());
        self
    }
    /// _Optional_. If set, pressing the button will prompt the user to select one of their chats of the specified type, open that chat and insert the bot's username and the specified inline query in the input field. Not supported for messages sent in channel direct messages chats and on behalf of a business account.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[must_use]
    pub fn switch_inline_query_chosen_chat(
        mut self,
        value: impl Into<crate::SwitchInlineQueryChosenChat>,
    ) -> Self {
        self.switch_inline_query_chosen_chat = Some(value.into());
        self
    }
    /// _Optional_. A button that copies the specified text to the clipboard
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[must_use]
    pub fn copy_text(mut self, value: impl Into<crate::CopyTextButton>) -> Self {
        self.copy_text = Some(value.into());
        self
    }
    /// _Optional_. If set, then the button is disabled and does nothing
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
    #[must_use]
    pub fn disabled(mut self, value: impl Into<crate::DisabledButton>) -> Self {
        self.disabled = Some(value.into());
        self
    }
}
/// _Optional_. Style of the button. Must be one of “danger”, “success”, “primary”, or “link” (the button is shown as a regular link without borders). Apps may use theme-specific colors for the button background and text based on the style. The style “link” is allowed only for callback buttons.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richmessagebutton)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RichMessageButtonStyle {
    Danger,
    Link,
    Primary,
    Success,
    Unknown(String),
}
impl AsRef<str> for RichMessageButtonStyle {
    fn as_ref(&self) -> &str {
        match self {
            Self::Danger => "danger",
            Self::Link => "link",
            Self::Primary => "primary",
            Self::Success => "success",
            Self::Unknown(value) => value,
        }
    }
}
impl std::fmt::Display for RichMessageButtonStyle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl From<&str> for RichMessageButtonStyle {
    fn from(value: &str) -> Self {
        match value {
            "danger" => Self::Danger,
            "link" => Self::Link,
            "primary" => Self::Primary,
            "success" => Self::Success,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}
impl From<String> for RichMessageButtonStyle {
    fn from(value: String) -> Self {
        match value.as_str() {
            "danger" => Self::Danger,
            "link" => Self::Link,
            "primary" => Self::Primary,
            "success" => Self::Success,
            _ => Self::Unknown(value),
        }
    }
}
impl std::str::FromStr for RichMessageButtonStyle {
    type Err = std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl serde::Serialize for RichMessageButtonStyle {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}
impl<'de> serde::Deserialize<'de> for RichMessageButtonStyle {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
    }
}
/// This object represents a rich formatted text. Currently, it can be either a String for plain text, an Array of [RichText](https://core.telegram.org/bots/api#richtext), or any of the following types:
///
/// - [RichTextBold](https://core.telegram.org/bots/api#richtextbold)
///  - [RichTextItalic](https://core.telegram.org/bots/api#richtextitalic)
///  - [RichTextUnderline](https://core.telegram.org/bots/api#richtextunderline)
///  - [RichTextStrikethrough](https://core.telegram.org/bots/api#richtextstrikethrough)
///  - [RichTextSpoiler](https://core.telegram.org/bots/api#richtextspoiler)
///  - [RichTextDateTime](https://core.telegram.org/bots/api#richtextdatetime)
///  - [RichTextTextMention](https://core.telegram.org/bots/api#richtexttextmention)
///  - [RichTextSubscript](https://core.telegram.org/bots/api#richtextsubscript)
///  - [RichTextSuperscript](https://core.telegram.org/bots/api#richtextsuperscript)
///  - [RichTextMarked](https://core.telegram.org/bots/api#richtextmarked)
///  - [RichTextCode](https://core.telegram.org/bots/api#richtextcode)
///  - [RichTextCustomEmoji](https://core.telegram.org/bots/api#richtextcustomemoji)
///  - [RichTextMathematicalExpression](https://core.telegram.org/bots/api#richtextmathematicalexpression)
///  - [RichTextUrl](https://core.telegram.org/bots/api#richtexturl)
///  - [RichTextEmailAddress](https://core.telegram.org/bots/api#richtextemailaddress)
///  - [RichTextPhoneNumber](https://core.telegram.org/bots/api#richtextphonenumber)
///  - [RichTextBankCardNumber](https://core.telegram.org/bots/api#richtextbankcardnumber)
///  - [RichTextTonAddress](https://core.telegram.org/bots/api#richtexttonaddress)
///  - [RichTextMention](https://core.telegram.org/bots/api#richtextmention)
///  - [RichTextHashtag](https://core.telegram.org/bots/api#richtexthashtag)
///  - [RichTextCashtag](https://core.telegram.org/bots/api#richtextcashtag)
///  - [RichTextBotCommand](https://core.telegram.org/bots/api#richtextbotcommand)
///  - [RichTextButton](https://core.telegram.org/bots/api#richtextbutton)
///  - [RichTextAnchor](https://core.telegram.org/bots/api#richtextanchor)
///  - [RichTextAnchorLink](https://core.telegram.org/bots/api#richtextanchorlink)
///  - [RichTextReference](https://core.telegram.org/bots/api#richtextreference)
///  - [RichTextReferenceLink](https://core.telegram.org/bots/api#richtextreferencelink)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtext)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum RichText {
    String(String),
    Array(Vec<crate::RichText>),
    /// A bold text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbold)
    Bold(Box<crate::RichTextBold>),
    /// An italicized text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextitalic)
    Italic(Box<crate::RichTextItalic>),
    /// An underlined text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextunderline)
    Underline(Box<crate::RichTextUnderline>),
    /// A strikethrough text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextstrikethrough)
    Strikethrough(Box<crate::RichTextStrikethrough>),
    /// A text covered by a spoiler.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextspoiler)
    Spoiler(Box<crate::RichTextSpoiler>),
    /// Formatted date and time.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextdatetime)
    DateTime(Box<crate::RichTextDateTime>),
    /// A mention of a Telegram user by their identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttextmention)
    TextMention(Box<crate::RichTextTextMention>),
    /// A subscript text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextsubscript)
    Subscript(Box<crate::RichTextSubscript>),
    /// A superscript text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextsuperscript)
    Superscript(Box<crate::RichTextSuperscript>),
    /// A marked text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmarked)
    Marked(Box<crate::RichTextMarked>),
    /// A monowidth text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcode)
    Code(Box<crate::RichTextCode>),
    /// A custom emoji.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcustomemoji)
    CustomEmoji(Box<crate::RichTextCustomEmoji>),
    /// A mathematical expression.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmathematicalexpression)
    MathematicalExpression(Box<crate::RichTextMathematicalExpression>),
    /// A text with a link.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexturl)
    Url(Box<crate::RichTextUrl>),
    /// A text with an email address.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextemailaddress)
    EmailAddress(Box<crate::RichTextEmailAddress>),
    /// A text with a phone number.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextphonenumber)
    PhoneNumber(Box<crate::RichTextPhoneNumber>),
    /// A text with a bank card number.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbankcardnumber)
    BankCardNumber(Box<crate::RichTextBankCardNumber>),
    /// An address in the TON blockchain.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttonaddress)
    TonAddress(Box<crate::RichTextTonAddress>),
    /// A mention by a username.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmention)
    Mention(Box<crate::RichTextMention>),
    /// A hashtag.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexthashtag)
    Hashtag(Box<crate::RichTextHashtag>),
    /// A cashtag.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcashtag)
    Cashtag(Box<crate::RichTextCashtag>),
    /// A bot command.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbotcommand)
    BotCommand(Box<crate::RichTextBotCommand>),
    /// A button.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbutton)
    Button(Box<crate::RichTextButton>),
    /// An anchor.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextanchor)
    Anchor(Box<crate::RichTextAnchor>),
    /// A link to an anchor.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextanchorlink)
    AnchorLink(Box<crate::RichTextAnchorLink>),
    /// A reference.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreference)
    Reference(Box<crate::RichTextReference>),
    /// A link to a reference.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreferencelink)
    ReferenceLink(Box<crate::RichTextReferenceLink>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for RichText {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl RichText {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        if let serde_json::Value::String(value) = value {
            return Ok(Self::String(value));
        }
        if value.is_array() {
            return serde_json::from_value(value).map(Self::Array);
        }
        match value.get("type").and_then(serde_json::Value::as_str) {
            Some("anchor") => serde_json::from_value(value).map(Self::Anchor),
            Some("anchor_link") => serde_json::from_value(value).map(Self::AnchorLink),
            Some("bank_card_number") => serde_json::from_value(value).map(Self::BankCardNumber),
            Some("bold") => serde_json::from_value(value).map(Self::Bold),
            Some("bot_command") => serde_json::from_value(value).map(Self::BotCommand),
            Some("button") => serde_json::from_value(value).map(Self::Button),
            Some("cashtag") => serde_json::from_value(value).map(Self::Cashtag),
            Some("code") => serde_json::from_value(value).map(Self::Code),
            Some("custom_emoji") => serde_json::from_value(value).map(Self::CustomEmoji),
            Some("date_time") => serde_json::from_value(value).map(Self::DateTime),
            Some("email_address") => serde_json::from_value(value).map(Self::EmailAddress),
            Some("hashtag") => serde_json::from_value(value).map(Self::Hashtag),
            Some("italic") => serde_json::from_value(value).map(Self::Italic),
            Some("marked") => serde_json::from_value(value).map(Self::Marked),
            Some("mathematical_expression") => {
                serde_json::from_value(value).map(Self::MathematicalExpression)
            }
            Some("mention") => serde_json::from_value(value).map(Self::Mention),
            Some("phone_number") => serde_json::from_value(value).map(Self::PhoneNumber),
            Some("reference") => serde_json::from_value(value).map(Self::Reference),
            Some("reference_link") => serde_json::from_value(value).map(Self::ReferenceLink),
            Some("spoiler") => serde_json::from_value(value).map(Self::Spoiler),
            Some("strikethrough") => serde_json::from_value(value).map(Self::Strikethrough),
            Some("subscript") => serde_json::from_value(value).map(Self::Subscript),
            Some("superscript") => serde_json::from_value(value).map(Self::Superscript),
            Some("text_mention") => serde_json::from_value(value).map(Self::TextMention),
            Some("ton_address") => serde_json::from_value(value).map(Self::TonAddress),
            Some("underline") => serde_json::from_value(value).map(Self::Underline),
            Some("url") => serde_json::from_value(value).map(Self::Url),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<String> for RichText {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}
impl From<&str> for RichText {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}
impl From<Vec<crate::RichText>> for RichText {
    fn from(value: Vec<crate::RichText>) -> Self {
        Self::Array(value)
    }
}
impl From<crate::RichTextBold> for RichText {
    fn from(value: crate::RichTextBold) -> Self {
        Self::Bold(Box::new(value))
    }
}
impl From<crate::RichTextItalic> for RichText {
    fn from(value: crate::RichTextItalic) -> Self {
        Self::Italic(Box::new(value))
    }
}
impl From<crate::RichTextUnderline> for RichText {
    fn from(value: crate::RichTextUnderline) -> Self {
        Self::Underline(Box::new(value))
    }
}
impl From<crate::RichTextStrikethrough> for RichText {
    fn from(value: crate::RichTextStrikethrough) -> Self {
        Self::Strikethrough(Box::new(value))
    }
}
impl From<crate::RichTextSpoiler> for RichText {
    fn from(value: crate::RichTextSpoiler) -> Self {
        Self::Spoiler(Box::new(value))
    }
}
impl From<crate::RichTextDateTime> for RichText {
    fn from(value: crate::RichTextDateTime) -> Self {
        Self::DateTime(Box::new(value))
    }
}
impl From<crate::RichTextTextMention> for RichText {
    fn from(value: crate::RichTextTextMention) -> Self {
        Self::TextMention(Box::new(value))
    }
}
impl From<crate::RichTextSubscript> for RichText {
    fn from(value: crate::RichTextSubscript) -> Self {
        Self::Subscript(Box::new(value))
    }
}
impl From<crate::RichTextSuperscript> for RichText {
    fn from(value: crate::RichTextSuperscript) -> Self {
        Self::Superscript(Box::new(value))
    }
}
impl From<crate::RichTextMarked> for RichText {
    fn from(value: crate::RichTextMarked) -> Self {
        Self::Marked(Box::new(value))
    }
}
impl From<crate::RichTextCode> for RichText {
    fn from(value: crate::RichTextCode) -> Self {
        Self::Code(Box::new(value))
    }
}
impl From<crate::RichTextCustomEmoji> for RichText {
    fn from(value: crate::RichTextCustomEmoji) -> Self {
        Self::CustomEmoji(Box::new(value))
    }
}
impl From<crate::RichTextMathematicalExpression> for RichText {
    fn from(value: crate::RichTextMathematicalExpression) -> Self {
        Self::MathematicalExpression(Box::new(value))
    }
}
impl From<crate::RichTextUrl> for RichText {
    fn from(value: crate::RichTextUrl) -> Self {
        Self::Url(Box::new(value))
    }
}
impl From<crate::RichTextEmailAddress> for RichText {
    fn from(value: crate::RichTextEmailAddress) -> Self {
        Self::EmailAddress(Box::new(value))
    }
}
impl From<crate::RichTextPhoneNumber> for RichText {
    fn from(value: crate::RichTextPhoneNumber) -> Self {
        Self::PhoneNumber(Box::new(value))
    }
}
impl From<crate::RichTextBankCardNumber> for RichText {
    fn from(value: crate::RichTextBankCardNumber) -> Self {
        Self::BankCardNumber(Box::new(value))
    }
}
impl From<crate::RichTextTonAddress> for RichText {
    fn from(value: crate::RichTextTonAddress) -> Self {
        Self::TonAddress(Box::new(value))
    }
}
impl From<crate::RichTextMention> for RichText {
    fn from(value: crate::RichTextMention) -> Self {
        Self::Mention(Box::new(value))
    }
}
impl From<crate::RichTextHashtag> for RichText {
    fn from(value: crate::RichTextHashtag) -> Self {
        Self::Hashtag(Box::new(value))
    }
}
impl From<crate::RichTextCashtag> for RichText {
    fn from(value: crate::RichTextCashtag) -> Self {
        Self::Cashtag(Box::new(value))
    }
}
impl From<crate::RichTextBotCommand> for RichText {
    fn from(value: crate::RichTextBotCommand) -> Self {
        Self::BotCommand(Box::new(value))
    }
}
impl From<crate::RichTextButton> for RichText {
    fn from(value: crate::RichTextButton) -> Self {
        Self::Button(Box::new(value))
    }
}
impl From<crate::RichTextAnchor> for RichText {
    fn from(value: crate::RichTextAnchor) -> Self {
        Self::Anchor(Box::new(value))
    }
}
impl From<crate::RichTextAnchorLink> for RichText {
    fn from(value: crate::RichTextAnchorLink) -> Self {
        Self::AnchorLink(Box::new(value))
    }
}
impl From<crate::RichTextReference> for RichText {
    fn from(value: crate::RichTextReference) -> Self {
        Self::Reference(Box::new(value))
    }
}
impl From<crate::RichTextReferenceLink> for RichText {
    fn from(value: crate::RichTextReferenceLink) -> Self {
        Self::ReferenceLink(Box::new(value))
    }
}
/// An anchor.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextanchor)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextAnchor {
    /// Type of the rich text, always “anchor”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextanchor)
    #[serde(rename = "type")]
    pub kind: String,
    /// The name of the anchor
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextanchor)
    pub name: String,
}
impl RichTextAnchor {
    /// An anchor.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextanchor)
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            kind: ("anchor").into(),
            name: name.into(),
        }
    }
    /// The name of the anchor
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextanchor)
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self
    }
}
/// A link to an anchor.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextanchorlink)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextAnchorLink {
    /// Type of the rich text, always “`anchor_link`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextanchorlink)
    #[serde(rename = "type")]
    pub kind: String,
    /// The link text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextanchorlink)
    pub text: Box<crate::RichText>,
    /// The name of the anchor. If the name is empty, then the link brings the user back to the top of the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextanchorlink)
    pub anchor_name: String,
}
impl RichTextAnchorLink {
    /// A link to an anchor.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextanchorlink)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>, anchor_name: impl Into<String>) -> Self {
        Self {
            kind: ("anchor_link").into(),
            text: text.into(),
            anchor_name: anchor_name.into(),
        }
    }
    /// The link text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextanchorlink)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
    /// The name of the anchor. If the name is empty, then the link brings the user back to the top of the message.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextanchorlink)
    #[must_use]
    pub fn anchor_name(mut self, value: impl Into<String>) -> Self {
        self.anchor_name = value.into();
        self
    }
}
/// A text with a bank card number.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbankcardnumber)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextBankCardNumber {
    /// Type of the rich text, always “`bank_card_number`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbankcardnumber)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbankcardnumber)
    pub text: Box<crate::RichText>,
    /// The bank card number
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbankcardnumber)
    pub bank_card_number: String,
}
impl RichTextBankCardNumber {
    /// A text with a bank card number.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbankcardnumber)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>, bank_card_number: impl Into<String>) -> Self {
        Self {
            kind: ("bank_card_number").into(),
            text: text.into(),
            bank_card_number: bank_card_number.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbankcardnumber)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
    /// The bank card number
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbankcardnumber)
    #[must_use]
    pub fn bank_card_number(mut self, value: impl Into<String>) -> Self {
        self.bank_card_number = value.into();
        self
    }
}
/// A bold text.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbold)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextBold {
    /// Type of the rich text, always “bold”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbold)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbold)
    pub text: Box<crate::RichText>,
}
impl RichTextBold {
    /// A bold text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbold)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>) -> Self {
        Self {
            kind: ("bold").into(),
            text: text.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbold)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
}
/// A bot command.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbotcommand)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextBotCommand {
    /// Type of the rich text, always “`bot_command`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbotcommand)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbotcommand)
    pub text: Box<crate::RichText>,
    /// The bot command
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbotcommand)
    pub bot_command: String,
}
impl RichTextBotCommand {
    /// A bot command.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbotcommand)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>, bot_command: impl Into<String>) -> Self {
        Self {
            kind: ("bot_command").into(),
            text: text.into(),
            bot_command: bot_command.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbotcommand)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
    /// The bot command
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbotcommand)
    #[must_use]
    pub fn bot_command(mut self, value: impl Into<String>) -> Self {
        self.bot_command = value.into();
        self
    }
}
/// A button.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbutton)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextButton {
    /// Type of the rich text, always “button”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbutton)
    #[serde(rename = "type")]
    pub kind: String,
    /// The button
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbutton)
    pub button: Box<crate::RichMessageButton>,
}
impl RichTextButton {
    /// A button.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbutton)
    #[must_use]
    pub fn new(button: impl Into<Box<crate::RichMessageButton>>) -> Self {
        Self {
            kind: ("button").into(),
            button: button.into(),
        }
    }
    /// The button
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextbutton)
    #[must_use]
    pub fn button(mut self, value: impl Into<Box<crate::RichMessageButton>>) -> Self {
        self.button = value.into();
        self
    }
}
/// A cashtag.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcashtag)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextCashtag {
    /// Type of the rich text, always “cashtag”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcashtag)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcashtag)
    pub text: Box<crate::RichText>,
    /// The cashtag
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcashtag)
    pub cashtag: String,
}
impl RichTextCashtag {
    /// A cashtag.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcashtag)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>, cashtag: impl Into<String>) -> Self {
        Self {
            kind: ("cashtag").into(),
            text: text.into(),
            cashtag: cashtag.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcashtag)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
    /// The cashtag
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcashtag)
    #[must_use]
    pub fn cashtag(mut self, value: impl Into<String>) -> Self {
        self.cashtag = value.into();
        self
    }
}
/// A monowidth text.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcode)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextCode {
    /// Type of the rich text, always “code”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcode)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcode)
    pub text: Box<crate::RichText>,
}
impl RichTextCode {
    /// A monowidth text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcode)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>) -> Self {
        Self {
            kind: ("code").into(),
            text: text.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcode)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
}
/// A custom emoji.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcustomemoji)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextCustomEmoji {
    /// Type of the rich text, always “`custom_emoji`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcustomemoji)
    #[serde(rename = "type")]
    pub kind: String,
    /// Unique identifier of the custom emoji. Use [getCustomEmojiStickers](https://core.telegram.org/bots/api#getcustomemojistickers) to get full information about the sticker.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcustomemoji)
    pub custom_emoji_id: String,
    /// Alternative emoji for the custom emoji
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcustomemoji)
    pub alternative_text: String,
}
impl RichTextCustomEmoji {
    /// A custom emoji.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcustomemoji)
    #[must_use]
    pub fn new(custom_emoji_id: impl Into<String>, alternative_text: impl Into<String>) -> Self {
        Self {
            kind: ("custom_emoji").into(),
            custom_emoji_id: custom_emoji_id.into(),
            alternative_text: alternative_text.into(),
        }
    }
    /// Unique identifier of the custom emoji. Use [getCustomEmojiStickers](https://core.telegram.org/bots/api#getcustomemojistickers) to get full information about the sticker.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcustomemoji)
    #[must_use]
    pub fn custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.custom_emoji_id = value.into();
        self
    }
    /// Alternative emoji for the custom emoji
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextcustomemoji)
    #[must_use]
    pub fn alternative_text(mut self, value: impl Into<String>) -> Self {
        self.alternative_text = value.into();
        self
    }
}
/// Formatted date and time.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextdatetime)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextDateTime {
    /// Type of the rich text, always “`date_time`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextdatetime)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextdatetime)
    pub text: Box<crate::RichText>,
    /// The Unix time associated with the entity
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextdatetime)
    pub unix_time: crate::UnixTime,
    /// The string that defines the formatting of the date and time. See [date-time entity formatting](https://core.telegram.org/bots/api#date-time-entity-formatting) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextdatetime)
    pub date_time_format: String,
}
impl RichTextDateTime {
    /// Formatted date and time.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextdatetime)
    #[must_use]
    pub fn new(
        text: impl Into<Box<crate::RichText>>,
        unix_time: impl Into<crate::UnixTime>,
        date_time_format: impl Into<String>,
    ) -> Self {
        Self {
            kind: ("date_time").into(),
            text: text.into(),
            unix_time: unix_time.into(),
            date_time_format: date_time_format.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextdatetime)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
    /// The Unix time associated with the entity
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextdatetime)
    #[must_use]
    pub fn unix_time(mut self, value: impl Into<crate::UnixTime>) -> Self {
        self.unix_time = value.into();
        self
    }
    /// The string that defines the formatting of the date and time. See [date-time entity formatting](https://core.telegram.org/bots/api#date-time-entity-formatting) for more details.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextdatetime)
    #[must_use]
    pub fn date_time_format(mut self, value: impl Into<String>) -> Self {
        self.date_time_format = value.into();
        self
    }
}
/// A text with an email address.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextemailaddress)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextEmailAddress {
    /// Type of the rich text, always “`email_address`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextemailaddress)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextemailaddress)
    pub text: Box<crate::RichText>,
    /// The email address
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextemailaddress)
    pub email_address: String,
}
impl RichTextEmailAddress {
    /// A text with an email address.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextemailaddress)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>, email_address: impl Into<String>) -> Self {
        Self {
            kind: ("email_address").into(),
            text: text.into(),
            email_address: email_address.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextemailaddress)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
    /// The email address
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextemailaddress)
    #[must_use]
    pub fn email_address(mut self, value: impl Into<String>) -> Self {
        self.email_address = value.into();
        self
    }
}
/// A hashtag.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtexthashtag)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextHashtag {
    /// Type of the rich text, always “hashtag”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexthashtag)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexthashtag)
    pub text: Box<crate::RichText>,
    /// The hashtag
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexthashtag)
    pub hashtag: String,
}
impl RichTextHashtag {
    /// A hashtag.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexthashtag)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>, hashtag: impl Into<String>) -> Self {
        Self {
            kind: ("hashtag").into(),
            text: text.into(),
            hashtag: hashtag.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexthashtag)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
    /// The hashtag
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexthashtag)
    #[must_use]
    pub fn hashtag(mut self, value: impl Into<String>) -> Self {
        self.hashtag = value.into();
        self
    }
}
/// An italicized text.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextitalic)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextItalic {
    /// Type of the rich text, always “italic”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextitalic)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextitalic)
    pub text: Box<crate::RichText>,
}
impl RichTextItalic {
    /// An italicized text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextitalic)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>) -> Self {
        Self {
            kind: ("italic").into(),
            text: text.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextitalic)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
}
/// A marked text.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmarked)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextMarked {
    /// Type of the rich text, always “marked”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmarked)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmarked)
    pub text: Box<crate::RichText>,
}
impl RichTextMarked {
    /// A marked text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmarked)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>) -> Self {
        Self {
            kind: ("marked").into(),
            text: text.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmarked)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
}
/// A mathematical expression.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmathematicalexpression)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextMathematicalExpression {
    /// Type of the rich text, always “`mathematical_expression`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmathematicalexpression)
    #[serde(rename = "type")]
    pub kind: String,
    /// The expression in `LaTeX` format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmathematicalexpression)
    pub expression: String,
}
impl RichTextMathematicalExpression {
    /// A mathematical expression.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmathematicalexpression)
    #[must_use]
    pub fn new(expression: impl Into<String>) -> Self {
        Self {
            kind: ("mathematical_expression").into(),
            expression: expression.into(),
        }
    }
    /// The expression in `LaTeX` format
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmathematicalexpression)
    #[must_use]
    pub fn expression(mut self, value: impl Into<String>) -> Self {
        self.expression = value.into();
        self
    }
}
/// A mention by a username.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmention)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextMention {
    /// Type of the rich text, always “mention”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmention)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmention)
    pub text: Box<crate::RichText>,
    /// The username
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmention)
    pub username: String,
}
impl RichTextMention {
    /// A mention by a username.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmention)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>, username: impl Into<String>) -> Self {
        Self {
            kind: ("mention").into(),
            text: text.into(),
            username: username.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmention)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
    /// The username
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextmention)
    #[must_use]
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = value.into();
        self
    }
}
/// A text with a phone number.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextphonenumber)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextPhoneNumber {
    /// Type of the rich text, always “`phone_number`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextphonenumber)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextphonenumber)
    pub text: Box<crate::RichText>,
    /// The phone number
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextphonenumber)
    pub phone_number: String,
}
impl RichTextPhoneNumber {
    /// A text with a phone number.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextphonenumber)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>, phone_number: impl Into<String>) -> Self {
        Self {
            kind: ("phone_number").into(),
            text: text.into(),
            phone_number: phone_number.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextphonenumber)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
    /// The phone number
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextphonenumber)
    #[must_use]
    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = value.into();
        self
    }
}
/// A reference.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreference)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextReference {
    /// Type of the rich text, always “reference”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreference)
    #[serde(rename = "type")]
    pub kind: String,
    /// Text of the reference
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreference)
    pub text: Box<crate::RichText>,
    /// The name of the reference
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreference)
    pub name: String,
}
impl RichTextReference {
    /// A reference.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreference)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>, name: impl Into<String>) -> Self {
        Self {
            kind: ("reference").into(),
            text: text.into(),
            name: name.into(),
        }
    }
    /// Text of the reference
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreference)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
    /// The name of the reference
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreference)
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self
    }
}
/// A link to a reference.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreferencelink)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextReferenceLink {
    /// Type of the rich text, always “`reference_link`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreferencelink)
    #[serde(rename = "type")]
    pub kind: String,
    /// The link text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreferencelink)
    pub text: Box<crate::RichText>,
    /// The name of the reference
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreferencelink)
    pub reference_name: String,
}
impl RichTextReferenceLink {
    /// A link to a reference.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreferencelink)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>, reference_name: impl Into<String>) -> Self {
        Self {
            kind: ("reference_link").into(),
            text: text.into(),
            reference_name: reference_name.into(),
        }
    }
    /// The link text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreferencelink)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
    /// The name of the reference
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextreferencelink)
    #[must_use]
    pub fn reference_name(mut self, value: impl Into<String>) -> Self {
        self.reference_name = value.into();
        self
    }
}
/// A text covered by a spoiler.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextspoiler)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextSpoiler {
    /// Type of the rich text, always “spoiler”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextspoiler)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextspoiler)
    pub text: Box<crate::RichText>,
}
impl RichTextSpoiler {
    /// A text covered by a spoiler.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextspoiler)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>) -> Self {
        Self {
            kind: ("spoiler").into(),
            text: text.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextspoiler)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
}
/// A strikethrough text.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextstrikethrough)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextStrikethrough {
    /// Type of the rich text, always “strikethrough”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextstrikethrough)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextstrikethrough)
    pub text: Box<crate::RichText>,
}
impl RichTextStrikethrough {
    /// A strikethrough text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextstrikethrough)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>) -> Self {
        Self {
            kind: ("strikethrough").into(),
            text: text.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextstrikethrough)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
}
/// A subscript text.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextsubscript)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextSubscript {
    /// Type of the rich text, always “subscript”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextsubscript)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextsubscript)
    pub text: Box<crate::RichText>,
}
impl RichTextSubscript {
    /// A subscript text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextsubscript)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>) -> Self {
        Self {
            kind: ("subscript").into(),
            text: text.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextsubscript)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
}
/// A superscript text.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextsuperscript)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextSuperscript {
    /// Type of the rich text, always “superscript”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextsuperscript)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextsuperscript)
    pub text: Box<crate::RichText>,
}
impl RichTextSuperscript {
    /// A superscript text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextsuperscript)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>) -> Self {
        Self {
            kind: ("superscript").into(),
            text: text.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextsuperscript)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
}
/// A mention of a Telegram user by their identifier.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttextmention)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextTextMention {
    /// Type of the rich text, always “`text_mention`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttextmention)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttextmention)
    pub text: Box<crate::RichText>,
    /// The mentioned user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttextmention)
    pub user: crate::User,
}
impl RichTextTextMention {
    /// A mention of a Telegram user by their identifier.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttextmention)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>, user: impl Into<crate::User>) -> Self {
        Self {
            kind: ("text_mention").into(),
            text: text.into(),
            user: user.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttextmention)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
    /// The mentioned user
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttextmention)
    #[must_use]
    pub fn user(mut self, value: impl Into<crate::User>) -> Self {
        self.user = value.into();
        self
    }
}
/// An address in the TON blockchain.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttonaddress)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextTonAddress {
    /// Type of the rich text, always “`ton_address`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttonaddress)
    #[serde(rename = "type")]
    pub kind: String,
    /// Text of the address
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttonaddress)
    pub text: Box<crate::RichText>,
    /// The address
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttonaddress)
    pub address: String,
}
impl RichTextTonAddress {
    /// An address in the TON blockchain.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttonaddress)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>, address: impl Into<String>) -> Self {
        Self {
            kind: ("ton_address").into(),
            text: text.into(),
            address: address.into(),
        }
    }
    /// Text of the address
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttonaddress)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
    /// The address
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexttonaddress)
    #[must_use]
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = value.into();
        self
    }
}
/// An underlined text.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtextunderline)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextUnderline {
    /// Type of the rich text, always “underline”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextunderline)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextunderline)
    pub text: Box<crate::RichText>,
}
impl RichTextUnderline {
    /// An underlined text.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextunderline)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>) -> Self {
        Self {
            kind: ("underline").into(),
            text: text.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtextunderline)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
}
/// A text with a link.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#richtexturl)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RichTextUrl {
    /// Type of the rich text, always “url”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexturl)
    #[serde(rename = "type")]
    pub kind: String,
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexturl)
    pub text: Box<crate::RichText>,
    /// URL of the link
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexturl)
    pub url: String,
}
impl RichTextUrl {
    /// A text with a link.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexturl)
    #[must_use]
    pub fn new(text: impl Into<Box<crate::RichText>>, url: impl Into<String>) -> Self {
        Self {
            kind: ("url").into(),
            text: text.into(),
            url: url.into(),
        }
    }
    /// The text
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexturl)
    #[must_use]
    pub fn text(mut self, value: impl Into<Box<crate::RichText>>) -> Self {
        self.text = value.into();
        self
    }
    /// URL of the link
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#richtexturl)
    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = value.into();
        self
    }
}
