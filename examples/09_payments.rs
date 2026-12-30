use paperplane::prelude::*;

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
        "XTR",
        [LabeledPrice::new("Донат", 100)],
    )
    .await?;
    Ok(())
}

async fn approve(query: Ctx<PreCheckoutQuery>) -> HandlerResult {
    query.approve().await?;
    Ok(())
}

async fn thanks(msg: Ctx<Message>, payment: SuccessfulPayment) -> HandlerResult {
    msg.answer(text![
        "Получено ",
        bold(payment.total_amount.to_string()),
        " ⭐"
    ])
    .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    Dispatcher::new(router())
        .run_polling(Bot::from_env()?)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use paperplane::client::{AnswerPreCheckoutQuery, SendInvoice, SendMessage};
    use paperplane_test::{MockResponse, MockTransport, fake};
    use serde_json::{Value, json};

    fn bot(responses: impl IntoIterator<Item = MockResponse>) -> (Bot, MockTransport) {
        let transport = MockTransport::new(responses);
        let bot =
            Bot::with_transport("42:payments-secret".parse().unwrap(), transport.clone()).build();
        (bot, transport)
    }

    fn update(fields: Value) -> Update {
        serde_json::from_value(fields).unwrap()
    }

    fn message(update_id: i64, fields: Value) -> Update {
        let mut message = json!({
            "message_id": update_id,
            "date": 1,
            "chat": {"id": 7, "type": "private"},
            "from": {"id": 7, "is_bot": false, "first_name": "Анна"}
        });
        if let (Some(message), Value::Object(fields)) = (message.as_object_mut(), fields) {
            message.extend(fields);
        }
        update(json!({"update_id": update_id, "message": message}))
    }

    #[tokio::test]
    async fn donate_sends_a_stars_invoice_with_one_price() {
        let (bot, transport) =
            bot([MockResponse::ok::<SendInvoice>(&fake::message().build()).unwrap()]);
        assert_eq!(
            Dispatcher::new(router())
                .feed(bot, message(1, json!({"text": "/donate"})))
                .await
                .unwrap(),
            RouteOutcome::Handled
        );
        assert_eq!(
            serde_json::to_value(transport.journal().expect::<SendInvoice>()).unwrap(),
            json!({
                "chat_id": 7,
                "title": "Поддержать проект",
                "description": "Спасибо!",
                "payload": "donate:100",
                "currency": "XTR",
                "prices": [{"label": "Донат", "amount": 100}]
            })
        );
        transport.assert_finished();
    }

    #[tokio::test]
    async fn the_checkout_is_approved_and_the_payment_is_acknowledged_with_its_amount() {
        let (bot, transport) = bot([
            MockResponse::ok::<AnswerPreCheckoutQuery>(&true).unwrap(),
            MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap(),
        ]);
        let journal = transport.journal();
        let dispatcher = Dispatcher::new(router());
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
        let paid = message(
            3,
            json!({"successful_payment": {
                "currency": "XTR",
                "total_amount": 100,
                "invoice_payload": "donate:100",
                "telegram_payment_charge_id": "charge-1",
                "provider_payment_charge_id": ""
            }}),
        );
        for incoming in [checkout, paid] {
            assert_eq!(
                dispatcher.feed(bot.clone(), incoming).await.unwrap(),
                RouteOutcome::Handled
            );
        }
        assert_eq!(
            serde_json::to_value(journal.expect::<AnswerPreCheckoutQuery>()).unwrap(),
            json!({"pre_checkout_query_id": "query-1", "ok": true})
        );
        assert_eq!(
            serde_json::to_value(journal.expect::<SendMessage>()).unwrap(),
            json!({
                "chat_id": 7,
                "text": "Получено 100 ⭐",
                "entities": [{"type": "bold", "offset": 9, "length": 3}]
            })
        );
        transport.assert_finished();
    }

    #[tokio::test]
    async fn ordinary_messages_and_failed_requests_are_not_mistaken_for_payments() {
        let (bot, transport) = bot([MockResponse::json::<AnswerPreCheckoutQuery>(
            400,
            &json!({"ok": false, "error_code": 400, "description": "Bad Request: query is too old"}),
        )
        .unwrap()]);
        let dispatcher = Dispatcher::new(router());
        assert_eq!(
            dispatcher
                .feed(bot.clone(), message(1, json!({"text": "спасибо"})))
                .await
                .unwrap(),
            RouteOutcome::Unhandled
        );
        let checkout = update(json!({
            "update_id": 2,
            "pre_checkout_query": {
                "id": "query-2",
                "from": {"id": 7, "is_bot": false, "first_name": "Анна"},
                "currency": "XTR",
                "total_amount": 100,
                "invoice_payload": "donate:100"
            }
        }));
        let error = dispatcher.feed(bot, checkout).await.unwrap_err();
        assert!(error.to_string().contains("query is too old"), "{error}");
        transport.assert_finished();
    }
}

#[cfg(test)]
mod dialogs {
    use super::*;
    use paperplane::client::{AnswerPreCheckoutQuery, SendInvoice};
    use paperplane_test::prelude::*;
    use serde_json::json;

    #[tokio::test]
    async fn a_donation_goes_from_the_invoice_to_the_thanks() {
        let bot = TestBot::new(router());
        let mut chat = bot.private_chat(fake::user());

        chat.send("/donate").await;
        assert_eq!(chat.expect::<SendInvoice>().currency, "XTR");

        let checkout = fake::pre_checkout_query().update(100);
        assert_eq!(bot.feed(checkout).await.unwrap(), RouteOutcome::Handled);
        assert!(chat.expect::<AnswerPreCheckoutQuery>().ok);

        let payment: SuccessfulPayment = serde_json::from_value(json!({
            "currency": "XTR",
            "total_amount": 100,
            "invoice_payload": "donate:100",
            "telegram_payment_charge_id": "telegram-1",
            "provider_payment_charge_id": "provider-1"
        }))
        .unwrap();
        chat.send_message(fake::message().successful_payment(payment))
            .await;
        chat.expect_message().text("Получено 100 ⭐");
        chat.expect_no_more_requests();
    }
}
