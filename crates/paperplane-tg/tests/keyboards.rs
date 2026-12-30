#![cfg(all(feature = "utils", feature = "macros"))]

use paperplane::client::{EditMessageReplyMarkup, SendMessage};
use paperplane::prelude::*;
use paperplane_test::{MockResponse, MockTransport, fake};
use serde_json::json;

#[derive(CallbackData, Clone)]
#[callback(prefix = "buy")]
struct Buy {
    item: u32,
    quantity: u8,
}

#[derive(CallbackData, Clone)]
#[callback(prefix = "note")]
struct Note {
    text: String,
}

struct Item {
    id: u32,
    title: String,
}

fn items() -> impl Iterator<Item = Item> {
    ["Кофе", "Чай", "Сок"]
        .into_iter()
        .zip(1..)
        .map(|(title, id)| Item {
            id,
            title: title.to_owned(),
        })
}

fn catalog() -> InlineKeyboard {
    InlineKeyboard::new()
        .buttons(items().map(|item| {
            Button::callback(
                &item.title,
                Buy {
                    item: item.id,
                    quantity: 1,
                },
            )
        }))
        .adjust([2])
        .row([Button::url("Сайт магазина", "https://example.com")])
}

fn bot(responses: usize) -> (Bot, MockTransport) {
    let transport = MockTransport::new(
        (0..responses).map(|_| MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap()),
    );
    let bot = Bot::with_transport("42:keyboard-secret".parse().unwrap(), transport.clone()).build();
    (bot, transport)
}

#[tokio::test]
async fn the_contract_catalog_keyboard_reaches_the_send_message_payload() -> paperplane::Result<()>
{
    let (bot, transport) = bot(1);
    let journal = transport.journal();
    bot.send_message(ChatId(7), "Каталог:")
        .reply_markup(catalog().build()?)
        .await?;
    let payload = serde_json::to_value(journal.expect::<SendMessage>())?;
    assert_eq!(
        payload["reply_markup"],
        json!({"inline_keyboard": [
            [
                {"text": "Кофе", "callback_data": "buy:1:1"},
                {"text": "Чай", "callback_data": "buy:2:1"}
            ],
            [{"text": "Сок", "callback_data": "buy:3:1"}],
            [{"text": "Сайт магазина", "url": "https://example.com"}]
        ]})
    );
    transport.assert_finished();
    Ok(())
}

#[tokio::test]
async fn reply_keyboards_removal_and_force_reply_are_accepted_by_reply_markup_directly() {
    let (bot, transport) = bot(3);
    let journal = transport.journal();
    let keyboard = ReplyKeyboard::new()
        .row(["Да", "Нет"])
        .row([ReplyButton::request_contact("Телефон")])
        .resize_keyboard(true);
    bot.send_message(ChatId(7), "Вопрос")
        .reply_markup(keyboard)
        .await
        .unwrap();
    bot.send_message(ChatId(7), "Отменено")
        .reply_markup(ReplyKeyboardRemove::new())
        .await
        .unwrap();
    bot.send_message(ChatId(7), "Ответьте")
        .reply_markup(ForceReply::new().input_field_placeholder("Имя"))
        .await
        .unwrap();
    let markups: Vec<_> = (0..3)
        .map(|_| {
            serde_json::to_value(journal.expect::<SendMessage>()).unwrap()["reply_markup"].clone()
        })
        .collect();
    assert_eq!(
        markups,
        [
            json!({
                "keyboard": [
                    [{"text": "Да"}, {"text": "Нет"}],
                    [{"text": "Телефон", "request_contact": true}]
                ],
                "resize_keyboard": true
            }),
            json!({"remove_keyboard": true}),
            json!({"force_reply": true, "input_field_placeholder": "Имя"}),
        ]
    );
    transport.assert_finished();
}

#[tokio::test]
async fn inline_keyboards_update_existing_messages_and_unpackable_data_stops_before_any_request() {
    let transport = MockTransport::new([MockResponse::ok::<EditMessageReplyMarkup>(
        &paperplane::client::MessageOrTrue::True,
    )
    .unwrap()]);
    let journal = transport.journal();
    let bot = Bot::with_transport("42:keyboard-secret".parse().unwrap(), transport.clone()).build();
    bot.edit_message_reply_markup()
        .chat_id(ChatId(7))
        .message_id(11)
        .reply_markup(catalog().build().unwrap())
        .await
        .unwrap();
    let payload = serde_json::to_value(journal.expect::<EditMessageReplyMarkup>()).unwrap();
    assert_eq!(
        payload["reply_markup"]["inline_keyboard"][2][0]["url"],
        "https://example.com"
    );
    let unpackable = catalog().button(Button::callback(
        "Заметка",
        Note {
            text: "я".repeat(40),
        },
    ));
    let error = unpackable.clone().build().unwrap_err();
    assert!(matches!(
        &error,
        KeyboardError::CallbackData { text, .. } if text == "Заметка"
    ));
    assert!(
        propagate(unpackable)
            .unwrap_err()
            .to_string()
            .contains("Заметка")
    );
    transport.assert_finished();
}

fn propagate(keyboard: InlineKeyboard) -> paperplane::Result<InlineKeyboardMarkup> {
    Ok(keyboard.build()?)
}
