use paperplane_types::MessageEntity;
use paperplane_utils::formatting::*;
use proptest::prelude::*;

fn texts(parts: &[StyledText]) -> Vec<&str> {
    parts.iter().map(StyledText::text).collect()
}

fn utf16_length(text: &str) -> usize {
    text.encode_utf16().count()
}

fn kinds_by_unit(text: &StyledText) -> Vec<Vec<String>> {
    let mut kinds = vec![Vec::new(); utf16_length(text.text())];
    for entity in text.entities() {
        let start = usize::try_from(entity.offset).unwrap();
        let end = start + usize::try_from(entity.length).unwrap();
        for unit in &mut kinds[start..end] {
            unit.push(format!(
                "{}:{}",
                entity.kind.as_ref(),
                entity.url.as_deref().unwrap_or_default()
            ));
        }
    }
    kinds
}

#[test]
fn text_within_the_limit_is_one_untouched_part_and_empty_text_has_no_parts() {
    let text = text!["Привет, ", bold("мир"), "! 😀"];
    assert_eq!(split_text(text.clone(), 15), std::slice::from_ref(&text));
    assert_eq!(split_text(text.clone(), 14).len(), 2);
    assert_eq!(split_text(text.clone(), MESSAGE_TEXT_LIMIT), [text]);
    assert_eq!(split_text("", 10), []);
    assert_eq!(split_text(StyledText::default(), 0), []);
    assert_eq!(MESSAGE_TEXT_LIMIT, 4096);
    assert_eq!(CAPTION_LIMIT, 1024);
}

#[test]
fn the_cut_prefers_paragraphs_then_lines_then_sentences_then_spaces() {
    assert_eq!(
        texts(&split_text("aaaa bbbb.\n\ncccc dddd.\neeee", 16)),
        ["aaaa bbbb.\n\n", "cccc dddd.\neeee"]
    );
    assert_eq!(
        texts(&split_text("aaaa bbbb.\ncccc dddd", 14)),
        ["aaaa bbbb.\n", "cccc dddd"]
    );
    assert_eq!(
        texts(&split_text("Раз два. Три четыре! Пять", 15)),
        ["Раз два. ", "Три четыре! ", "Пять"]
    );
    assert_eq!(
        texts(&split_text("aaaa bbbb cccc dddd", 12)),
        ["aaaa bbbb ", "cccc dddd"]
    );
    assert_eq!(texts(&split_text("abcdefghij", 4)), ["abcd", "efgh", "ij"]);
}

#[test]
fn boundaries_in_the_first_half_of_the_window_do_not_produce_tiny_parts() {
    assert_eq!(
        texts(&split_text("a\n\nbbbbbbbbbbbbbbbb", 10)),
        ["a\n\nbbbbbbb", "bbbbbbbbb"]
    );
    assert_eq!(
        texts(&split_text("aaaaaa\n\nbbbbbbbbbb", 10)),
        ["aaaaaa\n\n", "bbbbbbbbbb"]
    );
}

#[test]
fn entities_crossing_a_cut_continue_in_the_next_part_with_local_offsets() {
    let text = text![
        "aa ",
        bold(text!["bbbb ", italic("cccc dddd"), " eeee"]),
        " ff"
    ];
    let parts = split_text(text, 10);
    assert_eq!(texts(&parts), ["aa bbbb ", "cccc dddd ", "eeee ff"]);
    assert_eq!(parts[0].entities(), [MessageEntity::new("bold", 3, 5)]);
    assert_eq!(
        parts[1].entities(),
        [
            MessageEntity::new("bold", 0, 10),
            MessageEntity::new("italic", 0, 9)
        ]
    );
    assert_eq!(parts[2].entities(), [MessageEntity::new("bold", 0, 4)]);
    for part in &parts {
        part.validate().unwrap();
    }
}

#[test]
fn a_short_entity_near_the_limit_moves_to_the_next_part_instead_of_being_cut() {
    let text = text![
        "0123456 ",
        link("ссылка тут", "https://example.com"),
        " хвост"
    ];
    let parts = split_text(text, 12);
    assert_eq!(texts(&parts), ["0123456 ", "ссылка тут ", "хвост"]);
    assert_eq!(
        parts[1].entities(),
        [MessageEntity::new("text_link", 0, 10).url("https://example.com")]
    );
    let long = split_text(code("abcdefghijklmnopqrstuvwxyz"), 10);
    assert_eq!(texts(&long), ["abcdefghij", "klmnopqrst", "uvwxyz"]);
    assert!(long.iter().all(|part| part.entities().len() == 1));
}

#[test]
fn surrogate_pairs_stay_whole_and_only_a_single_oversized_character_exceeds_the_limit() {
    assert_eq!(texts(&split_text("😀😀😀😀😀", 5)), ["😀😀", "😀😀", "😀"]);
    assert_eq!(texts(&split_text("a😀b", 1)), ["a", "😀", "b"]);
    assert_eq!(texts(&split_text("ab", 0)), ["a", "b"]);
    let emoji = split_text(text!["ab", custom_emoji("😀", "5"), "cd"], 3);
    assert_eq!(texts(&emoji), ["ab", "😀c", "d"]);
    assert_eq!(
        emoji[1].entities(),
        [MessageEntity::new("custom_emoji", 0, 2).custom_emoji_id("5")]
    );
}

#[derive(Debug, Clone)]
enum Node {
    Plain(String),
    Style(usize, Vec<Node>),
    Link(Vec<Node>),
}

impl Node {
    fn build(&self) -> StyledText {
        match self {
            Self::Plain(text) => StyledText::plain(text.as_str()),
            Self::Style(0, children) => bold(Self::build_all(children)),
            Self::Style(1, children) => italic(Self::build_all(children)),
            Self::Style(_, children) => quote(Self::build_all(children)),
            Self::Link(children) => link(Self::build_all(children), "https://example.com"),
        }
    }

    fn build_all(children: &[Self]) -> StyledText {
        children.iter().map(Self::build).collect()
    }
}

fn node() -> impl Strategy<Value = Node> {
    let fragment = prop::collection::vec(
        prop_oneof![
            Just("слово".to_owned()),
            Just(" ".to_owned()),
            Just(". ".to_owned()),
            Just("\n".to_owned()),
            Just("\n\n".to_owned()),
            Just("😀".to_owned()),
            Just("👩‍💻".to_owned()),
            any::<char>().prop_map(String::from),
        ],
        0..6,
    )
    .prop_map(|parts| parts.concat());
    fragment
        .prop_map(Node::Plain)
        .prop_recursive(3, 16, 4, |inner| {
            prop_oneof![
                (0_usize..3, prop::collection::vec(inner.clone(), 0..4))
                    .prop_map(|(style, children)| Node::Style(style, children)),
                prop::collection::vec(inner, 0..3).prop_map(Node::Link),
            ]
        })
}

proptest! {
    #[test]
    fn parts_rebuild_the_text_and_every_entity_within_the_limit(
        nodes in prop::collection::vec(node(), 0..6),
        limit in 0_usize..40,
    ) {
        let text = Node::build_all(&nodes);
        let parts = split_text(text.clone(), limit);
        let rebuilt: StyledText = parts.iter().cloned().collect();
        prop_assert_eq!(rebuilt.text(), text.text());
        prop_assert_eq!(kinds_by_unit(&rebuilt), kinds_by_unit(&text));
        for part in &parts {
            prop_assert!(!part.is_empty());
            let length = utf16_length(part.text());
            prop_assert!(
                length <= limit || part.text().chars().count() == 1,
                "{:?} is longer than {}",
                part.text(),
                limit
            );
            let units: Vec<u16> = part.text().encode_utf16().collect();
            for entity in part.entities() {
                let start = usize::try_from(entity.offset).unwrap();
                let end = start + usize::try_from(entity.length).unwrap();
                prop_assert!(entity.length > 0 && end <= units.len());
                prop_assert!(String::from_utf16(&units[start..end]).is_ok());
            }
        }
    }
}
