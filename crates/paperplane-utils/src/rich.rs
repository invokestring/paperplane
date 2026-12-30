use paperplane_types::{
    InputFile, InputMediaDocument, InputMediaPhoto, InputRichBlock, InputRichBlockBlockQuotation,
    InputRichBlockButtons, InputRichBlockButtonsAlign, InputRichBlockDetails,
    InputRichBlockDivider, InputRichBlockDocument, InputRichBlockExpandableBlockQuotation,
    InputRichBlockFooter, InputRichBlockList, InputRichBlockListItem, InputRichBlockListItemType,
    InputRichBlockMathematicalExpression, InputRichBlockParagraph, InputRichBlockPhoto,
    InputRichBlockPreformatted, InputRichBlockSectionHeading, InputRichBlockTable,
    InputRichMessage, MessageEntity, MessageEntityType, RichBlockTableCell,
    RichBlockTableCellValign, RichMessageButton, RichText, RichTextBankCardNumber, RichTextBold,
    RichTextCode, RichTextCustomEmoji, RichTextDateTime, RichTextItalic, RichTextSpoiler,
    RichTextStrikethrough, RichTextTextMention, RichTextTonAddress, RichTextUnderline, RichTextUrl,
};

use crate::StyledText;
use crate::markup::{Event, events};

const TOP_HEADING: i64 = 1;
const SECOND_HEADING: i64 = 2;

fn collapsed(mut parts: Vec<RichText>) -> RichText {
    match parts.len() {
        0 => RichText::from(""),
        1 => parts.remove(0),
        _ => RichText::from(parts),
    }
}

fn styled(entity: &MessageEntity, inner: RichText, source: &str) -> RichText {
    match &entity.kind {
        MessageEntityType::Bold => RichTextBold::new(inner).into(),
        MessageEntityType::Italic => RichTextItalic::new(inner).into(),
        MessageEntityType::Underline => RichTextUnderline::new(inner).into(),
        MessageEntityType::Strikethrough => RichTextStrikethrough::new(inner).into(),
        MessageEntityType::Spoiler => RichTextSpoiler::new(inner).into(),
        MessageEntityType::Code | MessageEntityType::Pre => RichTextCode::new(inner).into(),
        MessageEntityType::TextLink => match &entity.url {
            Some(url) => RichTextUrl::new(inner, url.clone()).into(),
            None => inner,
        },
        MessageEntityType::CustomEmoji => match &entity.custom_emoji_id {
            Some(id) => RichTextCustomEmoji::new(id.clone(), source).into(),
            None => inner,
        },
        MessageEntityType::TextMention => match &entity.user {
            Some(user) => RichTextTextMention::new(inner, user.clone()).into(),
            None => inner,
        },
        MessageEntityType::DateTime => match (entity.unix_time, &entity.date_time_format) {
            (Some(unix_time), Some(format)) => {
                RichTextDateTime::new(inner, unix_time, format.clone()).into()
            }
            _ => inner,
        },
        MessageEntityType::BankCardNumber => RichTextBankCardNumber::new(inner, source).into(),
        MessageEntityType::TonAddress => RichTextTonAddress::new(inner, source).into(),
        _ => inner,
    }
}

pub fn rich_text(text: impl Into<StyledText>) -> RichText {
    let text = text.into();
    let mut current = Vec::new();
    let mut byte_offset = 0;
    let mut parents = Vec::new();
    for event in events(text.text(), text.entities()) {
        match event {
            Event::Text(part) => {
                byte_offset += part.len();
                current.push(RichText::from(part));
            }
            Event::Open(_) => parents.push((std::mem::take(&mut current), byte_offset)),
            Event::Close(entity) => {
                let inner = collapsed(std::mem::take(&mut current));
                let (parent, start) = parents.pop().unwrap_or_default();
                current = parent;
                current.push(styled(entity, inner, &text.text()[start..byte_offset]));
            }
        }
    }
    collapsed(current)
}

pub fn callback_button(text: impl Into<String>, data: impl Into<String>) -> RichMessageButton {
    RichMessageButton::new(RichText::from(text.into())).callback_data(data)
}

pub fn url_button(text: impl Into<String>, url: impl Into<String>) -> RichMessageButton {
    RichMessageButton::new(RichText::from(text.into())).url(url)
}

fn paragraph(text: impl Into<StyledText>) -> InputRichBlock {
    InputRichBlockParagraph::new(rich_text(text)).into()
}

fn item(text: impl Into<StyledText>) -> InputRichBlockListItem {
    InputRichBlockListItem::new([paragraph(text)])
}

fn cell(text: impl Into<StyledText>, is_header: bool) -> RichBlockTableCell {
    RichBlockTableCell::new(
        InputRichBlockButtonsAlign::Left,
        RichBlockTableCellValign::Top,
    )
    .text(rich_text(text))
    .is_header(is_header)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RichMessage {
    blocks: Vec<InputRichBlock>,
}

impl RichMessage {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.blocks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    #[must_use]
    pub fn block(mut self, block: impl Into<InputRichBlock>) -> Self {
        self.blocks.push(block.into());
        self
    }

    #[must_use]
    pub fn paragraph(self, text: impl Into<StyledText>) -> Self {
        self.block(paragraph(text))
    }

    #[must_use]
    pub fn heading(self, text: impl Into<StyledText>) -> Self {
        self.heading_sized(TOP_HEADING, text)
    }

    #[must_use]
    pub fn subheading(self, text: impl Into<StyledText>) -> Self {
        self.heading_sized(SECOND_HEADING, text)
    }

    #[must_use]
    pub fn heading_sized(self, size: impl Into<i64>, text: impl Into<StyledText>) -> Self {
        self.block(InputRichBlockSectionHeading::new(rich_text(text), size))
    }

    #[must_use]
    pub fn code(self, code: impl Into<String>) -> Self {
        self.block(InputRichBlockPreformatted::new(RichText::from(code.into())))
    }

    #[must_use]
    pub fn code_in(self, language: impl Into<String>, code: impl Into<String>) -> Self {
        self.block(InputRichBlockPreformatted::new(RichText::from(code.into())).language(language))
    }

    #[must_use]
    pub fn list(self, items: impl IntoIterator<Item = impl Into<StyledText>>) -> Self {
        self.block(InputRichBlockList::new(items.into_iter().map(item)))
    }

    #[must_use]
    pub fn numbered_list(self, items: impl IntoIterator<Item = impl Into<StyledText>>) -> Self {
        let numbered = items
            .into_iter()
            .map(|text| item(text).kind(InputRichBlockListItemType::ValueU31));
        self.block(InputRichBlockList::new(numbered))
    }

    #[must_use]
    pub fn checklist(self, items: impl IntoIterator<Item = (bool, impl Into<StyledText>)>) -> Self {
        let checkboxes = items
            .into_iter()
            .map(|(done, text)| item(text).has_checkbox(true).is_checked(done));
        self.block(InputRichBlockList::new(checkboxes))
    }

    #[must_use]
    pub fn table(
        self,
        header: impl IntoIterator<Item = impl Into<StyledText>>,
        rows: impl IntoIterator<Item = impl IntoIterator<Item = impl Into<StyledText>>>,
    ) -> Self {
        let header: Vec<RichBlockTableCell> =
            header.into_iter().map(|text| cell(text, true)).collect();
        let body = rows
            .into_iter()
            .map(|row| row.into_iter().map(|text| cell(text, false)).collect());
        let cells: Vec<Vec<RichBlockTableCell>> = Some(header)
            .filter(|header| !header.is_empty())
            .into_iter()
            .chain(body)
            .collect();
        self.block(InputRichBlockTable::new(cells))
    }

    #[must_use]
    pub fn quote(self, text: impl Into<StyledText>) -> Self {
        self.block(InputRichBlockBlockQuotation::new([paragraph(text)]))
    }

    #[must_use]
    pub fn quote_by(self, text: impl Into<StyledText>, credit: impl Into<StyledText>) -> Self {
        self.block(InputRichBlockBlockQuotation::new([paragraph(text)]).credit(rich_text(credit)))
    }

    #[must_use]
    pub fn expandable_quote(self, body: Self) -> Self {
        self.block(InputRichBlockExpandableBlockQuotation::from_blocks(
            body.blocks,
        ))
    }

    #[must_use]
    pub fn expandable_quote_by(self, body: Self, credit: impl Into<StyledText>) -> Self {
        self.block(
            InputRichBlockExpandableBlockQuotation::from_blocks(body.blocks)
                .credit(rich_text(credit)),
        )
    }

    #[must_use]
    pub fn formula(self, expression: impl Into<String>) -> Self {
        self.block(InputRichBlockMathematicalExpression::new(expression))
    }

    #[must_use]
    pub fn buttons(self, buttons: impl IntoIterator<Item = impl Into<RichMessageButton>>) -> Self {
        self.block(InputRichBlockButtons::new(buttons))
    }

    #[must_use]
    pub fn document(self, document: impl Into<InputFile>) -> Self {
        self.block(InputRichBlockDocument::new(InputMediaDocument::new(
            document,
        )))
    }

    #[must_use]
    pub fn photo(self, photo: impl Into<InputFile>) -> Self {
        self.block(InputRichBlockPhoto::new(InputMediaPhoto::new(photo)))
    }

    #[must_use]
    pub fn details(self, summary: impl Into<StyledText>, body: Self) -> Self {
        self.block(InputRichBlockDetails::new(rich_text(summary), body.blocks))
    }

    #[must_use]
    pub fn divider(self) -> Self {
        self.block(InputRichBlockDivider::new())
    }

    #[must_use]
    pub fn footer(self, text: impl Into<StyledText>) -> Self {
        self.block(InputRichBlockFooter::new(rich_text(text)))
    }

    #[must_use]
    pub fn build(self) -> InputRichMessage {
        InputRichMessage::new().blocks(self.blocks)
    }
}

impl From<RichMessage> for InputRichMessage {
    fn from(message: RichMessage) -> Self {
        message.build()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::{bold, code, custom_emoji, italic, link, spoiler, text};

    fn blocks(message: RichMessage) -> Value {
        serde_json::to_value(message.build()).unwrap()["blocks"].clone()
    }

    fn rich(text: impl Into<StyledText>) -> Value {
        serde_json::to_value(rich_text(text)).unwrap()
    }

    #[test]
    fn styled_text_becomes_nested_rich_text() {
        assert_eq!(rich("просто текст"), json!("просто текст"));
        assert_eq!(rich(""), json!(""));
        assert_eq!(
            rich(text!["Итог: ", bold("готово")]),
            json!(["Итог: ", {"type": "bold", "text": "готово"}])
        );
        assert_eq!(
            rich(bold(text!["а ", italic("б"), " в"])),
            json!({"type": "bold", "text": ["а ", {"type": "italic", "text": "б"}, " в"]})
        );
        assert_eq!(
            rich(text![
                link("сайт", "https://example.com"),
                " ",
                code("x"),
                " ",
                spoiler("s")
            ]),
            json!([
                {"type": "url", "text": "сайт", "url": "https://example.com"},
                " ",
                {"type": "code", "text": "x"},
                " ",
                {"type": "spoiler", "text": "s"}
            ])
        );
        assert_eq!(
            rich(custom_emoji("🔥", "5368324170671202286")),
            json!({
                "type": "custom_emoji",
                "custom_emoji_id": "5368324170671202286",
                "alternative_text": "🔥"
            })
        );
    }

    #[test]
    fn payment_entities_keep_their_values_and_nested_formatting_in_rich_text() {
        for (kind, value_field, value) in [
            ("bank_card_number", "bank_card_number", "4111111111111111"),
            (
                "ton_address",
                "address",
                "UQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJKZ",
            ),
        ] {
            let length = i64::try_from(value.len()).unwrap();
            let text = StyledText::try_from(paperplane_types::FormattedText::with_entities(
                format!("😀 {value} end"),
                vec![
                    MessageEntity::new(kind, 3, length),
                    MessageEntity::new("bold", 3, length),
                ],
            ))
            .unwrap();
            assert_eq!(
                rich(text),
                json!(["😀 ", {"type": kind, "text": {"type": "bold", "text": value}, value_field: value}, " end"])
            );
        }
    }

    #[test]
    fn text_blocks_carry_their_formatting() {
        let message = RichMessage::new()
            .heading("Отчёт")
            .subheading("Раздел")
            .heading_sized(4, "Мелко")
            .paragraph(text!["Итог: ", bold("готово")])
            .quote("цитата")
            .quote_by("цитата", italic("автор"))
            .formula("E = mc^2")
            .code("x = 1")
            .code_in("rust", "fn main() {}")
            .divider()
            .footer("подвал");
        assert_eq!(message.len(), 11);
        assert_eq!(
            blocks(message),
            json!([
                {"type": "heading", "text": "Отчёт", "size": 1},
                {"type": "heading", "text": "Раздел", "size": 2},
                {"type": "heading", "text": "Мелко", "size": 4},
                {"type": "paragraph", "text": ["Итог: ", {"type": "bold", "text": "готово"}]},
                {"type": "blockquote", "blocks": [{"type": "paragraph", "text": "цитата"}]},
                {
                    "type": "blockquote",
                    "blocks": [{"type": "paragraph", "text": "цитата"}],
                    "credit": {"type": "italic", "text": "автор"}
                },
                {"type": "mathematical_expression", "expression": "E = mc^2"},
                {"type": "pre", "text": "x = 1"},
                {"type": "pre", "text": "fn main() {}", "language": "rust"},
                {"type": "divider"},
                {"type": "footer", "text": "подвал"}
            ])
        );
    }

    #[test]
    fn expandable_quotes_preserve_block_order_and_styled_credit() {
        let body = RichMessage::new()
            .paragraph("первый")
            .paragraph(bold("второй"));
        let message = RichMessage::new()
            .expandable_quote(RichMessage::new().paragraph("коротко"))
            .expandable_quote_by(body, italic("автор"));
        assert_eq!(
            blocks(message),
            json!([
                {"type":"expandable_blockquote","blocks":[{"type":"paragraph","text":"коротко"}]},
                {
                    "type":"expandable_blockquote",
                    "blocks":[
                        {"type":"paragraph","text":"первый"},
                        {"type":"paragraph","text":{"type":"bold","text":"второй"}}
                    ],
                    "credit":{"type":"italic","text":"автор"}
                }
            ])
        );
    }

    #[test]
    fn lists_come_bulleted_numbered_or_with_checkboxes() {
        let message = RichMessage::new()
            .list(["раз", "два"])
            .numbered_list(["первый"])
            .checklist([(true, "сделано"), (false, "осталось")]);
        let paragraph = |text: &str| json!([{"type": "paragraph", "text": text}]);
        assert_eq!(
            blocks(message),
            json!([
                {"type": "list", "items": [{"blocks": paragraph("раз")}, {"blocks": paragraph("два")}]},
                {"type": "list", "items": [{"blocks": paragraph("первый"), "type": "1"}]},
                {"type": "list", "items": [
                    {"blocks": paragraph("сделано"), "has_checkbox": true, "is_checked": true},
                    {"blocks": paragraph("осталось"), "has_checkbox": true, "is_checked": false}
                ]}
            ])
        );
    }

    #[test]
    fn a_table_has_an_optional_header_row() {
        let cell = |text: &str| json!({"text": text, "align": "left", "valign": "top"});
        let header =
            |text: &str| json!({"text": text, "is_header": true, "align": "left", "valign": "top"});
        assert_eq!(
            blocks(RichMessage::new().table(["Товар", "Цена"], [["Кофе", "200"], ["Чай", "150"]])),
            json!([{
                "type": "table",
                "cells": [
                    [header("Товар"), header("Цена")],
                    [cell("Кофе"), cell("200")],
                    [cell("Чай"), cell("150")]
                ]
            }])
        );
        assert_eq!(
            blocks(RichMessage::new().table(Vec::<&str>::new(), [["один"]])),
            json!([{"type": "table", "cells": [[cell("один")]]}])
        );
    }

    #[test]
    fn buttons_files_and_nested_details_are_blocks_too() {
        let message = RichMessage::new()
            .buttons([
                callback_button("Да", "yes"),
                url_button("Сайт", "https://example.com"),
            ])
            .document(InputFile::file_id("doc-1"))
            .photo(InputFile::file_id("photo-1"))
            .details(
                "Подробнее",
                RichMessage::new()
                    .paragraph("скрытый текст")
                    .list(["пункт"]),
            )
            .block(InputRichBlockDivider::new());
        assert_eq!(
            blocks(message),
            json!([
                {"type": "buttons", "buttons": [
                    {"text": "Да", "callback_data": "yes"},
                    {"text": "Сайт", "url": "https://example.com"}
                ]},
                {"type": "document", "document": {"type": "document", "media": "doc-1"}},
                {"type": "photo", "photo": {"type": "photo", "media": "photo-1"}},
                {
                    "type": "details",
                    "summary": "Подробнее",
                    "blocks": [
                        {"type": "paragraph", "text": "скрытый текст"},
                        {"type": "list", "items": [
                            {"blocks": [{"type": "paragraph", "text": "пункт"}]}
                        ]}
                    ]
                },
                {"type": "divider"}
            ])
        );
    }

    #[test]
    fn an_empty_builder_gives_a_message_with_no_blocks() {
        let empty = RichMessage::new();
        assert!(empty.is_empty());
        assert_eq!(
            serde_json::to_value(InputRichMessage::from(empty)).unwrap(),
            json!({"blocks": []})
        );
    }
}
