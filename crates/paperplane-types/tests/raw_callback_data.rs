use paperplane_types::{CallbackData, CallbackDataError};

#[test]
fn raw_strings_are_callback_data_within_the_same_64_byte_limit() {
    let exact = "é".repeat(32);
    assert_eq!(exact.pack().unwrap(), exact);
    assert_eq!(String::unpack(&exact).unwrap(), Some(exact.clone()));
    assert_eq!(String::unpack("").unwrap(), Some(String::new()));
    let oversized = format!("{exact}a");
    for result in [
        oversized.pack().map(|_| ()),
        String::unpack(&oversized).map(|_| ()),
    ] {
        assert!(matches!(
            result,
            Err(CallbackDataError::TooLong {
                bytes: 65,
                limit: 64
            })
        ));
    }
}
