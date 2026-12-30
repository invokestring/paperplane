use paperplane::prelude::*;

async fn introduce(bot: &Bot, chat: ChatId) -> paperplane::Result<Message> {
    let me = bot.get_me().await?;
    let sent = bot
        .send_message(chat, text!["Я ", bold(&me.first_name)])
        .disable_notification(true)
        .await?;
    Ok(sent)
}

async fn celebrate(bot: &Bot, sent: &Message) -> paperplane::Result<()> {
    bot.set_message_reaction(sent.chat.id, sent.message_id)
        .reaction([ReactionType::emoji("🔥")])
        .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    tracing_subscriber::fmt().try_init()?;
    let bot = Bot::from_env()?;
    let sent = introduce(&bot, ChatId(123)).await?;
    celebrate(&bot, &sent).await?;
    let updates = bot.get_updates().timeout(30).await?;
    tracing::info!(count = updates.len(), "updates received");
    Ok(())
}

#[cfg(test)]
mod tests {
    use paperplane::client::{GetMe, GetUpdates, SendMessage, SetMessageReaction};
    use paperplane_test::prelude::*;
    use serde_json::json;

    use super::*;

    #[tokio::test]
    async fn the_client_talks_to_telegram_without_a_dispatcher() {
        let telegram = FakeTelegram::new();
        let bot = Bot::with_transport(telegram.token(), telegram.clone()).build();
        let pending = vec![fake::message().text("привет").update(1)];
        let scripted = MockResponse::ok::<GetUpdates>(&pending);
        telegram.script(scripted.unwrap()).unwrap();

        let sent = introduce(&bot, ChatId(123)).await.unwrap();
        celebrate(&bot, &sent).await.unwrap();
        let updates = bot.get_updates().timeout(30).await.unwrap();
        assert_eq!(updates, pending);

        let journal = telegram.journal();
        journal.expect::<GetMe>();
        let sent = journal.expect::<SendMessage>();
        assert_eq!(sent.text, "Я Test Bot");
        assert_eq!(sent.disable_notification, Some(true));
        assert_eq!(
            serde_json::to_value(journal.expect::<SetMessageReaction>()).unwrap(),
            json!({
                "chat_id": 123,
                "message_id": 1,
                "reaction": [{"type": "emoji", "emoji": "🔥"}]
            })
        );
        assert_eq!(journal.expect::<GetUpdates>().timeout, Some(30));
    }
}
