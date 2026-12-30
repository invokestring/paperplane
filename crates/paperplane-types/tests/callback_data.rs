use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

use paperplane_types::{CallbackDataError, CallbackDataReader, CallbackDataWriter};

#[test]
fn writer_and_reader_round_trip_utf8_and_multicharacter_separators() {
    let mut writer = CallbackDataWriter::new("buy", "::").unwrap();
    writer.push("item", &17_u32).unwrap();
    writer.push("name", &"кофе ☕").unwrap();
    let packed = writer.finish().unwrap();
    assert_eq!(packed, "buy::17::кофе ☕");
    let mut reader = CallbackDataReader::new(&packed, "buy", "::")
        .unwrap()
        .unwrap();
    assert_eq!(reader.parse::<u32>("item").unwrap(), 17);
    assert_eq!(reader.parse::<String>("name").unwrap(), "кофе ☕");
    reader.finish().unwrap();
}

#[test]
fn the_64_byte_limit_keeps_unicode_intact_and_returns_an_error_above_the_limit() {
    let text = "é".repeat(31);
    let mut writer = CallbackDataWriter::new("p", ":").unwrap();
    writer.push("text", &text).unwrap();
    let packed = writer.finish().unwrap();
    assert_eq!(packed.len(), 64);
    assert!(packed.ends_with('é'));
    let mut writer = CallbackDataWriter::new("p", ":").unwrap();
    assert!(matches!(
        writer.push("text", &format!("{text}a")),
        Err(CallbackDataError::TooLong {
            bytes: 65,
            limit: 64
        })
    ));
    assert!(matches!(
        CallbackDataReader::new(&format!("{packed}a"), "p", ":"),
        Err(CallbackDataError::TooLong {
            bytes: 65,
            limit: 64
        })
    ));
}

#[test]
fn field_count_and_conversion_failures_are_typed_and_keep_the_original_source() {
    let mut reader = CallbackDataReader::new("p:invalid", "p", ":")
        .unwrap()
        .unwrap();
    let error = reader.parse::<u32>("item").unwrap_err();
    assert!(matches!(
        &error,
        CallbackDataError::InvalidField { field: "item", .. }
    ));
    assert!(
        error
            .source()
            .unwrap()
            .downcast_ref::<ParseIntError>()
            .is_some()
    );
    let mut reader = CallbackDataReader::new("p", "p", ":").unwrap().unwrap();
    assert!(matches!(
        reader.parse::<String>("item"),
        Err(CallbackDataError::MissingField { field: "item" })
    ));
    assert!(matches!(
        CallbackDataReader::new("p:extra", "p", ":")
            .unwrap()
            .unwrap()
            .finish(),
        Err(CallbackDataError::UnexpectedField)
    ));
    assert!(
        CallbackDataReader::new(&"other:".repeat(30), "p", ":")
            .unwrap()
            .is_none()
    );
}

#[test]
fn empty_fields_are_preserved_and_configuration_and_separator_collisions_are_rejected() {
    let mut writer = CallbackDataWriter::new("p", ":").unwrap();
    writer.push("first", &"").unwrap();
    writer.push("second", &"").unwrap();
    let packed = writer.finish().unwrap();
    assert_eq!(packed, "p::");
    let mut reader = CallbackDataReader::new(&packed, "p", ":").unwrap().unwrap();
    assert_eq!(reader.parse::<String>("first").unwrap(), "");
    assert_eq!(reader.parse::<String>("second").unwrap(), "");
    reader.finish().unwrap();
    assert!(matches!(
        CallbackDataWriter::new("", ":"),
        Err(CallbackDataError::InvalidPrefix)
    ));
    assert!(matches!(
        CallbackDataWriter::new("p:x", ":"),
        Err(CallbackDataError::InvalidPrefix)
    ));
    assert!(matches!(
        CallbackDataWriter::new("p", ""),
        Err(CallbackDataError::InvalidSeparator)
    ));
    let mut writer = CallbackDataWriter::new("p", ":").unwrap();
    assert!(matches!(
        writer.push("text", &"a:b"),
        Err(CallbackDataError::SeparatorInField { field: "text" })
    ));
}

#[test]
fn a_failing_display_returns_a_field_error_without_panicking() {
    struct InvalidDisplay;

    impl fmt::Display for InvalidDisplay {
        fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
            Err(fmt::Error)
        }
    }

    let mut writer = CallbackDataWriter::new("p", ":").unwrap();
    let error = writer.push("item", &InvalidDisplay).unwrap_err();
    assert!(matches!(
        error,
        CallbackDataError::FormatField { field: "item", .. }
    ));
    assert!(error.source().unwrap().is::<fmt::Error>());
}

#[test]
fn separator_overlaps_at_boundaries_are_rejected_before_they_corrupt_fields() {
    assert!(matches!(
        CallbackDataWriter::new("p:", "::"),
        Err(CallbackDataError::InvalidPrefix)
    ));
    let mut writer = CallbackDataWriter::new("p", "::").unwrap();
    assert!(matches!(
        writer.push("name", &"value:"),
        Err(CallbackDataError::SeparatorInField { field: "name" })
    ));
    let mut writer = CallbackDataWriter::new("p", "aba").unwrap();
    assert!(matches!(
        writer.push("name", &"valueab"),
        Err(CallbackDataError::SeparatorInField { field: "name" })
    ));
}
