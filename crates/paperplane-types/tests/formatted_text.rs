use paperplane_types::{FormattedText, Html, MarkdownV2, MessageEntity, ParseMode};

#[test]
fn plain_strings_preserve_unicode_and_have_no_formatting() {
    for value in [
        FormattedText::from("hi 👩‍💻"),
        FormattedText::from(String::from("hi 👩‍💻")),
    ] {
        assert_eq!(value.text(), "hi 👩‍💻");
        assert!(value.parse_mode().is_none());
        assert!(value.entities().is_none());
        assert_eq!(value.into_parts(), (String::from("hi 👩‍💻"), None, None));
    }
    let value = String::from("borrowed");
    assert_eq!(FormattedText::from(&value).text(), value);
}

#[test]
fn markup_wrappers_select_the_wire_mode_and_preserve_unparsed_markup() {
    let html = FormattedText::from(Html("<b>hello</b>"));
    assert_eq!(html.text(), "<b>hello</b>");
    assert_eq!(html.parse_mode(), Some(&ParseMode::Html));
    assert!(html.entities().is_none());
    let markdown = FormattedText::from(MarkdownV2(String::from("*hello*")));
    assert_eq!(
        markdown.into_parts(),
        (String::from("*hello*"), Some(ParseMode::MarkdownV2), None)
    );
}

#[test]
fn entity_text_preserves_offsets_and_explicit_empty_entity_lists() {
    let entity = MessageEntity::new("bold", 2, 5);
    let value = FormattedText::with_entities("😀hello", [entity.clone()]);
    assert_eq!(value.text(), "😀hello");
    assert_eq!(value.entities(), Some([entity].as_slice()));
    assert!(value.parse_mode().is_none());
    assert_eq!(
        FormattedText::with_entities("plain", []).entities(),
        Some([].as_slice())
    );
}

#[test]
fn formatted_text_is_owned_cloneable_equatable_and_hashable() {
    let value =
        FormattedText::with_entities(String::from("hello"), [MessageEntity::new("bold", 0, 5)]);
    let set = std::collections::HashSet::from([value.clone()]);
    assert!(set.contains(&value));
    assert!(format!("{value:?}").contains("hello"));
}
