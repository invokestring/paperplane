use paperplane_types::{InputInvoiceMessageContent, LabeledPrice};

const PROVIDER_TOKEN: &str = "284685063:TEST:provider-secret";

fn invoice() -> InputInvoiceMessageContent {
    InputInvoiceMessageContent::new(
        "Coffee",
        "A cup of coffee",
        "order-1",
        "EUR",
        [LabeledPrice::new("Coffee", 150)],
    )
}

#[test]
fn the_payment_provider_token_never_reaches_a_debug_rendering() {
    let printed = format!("{:?}", invoice().provider_token(PROVIDER_TOKEN));
    assert!(!printed.contains(PROVIDER_TOKEN), "{printed}");
    assert!(printed.contains("<redacted>"), "{printed}");
    assert!(printed.contains("A cup of coffee"), "{printed}");
}

#[test]
fn an_absent_provider_token_is_printed_as_none() {
    let printed = format!("{:?}", invoice());
    assert!(printed.contains("provider_token: None"), "{printed}");
    assert!(!printed.contains("<redacted>"), "{printed}");
}

#[test]
fn redaction_does_not_change_the_wire_format() {
    let invoice = invoice().provider_token(PROVIDER_TOKEN);
    let encoded = serde_json::to_string(&invoice).unwrap();
    assert!(encoded.contains(PROVIDER_TOKEN), "{encoded}");
    assert_eq!(
        serde_json::from_str::<InputInvoiceMessageContent>(&encoded).unwrap(),
        invoice
    );
}
