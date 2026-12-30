use paperplane::prelude::*;

fn router() -> Router {
    Router::new().business_message(any(), away)
}

fn dispatcher() -> Dispatcher {
    Dispatcher::new(router()).extension(BusinessConnections::new())
}

async fn away(msg: Ctx<Message>, business: Business) -> HandlerResult {
    if business.is_owner(msg.from.as_ref()) || !business.can(|rights| rights.can_reply) {
        return Ok(());
    }
    if business.can(|rights| rights.can_read_messages) {
        business.read(&msg).await?;
    }
    msg.answer(text![
        "Здравствуйте! ",
        business.owner().mention(),
        " ответит, как только освободится."
    ])
    .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    dispatcher().run_polling(Bot::from_env()?).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use paperplane::client::{GetBusinessConnection, ReadBusinessMessage, SendMessage};
    use paperplane_test::{MockResponse, MockTransport, fake};
    use serde_json::{Value, json};

    const OWNER: i64 = 5;
    const CLIENT: i64 = 9;

    fn connection(rights: &Value) -> MockResponse {
        let connection: BusinessConnection = serde_json::from_value(json!({
            "id": "conn-1",
            "user": {"id": OWNER, "is_bot": false, "first_name": "Мария"},
            "user_chat_id": OWNER,
            "date": 1,
            "rights": rights,
            "is_enabled": true
        }))
        .unwrap();
        MockResponse::ok::<GetBusinessConnection>(&connection).unwrap()
    }

    fn bot(responses: impl IntoIterator<Item = MockResponse>) -> (Bot, MockTransport) {
        let transport = MockTransport::new(responses);
        let bot =
            Bot::with_transport("42:business-secret".parse().unwrap(), transport.clone()).build();
        (bot, transport)
    }

    fn message_from(user: i64) -> Update {
        serde_json::from_value(json!({
            "update_id": 1,
            "business_message": {
                "message_id": 11,
                "date": 1,
                "business_connection_id": "conn-1",
                "chat": {"id": CLIENT, "type": "private"},
                "from": {"id": user, "is_bot": false, "first_name": "Пётр"},
                "text": "Добрый день"
            }
        }))
        .unwrap()
    }

    #[tokio::test]
    async fn a_client_gets_an_away_reply_and_the_message_is_marked_read() {
        let (bot, transport) = bot([
            connection(&json!({"can_reply": true, "can_read_messages": true})),
            MockResponse::ok::<ReadBusinessMessage>(&true).unwrap(),
            MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap(),
        ]);
        dispatcher().feed(bot, message_from(CLIENT)).await.unwrap();
        let journal = transport.journal();
        journal.expect::<GetBusinessConnection>();
        assert_eq!(
            serde_json::to_value(journal.expect::<ReadBusinessMessage>()).unwrap(),
            json!({"business_connection_id": "conn-1", "chat_id": CLIENT, "message_id": 11})
        );
        let reply = serde_json::to_value(journal.expect::<SendMessage>()).unwrap();
        assert_eq!(reply["business_connection_id"], "conn-1");
        assert_eq!(reply["chat_id"], CLIENT);
        assert_eq!(
            reply["text"],
            "Здравствуйте! Мария ответит, как только освободится."
        );
        transport.assert_finished();
    }

    #[tokio::test]
    async fn the_owner_and_a_bot_without_reply_rights_are_left_alone() {
        let (bot, transport) = bot([connection(&json!({"can_reply": true}))]);
        dispatcher().feed(bot, message_from(OWNER)).await.unwrap();
        transport.assert_finished();
        let (bot, transport) = self::bot([connection(&json!({"can_read_messages": true}))]);
        dispatcher().feed(bot, message_from(CLIENT)).await.unwrap();
        transport.assert_finished();
    }
}

#[cfg(test)]
mod dialogs {
    use super::*;
    use paperplane::client::{GetBusinessConnection, SendMessage};
    use paperplane_test::prelude::*;
    use serde_json::json;

    #[tokio::test]
    async fn a_client_gets_the_away_reply_from_the_fake_telegram() {
        let bot = TestBot::from_dispatcher(dispatcher());
        let connection: BusinessConnection = serde_json::from_value(json!({
            "id": "conn-1",
            "user": {"id": 5, "is_bot": false, "first_name": "Мария"},
            "user_chat_id": 5,
            "date": 1,
            "rights": {"can_reply": true},
            "is_enabled": true
        }))
        .unwrap();
        let scripted = MockResponse::ok::<GetBusinessConnection>(&connection);
        bot.telegram().script(scripted.unwrap()).unwrap();

        let message = fake::business_message()
            .business_connection_id("conn-1")
            .chat(fake::chat().id(ChatId(9)))
            .from(fake::user().id(UserId(9)).first_name("Пётр"))
            .text("Добрый день");
        assert_eq!(
            bot.feed(message.update(1)).await.unwrap(),
            RouteOutcome::Handled
        );

        let journal = bot.journal();
        journal.expect::<GetBusinessConnection>();
        let reply = journal.expect::<SendMessage>();
        assert_eq!(reply.business_connection_id.as_deref(), Some("conn-1"));
        assert_eq!(
            reply.text,
            "Здравствуйте! Мария ответит, как только освободится."
        );
        assert_eq!(journal.remaining_requests().unwrap(), 0);
    }
}
