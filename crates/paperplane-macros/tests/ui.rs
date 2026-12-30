#[test]
fn invalid_macro_attributes_point_to_the_configuration_error() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/unknown_crate_option.rs");
    cases.compile_fail("tests/ui/duplicate_crate_option.rs");
    cases.compile_fail("tests/ui/invalid_crate_literal.rs");
    cases.compile_fail("tests/ui/invalid_crate_path.rs");
    cases.compile_fail("tests/ui/generic_crate_path.rs");
    cases.compile_fail("tests/ui/unsupported_receiver.rs");
    cases.compile_fail("tests/ui/invalid_rename_rule.rs");
    cases.compile_fail("tests/ui/duplicate_alias.rs");
    cases.compile_fail("tests/ui/rest_not_last.rs");
    cases.compile_fail("tests/ui/misplaced_options.rs");
    cases.compile_fail("tests/ui/invalid_command_language.rs");
    cases.compile_fail("tests/ui/invalid_command_scope.rs");
    cases.compile_fail("tests/ui/duplicate_command_description.rs");
    cases.compile_fail("tests/ui/missing_scope_recipient.rs");
    cases.compile_fail("tests/ui/callback_missing_prefix.rs");
    cases.compile_fail("tests/ui/callback_invalid_separator.rs");
    cases.compile_fail("tests/ui/callback_duplicate_variant.rs");
    cases.compile_fail("tests/ui/callback_invalid_receiver.rs");
    cases.compile_fail("tests/ui/states_invalid_receiver.rs");
    cases.compile_fail("tests/ui/states_with_fields.rs");
    cases.compile_fail("tests/ui/states_generic.rs");
    cases.compile_fail("tests/ui/states_empty.rs");
    cases.pass("tests/ui/valid_paths.rs");
    cases.pass("tests/ui/states_valid_paths.rs");
}
