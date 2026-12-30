#![no_main]

use libfuzzer_sys::fuzz_target;
use paperplane_fuzz::{
    assert_entities_address_valid_text, assert_html_keeps_the_text, assert_markdown_keeps_the_text,
};
use paperplane_utils::{StyledText, html, markdown};

fuzz_target!(|markup: &str| {
    if let Ok(text) = html::parse(markup) {
        assert_entities_address_valid_text(&text);
        assert_html_keeps_the_text(&text);
    }
    if let Ok(text) = markdown::parse(markup) {
        assert_entities_address_valid_text(&text);
        assert_markdown_keeps_the_text(&text);
    }
    let plain = StyledText::plain(markup);
    assert_eq!(
        html::parse(&html::escape(markup)).ok().as_ref(),
        Some(&plain),
        "escaped HTML must parse back as the original plain text"
    );
    assert_eq!(
        markdown::parse(&markdown::escape(markup)).ok().as_ref(),
        Some(&plain),
        "escaped MarkdownV2 must parse back as the original plain text"
    );
});
