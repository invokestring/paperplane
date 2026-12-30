use paperplane_types::{FormattedText, MessageEntity};

fn nested(outer: &str, inner: &str) -> FormattedText {
    FormattedText::with_entities(
        "abcdef",
        [
            MessageEntity::new(outer, 0, 6),
            MessageEntity::new(inner, 2, 2),
        ],
    )
}

#[test]
fn semantic_nesting_preserves_quotes_and_styles_around_continuous_entities() {
    for (outer, inner) in [
        ("bold", "italic"),
        ("text_link", "bold"),
        ("bold", "text_link"),
        ("blockquote", "text_link"),
        ("expandable_blockquote", "pre"),
        ("blockquote", "code"),
        ("bold", "blockquote"),
    ] {
        nested(outer, inner).validate_entities().unwrap();
    }
    for entities in [
        [
            MessageEntity::new("pre", 0, 6),
            MessageEntity::new("blockquote", 0, 6),
        ],
        [
            MessageEntity::new("blockquote", 0, 6),
            MessageEntity::new("pre", 0, 6),
        ],
    ] {
        FormattedText::with_entities("abcdef", entities)
            .validate_entities()
            .unwrap();
    }
}

#[test]
fn forbidden_nesting_is_an_error_for_all_ancestors_not_only_the_nearest_one() {
    for (outer, inner) in [
        ("code", "bold"),
        ("bold", "pre"),
        ("pre", "italic"),
        ("text_link", "url"),
        ("text_mention", "custom_emoji"),
        ("blockquote", "expandable_blockquote"),
        ("blockquote", "blockquote"),
        ("code", "blockquote"),
        ("text_link", "blockquote"),
    ] {
        assert!(
            nested(outer, inner).validate_entities().is_err(),
            "{outer} / {inner}"
        );
    }
    for kinds in [["text_link", "bold", "url"], ["bold", "blockquote", "pre"]] {
        let entities = [
            MessageEntity::new(kinds[0], 0, 6),
            MessageEntity::new(kinds[1], 1, 4),
            MessageEntity::new(kinds[2], 2, 2),
        ];
        assert!(
            FormattedText::with_entities("abcdef", entities)
                .validate_entities()
                .is_err()
        );
    }
}

#[test]
fn unknown_entity_kinds_keep_forward_compatible_range_validation() {
    for (outer, inner) in [("future_entity", "code"), ("pre", "future_entity")] {
        nested(outer, inner).validate_entities().unwrap();
    }
}
