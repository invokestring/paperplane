use paperplane::prelude::*;

use self::shop::Shop;

mod signup {
    use paperplane::prelude::*;

    #[derive(States, Clone, Copy, PartialEq, Eq)]
    enum Signup {
        Name,
        Age,
    }

    #[derive(Default, Serialize, Deserialize)]
    struct Profile {
        name: String,
    }

    pub(super) fn router() -> Router {
        Router::new()
            .message(command("signup"), ask_name)
            .message(state(Signup::Name) & text(), save_name)
            .message(state(Signup::Age) & text(), save_age)
    }

    async fn ask_name(msg: Ctx<Message>, fsm: Fsm<Signup, Profile>) -> HandlerResult {
        fsm.set(Signup::Name).await?;
        msg.answer("Как тебя зовут?").await?;
        Ok(())
    }

    async fn save_name(
        msg: Ctx<Message>,
        Text(name): Text,
        fsm: Fsm<Signup, Profile>,
    ) -> HandlerResult {
        fsm.update(|profile| profile.name = name).await?;
        fsm.set(Signup::Age).await?;
        msg.answer("Сколько тебе лет?").await?;
        Ok(())
    }

    async fn save_age(
        msg: Ctx<Message>,
        Text(age): Text,
        fsm: Fsm<Signup, Profile>,
    ) -> HandlerResult {
        let Ok(age) = age.parse::<u8>() else {
            msg.reply("Нужно число от 0 до 255").await?;
            return Ok(());
        };
        let profile = fsm.data().await?;
        fsm.clear().await?;
        msg.answer(format!("Готово, {}! Возраст: {age}", profile.name))
            .await?;
        Ok(())
    }
}

mod shop {
    use std::sync::Arc;

    use paperplane::prelude::*;

    #[derive(CallbackData, Clone)]
    #[callback(prefix = "buy")]
    struct Buy {
        item: u32,
    }

    #[derive(Debug, thiserror::Error)]
    #[error("item {item} is not in the catalog")]
    struct UnknownItem {
        item: u32,
    }

    #[derive(Debug, Clone)]
    pub(super) struct Shop {
        items: Arc<[(u32, &'static str)]>,
    }

    impl Shop {
        pub(super) fn demo() -> Self {
            Self {
                items: Arc::new([(1, "Кофе"), (2, "Чай")]),
            }
        }

        fn title(&self, item: u32) -> Result<&'static str, UnknownItem> {
            self.items
                .iter()
                .find(|(id, _)| *id == item)
                .map(|(_, title)| *title)
                .ok_or(UnknownItem { item })
        }
    }

    pub(super) fn router() -> Router {
        Router::new()
            .message(command("catalog"), catalog)
            .callback_query(callback::<Buy>(), buy)
    }

    async fn catalog(msg: Ctx<Message>, shop: Data<Shop>) -> HandlerResult {
        let buttons = shop
            .items
            .iter()
            .map(|(item, title)| Button::callback(*title, Buy { item: *item }));
        let keyboard = InlineKeyboard::new().buttons(buttons).adjust([2]);
        msg.answer("Каталог:")
            .reply_markup(keyboard.build()?)
            .await?;
        Ok(())
    }

    async fn buy(callback: Ctx<CallbackQuery>, order: Buy, shop: Data<Shop>) -> HandlerResult {
        let title = shop.title(order.item)?;
        callback.answer().text("Добавлено в корзину").await?;
        callback.edit_text(format!("{title} в корзине")).await?;
        Ok(())
    }
}

fn dispatcher() -> Dispatcher {
    let router = Router::new()
        .include(signup::router())
        .include(shop::router());
    Dispatcher::new(router)
        .data(Shop::demo())
        .extension(FsmExtension::new(MemoryStorage::new()))
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    dispatcher().run_polling(Bot::from_env()?).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use paperplane_test::prelude::*;

    use super::*;

    #[tokio::test]
    async fn signup_collects_name_and_age() {
        let bot = TestBot::new(signup::router());
        let mut chat = bot.private_chat(fake::user().first_name("Иван"));

        chat.send("/signup").await;
        chat.expect_message().text("Как тебя зовут?");

        chat.send("Иван").await;
        chat.expect_message().text("Сколько тебе лет?");

        chat.send("много").await;
        chat.expect_message()
            .text("Нужно число от 0 до 255")
            .replies_to_last();

        chat.send("30").await;
        chat.expect_message().text_contains("Готово, Иван");
        chat.expect_no_more_requests();
    }

    #[tokio::test]
    async fn buying_answers_callback() {
        let bot = TestBot::new(shop::router()).data(Shop::demo());
        let mut chat = bot.private_chat(fake::user());

        chat.send("/catalog").await;
        chat.click("Кофе").await;
        chat.expect_callback_answer().text("Добавлено в корзину");
        chat.expect_edit().text_contains("в корзине");
    }

    #[tokio::test]
    async fn the_whole_bot_reads_as_a_transcript() {
        let bot = TestBot::from_dispatcher(dispatcher());
        let mut chat = bot.private_chat(fake::user().first_name("Иван"));

        chat.send("/signup").await;
        chat.send("Иван").await;
        chat.send("30").await;
        chat.send("/catalog").await;
        chat.click("Чай").await;

        insta::assert_snapshot!(bot.transcript(), @r"
        → Иван: /signup
        ← sendMessage: Как тебя зовут?
        → Иван: Иван
        ← sendMessage: Сколько тебе лет?
        → Иван: 30
        ← sendMessage: Готово, Иван! Возраст: 30
        → Иван: /catalog
        ← sendMessage: Каталог:
          [Кофе] [Чай]
        → Иван: [click] Чай
        ← answerCallbackQuery: Добавлено в корзину
        ← editMessageText #8: Чай в корзине
        ");
    }
}
