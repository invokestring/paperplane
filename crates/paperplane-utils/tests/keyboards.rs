use std::error::Error;

use paperplane_client::ReplyMarkup;
use paperplane_types::{
    CallbackData, CallbackDataError, CallbackDataReader, CallbackDataWriter, InlineKeyboardButton,
    InlineKeyboardMarkup, KeyboardButton, KeyboardButtonPollType, KeyboardButtonRequestChat,
    KeyboardButtonRequestManagedBot, KeyboardButtonRequestUsers, LoginUrl, ReplyKeyboardMarkup,
    SwitchInlineQueryChosenChat,
};
use paperplane_utils::keyboard::*;
use proptest::prelude::*;
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq)]
struct Buy {
    item: u32,
    note: String,
}

impl CallbackData for Buy {
    fn pack(&self) -> Result<String, CallbackDataError> {
        let mut writer = CallbackDataWriter::new("buy", ":")?;
        writer.push("item", &self.item)?;
        writer.push("note", &self.note)?;
        writer.finish()
    }

    fn unpack(data: &str) -> Result<Option<Self>, CallbackDataError> {
        let Some(mut reader) = CallbackDataReader::new(data, "buy", ":")? else {
            return Ok(None);
        };
        let item = reader.parse("item")?;
        let note = reader.parse("note")?;
        reader.finish()?;
        Ok(Some(Self { item, note }))
    }
}

fn buy(item: u32, note: &str) -> Buy {
    Buy {
        item,
        note: note.to_owned(),
    }
}

fn inline_json(button: Button) -> Value {
    serde_json::to_value(button.build().unwrap()).unwrap()
}

fn reply_json(button: ReplyButton) -> Value {
    serde_json::to_value(KeyboardButton::from(button)).unwrap()
}

fn row_sizes(markup: &InlineKeyboardMarkup) -> Vec<usize> {
    markup.inline_keyboard.iter().map(Vec::len).collect()
}

fn labels(markup: &InlineKeyboardMarkup) -> Vec<&str> {
    markup
        .inline_keyboard
        .iter()
        .flatten()
        .map(|button| button.text.as_str())
        .collect()
}

fn numbered(count: usize) -> impl Iterator<Item = Button> {
    (0..count).map(|index| Button::callback_data(index.to_string(), format!("n:{index}")))
}

#[test]
fn every_inline_constructor_sets_exactly_its_own_action_field() {
    let cases = [
        (
            Button::callback("Купить", buy(7, "x")),
            json!({"text": "Купить", "callback_data": "buy:7:x"}),
        ),
        (
            Button::callback_data("Назад", "back"),
            json!({"text": "Назад", "callback_data": "back"}),
        ),
        (
            Button::url("Сайт", "https://example.com"),
            json!({"text": "Сайт", "url": "https://example.com"}),
        ),
        (
            Button::web_app("Открыть", "https://example.com/app"),
            json!({"text": "Открыть", "web_app": {"url": "https://example.com/app"}}),
        ),
        (
            Button::login_url(
                "Войти",
                LoginUrl::new("https://example.com/login").request_write_access(true),
            ),
            json!({
                "text": "Войти",
                "login_url": {"url": "https://example.com/login", "request_write_access": true}
            }),
        ),
        (
            Button::switch_inline_query("Поделиться", "кот"),
            json!({"text": "Поделиться", "switch_inline_query": "кот"}),
        ),
        (
            Button::switch_inline_query_current_chat("Здесь", ""),
            json!({"text": "Здесь", "switch_inline_query_current_chat": ""}),
        ),
        (
            Button::switch_inline_query_chosen_chat(
                "Выбрать чат",
                SwitchInlineQueryChosenChat::new()
                    .query("кот")
                    .allow_group_chats(true),
            ),
            json!({
                "text": "Выбрать чат",
                "switch_inline_query_chosen_chat": {"query": "кот", "allow_group_chats": true}
            }),
        ),
        (
            Button::copy_text("Скопировать", "PROMO-2026"),
            json!({"text": "Скопировать", "copy_text": {"text": "PROMO-2026"}}),
        ),
        (
            Button::pay("Оплатить"),
            json!({"text": "Оплатить", "pay": true}),
        ),
        (
            Button::callback_game("Играть"),
            json!({"text": "Играть", "callback_game": {}}),
        ),
        (
            Button::disabled("Недоступно"),
            json!({"text": "Недоступно", "disabled": {}}),
        ),
    ];
    for (button, expected) in cases {
        assert_eq!(inline_json(button), expected);
    }
}

#[test]
fn every_reply_constructor_sets_exactly_its_own_request_field() {
    let cases = [
        (ReplyButton::text("Да"), json!({"text": "Да"})),
        (ReplyButton::from("Нет"), json!({"text": "Нет"})),
        (
            ReplyButton::request_users(
                "Друзья",
                KeyboardButtonRequestUsers::new(1).max_quantity(3),
            ),
            json!({"text": "Друзья", "request_users": {"request_id": 1, "max_quantity": 3}}),
        ),
        (
            ReplyButton::request_chat("Канал", KeyboardButtonRequestChat::new(2, true)),
            json!({"text": "Канал", "request_chat": {"request_id": 2, "chat_is_channel": true}}),
        ),
        (
            ReplyButton::request_managed_bot("Бот", KeyboardButtonRequestManagedBot::new(3)),
            json!({"text": "Бот", "request_managed_bot": {"request_id": 3}}),
        ),
        (
            ReplyButton::request_contact("Телефон"),
            json!({"text": "Телефон", "request_contact": true}),
        ),
        (
            ReplyButton::request_location("Где я"),
            json!({"text": "Где я", "request_location": true}),
        ),
        (
            ReplyButton::request_poll("Опрос", KeyboardButtonPollType::new().kind("quiz")),
            json!({"text": "Опрос", "request_poll": {"type": "quiz"}}),
        ),
        (
            ReplyButton::web_app("Открыть", "https://example.com/app"),
            json!({"text": "Открыть", "web_app": {"url": "https://example.com/app"}}),
        ),
    ];
    for (button, expected) in cases {
        assert_eq!(reply_json(button), expected);
    }
}

#[test]
fn styles_and_icons_decorate_inline_and_reply_buttons_without_touching_the_action() {
    assert_eq!(
        inline_json(
            Button::url("Сайт", "https://example.com")
                .style("primary")
                .icon_custom_emoji_id("5368324170671202286")
        ),
        json!({
            "text": "Сайт",
            "url": "https://example.com",
            "style": "primary",
            "icon_custom_emoji_id": "5368324170671202286"
        })
    );
    assert_eq!(
        reply_json(
            ReplyButton::request_contact("Телефон")
                .style("danger")
                .icon_custom_emoji_id("42")
        ),
        json!({
            "text": "Телефон",
            "request_contact": true,
            "style": "danger",
            "icon_custom_emoji_id": "42"
        })
    );
}

#[test]
fn buttons_adjust_and_row_reproduce_the_contract_catalog_layout() {
    let titles = ["Кофе", "Чай", "Сок", "Вода", "Морс"];
    let keyboard = InlineKeyboard::new()
        .buttons(
            titles
                .iter()
                .zip(1_u32..)
                .map(|(title, item)| Button::callback(*title, buy(item, "1"))),
        )
        .adjust([2])
        .row([Button::url("Сайт магазина", "https://example.com")]);
    let markup = keyboard.build().unwrap();
    assert_eq!(row_sizes(&markup), [2, 2, 1, 1]);
    assert_eq!(
        labels(&markup),
        ["Кофе", "Чай", "Сок", "Вода", "Морс", "Сайт магазина"]
    );
    assert_eq!(
        markup.inline_keyboard[1][0].callback_data.as_deref(),
        Some("buy:3:1")
    );
    assert_eq!(
        markup.inline_keyboard[3][0].url.as_deref(),
        Some("https://example.com")
    );
}

#[test]
fn buttons_start_as_single_rows_and_adjust_reflows_every_button_repeating_the_last_size() {
    let vertical = InlineKeyboard::new().buttons(numbered(3)).build().unwrap();
    assert_eq!(row_sizes(&vertical), [1, 1, 1]);
    let stepped = InlineKeyboard::new()
        .row(numbered(2))
        .buttons(numbered(6).skip(2))
        .button(Button::pay("pay"))
        .adjust([3, 1, 2])
        .build()
        .unwrap();
    assert_eq!(row_sizes(&stepped), [3, 1, 2, 1]);
    assert_eq!(labels(&stepped), ["0", "1", "2", "3", "4", "5", "pay"]);
    for sizes in [vec![], vec![0], vec![0, 0]] {
        let clamped = InlineKeyboard::new()
            .row(numbered(3))
            .adjust(sizes)
            .build()
            .unwrap();
        assert_eq!(row_sizes(&clamped), [1, 1, 1]);
    }
    let wide = InlineKeyboard::new()
        .buttons(numbered(3))
        .adjust([8])
        .build()
        .unwrap();
    assert_eq!(row_sizes(&wide), [3]);
}

#[test]
fn empty_rows_never_reach_the_markup() {
    let markup = InlineKeyboard::new()
        .row(numbered(0))
        .buttons(numbered(0))
        .adjust([2])
        .row([Button::pay("pay")])
        .row(Vec::<Button>::new())
        .build()
        .unwrap();
    assert_eq!(row_sizes(&markup), [1]);
    assert_eq!(
        InlineKeyboard::new().build().unwrap().inline_keyboard,
        Vec::<Vec<_>>::new()
    );
    let reply = ReplyKeyboardMarkup::from(ReplyKeyboard::new().row(Vec::<ReplyButton>::new()));
    assert_eq!(reply.keyboard, Vec::<Vec<_>>::new());
}

#[test]
fn callback_data_that_cannot_be_packed_is_an_error_at_build_and_never_truncated() {
    let exact = "é".repeat(31);
    let fitting = Button::callback_data("ok", format!("p:{exact}"));
    assert_eq!(fitting.build().unwrap().callback_data.unwrap().len(), 64);
    let oversized = Button::callback("Длинная", buy(1, &"x".repeat(80)))
        .style("danger")
        .icon_custom_emoji_id("1");
    let error = oversized.clone().build().unwrap_err();
    let KeyboardError::CallbackData { text, source } = &error else {
        panic!("unexpected keyboard error {error:?}");
    };
    assert_eq!(text, "Длинная");
    assert!(matches!(
        source,
        CallbackDataError::TooLong { limit: 64, .. }
    ));
    let debug = format!("{oversized:?}");
    assert!(
        debug.contains("TooLong") && debug.contains("Длинная"),
        "{debug}"
    );
    assert!(error.to_string().contains("Длинная"));
    assert!(
        error
            .source()
            .unwrap()
            .downcast_ref::<CallbackDataError>()
            .is_some()
    );
    assert!(matches!(
        Button::callback_data("raw", "é".repeat(33)).build(),
        Err(KeyboardError::CallbackData { .. })
    ));
    assert!(matches!(
        Button::callback("Разделитель", buy(1, "a:b")).build(),
        Err(KeyboardError::CallbackData {
            source: CallbackDataError::SeparatorInField { field: "note" },
            ..
        })
    ));
    let keyboard = InlineKeyboard::new()
        .row([
            Button::pay("pay"),
            Button::callback("Первая", buy(1, "a:b")),
        ])
        .button(oversized)
        .adjust([1]);
    for result in [
        keyboard.clone().build().map(|_| ()),
        InlineKeyboardMarkup::try_from(keyboard.clone()).map(|_| ()),
        ReplyMarkup::try_from(keyboard).map(|_| ()),
    ] {
        assert!(matches!(
            result,
            Err(KeyboardError::CallbackData { ref text, .. }) if text == "Первая"
        ));
    }
}

#[test]
fn keyboards_convert_into_the_request_reply_markup_union() {
    let inline = InlineKeyboard::new().row([
        Button::from(InlineKeyboardButton::new("raw").url("https://example.com")),
        Button::callback("typed", buy(2, "y")),
    ]);
    let ReplyMarkup::InlineKeyboardMarkup(markup) = ReplyMarkup::try_from(inline.clone()).unwrap()
    else {
        panic!("inline keyboard must become InlineKeyboardMarkup");
    };
    assert_eq!(*markup, inline.build().unwrap());
    assert_eq!(labels(&markup), ["raw", "typed"]);
    let reply = ReplyKeyboard::new()
        .row(["Да", "Нет"])
        .row([ReplyButton::request_contact("Телефон")])
        .buttons([String::from("А"), String::from("Б"), String::from("В")])
        .adjust([2, 3])
        .button(KeyboardButton::new("Отмена"))
        .is_persistent(true)
        .resize_keyboard(true)
        .one_time_keyboard(true)
        .input_field_placeholder("Выберите")
        .selective(true);
    assert_eq!(
        serde_json::to_value(ReplyMarkup::from(reply.clone())).unwrap(),
        json!({
            "keyboard": [
                [{"text": "Да"}, {"text": "Нет"}],
                [{"text": "Телефон", "request_contact": true}, {"text": "А"}, {"text": "Б"}],
                [{"text": "В"}],
                [{"text": "Отмена"}]
            ],
            "is_persistent": true,
            "resize_keyboard": true,
            "one_time_keyboard": true,
            "input_field_placeholder": "Выберите",
            "selective": true
        })
    );
    assert_eq!(
        serde_json::to_value(ReplyKeyboardMarkup::from(ReplyKeyboard::new().row(["Да"]))).unwrap(),
        json!({"keyboard": [[{"text": "Да"}]]})
    );
}

proptest! {
    #[test]
    fn adjust_keeps_every_button_in_order_and_follows_the_requested_sizes(
        count in 0_usize..40,
        sizes in prop::collection::vec(0_usize..6, 0..5),
    ) {
        let markup = InlineKeyboard::new()
            .buttons(numbered(count))
            .adjust(sizes.clone())
            .build()
            .unwrap();
        let expected_labels: Vec<String> = (0..count).map(|index| index.to_string()).collect();
        prop_assert_eq!(labels(&markup), expected_labels.iter().map(String::as_str).collect::<Vec<_>>());
        let actual = row_sizes(&markup);
        prop_assert_eq!(actual.iter().sum::<usize>(), count);
        let mut remaining = count;
        for (index, actual_size) in actual.iter().enumerate() {
            let requested = sizes
                .get(index)
                .or(sizes.last())
                .copied()
                .unwrap_or(1)
                .max(1);
            prop_assert_eq!(*actual_size, requested.min(remaining));
            remaining -= actual_size;
        }
        prop_assert_eq!(remaining, 0);
    }
}
