use paperplane_types::{Message, MessageEntity, UnixTime, User, UserId};
use paperplane_utils::formatting::*;
use paperplane_utils::html::{self, HtmlError};
use proptest::prelude::*;
use serde_json::json;

fn message(fields: serde_json::Value) -> Message {
    let mut message = json!({"message_id": 1, "date": 1, "chat": {"id": 1, "type": "private"}});
    if let (Some(message), serde_json::Value::Object(fields)) = (message.as_object_mut(), fields) {
        message.extend(fields);
    }
    serde_json::from_value(message).unwrap()
}

#[test]
fn escape_replaces_only_the_characters_telegram_treats_as_markup() {
    assert_eq!(
        html::escape("a < b && c > \"d\" 'e' 😀"),
        "a &lt; b &amp;&amp; c &gt; &quot;d&quot; 'e' 😀"
    );
    assert_eq!(html::escape(""), "");
    assert_eq!(
        html::parse(&html::escape("<b>&amp;</b>")).unwrap(),
        StyledText::plain("<b>&amp;</b>")
    );
}

#[test]
fn every_renderable_entity_kind_has_its_documented_tag() {
    let user = User::new(UserId(42), false, "actor");
    let cases = [
        (bold("x"), "<b>x</b>"),
        (italic("x"), "<i>x</i>"),
        (underline("x"), "<u>x</u>"),
        (strikethrough("x"), "<s>x</s>"),
        (spoiler("x"), "<tg-spoiler>x</tg-spoiler>"),
        (code("x"), "<code>x</code>"),
        (pre("x"), "<pre>x</pre>"),
        (
            pre_with_language("x", "rust"),
            "<pre><code class=\"language-rust\">x</code></pre>",
        ),
        (
            link("x", "https://example.com/?a=1&b=\"2\""),
            "<a href=\"https://example.com/?a=1&amp;b=&quot;2&quot;\">x</a>",
        ),
        (mention("x", UserId(7)), "<a href=\"tg://user?id=7\">x</a>"),
        (text_mention("x", user), "<a href=\"tg://user?id=42\">x</a>"),
        (
            custom_emoji("🔥", "5368324170671202286"),
            "<tg-emoji emoji-id=\"5368324170671202286\">🔥</tg-emoji>",
        ),
        (blockquote("x"), "<blockquote>x</blockquote>"),
        (
            expandable_blockquote("x"),
            "<blockquote expandable>x</blockquote>",
        ),
        (
            date_time("x", UnixTime(1_647_531_900)),
            "<tg-time unix=\"1647531900\">x</tg-time>",
        ),
        (
            date_time_with_format("x", UnixTime(1_647_531_900), "wDT"),
            "<tg-time unix=\"1647531900\" format=\"wDT\">x</tg-time>",
        ),
    ];
    for (text, expected) in cases {
        assert_eq!(html::render(&text), expected);
    }
    for automatic in [
        username("@actor"),
        hashtag("#tag"),
        cashtag("$USD"),
        bot_command("/start"),
        url("https://example.com/?a&b"),
        email("a@example.com"),
        phone_number("+123"),
        bank_card_number("4111111111111111"),
        ton_address("UQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJKZ"),
        entity("<future>", "future_entity"),
    ] {
        assert_eq!(html::render(&automatic), html::escape(automatic.text()));
    }
}

#[test]
fn entities_telegram_cannot_express_are_rendered_without_their_tag() {
    let cases = [
        MessageEntity::new("custom_emoji", 0, 1).custom_emoji_id("not-an-id"),
        MessageEntity::new("custom_emoji", 0, 1).custom_emoji_id("0"),
        MessageEntity::new("custom_emoji", 0, 1),
        MessageEntity::new("date_time", 0, 1)
            .unix_time(UnixTime(1))
            .date_time_format("zz"),
    ];
    for entity in cases {
        let rendered = message(json!({
            "text": "x",
            "entities": [serde_json::to_value(&entity).unwrap()]
        }))
        .html_text();
        assert_eq!(
            html::parse(&rendered),
            Ok(StyledText::plain("x")),
            "{entity:?} rendered as {rendered:?}"
        );
    }
}

#[test]
fn nested_text_is_rendered_with_escaped_content_and_properly_closed_tags() {
    let text = text![
        "1 < 2 ",
        bold(text![italic("a&b 👩‍💻"), " c"]),
        "\n",
        quote(text![code("x<y"), " ", link("сайт", "https://example.com")]),
    ];
    assert_eq!(
        html::render(&text),
        "1 &lt; 2 <b><i>a&amp;b 👩‍💻</i> c</b>\n<blockquote><code>x&lt;y</code> <a href=\"https://example.com\">сайт</a></blockquote>"
    );
    assert_eq!(html::render(&StyledText::default()), "");
}

#[test]
fn message_text_and_captions_render_without_panicking_on_crossing_or_invalid_entities() {
    let crossing = message(json!({
        "text": "abcdef",
        "entities": [
            {"type": "bold", "offset": 0, "length": 4},
            {"type": "italic", "offset": 2, "length": 4}
        ]
    }));
    assert_eq!(crossing.html_text(), "<b>ab<i>cd</i></b><i>ef</i>");
    let invalid = message(json!({
        "text": "😀<x>",
        "entities": [
            {"type": "bold", "offset": 1, "length": 2},
            {"type": "italic", "offset": 0, "length": 99},
            {"type": "underline", "offset": -1, "length": 2},
            {"type": "spoiler", "offset": 2, "length": 0},
            {"type": "text_link", "offset": 2, "length": 3},
            {"type": "code", "offset": 0, "length": 2}
        ]
    }));
    assert_eq!(invalid.html_text(), "<code>😀</code>&lt;x&gt;");
    let caption = message(json!({
        "caption": "фото & подпись",
        "caption_entities": [{"type": "bold", "offset": 7, "length": 7}]
    }));
    assert_eq!(caption.html_text(), "фото &amp; <b>подпись</b>");
    assert_eq!(message(json!({})).html_text(), "");
    assert_eq!(message(json!({"text": "a<b"})).html_text(), "a&lt;b");
}

#[test]
fn every_supported_tag_and_alias_is_parsed_into_its_entity() {
    let cases = [
        ("<b>x</b>", bold("x")),
        ("<strong>x</strong>", bold("x")),
        ("<i>x</i>", italic("x")),
        ("<em>x</em>", italic("x")),
        ("<u>x</u>", underline("x")),
        ("<ins>x</ins>", underline("x")),
        ("<s>x</s>", strikethrough("x")),
        ("<strike>x</strike>", strikethrough("x")),
        ("<del>x</del>", strikethrough("x")),
        ("<span class=\"tg-spoiler\">x</span>", spoiler("x")),
        ("<span class=tg-spoiler>x</span>", spoiler("x")),
        ("<tg-spoiler>x</tg-spoiler>", spoiler("x")),
        (
            "<a href=\"http://www.example.com/\">inline URL</a>",
            link("inline URL", "http://www.example.com/"),
        ),
        (
            "<a href='tg://user?id=123456789'>mention</a>",
            mention("mention", UserId(123_456_789)),
        ),
        (
            "<a>https://example.com</a>",
            link("https://example.com", "https://example.com"),
        ),
        (
            "<tg-emoji emoji-id=\"5368324170671202286\">👍</tg-emoji>",
            custom_emoji("👍", "5368324170671202286"),
        ),
        (
            "<tg-time unix=\"1647531900\" format=\"wDT\">22:45 tomorrow</tg-time>",
            date_time_with_format("22:45 tomorrow", UnixTime(1_647_531_900), "wDT"),
        ),
        (
            "<tg-time unix=\"1647531900\">22:45 tomorrow</tg-time>",
            date_time("22:45 tomorrow", UnixTime(1_647_531_900)),
        ),
        ("<code>x</code>", code("x")),
        ("<pre>x</pre>", pre("x")),
        (
            "<pre><code class=\"language-python\">x</code></pre>",
            pre_with_language("x", "python"),
        ),
        (
            "<code class=\"language-python\"><pre>x</pre></code>",
            pre_with_language("x", "python"),
        ),
        ("<code class=\"language-python\">x</code>", code("x")),
        ("<blockquote>a\nb</blockquote>", blockquote("a\nb")),
        (
            "<blockquote expandable>a\nb</blockquote>",
            expandable_blockquote("a\nb"),
        ),
        (
            "<blockquote expandable=\"\">x</blockquote>",
            expandable_blockquote("x"),
        ),
        ("<B >x</b >", bold("x")),
        ("<b>x</>", bold("x")),
    ];
    for (markup, expected) in cases {
        assert_eq!(html::parse(markup).unwrap(), expected, "{markup}");
    }
}

#[test]
fn nesting_references_and_empty_tags_follow_the_bot_api_rules() {
    assert_eq!(
        html::parse(
            "<b>bold <i>italic bold <s>italic bold strikethrough <span class=\"tg-spoiler\">italic bold strikethrough spoiler</span></s> <u>underline italic bold</u></i> bold</b>"
        )
        .unwrap(),
        bold(text![
            "bold ",
            italic(text![
                "italic bold ",
                strikethrough(text![
                    "italic bold strikethrough ",
                    spoiler("italic bold strikethrough spoiler")
                ]),
                " ",
                underline("underline italic bold")
            ]),
            " bold"
        ])
    );
    assert_eq!(
        html::parse("&lt;&gt;&amp;&quot; &#128512;&#x1F600 &#65;&#x41; &nbsp; &; & a > b").unwrap(),
        StyledText::plain("<>&\" 😀😀 AA &nbsp; &; & a > b")
    );
    assert_eq!(
        html::parse("😀 <b>👩‍💻</b><i></i><a href=\"https://example.com\"></a>!").unwrap(),
        text!["😀 ", bold("👩‍💻"), "!"]
    );
    assert_eq!(
        html::parse("<pre><code>x</code></pre>").unwrap(),
        entity(code("x"), "pre")
    );
    assert_eq!(
        html::parse("<pre><i><code class=\"language-rust\">x</code></i></pre>").unwrap(),
        entity(italic(code("x")), "pre")
    );
    for dropped in [
        "<tg-time>x</tg-time>",
        "<tg-time unix=\"0\">x</tg-time>",
        "<tg-time unix=\"-5\" format=\"t\">x</tg-time>",
        "<tg-time unix=\"soon\">x</tg-time>",
    ] {
        assert_eq!(
            html::parse(dropped).unwrap(),
            StyledText::plain("x"),
            "{dropped}"
        );
    }
    assert_eq!(html::parse("").unwrap(), StyledText::default());
}

#[test]
fn malformed_markup_is_rejected_with_the_byte_offset_of_the_problem() {
    let cases = [
        ("a <b", HtmlError::UnclosedStartTag { offset: 2 }),
        (
            "<b>x",
            HtmlError::MissingEndTag {
                tag: "b".into(),
                offset: 0,
            },
        ),
        (
            "<script>x</script>",
            HtmlError::UnsupportedTag {
                tag: "script".into(),
                offset: 0,
            },
        ),
        (
            "<br/>",
            HtmlError::UnsupportedTag {
                tag: "br/".into(),
                offset: 0,
            },
        ),
        (
            "x<b />",
            HtmlError::EmptyAttributeName {
                tag: "b".into(),
                offset: 1,
            },
        ),
        (
            "<a href=x\"y\">z</a>",
            HtmlError::InvalidAttributeValue { offset: 8 },
        ),
        (
            "<a href=\"x>z</a>",
            HtmlError::UnclosedStartTag { offset: 0 },
        ),
        (
            "<span>x</span>",
            HtmlError::SpanWithoutSpoilerClass { offset: 0 },
        ),
        (
            "<span class=\"other\">x</span>",
            HtmlError::SpanWithoutSpoilerClass { offset: 0 },
        ),
        ("x</b>", HtmlError::UnexpectedEndTag { offset: 1 }),
        ("<b>x</b", HtmlError::UnclosedEndTag { offset: 4 }),
        (
            "<b><i>x</b></i>",
            HtmlError::UnmatchedEndTag {
                offset: 7,
                expected: "i".into(),
                found: "b".into(),
            },
        ),
        (
            "<tg-emoji emoji-id=\"fire\">🔥</tg-emoji>",
            HtmlError::InvalidCustomEmojiId {
                value: "fire".into(),
            },
        ),
        (
            "<tg-emoji>🔥</tg-emoji>",
            HtmlError::InvalidCustomEmojiId {
                value: String::new(),
            },
        ),
        (
            "<tg-time unix=\"5\" format=\"rD\">x</tg-time>",
            HtmlError::InvalidDateTimeFormat {
                format: "rD".into(),
            },
        ),
        (
            "a &#xD83D;&#xDE00;",
            HtmlError::SurrogateCharacterReference { offset: 2 },
        ),
    ];
    for (markup, expected) in cases {
        assert_eq!(html::parse(markup).unwrap_err(), expected, "{markup}");
    }
    assert!(
        HtmlError::UnmatchedEndTag {
            offset: 7,
            expected: "i".into(),
            found: "b".into()
        }
        .to_string()
        .contains("</i>")
    );
}

#[derive(Debug, Clone)]
enum Node {
    Plain(String),
    Code(String),
    Pre(String, Option<String>),
    Emoji(u64),
    Style(usize, Vec<Node>),
    Link(String, Vec<Node>),
    Quote(bool, Vec<Node>),
    Time(i64, usize, Vec<Node>),
}

const DATE_TIME_FORMATS: [&str; 6] = ["", "r", "w", "wD", "dT", "wdt"];

fn styled(style: usize, text: StyledText) -> StyledText {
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
            Self::Pre(text, None) => pre(text.as_str()),
            Self::Pre(text, Some(language)) => pre_with_language(text.as_str(), language.as_str()),
            Self::Emoji(id) => custom_emoji("🔥", id.to_string()),
            Self::Style(style, children) => styled(*style, Self::build_all(children)),
            Self::Link(url, children) => link(Self::build_all(children), url.as_str()),
            Self::Quote(false, children) => blockquote(Self::build_all(children)),
            Self::Quote(true, children) => expandable_blockquote(Self::build_all(children)),
            Self::Time(unix, format, children) if DATE_TIME_FORMATS[*format].is_empty() => {
                date_time(Self::build_all(children), UnixTime(*unix))
            }
            Self::Time(unix, format, children) => date_time_with_format(
                Self::build_all(children),
                UnixTime(*unix),
                DATE_TIME_FORMATS[*format],
            ),
        }
    }

    fn build_all(children: &[Self]) -> StyledText {
        children.iter().map(Self::build).collect()
    }
}

fn fragment() -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop_oneof![
            Just("a".to_owned()),
            Just("<b>&amp;</b>".to_owned()),
            Just("\"'&<> ".to_owned()),
            Just("😀".to_owned()),
            Just("👩‍💻".to_owned()),
            Just("\n".to_owned()),
            any::<char>().prop_map(String::from),
        ],
        0..4,
    )
    .prop_map(|parts| parts.concat())
}

fn node() -> impl Strategy<Value = Node> {
    let leaf = prop_oneof![
        fragment().prop_map(Node::Plain),
        fragment().prop_map(Node::Code),
        (fragment(), prop::option::of("[a-z+#\"&<]{1,8}"))
            .prop_map(|(text, language)| Node::Pre(text, language)),
        (1_u64..u64::from(u32::MAX)).prop_map(Node::Emoji),
    ];
    leaf.prop_recursive(4, 24, 4, |inner| {
        let children = prop::collection::vec(inner, 0..4);
        prop_oneof![
            (0_usize..5, children.clone())
                .prop_map(|(style, children)| Node::Style(style, children)),
            ("[a-z:/?&=\"<>']{1,12}", children.clone())
                .prop_map(|(url, children)| Node::Link(url, children)),
            (any::<bool>(), children.clone())
                .prop_map(|(expandable, children)| Node::Quote(expandable, children)),
            (1_i64..4_000_000_000, 0..DATE_TIME_FORMATS.len(), children)
                .prop_map(|(unix, format, children)| Node::Time(unix, format, children)),
        ]
    })
}

proptest! {
    #[test]
    fn rendering_and_parsing_are_inverse_for_every_composed_text(
        nodes in prop::collection::vec(node(), 0..5),
    ) {
        let text = Node::build_all(&nodes);
        let markup = html::render(&text);
        prop_assert_eq!(html::parse(&markup).unwrap(), text, "{}", markup);
    }

    #[test]
    fn parsing_arbitrary_input_never_panics_and_accepted_entities_address_valid_text(
        input in prop_oneof![
            any::<String>(),
            "[<>/&#;=\"' a-zA-Z0-9-]{0,40}",
            "(<(b|i|a href=\"x\"|pre|code class=\"language-x\"|blockquote expandable|tg-emoji emoji-id=\"1\")>|</(b|i|a|pre|code|blockquote|tg-emoji)?>|&(lt|amp|#12|#xD800|zz);?|[a😀 ]){0,12}",
        ],
    ) {
        if let Ok(text) = html::parse(&input) {
            let units: Vec<u16> = text.text().encode_utf16().collect();
            for entity in text.entities() {
                let start = usize::try_from(entity.offset).unwrap();
                let end = start + usize::try_from(entity.length).unwrap();
                prop_assert!(entity.length > 0 && end <= units.len());
                prop_assert!(String::from_utf16(&units[start..end]).is_ok());
            }
            prop_assert_eq!(
                text.utf16_len(),
                i64::try_from(units.len()).unwrap()
            );
            let rendered = html::render(&text);
            let reparsed = html::parse(&rendered).unwrap();
            prop_assert_eq!(reparsed.text(), text.text());
        }
    }

    #[test]
    fn message_rendering_accepts_arbitrary_entity_ranges_and_keeps_the_text(
        text in fragment(),
        ranges in prop::collection::vec((-3_i64..12, -2_i64..12, 0_usize..5), 0..8),
    ) {
        let entities: Vec<MessageEntity> = ranges
            .iter()
            .map(|(offset, length, kind)| {
                MessageEntity::new(["bold", "italic", "code", "blockquote", "spoiler"][*kind], *offset, *length)
            })
            .collect();
        let message = message(json!({
            "text": text,
            "entities": serde_json::to_value(&entities).unwrap()
        }));
        let rendered = message.html_text();
        let reparsed = html::parse(&rendered).unwrap();
        prop_assert_eq!(reparsed.text(), text.as_str(), "{}", rendered);
    }
}
