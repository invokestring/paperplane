#![no_main]

use arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;
use paperplane_fuzz::{
    assert_entities_address_valid_text, assert_html_keeps_the_text, assert_markdown_keeps_the_text,
    entities, text,
};
use paperplane_test::fake;
use paperplane_types::{FormattedText, Message, MessageEntity};
use paperplane_utils::{MessageTextExt, StyledText, bold, html, italic, markdown, split_text};

fuzz_target!(|data: &[u8]| {
    let mut source = Unstructured::new(data);
    let Ok(content) = text(&mut source) else {
        return;
    };
    let Ok(entities) = entities(&mut source) else {
        return;
    };
    let Ok(in_caption) = source.arbitrary::<bool>() else {
        return;
    };
    let Ok(limit) = source.int_in_range(0..=96) else {
        return;
    };

    let composed = paperplane_utils::text![
        content.clone(),
        bold(paperplane_utils::text![
            italic(content.clone()),
            content.clone()
        ]),
    ];
    let units = i64::try_from(content.encode_utf16().count())
        .expect("fuzz inputs stay far below i64::MAX UTF-16 units");
    let expected_entities = if content.is_empty() {
        Vec::new()
    } else {
        vec![
            MessageEntity::new("bold", units, units * 2),
            MessageEntity::new("italic", units, units),
        ]
    };
    assert_eq!(composed.text(), content.repeat(3));
    assert_eq!(composed.entities(), expected_entities);
    assert_entities_address_valid_text(&composed);
    assert_eq!(
        html::parse(&html::render(&composed)).ok().as_ref(),
        Some(&composed)
    );
    assert_split_keeps_everything(&composed, limit);

    let message = message(&content, &entities, in_caption);
    let rendered = message.html_text();
    let reparsed = html::parse(&rendered)
        .unwrap_or_else(|error| panic!("message HTML must parse: {rendered:?}: {error}"));
    assert_eq!(
        reparsed.text(),
        content,
        "message HTML must keep the text: {rendered:?}"
    );
    assert_entities_address_valid_text(&reparsed);

    let rendered = message.markdown_text();
    let reparsed = markdown::parse(&rendered)
        .unwrap_or_else(|error| panic!("message MarkdownV2 must parse: {rendered:?}: {error}"));
    assert_eq!(
        reparsed.text(),
        content,
        "message MarkdownV2 must keep the text: {rendered:?}"
    );
    assert_entities_address_valid_text(&reparsed);

    let formatted = FormattedText::with_entities(content.clone(), entities);
    let Ok(styled) = StyledText::try_from(formatted) else {
        return;
    };
    assert_eq!(
        styled.text(),
        content,
        "validated entity text must keep the text"
    );
    assert_entities_address_valid_text(&styled);
    assert_html_keeps_the_text(&styled);
    assert_markdown_keeps_the_text(&styled);
    assert_split_keeps_everything(&styled, limit);
});

fn message(content: &str, entities: &[MessageEntity], in_caption: bool) -> Message {
    let mut message = fake::message();
    if in_caption {
        message.caption = Some(content.to_owned());
        message.caption_entities = entities.to_vec();
    } else {
        message.text = Some(content.to_owned());
        message.entities = entities.to_vec();
    }
    message.build()
}

fn assert_split_keeps_everything(text: &StyledText, limit: usize) {
    let parts = split_text(text, limit);
    let mut joined = String::new();
    let mut units = 0;
    for part in &parts {
        assert!(!part.is_empty(), "splitting must not produce empty parts");
        assert_entities_address_valid_text(part);
        joined.push_str(part.text());
        units += part.utf16_len();
    }
    assert_eq!(joined, text.text(), "splitting must keep the whole text");
    assert_eq!(
        units,
        text.utf16_len(),
        "splitting must keep every UTF-16 unit"
    );
}
