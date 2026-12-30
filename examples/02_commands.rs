use paperplane::prelude::*;

#[derive(BotCommands, Clone)]
#[commands(rename_all = "lowercase")]
enum Command {
    #[command(description = "запустить бота")]
    Start,
    #[command(description = "список команд")]
    Help,
    #[command(description = "замьютить пользователя на N минут")]
    Mute { username: String, minutes: u32 },
}

fn router() -> Router {
    Router::new().message(commands::<Command>(), on_command)
}

async fn on_command(msg: Ctx<Message>, command: Command) -> HandlerResult {
    match command {
        Command::Start => msg.answer("Привет! Я paperplane-бот.").await?,
        Command::Help => msg.answer(Command::help_text()).await?,
        Command::Mute { username, minutes } => {
            msg.reply(text![
                "Мьют ",
                bold(username),
                " на ",
                minutes.to_string(),
                " мин."
            ])
            .await?
        }
    };
    Ok(())
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    Dispatcher::new(router())
        .publish_commands::<Command>()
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

    fn bot(replies: usize) -> (Bot, MockTransport) {
        let transport = MockTransport::new(
            (0..replies)
                .map(|_| MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap()),
        );
        let bot =
            Bot::with_transport("42:commands-secret".parse().unwrap(), transport.clone()).build();
        (bot, transport)
    }

    async fn send(text: &str) -> Value {
        let (bot, transport) = bot(1);
        let update = fake::message()
            .message_id(31)
            .chat(fake::chat().id(ChatId(-100)))
            .text(text)
            .update(1);
        assert_eq!(
            Dispatcher::new(router()).feed(bot, update).await.unwrap(),
            RouteOutcome::Handled
        );
        let payload = serde_json::to_value(transport.journal().expect::<SendMessage>()).unwrap();
        transport.assert_finished();
        payload
    }

    #[tokio::test]
    async fn start_and_help_answer_in_the_chat_with_plain_text() {
        assert_eq!(
            send("/start").await,
            json!({"chat_id": -100, "text": "Привет! Я paperplane-бот."})
        );
        assert_eq!(
            send("/help").await,
            json!({
                "chat_id": -100,
                "text": "/start — запустить бота\n/help — список команд\n/mute — замьютить пользователя на N минут"
            })
        );
    }

    #[tokio::test]
    async fn mute_replies_with_the_username_in_bold_without_escaping_it() {
        assert_eq!(
            send("/mute <b>&спамер</b> 15").await,
            json!({
                "chat_id": -100,
                "text": "Мьют <b>&спамер</b> на 15 мин.",
                "entities": [{"type": "bold", "offset": 5, "length": 14}],
                "reply_parameters": {"message_id": 31}
            })
        );
    }

    #[tokio::test]
    async fn unknown_commands_and_plain_text_are_left_unhandled() {
        let (bot, transport) = bot(0);
        let dispatcher = Dispatcher::new(router());
        for (id, text) in [(1, "/unknown"), (2, "просто текст")] {
            assert_eq!(
                dispatcher
                    .feed(bot.clone(), fake::message().text(text).update(id))
                    .await
                    .unwrap(),
                RouteOutcome::Unhandled
            );
        }
        assert_eq!(transport.journal().snapshot().unwrap(), []);
    }

    #[tokio::test]
    async fn invalid_mute_arguments_are_reported_instead_of_being_ignored() {
        let (bot, transport) = bot(0);
        let error = Dispatcher::new(router())
            .feed(bot, fake::message().text("/mute спамер скоро").update(1))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("minutes"), "{error}");
        assert_eq!(transport.journal().snapshot().unwrap(), []);
    }

    #[test]
    fn the_published_menu_lists_every_command_in_declaration_order() {
        assert_eq!(
            Command::commands()
                .iter()
                .map(|command| command.command.as_str())
                .collect::<Vec<_>>(),
            ["start", "help", "mute"]
        );
    }
}

#[cfg(test)]
mod dialogs {
    use super::*;
    use paperplane_test::prelude::*;

    #[tokio::test]
    async fn commands_are_answered_in_a_conversation() {
        let bot = TestBot::new(router());
        let mut chat = bot.private_chat(fake::user());

        chat.send("/start").await;
        chat.expect_message().text("Привет! Я paperplane-бот.");

        chat.send("/help").await;
        chat.expect_message().text_contains("/mute");

        chat.send("/mute spammer 15").await;
        chat.expect_message()
            .text("Мьют spammer на 15 мин.")
            .replies_to_last();
        chat.expect_no_more_requests();
    }
}
