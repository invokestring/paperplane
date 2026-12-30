use paperplane::prelude::*;

#[derive(States, Clone, Copy, PartialEq, Eq)]
enum Signup {
    Name,
    Age,
}

#[derive(Default, Serialize, Deserialize)]
struct Profile {
    name: String,
    age: u8,
}

fn router() -> Router {
    Router::new()
        .message(command("signup"), ask_name)
        .message(command("cancel"), cancel)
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

async fn save_age(msg: Ctx<Message>, Text(age): Text, fsm: Fsm<Signup, Profile>) -> HandlerResult {
    let Ok(age) = age.parse::<u8>() else {
        msg.reply("Нужно число от 0 до 255").await?;
        return Ok(());
    };
    let profile = fsm.data().await?;
    fsm.clear().await?;
    msg.answer(text![
        "Готово, ",
        bold(&profile.name),
        "! Возраст: ",
        age.to_string()
    ])
    .await?;
    Ok(())
}

async fn cancel(msg: Ctx<Message>, fsm: Fsm<Signup, Profile>) -> HandlerResult {
    fsm.clear().await?;
    msg.answer("Отменено")
        .reply_markup(ReplyKeyboardRemove::new())
        .await?;
    Ok(())
}

fn dispatcher(storage: MemoryStorage) -> Dispatcher {
    Dispatcher::new(router()).extension(FsmExtension::new(storage))
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    dispatcher(MemoryStorage::new())
        .run_polling(Bot::from_env()?)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use paperplane::client::SendMessage;
    use paperplane_test::{MockResponse, MockTransport, fake};
    use serde_json::{Value, json};

    struct Conversation {
        dispatcher: Dispatcher,
        bot: Bot,
        transport: MockTransport,
        next_update: i64,
    }

    impl Conversation {
        fn new(replies: usize) -> Self {
            let transport = MockTransport::new(
                (0..replies)
                    .map(|_| MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap()),
            );
            let bot =
                Bot::with_transport("42:fsm-secret".parse().unwrap(), transport.clone()).build();
            Self {
                dispatcher: dispatcher(MemoryStorage::new()),
                bot,
                transport,
                next_update: 1,
            }
        }

        async fn say(&mut self, chat: i64, text: &str) -> RouteOutcome {
            let update = fake::message()
                .message_id(self.next_update)
                .chat(fake::chat().id(ChatId(chat)))
                .from(fake::user().id(UserId(chat)))
                .text(text)
                .update(self.next_update);
            self.next_update += 1;
            self.dispatcher
                .feed(self.bot.clone(), update)
                .await
                .unwrap()
        }

        fn sent(&self) -> Value {
            serde_json::to_value(self.transport.journal().expect::<SendMessage>()).unwrap()
        }
    }

    #[tokio::test]
    async fn the_questionnaire_collects_the_name_and_age_and_formats_the_summary() {
        let mut conversation = Conversation::new(3);
        assert_eq!(conversation.say(7, "/signup").await, RouteOutcome::Handled);
        assert_eq!(conversation.sent()["text"], "Как тебя зовут?");
        assert_eq!(conversation.say(7, "Анна <&>").await, RouteOutcome::Handled);
        assert_eq!(conversation.sent()["text"], "Сколько тебе лет?");
        assert_eq!(conversation.say(7, "29").await, RouteOutcome::Handled);
        assert_eq!(
            conversation.sent(),
            json!({
                "chat_id": 7,
                "text": "Готово, Анна <&>! Возраст: 29",
                "entities": [{"type": "bold", "offset": 8, "length": 8}]
            })
        );
        assert_eq!(
            conversation.say(7, "ещё текст").await,
            RouteOutcome::Unhandled
        );
        conversation.transport.assert_finished();
    }

    #[tokio::test]
    async fn an_invalid_age_keeps_the_state_until_a_number_arrives() {
        let mut conversation = Conversation::new(5);
        conversation.say(7, "/signup").await;
        conversation.say(7, "Борис").await;
        assert_eq!(conversation.say(7, "много").await, RouteOutcome::Handled);
        conversation.sent();
        conversation.sent();
        assert_eq!(
            conversation.sent(),
            json!({
                "chat_id": 7,
                "text": "Нужно число от 0 до 255",
                "reply_parameters": {"message_id": 3}
            })
        );
        assert_eq!(conversation.say(7, "256").await, RouteOutcome::Handled);
        assert_eq!(conversation.sent()["text"], "Нужно число от 0 до 255");
        assert_eq!(conversation.say(7, "255").await, RouteOutcome::Handled);
        assert_eq!(conversation.sent()["text"], "Готово, Борис! Возраст: 255");
        conversation.transport.assert_finished();
    }

    #[tokio::test]
    async fn cancel_clears_the_state_and_removes_the_reply_keyboard() {
        let mut conversation = Conversation::new(2);
        conversation.say(7, "/signup").await;
        conversation.sent();
        assert_eq!(conversation.say(7, "/cancel").await, RouteOutcome::Handled);
        assert_eq!(
            conversation.sent(),
            json!({
                "chat_id": 7,
                "text": "Отменено",
                "reply_markup": {"remove_keyboard": true}
            })
        );
        assert_eq!(conversation.say(7, "Анна").await, RouteOutcome::Unhandled);
        conversation.transport.assert_finished();
    }

    #[tokio::test]
    async fn each_chat_fills_its_own_questionnaire() {
        let mut conversation = Conversation::new(6);
        conversation.say(7, "/signup").await;
        conversation.say(8, "/signup").await;
        conversation.say(7, "Анна").await;
        conversation.say(8, "Борис").await;
        conversation.say(8, "40").await;
        conversation.say(7, "30").await;
        let texts: Vec<Value> = (0..6)
            .map(|_| conversation.sent()["text"].clone())
            .collect();
        assert_eq!(texts[4], "Готово, Борис! Возраст: 40");
        assert_eq!(texts[5], "Готово, Анна! Возраст: 30");
        conversation.transport.assert_finished();
    }
}

#[cfg(test)]
mod dialogs {
    use super::*;
    use paperplane_test::prelude::*;

    #[tokio::test]
    async fn signup_collects_name_and_age() {
        let bot = TestBot::new(router());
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
        chat.expect_message().text("Готово, Иван! Возраст: 30");
        chat.expect_no_more_requests();
    }

    #[tokio::test]
    async fn cancel_leaves_the_conversation() {
        let bot = TestBot::new(router());
        let mut chat = bot.private_chat(fake::user());

        chat.send("/signup").await;
        chat.send("/cancel").await;
        chat.expect_message().text("Отменено");

        assert_eq!(chat.send("Иван").await, RouteOutcome::Unhandled);
        chat.expect_no_more_requests();
    }
}
