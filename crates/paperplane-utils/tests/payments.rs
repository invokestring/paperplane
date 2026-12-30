use paperplane_client::{
    Bot, CreateInvoiceLink, EditUserStarSubscription, RefundStarPayment, SendInvoice,
};
use paperplane_test::{MockResponse, MockTransport, fake};
use paperplane_types::{ChatId, SuccessfulPayment, UserId};
use paperplane_utils::payments::{STAR_SUBSCRIPTION_PERIOD, STARS, SuccessfulPaymentExt, stars};
use serde_json::json;

fn bot(responses: impl IntoIterator<Item = MockResponse>) -> (Bot, MockTransport) {
    let transport = MockTransport::new(responses);
    let bot = Bot::with_transport("42:payments-secret".parse().unwrap(), transport.clone()).build();
    (bot, transport)
}

fn payment(fields: serde_json::Value) -> SuccessfulPayment {
    let mut payment = json!({
        "currency": "XTR",
        "total_amount": 100,
        "invoice_payload": "donate:100",
        "telegram_payment_charge_id": "charge-1",
        "provider_payment_charge_id": ""
    });
    if let (Some(payment), serde_json::Value::Object(fields)) = (payment.as_object_mut(), fields) {
        payment.extend(fields);
    }
    serde_json::from_value(payment).unwrap()
}

#[tokio::test]
async fn a_stars_invoice_has_the_xtr_currency_one_price_and_no_provider_token() {
    let (bot, transport) = bot([
        MockResponse::ok::<SendInvoice>(&fake::message().build()).unwrap(),
        MockResponse::ok::<CreateInvoiceLink>(&"https://t.me/$invoice".to_owned()).unwrap(),
    ]);
    let journal = transport.journal();
    bot.send_invoice(
        ChatId(7),
        "Поддержать проект",
        "Спасибо!",
        "donate:100",
        STARS,
        stars("Донат", 100),
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::to_value(journal.expect::<SendInvoice>()).unwrap(),
        json!({
            "chat_id": 7,
            "title": "Поддержать проект",
            "description": "Спасибо!",
            "payload": "donate:100",
            "currency": "XTR",
            "prices": [{"label": "Донат", "amount": 100}]
        })
    );
    let link = bot
        .create_invoice_link("Подписка", "Месяц", "sub:1", STARS, stars("Подписка", 250))
        .subscription_period(STAR_SUBSCRIPTION_PERIOD)
        .await
        .unwrap();
    assert_eq!(link, "https://t.me/$invoice");
    let payload = serde_json::to_value(journal.expect::<CreateInvoiceLink>()).unwrap();
    assert_eq!(payload["subscription_period"], 2_592_000);
    assert_eq!(payload["currency"], "XTR");
    assert_eq!(
        payload["prices"],
        json!([{"label": "Подписка", "amount": 250}])
    );
    transport.assert_finished();
}

#[tokio::test]
async fn a_received_payment_is_refunded_and_its_subscription_cancelled_or_restored_by_charge_id() {
    let (bot, transport) = bot([
        MockResponse::ok::<RefundStarPayment>(&true).unwrap(),
        MockResponse::ok::<EditUserStarSubscription>(&true).unwrap(),
        MockResponse::ok::<EditUserStarSubscription>(&true).unwrap(),
    ]);
    let journal = transport.journal();
    let payment = payment(json!({}));
    assert!(payment.refund(&bot, UserId(5)).await.unwrap());
    assert!(payment.cancel_subscription(&bot, UserId(5)).await.unwrap());
    assert!(payment.restore_subscription(&bot, UserId(5)).await.unwrap());
    assert_eq!(
        serde_json::to_value(journal.expect::<RefundStarPayment>()).unwrap(),
        json!({"user_id": 5, "telegram_payment_charge_id": "charge-1"})
    );
    for is_canceled in [true, false] {
        assert_eq!(
            serde_json::to_value(journal.expect::<EditUserStarSubscription>()).unwrap(),
            json!({
                "user_id": 5,
                "telegram_payment_charge_id": "charge-1",
                "is_canceled": is_canceled
            })
        );
    }
    transport.assert_finished();
}

#[test]
fn payments_are_classified_by_currency_and_subscription_fields() {
    let donation = payment(json!({}));
    assert!(donation.is_stars());
    assert!(!donation.is_subscription());
    let subscription = payment(json!({
        "subscription_expiration_date": 1_700_000_000,
        "is_recurring": true,
        "is_first_recurring": true
    }));
    assert!(subscription.is_stars() && subscription.is_subscription());
    let fiat = payment(json!({"currency": "USD", "total_amount": 499}));
    assert!(!fiat.is_stars() && !fiat.is_subscription());
    assert_eq!(STARS, "XTR");
    assert_eq!(STAR_SUBSCRIPTION_PERIOD, 30 * 24 * 60 * 60);
}
