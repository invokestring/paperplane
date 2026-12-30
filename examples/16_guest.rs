use paperplane::prelude::*;

fn router() -> Router {
    Router::new().guest_message(any(), count)
}

async fn count(msg: Ctx<Message>) -> HandlerResult {
    let text = msg.text.as_deref().unwrap_or_default();
    let words = text.split_whitespace().count();
    let characters = text.chars().count();
    let summary = text![
        "Слов: ",
        bold(words.to_string()),
        ", символов: ",
        bold(characters.to_string())
    ];
    msg.answer_guest(guest::text(summary))?.await?;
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
    use super::*;
    use paperplane::client::AnswerGuestQuery;
    use paperplane_test::{MockResponse, MockTransport};
    use serde_json::json;

    #[tokio::test]
    async fn a_guest_message_is_answered_with_its_word_and_character_count() {
        let sent: SentGuestMessage =
            serde_json::from_value(json!({"inline_message_id": "inline-1"})).unwrap();
        let transport = MockTransport::new([MockResponse::ok::<AnswerGuestQuery>(&sent).unwrap()]);
        let bot =
            Bot::with_transport("42:guest-secret".parse().unwrap(), transport.clone()).build();
        let update: Update = serde_json::from_value(json!({
            "update_id": 1,
            "guest_message": {
                "message_id": 3,
                "date": 1,
                "guest_query_id": "guest-query-1",
                "chat": {"id": -100_200, "type": "supergroup", "title": "Чат"},
                "from": {"id": 7, "is_bot": false, "first_name": "Анна"},
                "text": "@counter_bot сколько тут слов"
            }
        }))
        .unwrap();
        assert_eq!(
            Dispatcher::new(router()).feed(bot, update).await.unwrap(),
            RouteOutcome::Handled
        );
        assert_eq!(
            serde_json::to_value(transport.journal().expect::<AnswerGuestQuery>()).unwrap(),
            json!({
                "guest_query_id": "guest-query-1",
                "result": {
                    "type": "article",
                    "id": "guest-reply",
                    "title": "Слов: 4, символов: 29",
                    "input_message_content": {
                        "message_text": "Слов: 4, символов: 29",
                        "entities": [
                            {"type": "bold", "offset": 6, "length": 1},
                            {"type": "bold", "offset": 19, "length": 2}
                        ]
                    }
                }
            })
        );
        transport.assert_finished();
    }
}

#[cfg(test)]
mod dialogs {
    use super::*;
    use paperplane::client::AnswerGuestQuery;
    use paperplane_test::prelude::*;
    use serde_json::json;

    #[tokio::test]
    async fn a_guest_message_is_answered_through_the_fake_telegram() {
        let bot = TestBot::new(router());
        let sent: SentGuestMessage =
            serde_json::from_value(json!({"inline_message_id": "inline-1"})).unwrap();
        let scripted = MockResponse::ok::<AnswerGuestQuery>(&sent);
        bot.telegram().script(scripted.unwrap()).unwrap();

        let message = fake::guest_message()
            .guest_query_id("guest-query-1")
            .text("раз два три");
        assert_eq!(
            bot.feed(message.update(1)).await.unwrap(),
            RouteOutcome::Handled
        );

        let answer = serde_json::to_value(bot.journal().expect::<AnswerGuestQuery>()).unwrap();
        assert_eq!(answer["guest_query_id"], "guest-query-1");
        assert_eq!(answer["result"]["title"], "Слов: 3, символов: 11");
    }
}
