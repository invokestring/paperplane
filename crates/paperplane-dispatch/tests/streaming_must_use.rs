#[test]
fn a_streaming_answer_warns_when_it_is_dropped_without_being_awaited() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/unused_streaming_answer.rs");
}

#[test]
fn the_diagnostic_explains_that_the_answer_has_to_be_awaited() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/ui/unused_streaming_answer.stderr");
    let diagnostic = std::fs::read_to_string(path).unwrap();
    assert_eq!(
        diagnostic
            .matches("a streaming answer does nothing until awaited")
            .count(),
        2,
        "{diagnostic}"
    );
    assert!(diagnostic.contains("StreamingAnswer"), "{diagnostic}");
}
