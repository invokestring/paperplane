use std::borrow::Cow;
use std::cell::Cell;
use std::collections::BTreeSet;

use paperplane_types::{
    FormattedText, FormattedTextError, Html, MessageEntity, ParseMode, UnixTime, User, UserId,
};
use paperplane_utils::formatting::*;
use proptest::prelude::*;

fn utf16_slice(text: &str, offset: i64, length: i64) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let start = usize::try_from(offset).unwrap();
    let end = start + usize::try_from(length).unwrap();
    String::from_utf16(&units[start..end]).unwrap()
}

#[test]
fn helpers_cover_every_entity_kind_with_valid_ranges() {
    let user = User::new(UserId(42), false, "actor");
    let values = [
        bold("x"),
        italic("x"),
        underline("x"),
        strikethrough("x"),
        spoiler("x"),
        code("x"),
        pre("x"),
        pre_with_language("🦀", "rust"),
        link("x", "https://example.com/?x=1&y=2"),
        mention("actor", UserId(42)),
        text_mention("x", user),
        custom_emoji("🔥", "emoji-id"),
        blockquote("x"),
        expandable_blockquote("x"),
        quote("x"),
        expandable_quote("x"),
        date_time("x", UnixTime(42)),
        date_time_with_format("x", UnixTime(42), "wD"),
        username("@actor"),
        hashtag("#tag"),
        cashtag("$USD"),
        bot_command("/start"),
        url("https://example.com/"),
        email("a@example.com"),
        phone_number("+123456"),
        bank_card_number("4111111111111111"),
        ton_address("UQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJKZ"),
        entity("x", "future_entity"),
    ];
    let mut kinds = BTreeSet::new();
    for value in values {
        value.validate().unwrap();
        let [entity] = value.entities() else {
            panic!("exactly one entity expected for {value:?}");
        };
        assert_eq!(entity.offset, 0);
        assert_eq!(
            entity.length,
            i64::try_from(value.text().encode_utf16().count()).unwrap()
        );
        assert_eq!(entity.length, value.utf16_len());
        kinds.insert(entity.kind.as_ref().to_owned());
    }
    let expected: BTreeSet<_> = [
        "bold",
        "italic",
        "underline",
        "strikethrough",
        "spoiler",
        "code",
        "pre",
        "text_link",
        "text_mention",
        "custom_emoji",
        "blockquote",
        "expandable_blockquote",
        "date_time",
        "mention",
        "hashtag",
        "cashtag",
        "bot_command",
        "url",
        "email",
        "phone_number",
        "bank_card_number",
        "ton_address",
        "future_entity",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(kinds, expected);
}

#[test]
fn helpers_preserve_entity_metadata() {
    let user = User::new(UserId(42), false, "actor");
    assert_eq!(
        pre_with_language("x", "rust").entities()[0]
            .language
            .as_deref(),
        Some("rust")
    );
    assert_eq!(
        text_mention("x", user.clone()).entities()[0].user.as_ref(),
        Some(&user)
    );
    assert_eq!(
        custom_emoji("🔥", "emoji-id").entities()[0]
            .custom_emoji_id
            .as_deref(),
        Some("emoji-id")
    );
    let date = date_time_with_format("x", UnixTime(42), "wD");
    assert_eq!(date.entities()[0].unix_time, Some(UnixTime(42)));
    assert_eq!(date.entities()[0].date_time_format.as_deref(), Some("wD"));
    assert_eq!(
        date_time("x", UnixTime(7)).entities()[0].date_time_format,
        None
    );
    assert_eq!(
        mention("actor", UserId(42)).entities()[0].url.as_deref(),
        Some("tg://user?id=42")
    );
}

#[test]
fn nested_text_macro_keeps_literal_text_and_utf16_offsets() {
    let text = text![
        "😀 ",
        bold(text![italic("👩‍💻"), "x"]),
        link("!", "https://example.com/?x=1&y=2"),
        ' ',
        custom_emoji("🔥", "id"),
    ];
    assert_eq!(text.text(), "😀 👩‍💻x! 🔥");
    assert_eq!(
        text.entities(),
        [
            MessageEntity::new("bold", 3, 6),
            MessageEntity::new("italic", 3, 5),
            MessageEntity::new("text_link", 9, 1).url("https://example.com/?x=1&y=2"),
            MessageEntity::new("custom_emoji", 11, 2).custom_emoji_id("id"),
        ]
    );
    assert_eq!(text.utf16_len(), 13);
    text.validate().unwrap();
    let literal = text!["<&> *_\\ [] 😀"];
    assert_eq!(literal.text(), "<&> *_\\ [] 😀");
    assert_eq!(literal.entities(), []);
    let formatted = FormattedText::from(literal);
    assert_eq!(formatted.parse_mode(), None);
    assert_eq!(formatted.entities(), Some([].as_slice()));
    assert_eq!(text![], StyledText::default());
    assert!(text![].is_empty());
    for empty in [
        bold(""),
        pre(""),
        link("", "https://example.com"),
        bold(text![]),
    ] {
        assert_eq!(empty.text(), "");
        assert_eq!(empty.entities(), []);
    }
}

#[test]
fn macro_accepts_owned_borrowed_and_nested_parts_evaluating_each_once_in_order() {
    let order = Cell::new(String::new());
    let visit = |label: &str| {
        let mut visited = order.take();
        visited.push_str(label);
        order.set(visited);
    };
    let owned = String::from("owned");
    let borrowed = String::from("borrowed");
    let reused = bold("reused");
    let text = text![
        {
            visit("a");
            owned
        },
        &borrowed,
        &reused,
        Cow::Borrowed("cow"),
        {
            visit("b");
            italic(42.to_string())
        },
    ];
    assert_eq!(order.take(), "ab");
    assert_eq!(text.text(), "ownedborrowedreusedcow42");
    assert_eq!(
        text.entities(),
        [
            MessageEntity::new("bold", 13, 6),
            MessageEntity::new("italic", 22, 2)
        ]
    );
    assert_eq!(reused.text(), "reused");
}

#[test]
fn collecting_and_extending_shift_every_part_like_the_macro() {
    let items = ["🍎", "👨‍👩‍👧", "x"];
    let collected: StyledText = items.iter().map(|item| bold(*item)).collect();
    let mut extended = StyledText::plain("> ");
    extended.extend(items.iter().map(|item| bold(*item)));
    assert_eq!(collected, text![bold("🍎"), bold("👨‍👩‍👧"), bold("x")]);
    assert_eq!(
        collected.entities(),
        [
            MessageEntity::new("bold", 0, 2),
            MessageEntity::new("bold", 2, 8),
            MessageEntity::new("bold", 10, 1),
        ]
    );
    assert_eq!(extended.entities()[0].offset, 2);
    assert_eq!(extended.utf16_len(), 13);
    let (plain, entities) = extended.into_parts();
    assert_eq!(plain, "> 🍎👨‍👩‍👧x");
    assert_eq!(entities.len(), 3);
}

#[test]
fn validation_reports_bot_api_nesting_violations_that_construction_cannot_express() {
    for invalid in [
        bold(code("x")),
        link(link("x", "https://one.example"), "https://two.example"),
        quote(expandable_quote("x")),
        link(text!["a", quote("x")], "https://example.com"),
        link(text![code("x"), "a"], "https://example.com"),
    ] {
        assert!(
            matches!(
                invalid.validate(),
                Err(FormattedTextError::InvalidEntityNesting { .. })
            ),
            "{invalid:?}"
        );
    }
    for valid in [
        bold(link(italic("x"), "https://example.com")),
        quote(text![code("x"), " ", link("y", "https://example.com")]),
        bold(quote("x")),
        spoiler(custom_emoji("🔥", "id")),
        link(quote("x"), "https://example.com"),
    ] {
        valid.validate().unwrap();
    }
}

#[test]
fn existing_formatted_text_is_converted_only_when_it_is_entity_based_and_valid() {
    let entity_based = FormattedText::with_entities(
        "😀 hi",
        [
            MessageEntity::new("bold", 3, 2),
            MessageEntity::new("italic", 0, 2),
        ],
    );
    let converted = StyledText::try_from(entity_based.clone()).unwrap();
    assert_eq!(FormattedText::from(converted.clone()), entity_based);
    assert_eq!(
        text!["> ", converted].entities(),
        [
            MessageEntity::new("bold", 5, 2),
            MessageEntity::new("italic", 2, 2)
        ]
    );
    assert_eq!(
        StyledText::try_from(FormattedText::new("plain")).unwrap(),
        StyledText::plain("plain")
    );
    assert!(matches!(
        StyledText::try_from(FormattedText::from(Html("<b>raw</b>"))),
        Err(FormattedTextError::RawMarkup {
            parse_mode: ParseMode::Html
        })
    ));
    for invalid in [
        FormattedText::with_entities("😀", [MessageEntity::new("bold", 0, 1)]),
        FormattedText::with_entities("x", [MessageEntity::new("bold", 0, 2)]),
        FormattedText::with_entities(
            "abc",
            [
                MessageEntity::new("bold", 0, 2),
                MessageEntity::new("italic", 1, 2),
            ],
        ),
    ] {
        assert!(StyledText::try_from(invalid).is_err());
    }
}

#[derive(Debug, Clone)]
enum Node {
    Plain(String),
    Code(String),
    Style(usize, Vec<Node>),
    Link(Vec<Node>),
}

const STYLE_COUNT: usize = 5;

fn apply_style(style: usize, text: StyledText) -> StyledText {
    match style {
        0 => bold(text),
        1 => italic(text),
        2 => underline(text),
        3 => strikethrough(text),
        _ => spoiler(text),
    }
}

impl Node {
    fn build(&self) -> StyledText {
        match self {
            Self::Plain(text) => StyledText::plain(text.as_str()),
            Self::Code(text) => code(text.as_str()),
            Self::Style(style, children) => apply_style(*style, Self::build_all(children)),
            Self::Link(children) => link(Self::build_all(children), "https://example.com"),
        }
    }

    fn build_all(children: &[Self]) -> StyledText {
        children.iter().map(Self::build).collect()
    }

    fn plain_text(&self) -> String {
        match self {
            Self::Plain(text) | Self::Code(text) => text.clone(),
            Self::Style(_, children) | Self::Link(children) => {
                children.iter().map(Self::plain_text).collect()
            }
        }
    }

    fn collect_entity_texts(&self, output: &mut Vec<String>) {
        if matches!(self, Self::Plain(_)) {
            return;
        }
        let text = self.plain_text();
        if !text.is_empty() {
            output.push(text);
        }
        if let Self::Style(_, children) | Self::Link(children) = self {
            for child in children {
                child.collect_entity_texts(output);
            }
        }
    }

    fn wraps_nonempty_code(&self) -> bool {
        match self {
            Self::Plain(_) | Self::Code(_) => false,
            Self::Style(_, children) | Self::Link(children) => children
                .iter()
                .any(|child| child.contains_nonempty_code() || child.wraps_nonempty_code()),
        }
    }

    fn contains_nonempty_code(&self) -> bool {
        match self {
            Self::Plain(_) => false,
            Self::Code(text) => !text.is_empty(),
            Self::Style(_, children) | Self::Link(children) => {
                children.iter().any(Self::contains_nonempty_code)
            }
        }
    }

    fn without_code(&self) -> Self {
        match self {
            Self::Plain(text) | Self::Code(text) => Self::Plain(text.clone()),
            Self::Style(style, children) => {
                Self::Style(*style, children.iter().map(Self::without_code).collect())
            }
            Self::Link(children) => Self::Link(children.iter().map(Self::without_code).collect()),
        }
    }
}

fn unicode_fragment() -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop_oneof![
            Just("a".to_owned()),
            Just("<&>".to_owned()),
            Just("😀".to_owned()),
            Just("👩‍💻".to_owned()),
            Just("🇺🇦".to_owned()),
            Just("e\u{301}".to_owned()),
            Just("\u{10FFFF}".to_owned()),
            any::<char>().prop_map(String::from),
        ],
        0..4,
    )
    .prop_map(|parts| parts.concat())
}

fn node() -> impl Strategy<Value = Node> {
    let leaf = prop_oneof![
        unicode_fragment().prop_map(Node::Plain),
        unicode_fragment().prop_map(Node::Code),
    ];
    leaf.prop_recursive(4, 24, 4, |inner| {
        prop_oneof![
            (0..STYLE_COUNT, prop::collection::vec(inner, 0..4))
                .prop_map(|(style, children)| Node::Style(style, children)),
            prop::collection::vec(unicode_fragment().prop_map(Node::Plain), 0..3)
                .prop_map(Node::Link),
        ]
    })
}

proptest! {
    #[test]
    fn composed_entities_always_address_their_own_utf16_text(
        nodes in prop::collection::vec(node(), 0..6),
    ) {
        let text = Node::build_all(&nodes);
        let expected_text: String = nodes.iter().map(Node::plain_text).collect();
        prop_assert_eq!(text.text(), expected_text.as_str());
        prop_assert_eq!(
            text.utf16_len(),
            i64::try_from(expected_text.encode_utf16().count()).unwrap()
        );
        let mut expected_entities = Vec::new();
        for node in &nodes {
            node.collect_entity_texts(&mut expected_entities);
        }
        let actual: Vec<String> = text
            .entities()
            .iter()
            .map(|entity| utf16_slice(text.text(), entity.offset, entity.length))
            .collect();
        prop_assert_eq!(actual, expected_entities);
        let wraps_code = nodes.iter().any(Node::wraps_nonempty_code);
        prop_assert_eq!(text.validate().is_ok(), !wraps_code);
        prop_assert_eq!(
            StyledText::try_from(FormattedText::from(text.clone())).is_ok(),
            !wraps_code
        );
    }

    #[test]
    fn code_free_trees_are_valid_and_round_trip_through_formatted_text(
        nodes in prop::collection::vec(node(), 0..6),
    ) {
        let nodes: Vec<Node> = nodes.iter().map(Node::without_code).collect();
        let text = Node::build_all(&nodes);
        prop_assert!(text.validate().is_ok());
        prop_assert_eq!(
            StyledText::try_from(FormattedText::from(text.clone())).unwrap(),
            text
        );
    }
}
