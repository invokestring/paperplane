#![cfg(all(feature = "utils", feature = "dispatch"))]

use paperplane::client::{AnswerPreCheckoutQuery, RefundStarPayment, SendInvoice, SendMessage};
use paperplane::prelude::*;
use paperplane_test::{MockResponse, MockTransport, fake};
use serde_json::json;

fn router() -> Router {
    Router::new()
        .message(command("donate"), invoice)
        .pre_checkout_query(any(), approve)
        .message(successful_payment(), thanks)
}

async fn invoice(msg: Ctx<Message>) -> HandlerResult {
    msg.answer_invoice(
        "Поддержать проект",
        "Спасибо!",
        "donate:100",
        payments::STARS,
        payments::stars("Донат", 100),
    )
    .await?;
    Ok(())
}

async fn approve(query: Ctx<PreCheckoutQuery>) -> HandlerResult {
    query.approve().await?;
    Ok(())
}

async fn thanks(msg: Ctx<Message>, payment: SuccessfulPayment) -> HandlerResult {
    if payment.total_amount > 1_000 {
        payment.refund(msg.bot(), UserId(msg.chat.id.0)).await?;
        return Ok(());
    }
    msg.answer(text![
        "Получено ",
        bold(payment.total_amount.to_string()),
        " ⭐"
    ])
    .await?;
    Ok(())
}

fn update(fields: serde_json::Value) -> Update {
    serde_json::from_value(fields).unwrap()
}

fn paid(amount: i64) -> Update {
    update(json!({
        "update_id": 3,
        "message": {
            "message_id": 9,
            "date": 1,
            "chat": {"id": 7, "type": "private"},
            "successful_payment": {
                "currency": "XTR",
                "total_amount": amount,
                "invoice_payload": "donate:100",
                "telegram_payment_charge_id": "charge-1",
                "provider_payment_charge_id": ""
            }
        }
    }))
}

#[tokio::test]
async fn the_stars_donation_flow_from_the_contract_runs_end_to_end() {
    let transport = MockTransport::new([
        MockResponse::ok::<SendInvoice>(&fake::message().build()).unwrap(),
        MockResponse::ok::<AnswerPreCheckoutQuery>(&true).unwrap(),
        MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap(),
        MockResponse::ok::<RefundStarPayment>(&true).unwrap(),
    ]);
    let journal = transport.journal();
    let bot = Bot::with_transport("42:stars-secret".parse().unwrap(), transport.clone()).build();
    let dispatcher = Dispatcher::new(router());
    let donate = fake::message()
        .chat(fake::chat().id(ChatId(7)))
        .text("/donate")
        .update(1);
    let checkout = update(json!({
        "update_id": 2,
        "pre_checkout_query": {
            "id": "query-1",
            "from": {"id": 7, "is_bot": false, "first_name": "Анна"},
            "currency": "XTR",
            "total_amount": 100,
            "invoice_payload": "donate:100"
        }
    }));
    for incoming in [donate, checkout, paid(100), paid(5_000)] {
        assert_eq!(
            dispatcher.feed(bot.clone(), incoming).await.unwrap(),
            RouteOutcome::Handled
        );
    }
    let invoice = serde_json::to_value(journal.expect::<SendInvoice>()).unwrap();
    assert_eq!(invoice["currency"], "XTR");
    assert_eq!(
        invoice["prices"],
        json!([{"label": "Донат", "amount": 100}])
    );
    assert!(invoice.get("provider_token").is_none());
    assert_eq!(
        serde_json::to_value(journal.expect::<AnswerPreCheckoutQuery>()).unwrap(),
        json!({"pre_checkout_query_id": "query-1", "ok": true})
    );
    let thanks = serde_json::to_value(journal.expect::<SendMessage>()).unwrap();
    assert_eq!(thanks["text"], "Получено 100 ⭐");
    assert_eq!(
        thanks["entities"],
        json!([{"type": "bold", "offset": 9, "length": 3}])
    );
    assert_eq!(
        serde_json::to_value(journal.expect::<RefundStarPayment>()).unwrap(),
        json!({"user_id": 7, "telegram_payment_charge_id": "charge-1"})
    );
    transport.assert_finished();
}
