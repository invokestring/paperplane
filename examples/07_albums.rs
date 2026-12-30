use paperplane::prelude::*;

fn router() -> Router {
    Router::new().media_group(any(), album)
}

async fn album(group: Ctx<MediaGroup>) -> HandlerResult {
    let photos = group
        .messages
        .iter()
        .filter(|part| !part.photo.is_empty())
        .count();
    group
        .answer(format!(
            "Альбом из {} файлов, фото: {photos}",
            group.messages.len()
        ))
        .await?;
    group
        .answer_media_group(
            MediaGroupBuilder::new()
                .photo(InputFile::path("cat.jpg"))
                .photo(InputFile::url("https://example.com/dog.jpg"))
                .caption(text![bold("Котики и собачки")]),
        )
        .await?;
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
    use paperplane::client::{SendMediaGroup, SendMessage};
    use paperplane_test::{MockResponse, MockTransport, fake};
    use serde_json::json;

    fn part(update_id: i64, message_id: i64, content: serde_json::Value) -> Update {
        let mut message = json!({
            "message_id": message_id,
            "date": 1,
            "chat": {"id": 7, "type": "private"},
            "media_group_id": "album-1"
        });
        if let (Some(message), serde_json::Value::Object(content)) =
            (message.as_object_mut(), content)
        {
            message.extend(content);
        }
        serde_json::from_value(json!({"update_id": update_id, "message": message})).unwrap()
    }

    fn photo() -> serde_json::Value {
        json!({"photo": [{"file_id": "p", "file_unique_id": "u", "width": 1, "height": 1}]})
    }

    fn video() -> serde_json::Value {
        json!({"video": {"file_id": "v", "file_unique_id": "u", "width": 1, "height": 1, "duration": 1}})
    }

    #[tokio::test(start_paused = true)]
    async fn an_incoming_album_is_counted_once_and_answered_with_a_new_album() {
        let transport = MockTransport::new([
            MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap(),
            MockResponse::ok::<SendMediaGroup>(&vec![
                fake::message().build(),
                fake::message().build(),
            ])
            .unwrap(),
        ]);
        let journal = transport.journal();
        let bot =
            Bot::with_transport("42:album-secret".parse().unwrap(), transport.clone()).build();
        let dispatcher = Dispatcher::new(router());
        let outcomes = tokio::join!(
            dispatcher.feed(bot.clone(), part(1, 11, photo())),
            dispatcher.feed(bot.clone(), part(2, 12, video())),
            dispatcher.feed(bot.clone(), part(3, 10, photo())),
        );
        for outcome in [outcomes.0, outcomes.1, outcomes.2] {
            assert_eq!(outcome.unwrap(), RouteOutcome::Handled);
        }
        assert_eq!(
            serde_json::to_value(journal.expect::<SendMessage>()).unwrap(),
            json!({"chat_id": 7, "text": "Альбом из 3 файлов, фото: 2"})
        );
        let album = journal.expect::<SendMediaGroup>();
        assert_eq!(album.media.len(), 2);
        transport.assert_finished();
    }

    #[tokio::test(start_paused = true)]
    async fn a_single_photo_is_not_an_album() {
        let transport = MockTransport::new([]);
        let bot =
            Bot::with_transport("42:album-secret".parse().unwrap(), transport.clone()).build();
        let single: Update = serde_json::from_value(json!({
            "update_id": 1,
            "message": {
                "message_id": 5,
                "date": 1,
                "chat": {"id": 7, "type": "private"},
                "photo": [{"file_id": "p", "file_unique_id": "u", "width": 1, "height": 1}]
            }
        }))
        .unwrap();
        assert_eq!(
            Dispatcher::new(router()).feed(bot, single).await.unwrap(),
            RouteOutcome::Unhandled
        );
        assert_eq!(transport.journal().snapshot().unwrap(), []);
    }
}

#[cfg(test)]
mod dialogs {
    use super::*;
    use paperplane::client::SendMediaGroup;
    use paperplane_test::prelude::*;

    #[tokio::test(start_paused = true)]
    async fn an_album_from_the_user_is_counted_and_answered_with_a_new_album() {
        let bot = TestBot::new(router());
        let mut chat = bot.private_chat(fake::user());

        chat.send_photos(3).await;
        chat.expect_message().text("Альбом из 3 файлов, фото: 3");
        assert_eq!(chat.expect::<SendMediaGroup>().media.len(), 2);
        chat.expect_no_more_requests();
    }
}
