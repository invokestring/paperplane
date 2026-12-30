use paperplane_types::{FormattedText, FormattedTextError, Html, MessageEntity, ParseMode};
use proptest::prelude::*;

#[test]
fn concatenation_shifts_entities_in_utf16_and_preserves_nested_metadata() {
    let prefix = FormattedText::with_entities("😀 ", [MessageEntity::new("italic", 0, 2)]);
    let content = FormattedText::with_entities(
        "👩‍💻 <&>",
        [
            MessageEntity::new("bold", 0, 9),
            MessageEntity::new("text_link", 0, 5).url("https://example.com/?x=1&y=2"),
            MessageEntity::new("spoiler", 6, 3),
        ],
    );
    let composed = prefix.try_concat(content).unwrap().try_concat("!").unwrap();
    assert_eq!(composed.text(), "😀 👩‍💻 <&>!");
    assert_eq!(
        composed.entities().unwrap(),
        [
            MessageEntity::new("italic", 0, 2),
            MessageEntity::new("bold", 3, 9),
            MessageEntity::new("text_link", 3, 5).url("https://example.com/?x=1&y=2"),
            MessageEntity::new("spoiler", 9, 3),
        ]
    );
    assert_eq!(composed.parse_mode(), None);
    composed.validate_entities().unwrap();
    assert_eq!(
        FormattedText::new("one")
            .try_concat("two")
            .unwrap()
            .entities(),
        None
    );
    assert_eq!(
        FormattedText::with_entities("", [])
            .try_concat("two")
            .unwrap()
            .entities(),
        Some([].as_slice())
    );
}

#[test]
fn validation_rejects_invalid_ranges_and_surrogate_splits_without_panicking() {
    for (offset, length) in [
        (-1, 1),
        (0, -1),
        (0, 0),
        (0, 4),
        (3, 1),
        (i64::MAX, 1),
        (1, i64::MAX),
    ] {
        let text =
            FormattedText::with_entities("😀x", [MessageEntity::new("bold", offset, length)]);
        assert!(matches!(
            text.validate_entities(),
            Err(FormattedTextError::InvalidEntityRange {
                entity_index: 0,
                ..
            })
        ));
        assert!(text.try_concat("suffix").is_err());
    }
    for (offset, length, boundary) in [(0, 1, 1), (1, 1, 1), (1, 2, 1)] {
        let text =
            FormattedText::with_entities("😀x", [MessageEntity::new("bold", offset, length)]);
        assert!(
            matches!(text.validate_entities(), Err(FormattedTextError::InvalidUtf16Boundary { entity_index: 0, offset }) if offset == boundary)
        );
    }
    FormattedText::with_entities(
        "😀x",
        [
            MessageEntity::new("bold", 0, 2),
            MessageEntity::new("italic", 2, 1),
        ],
    )
    .validate_entities()
    .unwrap();
}

#[test]
fn nested_disjoint_and_equal_ranges_are_valid_but_crossing_ranges_are_errors() {
    FormattedText::with_entities(
        "abcdef",
        [
            MessageEntity::new("italic", 2, 2),
            MessageEntity::new("bold", 0, 6),
            MessageEntity::new("underline", 0, 6),
            MessageEntity::new("strikethrough", 0, 2),
        ],
    )
    .validate_entities()
    .unwrap();
    let crossing = FormattedText::with_entities(
        "abcdef",
        [
            MessageEntity::new("bold", 1, 3),
            MessageEntity::new("italic", 2, 4),
        ],
    );
    assert!(matches!(
        crossing.validate_entities(),
        Err(FormattedTextError::CrossingEntities {
            first: 0,
            second: 1
        })
    ));
    assert!(FormattedText::new("prefix").try_concat(crossing).is_err());
}

#[test]
fn raw_markup_must_be_parsed_explicitly_before_entity_composition() {
    let raw = FormattedText::from(Html("<b>raw</b>"));
    assert!(matches!(
        raw.clone().try_concat("literal <&>"),
        Err(FormattedTextError::RawMarkup {
            parse_mode: ParseMode::Html
        })
    ));
    assert!(matches!(
        FormattedText::new("literal <&>").try_concat(raw),
        Err(FormattedTextError::RawMarkup {
            parse_mode: ParseMode::Html
        })
    ));
}

#[test]
fn concatenation_preserves_unknown_kinds_and_every_optional_metadata_field() {
    let metadata = serde_json::json!({
        "type":"future_entity", "offset":0, "length":1,
        "url":"https://example.com/", "language":"rust", "custom_emoji_id":"emoji",
        "user":{"id":42,"is_bot":false,"first_name":"actor"},
        "unix_time":42,"date_time_format":"wDDD"
    });
    let entity: MessageEntity = serde_json::from_value(metadata.clone()).unwrap();
    let composed = FormattedText::new("😀")
        .try_concat(FormattedText::with_entities("x", [entity]))
        .unwrap();
    let mut expected = metadata;
    expected["offset"] = serde_json::json!(2);
    assert_eq!(
        serde_json::to_value(&composed.entities().unwrap()[0]).unwrap(),
        expected
    );
    composed.validate_entities().unwrap();
}

fn unicode_part() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::from("😀")),
        Just(String::from("👩‍💻")),
        Just(String::from("🇷🇺")),
        Just(String::from("e\u{301}")),
        prop::collection::vec(any::<char>(), 0..12).prop_map(|chars| chars.into_iter().collect()),
    ]
}

proptest! {
    #[test]
    fn arbitrary_entity_ranges_never_panic_and_accepted_ranges_are_valid_utf16(
        text in unicode_part(),
        ranges in prop::collection::vec((prop_oneof![any::<i64>(), 0_i64..50], prop_oneof![any::<i64>(), 0_i64..50]), 0..20)
    ) {
        let entities = ranges.iter().map(|&(offset, length)| MessageEntity::new("bold", offset, length));
        let value = FormattedText::with_entities(&text, entities);
        if value.validate_entities().is_ok() {
            let utf16: Vec<_> = text.encode_utf16().collect();
            let composed = FormattedText::new("👩‍💻").try_concat(value.clone()).unwrap();
            let composed_utf16: Vec<_> = composed.text().encode_utf16().collect();
            for entity in value.entities().unwrap() {
                prop_assert!(entity.offset >= 0);
                prop_assert!(entity.length > 0);
                let start = usize::try_from(entity.offset).unwrap();
                let end = start + usize::try_from(entity.length).unwrap();
                prop_assert!(end <= utf16.len());
                prop_assert!(String::from_utf16(&utf16[start..end]).is_ok());
                prop_assert_eq!(&composed_utf16[start + 5..end + 5], &utf16[start..end]);
            }
        }
    }

    #[test]
    fn composed_entity_slices_always_decode_to_their_original_unicode_parts(parts in prop::collection::vec(unicode_part(), 0..24)) {
        let mut result = FormattedText::new("");
        let mut expected = Vec::new();
        for part in &parts {
            let formatted = if part.is_empty() {
                FormattedText::new(part)
            } else {
                expected.push(part.clone());
                FormattedText::with_entities(part, [MessageEntity::new("bold", 0, i64::try_from(part.encode_utf16().count()).unwrap())])
            };
            result = result.try_concat(formatted).unwrap();
        }
        prop_assert_eq!(result.text(), parts.concat());
        result.validate_entities().unwrap();
        let utf16: Vec<_> = result.text().encode_utf16().collect();
        let entities = result.entities().unwrap_or(&[]);
        prop_assert_eq!(entities.len(), expected.len());
        for (entity, expected) in entities.iter().zip(&expected) {
            let start = usize::try_from(entity.offset).unwrap();
            let end = start + usize::try_from(entity.length).unwrap();
            prop_assert_eq!(String::from_utf16(&utf16[start..end]).unwrap(), expected.as_str());
        }
    }
}
