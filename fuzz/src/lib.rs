use arbitrary::{Result, Unstructured};
use paperplane_types::{MessageEntity, UnixTime, User, UserId};
use paperplane_utils::{StyledText, html, markdown};

#[derive(Debug, Clone, PartialEq, paperplane_macros::BotCommands)]
#[paperplane(crate = "::paperplane_dispatch")]
#[commands(rename_all = "lowercase")]
pub enum Command {
    #[command(description = "start the bot", aliases("begin"))]
    Start,
    #[command(description = "mute a member")]
    Mute { username: String, minutes: u32 },
    #[command(description = "say something")]
    Say {
        #[command(rest)]
        message: String,
    },
    #[command(description = "set a ratio", rename = "ratio")]
    Ratio { value: f64, label: String },
}

#[derive(Debug, Clone, PartialEq, Eq, paperplane_macros::CallbackData)]
#[paperplane(crate = "::paperplane_dispatch")]
#[callback(prefix = "cart", separator = ":")]
pub enum Cart {
    Open,
    Add { item: u32, quantity: u8 },
    Remove { item: i64 },
    Note { note: String },
}

const FRAGMENTS: [&str; 18] = [
    "a",
    "Z",
    " ",
    "\t",
    "\n",
    "\n\n",
    "\r\n",
    "\0",
    "я",
    "😀",
    "👩\u{200d}💻",
    ".",
    "*",
    "`",
    ">",
    "|",
    "<b>",
    "&amp;",
];

const KINDS: [&str; 20] = [
    "mention",
    "hashtag",
    "cashtag",
    "bot_command",
    "url",
    "email",
    "phone_number",
    "bold",
    "italic",
    "underline",
    "strikethrough",
    "spoiler",
    "blockquote",
    "expandable_blockquote",
    "code",
    "pre",
    "text_link",
    "text_mention",
    "custom_emoji",
    "date_time",
];

const WORDS: [&str; 14] = [
    "",
    "0",
    "1",
    "-1",
    "5368324170671202286",
    "99999999999999999999",
    "rust",
    "c++",
    "two words",
    "a`b",
    "r",
    "wDT",
    "https://example.com/?a=b&c=d",
    "tg://user?id=1",
];

const EXTREME_OFFSETS: [i64; 6] = [i64::MIN, i64::MIN + 1, -1, 0, i64::MAX - 1, i64::MAX];

pub fn text(source: &mut Unstructured<'_>) -> Result<String> {
    if source.ratio(1, 4)? {
        return source.arbitrary();
    }
    let parts = source.int_in_range(0..=12)?;
    let mut text = String::new();
    for _ in 0..parts {
        text.push_str(source.choose(&FRAGMENTS)?);
    }
    Ok(text)
}

pub fn word(source: &mut Unstructured<'_>) -> Result<String> {
    if source.ratio(1, 4)? {
        return source.arbitrary();
    }
    Ok((*source.choose(&WORDS)?).to_owned())
}

pub fn offset(source: &mut Unstructured<'_>) -> Result<i64> {
    if source.ratio(1, 8)? {
        return Ok(*source.choose(&EXTREME_OFFSETS)?);
    }
    source.int_in_range(-4..=24)
}

pub fn cart(source: &mut Unstructured<'_>) -> Result<Cart> {
    Ok(match source.int_in_range(0..=3)? {
        0 => Cart::Open,
        1 => Cart::Add {
            item: source.arbitrary()?,
            quantity: source.arbitrary()?,
        },
        2 => Cart::Remove {
            item: source.arbitrary()?,
        },
        _ => Cart::Note {
            note: word(source)?,
        },
    })
}

pub fn entities(source: &mut Unstructured<'_>) -> Result<Vec<MessageEntity>> {
    let count = source.int_in_range(0..=6)?;
    (0..count).map(|_| entity(source)).collect()
}

pub fn entity(source: &mut Unstructured<'_>) -> Result<MessageEntity> {
    let kind = *source.choose(&KINDS)?;
    let entity = MessageEntity::new(kind, offset(source)?, offset(source)?);
    if !source.ratio(3, 4)? {
        return Ok(entity);
    }
    Ok(match kind {
        "pre" => entity.language(word(source)?),
        "text_link" => entity.url(word(source)?),
        "text_mention" => entity.user(User::new(
            UserId(source.arbitrary()?),
            source.arbitrary::<bool>()?,
            word(source)?,
        )),
        "custom_emoji" => entity.custom_emoji_id(word(source)?),
        "date_time" => entity
            .unix_time(UnixTime(offset(source)?))
            .date_time_format(word(source)?),
        _ => entity,
    })
}

pub fn assert_entities_address_valid_text(text: &StyledText) {
    let units: Vec<u16> = text.text().encode_utf16().collect();
    let length =
        i64::try_from(units.len()).expect("fuzz inputs stay far below i64::MAX UTF-16 units");
    assert_eq!(
        text.utf16_len(),
        length,
        "the cached UTF-16 length must match the text"
    );
    for entity in text.entities() {
        assert!(
            entity.length > 0,
            "a produced entity must cover at least one UTF-16 unit: {entity:?}"
        );
        let start = usize::try_from(entity.offset)
            .unwrap_or_else(|_| panic!("a produced entity must start inside the text: {entity:?}"));
        let end = usize::try_from(entity.length)
            .ok()
            .and_then(|length| start.checked_add(length))
            .unwrap_or_else(|| panic!("a produced entity must end inside the text: {entity:?}"));
        assert!(
            end <= units.len(),
            "a produced entity must end inside the text: {entity:?}"
        );
        String::from_utf16(&units[start..end]).unwrap_or_else(|error| {
            panic!("a produced entity must not split a surrogate pair: {entity:?}: {error}")
        });
    }
}

pub fn assert_html_keeps_the_text(text: &StyledText) {
    let markup = html::render(text);
    let reparsed = html::parse(&markup)
        .unwrap_or_else(|error| panic!("rendered HTML must parse again: {markup:?}: {error}"));
    assert_eq!(
        reparsed.text(),
        text.text(),
        "rendering and parsing HTML must keep the text: {markup:?}"
    );
    assert_entities_address_valid_text(&reparsed);
}

pub fn assert_markdown_keeps_the_text(text: &StyledText) {
    let markup = markdown::render(text);
    let reparsed = markdown::parse(&markup).unwrap_or_else(|error| {
        panic!("rendered MarkdownV2 must parse again: {markup:?}: {error}")
    });
    assert_eq!(
        reparsed.text(),
        text.text(),
        "rendering and parsing MarkdownV2 must keep the text: {markup:?}"
    );
    assert_entities_address_valid_text(&reparsed);
}
