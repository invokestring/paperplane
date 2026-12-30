use std::sync::Arc;

use paperplane::prelude::*;
use tokio::sync::Mutex;

#[derive(CallbackData, Clone)]
#[callback(prefix = "buy")]
struct Buy {
    item: u32,
    quantity: u8,
}

#[derive(Debug)]
struct Item {
    id: u32,
    title: String,
    stock: Mutex<u32>,
}

#[derive(Debug, thiserror::Error)]
enum ShopError {
    #[error("item {item} is not in the catalog")]
    UnknownItem { item: u32 },
    #[error("item {item} has only {available} left, {requested} requested")]
    OutOfStock {
        item: u32,
        available: u32,
        requested: u8,
    },
}

#[derive(Debug, Clone)]
struct Shop {
    items: Arc<[Item]>,
}

impl Shop {
    fn new(items: impl IntoIterator<Item = (u32, &'static str, u32)>) -> Self {
        Self {
            items: items
                .into_iter()
                .map(|(id, title, stock)| Item {
                    id,
                    title: title.to_owned(),
                    stock: Mutex::new(stock),
                })
                .collect(),
        }
    }

    fn items(&self) -> impl Iterator<Item = &Item> {
        self.items.iter()
    }

    async fn reserve(&self, item: u32, quantity: u8) -> Result<(), ShopError> {
        let entry = self
            .items()
            .find(|candidate| candidate.id == item)
            .ok_or(ShopError::UnknownItem { item })?;
        let mut stock = entry.stock.lock().await;
        *stock = stock
            .checked_sub(u32::from(quantity))
            .ok_or(ShopError::OutOfStock {
                item,
                available: *stock,
                requested: quantity,
            })?;
        Ok(())
    }
}

fn router() -> Router {
    Router::new()
        .message(command("catalog"), catalog)
        .callback_query(callback::<Buy>(), buy)
}

async fn catalog(msg: Ctx<Message>, shop: Data<Shop>) -> HandlerResult {
    let keyboard = InlineKeyboard::new()
        .buttons(shop.items().map(|item| {
            Button::callback(
                &item.title,
                Buy {
                    item: item.id,
                    quantity: 1,
                },
            )
        }))
        .adjust([2])
        .row([Button::url("Сайт магазина", "https://example.com")]);
    msg.answer("Каталог:")
        .reply_markup(keyboard.build()?)
        .await?;
    Ok(())
}

async fn buy(callback: Ctx<CallbackQuery>, order: Buy, shop: Data<Shop>) -> HandlerResult {
    shop.reserve(order.item, order.quantity).await?;
    callback.answer().text("Добавлено в корзину").await?;
    callback
        .edit_text(text!["Товар ", bold(order.item.to_string()), " в корзине"])
        .await?;
    Ok(())
}

fn dispatcher(shop: Shop) -> Dispatcher {
    Dispatcher::new(router()).data(shop)
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    let shop = Shop::new([(1, "Кофе", 10), (2, "Чай", 10), (3, "Сок", 5)]);
    dispatcher(shop).run_polling(Bot::from_env()?).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use paperplane::client::{AnswerCallbackQuery, EditMessageText, MessageOrTrue, SendMessage};
    use paperplane_test::{MockResponse, MockTransport, fake};
    use serde_json::json;

    fn shop() -> Shop {
        Shop::new([(1, "Кофе", 2), (2, "Чай", 1), (3, "Сок <свежий>", 0)])
    }

    fn bot(responses: impl IntoIterator<Item = MockResponse>) -> (Bot, MockTransport) {
        let transport = MockTransport::new(responses);
        let bot =
            Bot::with_transport("42:keyboard-secret".parse().unwrap(), transport.clone()).build();
        (bot, transport)
    }

    fn press(data: &str, update_id: i64) -> Update {
        fake::callback_query()
            .message(
                fake::message()
                    .message_id(19)
                    .chat(fake::chat().id(ChatId(23))),
            )
            .data(data)
            .update(update_id)
    }

    #[tokio::test]
    async fn catalog_sends_typed_buttons_in_rows_of_two_and_the_site_link_below() {
        let (bot, transport) =
            bot([MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap()]);
        let update = fake::message()
            .chat(fake::chat().id(ChatId(23)))
            .text("/catalog")
            .update(1);
        assert_eq!(
            dispatcher(shop()).feed(bot, update).await.unwrap(),
            RouteOutcome::Handled
        );
        assert_eq!(
            serde_json::to_value(transport.journal().expect::<SendMessage>()).unwrap(),
            json!({
                "chat_id": 23,
                "text": "Каталог:",
                "reply_markup": {"inline_keyboard": [
                    [
                        {"text": "Кофе", "callback_data": "buy:1:1"},
                        {"text": "Чай", "callback_data": "buy:2:1"}
                    ],
                    [{"text": "Сок <свежий>", "callback_data": "buy:3:1"}],
                    [{"text": "Сайт магазина", "url": "https://example.com"}]
                ]}
            })
        );
        transport.assert_finished();
    }

    #[tokio::test]
    async fn pressing_a_button_reserves_the_item_answers_and_edits_the_catalog_message() {
        let shop = shop();
        let (bot, transport) = bot([
            MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap(),
            MockResponse::ok::<EditMessageText>(&MessageOrTrue::True).unwrap(),
        ]);
        let journal = transport.journal();
        assert_eq!(
            dispatcher(shop.clone())
                .feed(bot, press("buy:1:2", 1))
                .await
                .unwrap(),
            RouteOutcome::Handled
        );
        assert_eq!(*shop.items[0].stock.lock().await, 0);
        let answer = serde_json::to_value(journal.expect::<AnswerCallbackQuery>()).unwrap();
        assert_eq!(answer["text"], "Добавлено в корзину");
        assert_eq!(
            serde_json::to_value(journal.expect::<EditMessageText>()).unwrap(),
            json!({
                "chat_id": 23,
                "message_id": 19,
                "text": "Товар 1 в корзине",
                "entities": [{"type": "bold", "offset": 6, "length": 1}]
            })
        );
        transport.assert_finished();
    }

    #[tokio::test]
    async fn shop_errors_stop_the_handler_before_any_request_and_keep_the_stock() {
        let shop = shop();
        let (bot, transport) =
            bot((0..2).map(|_| MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap()));
        let dispatcher = dispatcher(shop.clone());
        for (update_id, data, expected) in [
            (1, "buy:2:2", "item 2 has only 1 left, 2 requested"),
            (2, "buy:9:1", "item 9 is not in the catalog"),
        ] {
            let error = dispatcher
                .feed(bot.clone(), press(data, update_id))
                .await
                .unwrap_err();
            assert!(error.to_string().contains(expected), "{error}");
            assert_eq!(
                serde_json::to_value(transport.journal().expect::<AnswerCallbackQuery>()).unwrap(),
                json!({"callback_query_id": "sample"})
            );
        }
        assert_eq!(*shop.items[1].stock.lock().await, 1);
        assert_eq!(transport.journal().remaining_requests().unwrap(), 0);
        transport.assert_finished();
    }

    #[tokio::test]
    async fn foreign_callback_data_is_left_for_other_routes() {
        let (bot, transport) = bot([MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap()]);
        assert_eq!(
            dispatcher(shop())
                .feed(bot, press("page:2", 1))
                .await
                .unwrap(),
            RouteOutcome::Unhandled
        );
        let journal = transport.journal();
        assert_eq!(
            serde_json::to_value(journal.expect::<AnswerCallbackQuery>()).unwrap(),
            json!({"callback_query_id": "sample"})
        );
        assert_eq!(journal.remaining_requests().unwrap(), 0);
        transport.assert_finished();
    }
}

#[cfg(test)]
mod dialogs {
    use super::*;
    use paperplane_test::prelude::*;

    #[tokio::test]
    async fn buying_from_the_catalog_answers_the_click_and_edits_the_message() {
        let shop = Shop::new([(1, "Кофе", 1), (2, "Чай", 5)]);
        let bot = TestBot::new(router()).data(shop);
        let mut chat = bot.private_chat(fake::user());

        chat.send("/catalog").await;
        chat.expect_message()
            .text("Каталог:")
            .button("Кофе")
            .button("Чай")
            .button("Сайт магазина");

        chat.click("Кофе").await;
        chat.expect_callback_answer().text("Добавлено в корзину");
        chat.expect_edit().text("Товар 1 в корзине");
        chat.expect_no_more_requests();
    }
}
