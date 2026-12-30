use std::error::Error;
use std::num::ParseIntError;

use paperplane_dispatch::{CommandArguments, CommandMatch, CommandParseError};

fn command(args: &str) -> CommandMatch {
    CommandMatch {
        prefix: '/',
        name: "test".into(),
        mention: None,
        args: args.into(),
    }
}

#[test]
fn words_support_unicode_whitespace_quotes_fragments_and_escapes() {
    let source =
        command("  17\u{2003}'Иван Петров' \"hello \\\"world\\\"\" a\\ b pre\" mid\"post '' ");
    let mut arguments = CommandArguments::new(&source);
    assert_eq!(arguments.parse::<u32>("id").unwrap(), 17);
    assert_eq!(arguments.parse::<String>("name").unwrap(), "Иван Петров");
    assert_eq!(
        arguments.parse::<String>("quote").unwrap(),
        "hello \"world\""
    );
    assert_eq!(arguments.parse::<String>("escaped").unwrap(), "a b");
    assert_eq!(arguments.parse::<String>("joined").unwrap(), "pre midpost");
    assert_eq!(arguments.parse::<String>("empty").unwrap(), "");
    arguments.finish().unwrap();
}

#[test]
fn single_quotes_keep_backslashes_literal_and_rest_keeps_the_original_text() {
    let source = command("'a\\b'  don't \"change\" \\ anything  ");
    let mut arguments = CommandArguments::new(&source);
    assert_eq!(arguments.parse::<String>("first").unwrap(), "a\\b");
    assert_eq!(
        arguments.rest::<String>("body").unwrap(),
        "don't \"change\" \\ anything  "
    );
    arguments.finish().unwrap();
}

#[test]
fn missing_extra_unclosed_and_dangling_arguments_are_typed_errors() {
    let source = command(" ");
    let mut arguments = CommandArguments::new(&source);
    assert!(matches!(
        arguments.parse::<String>("name"),
        Err(CommandParseError::MissingArgument {
            argument: "name",
            ..
        })
    ));
    let source = command("first extra");
    let mut arguments = CommandArguments::new(&source);
    let _: String = arguments.parse("first").unwrap();
    assert!(matches!(
        arguments.finish(),
        Err(CommandParseError::UnexpectedArgument { position: 6, .. })
    ));
    for text in ["\"unclosed", "'unclosed"] {
        let source = command(text);
        assert!(matches!(
            CommandArguments::new(&source).parse::<String>("name"),
            Err(CommandParseError::UnclosedQuote { position: 0, .. })
        ));
    }
    let source = command("word\\");
    assert!(matches!(
        CommandArguments::new(&source).parse::<String>("name"),
        Err(CommandParseError::DanglingEscape { position: 4, .. })
    ));
}

#[test]
fn conversion_errors_keep_their_original_source_and_identify_the_field() {
    let source = command("invalid");
    let error = CommandArguments::new(&source)
        .parse::<u32>("minutes")
        .unwrap_err();
    assert!(
        matches!(&error, CommandParseError::InvalidArgument { command, argument: "minutes", .. } if command == "test")
    );
    assert!(
        error
            .source()
            .unwrap()
            .downcast_ref::<ParseIntError>()
            .is_some()
    );
    assert!(error.to_string().contains("minutes"));
}

#[test]
fn syntax_offsets_count_utf8_bytes_and_rest_requires_a_nonempty_tail() {
    let source = command("имя \\");
    let mut arguments = CommandArguments::new(&source);
    assert_eq!(arguments.parse::<String>("name").unwrap(), "имя");
    assert!(matches!(
        arguments.parse::<String>("tail"),
        Err(CommandParseError::DanglingEscape { position: 7, .. })
    ));
    let source = command("7 \u{2003}  ");
    let mut arguments = CommandArguments::new(&source);
    assert_eq!(arguments.parse::<u32>("id").unwrap(), 7);
    assert!(matches!(
        arguments.rest::<String>("body"),
        Err(CommandParseError::MissingArgument {
            argument: "body",
            ..
        })
    ));
}
