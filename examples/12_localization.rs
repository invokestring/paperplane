use paperplane::prelude::*;

const LOCALES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/locales");

#[derive(BotCommands, Clone)]
#[commands(rename_all = "lowercase")]
enum Command {
    #[command(description = "start over")]
    Start,
}

fn router() -> Router {
    Router::new()
        .message(commands::<Command>(), start)
        .message(text(), unread)
}

async fn start(msg: Ctx<Message>, user: User, i18n: I18n) -> HandlerResult {
    msg.answer(t!(i18n, "greeting", name = user.first_name))
        .await?;
    Ok(())
}

async fn unread(msg: Ctx<Message>, Text(count): Text, i18n: I18n) -> HandlerResult {
    let Ok(count) = count.parse::<u32>() else {
        return Ok(());
    };
    msg.answer(t!(i18n, "unread", count = count)).await?;
    Ok(())
}

fn dispatcher() -> paperplane::Result<Dispatcher> {
    let i18n = I18n::from_dir(LOCALES)?.default_locale("ru");
    Ok(Dispatcher::new(router())
        .publish_command_sets(i18n.command_sets::<Command>())
        .extension(i18n))
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    dispatcher()?.run_polling(Bot::from_env()?).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use paperplane::client::SendMessage;
    use paperplane_test::{MockResponse, MockTransport, fake};
    use serde_json::json;

    fn message(text: &str, language_code: &str) -> Update {
        serde_json::from_value(json!({
            "update_id": 1,
            "message": {
                "message_id": 1,
                "date": 1,
                "chat": {"id": 7, "type": "private"},
                "from": {
                    "id": 7,
                    "is_bot": false,
                    "first_name": "Анна",
                    "language_code": language_code
                },
                "text": text
            }
        }))
        .unwrap()
    }

    async fn answer(text: &str, language_code: &str) -> String {
        let transport = MockTransport::new([MockResponse::ok::<SendMessage>(
            &fake::message().build(),
        )
        .unwrap()]);
        let bot =
            Bot::with_transport("42:locale-secret".parse().unwrap(), transport.clone()).build();
        dispatcher()
            .unwrap()
            .feed(bot, message(text, language_code))
            .await
            .unwrap();
        transport.journal().expect::<SendMessage>().text
    }

    #[tokio::test]
    async fn the_greeting_is_in_the_language_of_the_user() {
        assert_eq!(answer("/start", "ru").await, "Привет, Анна!");
        assert_eq!(answer("/start", "en-US").await, "Hello, Анна!");
        assert_eq!(answer("/start", "de").await, "Привет, Анна!");
    }

    #[tokio::test]
    async fn plural_forms_follow_the_locale() {
        assert_eq!(answer("3", "ru").await, "3 непрочитанных сообщения");
        assert_eq!(answer("1", "en").await, "1 unread message");
    }

    #[test]
    fn command_descriptions_are_published_for_each_language() {
        let i18n = I18n::from_dir(LOCALES).unwrap().default_locale("ru");
        let sets = i18n.command_sets::<Command>();
        let descriptions: Vec<(Option<&str>, &str)> = sets
            .iter()
            .map(|set| {
                (
                    set.language_code.as_deref(),
                    set.commands[0].description.as_str(),
                )
            })
            .collect();
        assert_eq!(
            descriptions,
            [
                (None, "Начать заново"),
                (Some("en"), "Start over"),
                (Some("ru"), "Начать заново"),
            ]
        );
    }
}

#[cfg(test)]
mod dialogs {
    use super::*;
    use paperplane_test::prelude::*;

    #[tokio::test]
    async fn each_user_is_answered_in_their_language() {
        let bot = TestBot::from_dispatcher(dispatcher().unwrap());
        let anna = fake::user().id(UserId(7)).first_name("Анна");
        let john = fake::user().id(UserId(8)).first_name("John");
        let mut anna = bot.private_chat(anna.language_code("ru"));
        let mut john = bot.private_chat(john.language_code("en"));

        anna.send("/start").await;
        anna.expect_message().text("Привет, Анна!");
        john.send("/start").await;
        john.expect_message().text("Hello, John!");

        anna.send("3").await;
        anna.expect_message().text("3 непрочитанных сообщения");
        john.send("1").await;
        john.expect_message().text("1 unread message");
        john.expect_no_more_requests();
    }
}
