use paperplane::prelude::*;

const SEEN: &str = "👀";
const LIKE: &str = "👍";

fn router() -> Router {
    Router::new()
        .message(any(), mark_seen)
        .message_reaction(any(), thank_for_like)
}

async fn mark_seen(msg: Ctx<Message>) -> HandlerResult {
    msg.react().reaction([ReactionType::emoji(SEEN)]).await?;
    Ok(())
}

async fn thank_for_like(reaction: Ctx<MessageReactionUpdated>, bot: Bot) -> HandlerResult {
    let like = ReactionType::emoji(LIKE);
    let liked_now = reaction.new_reaction.contains(&like) && !reaction.old_reaction.contains(&like);
    if liked_now {
        bot.send_message(reaction.chat.id, "Спасибо за оценку!")
            .await?;
    }
    Ok(())
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    Dispatcher::new(router())
        .run_polling(Bot::from_env()?)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use paperplane::client::SetMessageReaction;
    use paperplane_test::prelude::*;
    use serde_json::json;

    use super::*;

    fn reaction(chat: &Dialog<'_>, emoji: &str) -> Update {
        fake::message_reaction()
            .chat(chat.chat().clone())
            .message_id(1)
            .new_reaction([ReactionType::emoji(emoji)])
            .update(100)
    }

    #[tokio::test]
    async fn messages_are_marked_as_seen_and_likes_are_thanked() {
        let bot = TestBot::new(router());
        let mut chat = bot.private_chat(fake::user());

        chat.send("Как вам новая версия?").await;
        let seen = serde_json::to_value(chat.expect::<SetMessageReaction>()).unwrap();
        assert_eq!(seen["message_id"], 1);
        assert_eq!(seen["reaction"], json!([{"type": "emoji", "emoji": SEEN}]));
        chat.expect_no_more_requests();

        bot.feed(reaction(&chat, "👎")).await.unwrap();
        chat.expect_no_more_requests();

        bot.feed(reaction(&chat, LIKE)).await.unwrap();
        chat.expect_message().text("Спасибо за оценку!");
        chat.expect_no_more_requests();
    }
}
