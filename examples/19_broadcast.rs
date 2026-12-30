use std::sync::Arc;

use paperplane::prelude::*;

const ADMINS: [UserId; 1] = [UserId(42)];

#[derive(Debug, Clone)]
struct Subscribers {
    chats: Arc<[ChatId]>,
}

fn router() -> Router {
    Router::new().message(command("broadcast") & from_users(ADMINS), broadcast)
}

async fn broadcast(msg: Ctx<Message>, bot: Bot, subscribers: Data<Subscribers>) -> HandlerResult {
    let Some(original) = msg.reply_to_message.as_deref() else {
        msg.reply("Ответьте командой /broadcast на сообщение для рассылки")
            .await?;
        return Ok(());
    };
    let report = Broadcast::new(bot, subscribers.chats.iter().copied())
        .concurrency(10)
        .copy(msg.chat.id, original.message_id)
        .await?;
    msg.answer(format!(
        "Доставлено: {}, заблокировали бота: {}, ошибок: {}",
        report.delivered,
        report.blocked.len(),
        report.failed.len()
    ))
    .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    let token = std::env::var("BOT_TOKEN")?.parse()?;
    let bot = Bot::builder(token).throttle(Throttle::default()).build();
    let subscribers = Subscribers {
        chats: Arc::new([ChatId(1001), ChatId(1002)]),
    };
    Dispatcher::new(router())
        .data(subscribers)
        .run_polling(bot)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use paperplane::client::CopyMessage;
    use paperplane_test::prelude::*;

    use super::*;

    fn test_bot() -> TestBot {
        let subscribers = Subscribers {
            chats: Arc::new([ChatId(1001), ChatId(1002), ChatId(1003)]),
        };
        TestBot::new(router()).data(subscribers)
    }

    #[tokio::test]
    async fn the_replied_message_is_copied_to_every_subscriber_with_a_report() {
        let bot = test_bot();
        let mut admin = bot.private_chat(fake::user().id(ADMINS[0]));
        let blocked =
            MockResponse::error::<CopyMessage>(403, "Forbidden: bot was blocked by the user");
        bot.telegram().script(blocked.unwrap()).unwrap();

        admin.send("Скидки до пятницы!").await;
        let announcement = fake::message().message_id(1).chat(admin.chat().clone());
        admin
            .send_message(
                fake::message()
                    .text("/broadcast")
                    .reply_to_message(announcement),
            )
            .await;

        admin
            .expect_message()
            .text("Доставлено: 2, заблокировали бота: 1, ошибок: 0");
        for _ in 0..3 {
            let copy = admin.expect::<CopyMessage>();
            assert_eq!(copy.message_id, 1);
        }
        admin.expect_no_more_requests();
    }

    #[tokio::test]
    async fn the_command_needs_a_message_to_send_and_an_admin_to_ask() {
        let bot = test_bot();
        let mut admin = bot.private_chat(fake::user().id(ADMINS[0]));
        let mut stranger = bot.private_chat(fake::user().id(UserId(7)));

        admin.send("/broadcast").await;
        admin
            .expect_message()
            .text_contains("Ответьте командой /broadcast")
            .replies_to_last();
        assert_eq!(stranger.send("/broadcast").await, RouteOutcome::Unhandled);
        stranger.expect_no_more_requests();
    }
}
