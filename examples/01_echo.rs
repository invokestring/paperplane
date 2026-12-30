use paperplane::prelude::*;

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    let bot = Bot::from_env()?;
    Dispatcher::new(router()).run_polling(bot).await?;
    Ok(())
}

fn router() -> Router {
    Router::new().message(any(), echo)
}

async fn echo(msg: Ctx<Message>) -> HandlerResult {
    msg.copy_to(msg.chat.id).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use paperplane::client::{AnswerCallbackQuery, CopyMessage};
    use paperplane_test::{MockResponse, MockTransport, fake};
    use serde_json::json;

    #[tokio::test]
    async fn copies_the_original_message_to_its_chat_through_the_dispatcher() {
        let transport = MockTransport::new([MockResponse::json::<CopyMessage>(
            200,
            &json!({"ok":true,"result":{"message_id":99}}),
        )
        .unwrap()]);
        let journal = transport.journal();
        let bot = Bot::with_transport("42:echo-secret".parse().unwrap(), transport.clone()).build();
        let update = fake::message()
            .message_id(13)
            .chat(fake::chat().id(ChatId(77)))
            .message_thread_id(8)
            .text("Привет <&> 🚀")
            .update(5);
        assert_eq!(
            Dispatcher::new(router()).feed(bot, update).await.unwrap(),
            RouteOutcome::Handled
        );
        let copy = serde_json::to_value(journal.expect::<CopyMessage>()).unwrap();
        assert_eq!(
            copy,
            json!({"chat_id":77,"from_chat_id":77,"message_id":13})
        );
        assert_eq!(journal.snapshot().unwrap().len(), 1);
        transport.assert_finished();
    }

    #[tokio::test]
    async fn copy_errors_reach_the_dispatcher_caller() {
        let transport = MockTransport::new([MockResponse::json::<CopyMessage>(400, &json!({"ok":false,"error_code":400,"description":"Bad Request: message cannot be copied"})).unwrap()]);
        let bot = Bot::with_transport("42:echo-secret".parse().unwrap(), transport.clone()).build();
        let error = Dispatcher::new(router())
            .feed(bot, fake::message().update(1))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("message cannot be copied"));
        transport.assert_finished();
    }

    #[tokio::test]
    async fn other_update_kinds_do_not_copy_the_embedded_message() {
        let transport =
            MockTransport::new([MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap()]);
        let bot = Bot::with_transport("42:echo-secret".parse().unwrap(), transport.clone()).build();
        assert_eq!(
            Dispatcher::new(router())
                .feed(bot, fake::callback_query().update(1))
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
    use paperplane::client::CopyMessage;
    use paperplane_test::prelude::*;

    #[tokio::test]
    async fn every_message_comes_back_as_a_copy() {
        let bot = TestBot::new(router());
        let mut chat = bot.private_chat(fake::user());

        chat.send("Привет").await;
        assert_eq!(chat.expect_message().method(), "copyMessage");

        chat.send_photo().await;
        assert_eq!(chat.expect::<CopyMessage>().message_id, 3);
        chat.expect_no_more_requests();
    }
}
