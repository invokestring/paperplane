#![cfg(all(feature = "dispatch", feature = "utils"))]

use paperplane::client::SendRichMessage;
use paperplane::prelude::*;
use paperplane_test::{MockResponse, MockTransport, fake};
use serde_json::json;

async fn report(msg: Ctx<Message>) -> HandlerResult {
    let report = RichMessage::new()
        .heading("Заказ")
        .paragraph(text!["Статус: ", bold("оплачен")])
        .table(["Товар", "Цена"], [["Кофе", "200"]])
        .buttons([rich::callback_button("Повторить", "repeat")]);
    msg.answer_rich_message(report).await?;
    Ok(())
}

#[tokio::test]
async fn a_built_rich_message_is_sent_by_the_shortcut_as_blocks() {
    let transport =
        MockTransport::new([
            MockResponse::ok::<SendRichMessage>(&fake::message().build()).unwrap(),
        ]);
    let bot = Bot::with_transport("42:rich-secret".parse().unwrap(), transport.clone()).build();
    let update: Update = serde_json::from_value(json!({
        "update_id": 1,
        "message": {"message_id": 1, "date": 1, "chat": {"id": 7, "type": "private"}, "text": "/report"}
    }))
    .unwrap();
    Dispatcher::new(Router::new().message(any(), report))
        .feed(bot, update)
        .await
        .unwrap();
    let sent = serde_json::to_value(transport.journal().expect::<SendRichMessage>()).unwrap();
    assert_eq!(sent["chat_id"], 7);
    assert_eq!(
        sent["rich_message"],
        json!({"blocks": [
            {"type": "heading", "text": "Заказ", "size": 1},
            {"type": "paragraph", "text": ["Статус: ", {"type": "bold", "text": "оплачен"}]},
            {"type": "table", "cells": [
                [
                    {"text": "Товар", "is_header": true, "align": "left", "valign": "top"},
                    {"text": "Цена", "is_header": true, "align": "left", "valign": "top"}
                ],
                [
                    {"text": "Кофе", "align": "left", "valign": "top"},
                    {"text": "200", "align": "left", "valign": "top"}
                ]
            ]},
            {"type": "buttons", "buttons": [{"text": "Повторить", "callback_data": "repeat"}]}
        ]})
    );
    transport.assert_finished();
}
