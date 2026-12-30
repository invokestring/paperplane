use crate::{
    InputRichBlock, InputRichBlockExpandableBlockQuotation,
    InputRichBlockExpandableBlockQuotationWithBlocks, InputRichBlockParagraph, RichText,
};

impl InputRichBlockExpandableBlockQuotation {
    #[must_use]
    pub fn from_blocks(
        blocks: impl IntoIterator<Item = impl Into<InputRichBlock>>,
    ) -> InputRichBlockExpandableBlockQuotationWithBlocks {
        InputRichBlockExpandableBlockQuotationWithBlocks::new(blocks)
    }
}

impl From<InputRichBlockExpandableBlockQuotation>
    for InputRichBlockExpandableBlockQuotationWithBlocks
{
    fn from(quote: InputRichBlockExpandableBlockQuotation) -> Self {
        Self {
            kind: quote.kind,
            blocks: vec![InputRichBlockParagraph::new(quote.text).into()],
            credit: quote.credit,
        }
    }
}

#[derive(serde::Deserialize)]
pub(crate) struct TextQuotation {
    #[serde(rename = "type")]
    kind: String,
    text: Option<RichText>,
    blocks: Option<[InputRichBlockParagraph; 1]>,
    credit: Option<RichText>,
}

impl TryFrom<TextQuotation> for InputRichBlockExpandableBlockQuotation {
    type Error = &'static str;

    fn try_from(value: TextQuotation) -> Result<Self, Self::Error> {
        let text = match (value.text, value.blocks) {
            (Some(text), None) => text,
            (None, Some([paragraph])) if paragraph.kind == "paragraph" => paragraph.text,
            _ => return Err("a text quotation requires text or a single paragraph"),
        };
        Ok(Self {
            kind: value.kind,
            text,
            credit: value.credit,
        })
    }
}
