#[test]
fn invalid_handlers_explain_the_required_signature() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/wrong_extractor.rs");
    cases.compile_fail("tests/ui/synchronous_handler.rs");
    cases.compile_fail("tests/ui/wrong_return_type.rs");
    cases.pass("tests/ui/corrected_handlers.rs");
}

#[test]
fn diagnostics_name_the_supported_fixes() {
    for name in [
        "wrong_extractor",
        "synchronous_handler",
        "wrong_return_type",
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("tests/ui/{name}.stderr"));
        let diagnostic = std::fs::read_to_string(path).unwrap();
        assert!(diagnostic.contains("async"), "{name}");
        assert!(diagnostic.contains("HandlerResult"), "{name}");
        assert!(diagnostic.contains("tests/ui/"), "{name}");
        if name == "wrong_extractor" {
            assert!(diagnostic.contains("FromContext"));
            assert!(diagnostic.contains("Data<T>"));
            assert!(diagnostic.contains("Dispatcher::data"));
        }
    }
}
