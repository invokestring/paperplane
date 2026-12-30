use std::io::Write;

use scraper::{Html, Selector};
use xtask::spec::ir::{TypeExpr, TypeKind};
use xtask::spec::parse::parse;

fn page(body: &str) -> String {
    format!(
        r#"<div id="dev_page_content"><h3>Recent changes</h3><h4>August 24, 2026</h4><p><strong>Bot API 10.3</strong></p>{body}</div>"#
    )
}

#[test]
fn parses_objects_and_optional_fields_with_markdown_descriptions() {
    let spec = parse(&page(
        r##"<h3>Available types</h3><h4>Message</h4>
        <p>A <strong>message</strong> with <code>text</code>. See <a href="#user">User</a>.</p>
        <table><thead><tr><th>Field</th><th>Type</th><th>Description</th></tr></thead><tbody>
        <tr><td>id</td><td>Integer</td><td>Identifier</td></tr>
        <tr><td>text</td><td>String</td><td><em>Optional</em>. Text of the message</td></tr>
        </tbody></table>"##,
    ))
    .unwrap();
    assert_eq!(spec.version, "10.3");
    assert_eq!(spec.release_date, "2026-08-24");
    assert_eq!(spec.types[0].section, "Available types");
    assert_eq!(
        spec.types[0].description,
        "A **message** with `text`. See [User](https://core.telegram.org/bots/api#user)."
    );
    let TypeKind::Object { fields } = &spec.types[0].kind else {
        panic!("expected object")
    };
    assert!(fields[0].required);
    assert!(!fields[1].required);
    assert_eq!(fields[1].description, "_Optional_. Text of the message");
}

#[test]
fn method_required_column_and_methods_without_parameters_are_preserved() {
    let spec = parse(&page(
        r"<h3>Available methods</h3><h4>sendMessage</h4><p>Returns Message.</p>
        <table><tr><th>Parameter</th><th>Type</th><th>Required</th><th>Description</th></tr>
        <tr><td>chat_id</td><td>Integer or String</td><td>Yes</td><td>Target chat</td></tr>
        <tr><td>text</td><td>String</td><td>Optional</td><td>Text</td></tr></table>
        <h4>getMe</h4><p>Returns User.</p>",
    ))
    .unwrap();
    assert_eq!(
        spec.methods
            .iter()
            .map(|method| method.name.as_str())
            .collect::<Vec<_>>(),
        ["sendMessage", "getMe"]
    );
    assert!(spec.methods[0].params[0].required);
    assert!(!spec.methods[0].params[1].required);
    assert_eq!(
        spec.methods[0].params[0].ty,
        TypeExpr::OneOf(vec![TypeExpr::Integer, TypeExpr::String])
    );
    assert_eq!(spec.methods[1].params, []);
}

#[test]
fn parses_unions_and_markers_without_confusing_description_lists_with_fields() {
    let spec = parse(&page(r##"<h3>Available types</h3><h4>ChatMember</h4><p>One of:</p>
        <ul><li><a href="#chatmemberowner">ChatMemberOwner</a></li><li><a href="#chatmembermember">ChatMemberMember</a></li></ul>
        <h4>CallbackGame</h4><p>A placeholder, currently holds no information.</p>
        <h4>InputFile</h4><p>Contents of a file to upload.</p>"##)).unwrap();
    assert_eq!(
        spec.types[0].kind,
        TypeKind::Union {
            native_forms: vec![],
            variants: vec!["ChatMemberOwner".into(), "ChatMemberMember".into()],
            discriminator: None
        }
    );
    assert_eq!(spec.types[1].kind, TypeKind::Marker);
    assert_eq!(spec.types[2].kind, TypeKind::Marker);
}

#[test]
fn entries_end_at_sections_and_non_identifier_headings() {
    let spec = parse(&page(r"<h3>Available types</h3><h4>CallbackGame</h4><p>A placeholder.</p>
        <h3>Available methods</h3><p>Unrelated section description.</p><h4>getMe</h4><p>Returns User.</p>
        <h4>Formatting options</h4><p>Unrelated formatting description.</p><h4>close</h4><p>Returns True.</p>")).unwrap();
    assert_eq!(spec.types[0].description, "A placeholder.");
    assert_eq!(spec.methods[0].description, "Returns User.");
    assert_eq!(spec.methods[1].name, "close");
    assert_eq!(
        spec.sections,
        ["Recent changes", "Available types", "Available methods"]
    );
}

#[test]
fn type_grammar_preserves_recursive_arrays_and_all_union_separators() {
    let cases = [
        (
            "Array of Array of PhotoSize",
            TypeExpr::Array(Box::new(TypeExpr::Array(Box::new(TypeExpr::Named(
                "PhotoSize".into(),
            ))))),
        ),
        (
            "InputFile or String",
            TypeExpr::OneOf(vec![TypeExpr::InputFile, TypeExpr::String]),
        ),
        (
            "A, B, C and D",
            TypeExpr::OneOf(
                ["A", "B", "C", "D"]
                    .map(|name| TypeExpr::Named(name.into()))
                    .into(),
            ),
        ),
        (
            "Array of X or Y",
            TypeExpr::Array(Box::new(TypeExpr::OneOf(vec![
                TypeExpr::Named("X".into()),
                TypeExpr::Named("Y".into()),
            ]))),
        ),
        ("Float", TypeExpr::Float),
        ("Boolean", TypeExpr::Boolean),
        ("True", TypeExpr::True),
    ];
    for (source, expected) in cases {
        let body = format!(
            "<h3>Available types</h3><h4>Object</h4><p>An object.</p><table><tr><th>Field</th><th>Type</th><th>Description</th></tr><tr><td>value</td><td>{source}</td><td>Value</td></tr></table>"
        );
        let spec = parse(&page(&body)).unwrap();
        let TypeKind::Object { fields } = &spec.types[0].kind else {
            panic!("expected object")
        };
        assert_eq!(fields[0].ty, expected, "{source}");
    }
}

#[test]
fn html5_recovery_handles_nested_anchors_and_decodes_entities() {
    let spec = parse(&page(r#"<h3>Available types</h3><h4>CallbackGame</h4><p>A placeholder. <a href="https://example.com"><a href="https://example.com">Example &amp; test</a></a> &lt;ok&gt;.</p>"#)).unwrap();
    assert!(
        spec.types[0]
            .description
            .contains("[Example & test](https://example.com) <ok>.")
    );
}

#[test]
fn identifiers_can_contain_digits_as_in_mpeg4_gif_types() {
    let spec = parse(&page(r##"<h3>Available types</h3><h4>Result</h4><p>One of:</p><ul><li><a href="#inlinequeryresultmpeg4gif">InlineQueryResultMpeg4Gif</a></li></ul><h4>InlineQueryResultMpeg4Gif</h4><p>An object.</p><table><tr><th>Field</th><th>Type</th><th>Description</th></tr><tr><td>value</td><td>InlineQueryResultCachedMpeg4Gif</td><td>A value</td></tr></table>"##)).unwrap();
    assert_eq!(spec.types.len(), 2);
    assert_eq!(spec.types[1].name, "InlineQueryResultMpeg4Gif");
    assert_eq!(
        spec.types[0].kind,
        TypeKind::Union {
            native_forms: vec![],
            variants: vec!["InlineQueryResultMpeg4Gif".into()],
            discriminator: None
        }
    );
}

#[test]
fn version_metadata_is_scoped_to_the_document_content() {
    let html = format!(
        "<strong>Bot API 999.0</strong>{}",
        page("<h3>Available types</h3><h4>CallbackGame</h4><p>A placeholder.</p>")
    );
    let spec = parse(&html).unwrap();
    assert_eq!(spec.version, "10.3");
}

#[test]
fn inline_emoji_images_preserve_their_alt_text() {
    let spec = parse(&page(r#"<h3>Available types</h3><h4>CallbackGame</h4><p>A placeholder with “<img class="emoji" alt="🎲" src="dice.png">”.</p>"#)).unwrap();
    assert_eq!(spec.types[0].description, "A placeholder with “🎲”.");
}

#[test]
fn release_dates_validate_calendar_days_including_leap_years() {
    let body = "<h3>Available types</h3><h4>CallbackGame</h4><p>A placeholder.</p>";
    for (date, expected) in [
        ("February 29, 2024", Some("2024-02-29")),
        ("February 29, 2026", None),
        ("April 31, 2026", None),
    ] {
        let html = page(body).replace("August 24, 2026", date);
        let result = parse(&html);
        if let Some(expected) = expected {
            assert_eq!(result.unwrap().release_date, expected);
        } else {
            assert!(result.is_err(), "{date}");
        }
    }
}

#[test]
fn malformed_tables_and_unknown_type_expressions_report_the_location() {
    for (ty, required, expected) in [
        ("a mystery", "Yes", "sendMessage.value"),
        ("String", "Maybe", "sendMessage.value"),
    ] {
        let body = format!(
            "<h3>Available methods</h3><h4>sendMessage</h4><p>A method.</p><table><tr><th>Parameter</th><th>Type</th><th>Required</th><th>Description</th></tr><tr><td>value</td><td>{ty}</td><td>{required}</td><td>A value</td></tr></table>"
        );
        let error = parse(&page(&body)).unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
    }
    assert!(parse("<h4>Message</h4>").is_err());
    assert!(
        parse(&page(
            "<h3>Available types</h3><h4>Mystery</h4><p>Unrecognized schema.</p>"
        ))
        .is_err()
    );
}

#[test]
fn snapshot_parses_every_definition_and_retains_thinking_block_fields() {
    let html = include_str!("../../spec/bot-api.html");
    let spec = parse(html).unwrap();
    let document = Html::parse_document(html);
    let headings = Selector::parse("#dev_page_content h4").unwrap();
    let names: Vec<_> = document
        .select(&headings)
        .map(|heading| heading.text().collect::<String>())
        .filter(|name| {
            name.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
                && name.bytes().all(|byte| byte.is_ascii_alphanumeric())
        })
        .collect();
    let types: Vec<_> = names
        .iter()
        .filter(|name| name.as_bytes()[0].is_ascii_uppercase())
        .map(String::as_str)
        .collect();
    let methods: Vec<_> = names
        .iter()
        .filter(|name| name.as_bytes()[0].is_ascii_lowercase())
        .map(String::as_str)
        .collect();
    assert_eq!(
        spec.types
            .iter()
            .map(|definition| definition.name.as_str())
            .collect::<Vec<_>>(),
        types
    );
    assert_eq!(
        spec.methods
            .iter()
            .map(|definition| definition.name.as_str())
            .collect::<Vec<_>>(),
        methods
    );
    let thinking = spec
        .types
        .iter()
        .find(|definition| definition.name == "InputRichBlockThinking")
        .unwrap();
    let TypeKind::Object { fields } = &thinking.kind else {
        panic!("thinking block has fields in the snapshot")
    };
    assert_eq!(
        fields
            .iter()
            .map(|field| field.name.as_str())
            .collect::<Vec<_>>(),
        ["type", "text"]
    );
    let object_count = spec
        .types
        .iter()
        .filter(|definition| matches!(definition.kind, TypeKind::Object { .. }))
        .count();
    let union_count = spec
        .types
        .iter()
        .filter(|definition| matches!(definition.kind, TypeKind::Union { .. }))
        .count();
    writeln!(
        std::io::stdout(),
        "snapshot: {} types ({} objects, {} unions, {} markers), {} methods",
        spec.types.len(),
        object_count,
        union_count,
        spec.types.len() - object_count - union_count,
        spec.methods.len()
    )
    .unwrap();
}
