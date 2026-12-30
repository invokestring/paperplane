use paperplane_types::{Message, MessageEntity, MessageEntityType, UnixTime, User, UserId};
use paperplane_utils::formatting::*;
use paperplane_utils::markdown::{self, MarkdownError};
use proptest::prelude::*;
use serde_json::json;

fn message(text: &str, entities: &[MessageEntity]) -> Message {
    serde_json::from_value(json!({
        "message_id": 1,
        "date": 1,
        "chat": {"id": 1, "type": "private"},
        "text": text,
        "entities": entities
    }))
    .unwrap()
}

fn utf16_slice(text: &StyledText, entity: &MessageEntity) -> String {
    let units: Vec<u16> = text.text().encode_utf16().collect();
    let start = usize::try_from(entity.offset).unwrap();
    let end = start + usize::try_from(entity.length).unwrap();
    String::from_utf16(&units[start..end]).unwrap()
}

fn spans(text: &StyledText) -> Vec<(String, String)> {
    text.entities()
        .iter()
        .map(|entity| (entity.kind.as_ref().to_owned(), utf16_slice(text, entity)))
        .collect()
}

#[test]
fn escape_prefixes_every_reserved_character_and_the_backslash() {
    assert_eq!(
        markdown::escape("_*[]()~`>#+-=|{}.!\\ a😀\n"),
        "\\_\\*\\[\\]\\(\\)\\~\\`\\>\\#\\+\\-\\=\\|\\{\\}\\.\\!\\\\ a😀\n"
    );
    assert_eq!(
        markdown::parse(&markdown::escape("*не жирный* > 1.5 (скидка!)")).unwrap(),
        StyledText::plain("*не жирный* > 1.5 (скидка!)")
    );
}

#[test]
fn every_renderable_entity_kind_has_its_documented_syntax() {
    let user = User::new(UserId(42), false, "actor");
    let cases = [
        (bold("a*b"), "*a\\*b*"),
        (italic("x"), "_x_"),
        (underline("x"), "__x__"),
        (strikethrough("x"), "~x~"),
        (spoiler("x"), "||x||"),
        (code("a`b\\c*d"), "`a\\`b\\\\c*d`"),
        (pre("x.y"), "```\nx.y```"),
        (pre_with_language("x", "python"), "```python\nx```"),
        (pre_with_language("x", "not a language"), "```\nx```"),
        (pre("\rx"), "```\n\\\rx```"),
        (
            link("a.b", "https://example.com/a_(b)\\c"),
            "[a\\.b](https://example.com/a_(b\\)\\\\c)",
        ),
        (mention("x", UserId(7)), "[x](tg://user?id=7)"),
        (text_mention("x", user), "[x](tg://user?id=42)"),
        (
            custom_emoji("👍", "5368324170671202286"),
            "![👍](tg://emoji?id=5368324170671202286)",
        ),
        (
            date_time("22:45", UnixTime(1_647_531_900)),
            "![22:45](tg://time?unix=1647531900)",
        ),
        (
            date_time_with_format("22:45", UnixTime(1_647_531_900), "wDT"),
            "![22:45](tg://time?unix=1647531900&format=wDT)",
        ),
        (blockquote("a\nb"), ">a\n>b"),
        (expandable_blockquote("a\nb"), ">a\n>b||"),
        (blockquote("a\n"), ">a\n"),
        (expandable_blockquote("a\n"), ">a||\n"),
        (username("@a_b"), "@a\\_b"),
        (entity("x-y", "future_entity"), "x\\-y"),
    ];
    for (text, expected) in cases {
        assert_eq!(markdown::render(&text), expected);
    }
}

#[test]
fn ambiguous_or_unrepresentable_structures_are_rendered_as_valid_markup() {
    let cases = [
        (underline(italic("x")), "___x_**__"),
        (italic(underline("x")), "_**__x___"),
        (text![italic("a"), italic("b")], "_a_**_b_"),
        (bold(text![italic("a"), underline("b")]), "*_a_~~__b__*"),
        (text![quote("a\n"), quote("b")], ">a\n**>b"),
        (
            text![quote("a"), "\n", expandable_quote("b\nc")],
            ">a\n**>b\n>c||",
        ),
        (bold(bold("x")), "*x*"),
        (text!["a ", quote("b")], "a b"),
        (text![quote("a"), " b"], "a b"),
        (quote(quote("a")), ">a"),
        (bold(quote("a\n")), "*>a\n*"),
        (
            quote(text![bold("a\nb"), "\n", code("c\nd")]),
            ">*a\n>b*\n>`c\nd`",
        ),
        (link("x", ""), "x"),
        (custom_emoji("x", "not-a-number"), "x"),
        (date_time_with_format("x", UnixTime(5), "zz"), "x"),
        (date_time("x", UnixTime(0)), "x"),
    ];
    for (text, expected) in cases {
        let rendered = markdown::render(&text);
        assert_eq!(rendered, expected);
        assert_eq!(markdown::parse(&rendered).unwrap().text(), text.text());
    }
    assert_eq!(
        markdown::parse("___x_**__").unwrap(),
        underline(italic("x"))
    );
    assert_eq!(
        markdown::parse(">a\n**>b\n>c||").unwrap(),
        text![quote("a\n"), expandable_quote("b\nc")]
    );
}

#[test]
fn the_bot_api_reference_sample_is_parsed_entity_by_entity() {
    let sample = "*bold \\*text*\n_italic \\*text_\n__underline__\n~strikethrough~\n||spoiler||\n*bold _italic bold ~italic bold strikethrough ||italic bold strikethrough spoiler||~ __underline italic bold___ bold*\n[inline URL](http://www.example.com/)\n[inline mention of a user](tg://user?id=123456789)\n![👍](tg://emoji?id=5368324170671202286)\n![22:45 tomorrow](tg://time?unix=1647531900&format=wDT)\n![22:45 tomorrow](tg://time?unix=1647531900)\n`inline fixed-width code`\n```\npre-formatted fixed-width code block\n```\n```python\npre-formatted fixed-width code block written in the Python programming language\n```\n>Block quotation started\n>Block quotation continued\n>The last line of the block quotation\n**>The expandable block quotation started right after the previous block quotation\n>It is separated from the previous block quotation by an empty bold entity\n>The last line of the expandable block quotation with the expandability mark||";
    let parsed = markdown::parse(sample).unwrap();
    parsed.validate().unwrap();
    let expected = [
        ("bold", "bold *text"),
        ("italic", "italic *text"),
        ("underline", "underline"),
        ("strikethrough", "strikethrough"),
        ("spoiler", "spoiler"),
        (
            "bold",
            "bold italic bold italic bold strikethrough italic bold strikethrough spoiler underline italic bold bold",
        ),
        (
            "italic",
            "italic bold italic bold strikethrough italic bold strikethrough spoiler underline italic bold",
        ),
        (
            "strikethrough",
            "italic bold strikethrough italic bold strikethrough spoiler",
        ),
        ("spoiler", "italic bold strikethrough spoiler"),
        ("underline", "underline italic bold"),
        ("text_link", "inline URL"),
        ("text_link", "inline mention of a user"),
        ("custom_emoji", "👍"),
        ("date_time", "22:45 tomorrow"),
        ("date_time", "22:45 tomorrow"),
        ("code", "inline fixed-width code"),
        ("pre", "pre-formatted fixed-width code block\n"),
        (
            "pre",
            "pre-formatted fixed-width code block written in the Python programming language\n",
        ),
        (
            "blockquote",
            "Block quotation started\nBlock quotation continued\nThe last line of the block quotation\n",
        ),
        (
            "expandable_blockquote",
            "The expandable block quotation started right after the previous block quotation\nIt is separated from the previous block quotation by an empty bold entity\nThe last line of the expandable block quotation with the expandability mark",
        ),
    ];
    let actual = spans(&parsed);
    assert_eq!(
        actual
            .iter()
            .map(|(kind, text)| (kind.as_str(), text.as_str()))
            .collect::<Vec<_>>(),
        expected
    );
    let entities = parsed.entities();
    assert_eq!(entities[10].url.as_deref(), Some("http://www.example.com/"));
    assert_eq!(entities[11].url.as_deref(), Some("tg://user?id=123456789"));
    assert_eq!(
        entities[12].custom_emoji_id.as_deref(),
        Some("5368324170671202286")
    );
    assert_eq!(entities[13].unix_time, Some(UnixTime(1_647_531_900)));
    assert_eq!(entities[13].date_time_format.as_deref(), Some("wDT"));
    assert_eq!(entities[14].date_time_format, None);
    assert_eq!(entities[16].language, None);
    assert_eq!(entities[17].language.as_deref(), Some("python"));
}

#[test]
fn syntax_details_match_the_server_parser() {
    let cases = [
        ("", StyledText::default()),
        ("a\\.b\\\\c \\😀 \\", StyledText::plain("a.b\\c \\😀 \\")),
        ("**____~~||||``", StyledText::default()),
        ("*a**b*", text![bold("a"), bold("b")]),
        ("`a\\`b` `*_`", text![code("a`b"), " ", code("*_")]),
        ("```a```", pre("a")),
        ("```a b```", pre_with_language(" b", "a")),
        ("```rust\r\nx```", pre_with_language("x", "rust")),
        ("```\n\nx```", pre("\nx")),
        ("[a]", link("a", "a")),
        ("[a]()", StyledText::plain("a")),
        ("[a](b\\)c\\\\d)", link("a", "b)c\\d")),
        ("[*a*](u)", link(bold("a"), "u")),
        (
            "[a [b](u) c](v)",
            link(text!["a ", link("b", "u"), " c"], "v"),
        ),
        ("_a __b__ c_", italic(text!["a ", underline("b"), " c"])),
        (">a", blockquote("a")),
        (">a\nb", text![blockquote("a\n"), "b"]),
        (">a\n>b\n\nc", text![blockquote("a\nb\n"), "\nc"]),
        (
            "x\n>a||\ny",
            text!["x\n", expandable_blockquote("a\n"), "y"],
        ),
        (">a||\r\ny", text![expandable_blockquote("a\r\n"), "y"]),
        (">a ||b||", blockquote(text!["a ", spoiler("b")])),
        (">\\>a\n>*b\n>c*", blockquote(text![">a\n", bold("b\nc")])),
        ("\\\n>a", text!["\n", blockquote("a")]),
        ("*>a\n*", bold(blockquote("a\n"))),
        (">", StyledText::default()),
    ];
    for (markup, expected) in cases {
        assert_eq!(markdown::parse(markup).unwrap(), expected, "{markup:?}");
    }
}

#[test]
fn malformed_markup_is_rejected_with_the_reason_and_byte_offset() {
    let reserved = |character, offset| MarkdownError::ReservedCharacter { character, offset };
    let unclosed = |kind: MessageEntityType, offset| MarkdownError::UnclosedEntity { kind, offset };
    let cases = [
        ("a.b", reserved('.', 1)),
        ("a-b", reserved('-', 1)),
        ("a]", reserved(']', 1)),
        ("(a)", reserved('(', 0)),
        ("a|b", reserved('|', 1)),
        ("a!", reserved('!', 1)),
        ("a>b", reserved('>', 1)),
        ("a `b`\n`c` >d", reserved('>', 10)),
        ("*a", unclosed(MessageEntityType::Bold, 0)),
        ("a _b", unclosed(MessageEntityType::Italic, 2)),
        ("__a_", unclosed(MessageEntityType::Italic, 3)),
        ("___a___", unclosed(MessageEntityType::Italic, 6)),
        ("`a", unclosed(MessageEntityType::Code, 0)),
        ("```a``", unclosed(MessageEntityType::Pre, 0)),
        ("[a", unclosed(MessageEntityType::TextLink, 0)),
        ("![a", unclosed(MessageEntityType::CustomEmoji, 0)),
        ("||a|", reserved('|', 3)),
        (">*a\nb*", unclosed(MessageEntityType::Bold, 1)),
        (">||a\nb", unclosed(MessageEntityType::Spoiler, 1)),
        ("[a](b", MarkdownError::UnclosedUrl { offset: 4 }),
        ("![a]", MarkdownError::MissingMediaUrl { offset: 0 }),
        (
            "![a](https://example.com)",
            MarkdownError::InvalidMediaUrl {
                url: "https://example.com".into(),
            },
        ),
        (
            "![a](tg://emoji?id=0)",
            MarkdownError::InvalidMediaUrl {
                url: "tg://emoji?id=0".into(),
            },
        ),
        (
            "![a](tg://time?unix=5&format=rD)",
            MarkdownError::InvalidMediaUrl {
                url: "tg://time?unix=5&format=rD".into(),
            },
        ),
    ];
    for (markup, expected) in cases {
        assert_eq!(markdown::parse(markup).unwrap_err(), expected, "{markup:?}");
    }
    assert!(
        unclosed(MessageEntityType::Bold, 3)
            .to_string()
            .contains("bold")
    );
}

#[test]
fn message_markdown_survives_crossing_and_invalid_entities() {
    let crossing = message(
        "abcdef",
        &[
            MessageEntity::new("bold", 0, 4),
            MessageEntity::new("italic", 2, 4),
        ],
    );
    assert_eq!(crossing.markdown_text(), "*ab_cd_*_ef_");
    let invalid = message(
        "😀_x",
        &[
            MessageEntity::new("bold", 1, 2),
            MessageEntity::new("code", 0, 2),
            MessageEntity::new("italic", 3, 9),
        ],
    );
    assert_eq!(invalid.markdown_text(), "`😀`\\_x");
    let caption: Message = serde_json::from_value(json!({
        "message_id": 1,
        "date": 1,
        "chat": {"id": 1, "type": "private"},
        "caption": "цена: 1.5",
        "caption_entities": [{"type": "underline", "offset": 6, "length": 3}]
    }))
    .unwrap();
    assert_eq!(caption.markdown_text(), "цена: __1\\.5__");
    assert_eq!(message("", &[]).markdown_text(), "");
}

#[derive(Debug, Clone)]
enum Inline {
    Plain(String),
    Code(String),
    Emoji(u64),
    Style(usize, Vec<Inline>),
    Link(String, Vec<Inline>),
    Time(i64, usize, Vec<Inline>),
}

#[derive(Debug, Clone)]
enum Block {
    Line(Vec<Inline>),
    Pre(String, Option<String>),
    Quote(bool, Vec<Vec<Inline>>),
}

const DATE_TIME_FORMATS: [&str; 5] = ["", "r", "w", "wD", "dT"];
const STYLE_KINDS: [MessageEntityType; 5] = [
    MessageEntityType::Bold,
    MessageEntityType::Italic,
    MessageEntityType::Underline,
    MessageEntityType::Strikethrough,
    MessageEntityType::Spoiler,
];

impl Inline {
    fn build(&self, parent: Option<usize>) -> StyledText {
        match self {
            Self::Plain(text) => StyledText::plain(text.as_str()),
            Self::Code(text) => code(text.as_str()),
            Self::Emoji(id) => custom_emoji("🔥", id.to_string()),
            Self::Style(style, children) if Some(*style) == parent => {
                Self::build_all(children, parent)
            }
            Self::Style(style, children) => entity(
                Self::build_all(children, Some(*style)),
                STYLE_KINDS[*style].clone(),
            ),
            Self::Link(url, children) => link(Self::build_all(children, None), url.as_str()),
            Self::Time(unix, format, children) if DATE_TIME_FORMATS[*format].is_empty() => {
                date_time(Self::build_all(children, None), UnixTime(*unix))
            }
            Self::Time(unix, format, children) => date_time_with_format(
                Self::build_all(children, None),
                UnixTime(*unix),
                DATE_TIME_FORMATS[*format],
            ),
        }
    }

    fn build_all(children: &[Self], parent: Option<usize>) -> StyledText {
        children.iter().map(|child| child.build(parent)).collect()
    }
}

impl Block {
    fn build(&self) -> StyledText {
        match self {
            Self::Line(inlines) => text![Inline::build_all(inlines, None), "\n"],
            Self::Pre(text, None) => text![pre(text.as_str()), "\n"],
            Self::Pre(text, Some(language)) => {
                text![pre_with_language(text.as_str(), language.as_str()), "\n"]
            }
            Self::Quote(expandable, lines) => {
                let content: StyledText = lines
                    .iter()
                    .map(|line| text![Inline::build_all(line, None), "\n"])
                    .collect();
                if *expandable {
                    expandable_blockquote(content)
                } else {
                    blockquote(content)
                }
            }
        }
    }
}

fn fragment() -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop_oneof![
            Just("a".to_owned()),
            Just("_*[]()~`>#+-=|{}.!\\".to_owned()),
            Just("😀".to_owned()),
            Just("👩‍💻".to_owned()),
            Just(" ".to_owned()),
            Just("\r".to_owned()),
            "[^\n]".prop_map(String::from),
        ],
        0..4,
    )
    .prop_map(|parts| parts.concat())
}

fn inline() -> impl Strategy<Value = Inline> {
    let leaf = prop_oneof![
        fragment().prop_map(Inline::Plain),
        fragment().prop_map(Inline::Code),
        (1_u64..u64::from(u32::MAX)).prop_map(Inline::Emoji),
    ];
    leaf.prop_recursive(3, 16, 3, |inner| {
        let children = prop::collection::vec(inner, 0..3);
        prop_oneof![
            (0_usize..5, children.clone())
                .prop_map(|(style, children)| Inline::Style(style, children)),
            ("[a-z:/?&=()\\\\]{1,10}", children.clone())
                .prop_map(|(url, children)| Inline::Link(url, children)),
            (1_i64..4_000_000_000, 0..DATE_TIME_FORMATS.len(), children)
                .prop_map(|(unix, format, children)| Inline::Time(unix, format, children)),
        ]
    })
}

fn block() -> impl Strategy<Value = Block> {
    let line = || prop::collection::vec(inline(), 0..3);
    prop_oneof![
        line().prop_map(Block::Line),
        (
            prop_oneof![
                fragment(),
                Just("\nx\n".to_owned()),
                Just("\r\ny".to_owned())
            ],
            prop::option::of("[a-z+#]{1,6}")
        )
            .prop_map(|(text, language)| Block::Pre(text, language)),
        (any::<bool>(), prop::collection::vec(line(), 1..3))
            .prop_map(|(expandable, lines)| Block::Quote(expandable, lines)),
    ]
}

proptest! {
    #[test]
    fn rendering_and_parsing_are_inverse_for_representable_documents(
        blocks in prop::collection::vec(block(), 0..5),
    ) {
        let document: StyledText = blocks.iter().map(Block::build).collect();
        let markup = markdown::render(&document);
        prop_assert_eq!(markdown::parse(&markup).unwrap(), document, "{:?}", markup);
    }

    #[test]
    fn rendering_any_message_gives_valid_markup_with_the_same_text(
        text in prop::collection::vec(
            prop_oneof![fragment(), Just("\n".to_owned()), Just("\n>".to_owned())],
            0..6,
        ).prop_map(|parts| parts.concat()),
        ranges in prop::collection::vec((-2_i64..14, -1_i64..14, 0_usize..9), 0..8),
    ) {
        const KINDS: [&str; 9] = [
            "bold", "italic", "underline", "strikethrough", "spoiler", "code", "pre",
            "blockquote", "expandable_blockquote",
        ];
        let entities: Vec<MessageEntity> = ranges
            .iter()
            .map(|(offset, length, kind)| MessageEntity::new(KINDS[*kind], *offset, *length))
            .collect();
        let rendered = message(&text, &entities).markdown_text();
        let reparsed = markdown::parse(&rendered);
        prop_assert!(reparsed.is_ok(), "{:?} -> {:?}", rendered, reparsed);
        let reparsed = reparsed.unwrap();
        prop_assert_eq!(reparsed.text(), text.as_str(), "{:?}", rendered);
    }

    #[test]
    fn parsing_arbitrary_input_never_panics_and_accepted_entities_address_valid_text(
        input in prop_oneof![
            any::<String>(),
            "[_*\\[\\]()~`>|!\\\\\n a😀.-]{0,30}",
            "(\\*|_|__|~|\\|\\||`|```|```py\n|\\[|\\]\\(u\\)|!\\[|\\]\\(tg://emoji\\?id=5\\)|\n>|\n|\\\\.|a|😀| ){0,14}",
        ],
    ) {
        if let Ok(text) = markdown::parse(&input) {
            let units: Vec<u16> = text.text().encode_utf16().collect();
            for entity in text.entities() {
                let start = usize::try_from(entity.offset).unwrap();
                let end = start + usize::try_from(entity.length).unwrap();
                prop_assert!(entity.length > 0 && end <= units.len());
                prop_assert!(String::from_utf16(&units[start..end]).is_ok());
            }
            let rendered = markdown::render(&text);
            let reparsed = markdown::parse(&rendered);
            prop_assert!(reparsed.is_ok(), "{:?} -> {:?}", rendered, reparsed);
            let reparsed = reparsed.unwrap();
            prop_assert_eq!(reparsed.text(), text.text(), "{:?}", rendered);
        }
    }
}
