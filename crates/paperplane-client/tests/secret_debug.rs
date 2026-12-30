use paperplane_client::{
    Bot, CreateInvoiceLink, HttpRequest, HttpResponse, SetWebhook, Transport, TransportFuture,
};
use paperplane_types::LabeledPrice;

const WEBHOOK_URL: &str = "https://bot.example/hook";
const WEBHOOK_SECRET: &str = "ZqF3kTwn-webhook-secret";
const PROVIDER_TOKEN: &str = "284685063:TEST:provider-secret";

#[derive(Debug)]
struct Accepting;

impl Transport for Accepting {
    fn send(&self, _: HttpRequest) -> TransportFuture<'_> {
        Box::pin(async {
            Ok(HttpResponse {
                status: 200,
                body: br#"{"ok":true,"result":true}"#.to_vec(),
            })
        })
    }
}

fn bot() -> Bot {
    Bot::with_transport(
        "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw".parse().unwrap(),
        Accepting,
    )
    .build()
}

#[test]
fn the_webhook_secret_token_never_reaches_a_debug_rendering() {
    let payload = SetWebhook::new(WEBHOOK_URL).secret_token(WEBHOOK_SECRET);
    let printed = format!("{payload:?}");
    assert!(!printed.contains(WEBHOOK_SECRET), "{printed}");
    assert!(printed.contains("<redacted>"), "{printed}");
    assert!(printed.contains(WEBHOOK_URL), "{printed}");
}

#[test]
fn a_webhook_request_hides_the_secret_token_of_its_payload() {
    let request = bot().set_webhook(WEBHOOK_URL).secret_token(WEBHOOK_SECRET);
    let printed = format!("{request:?}");
    assert!(!printed.contains(WEBHOOK_SECRET), "{printed}");
    assert!(printed.contains("<redacted>"), "{printed}");
    assert_eq!(
        request.payload().secret_token.as_deref(),
        Some(WEBHOOK_SECRET)
    );
}

#[test]
fn an_absent_secret_token_is_printed_as_none() {
    let printed = format!("{:?}", SetWebhook::new(WEBHOOK_URL));
    assert!(printed.contains("secret_token: None"), "{printed}");
    assert!(!printed.contains("<redacted>"), "{printed}");
}

#[test]
fn the_payment_provider_token_never_reaches_a_debug_rendering() {
    let payload = CreateInvoiceLink::new(
        "Coffee",
        "A cup of coffee",
        "order-1",
        "EUR",
        [LabeledPrice::new("Coffee", 150)],
    )
    .provider_token(PROVIDER_TOKEN);
    let printed = format!("{payload:?}");
    assert!(!printed.contains(PROVIDER_TOKEN), "{printed}");
    assert!(printed.contains("<redacted>"), "{printed}");
    assert!(printed.contains("Coffee"), "{printed}");
}
