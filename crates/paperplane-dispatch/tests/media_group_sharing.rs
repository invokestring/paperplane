use std::sync::{Arc, Mutex};

use paperplane_client::Bot;
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{Ctx, Data, Dispatcher, HandlerResult, MediaGroup, RouteOutcome, Router};
use paperplane_test::MockTransport;
use paperplane_types::{Message, Update};
use serde_json::json;

#[derive(Debug, Default)]
struct Observed {
    albums: Mutex<Vec<Album>>,
}

#[derive(Debug, PartialEq, Eq)]
struct Album {
    message_ids: Vec<i64>,
    shares_the_messages: bool,
    shares_the_origin: bool,
}

type Shared = Arc<Observed>;

fn bot() -> Bot {
    Bot::with_transport("42:album-secret".parse().unwrap(), MockTransport::new([])).build()
}

fn part(update_id: i64, message_id: i64) -> Update {
    serde_json::from_value(json!({
        "update_id": update_id,
        "message": {
            "message_id": message_id,
            "date": 1,
            "chat": {"id": 7, "type": "private"},
            "from": {"id": 7, "is_bot": false, "first_name": "actor"},
            "media_group_id": "g",
            "photo": [{
                "file_id": format!("photo-{message_id}"),
                "file_unique_id": "u",
                "width": 1,
                "height": 1
            }]
        }
    }))
    .unwrap()
}

fn origin_message(group: &MediaGroup) -> *const Message {
    let origin: &Message = group.origin();
    std::ptr::from_ref(origin)
}

async fn compare(
    owned: MediaGroup,
    context: Ctx<MediaGroup>,
    observed: Data<Shared>,
) -> HandlerResult {
    let album = Album {
        message_ids: owned
            .messages
            .iter()
            .map(|message| message.message_id)
            .collect(),
        shares_the_messages: Arc::ptr_eq(&owned.messages, &context.messages),
        shares_the_origin: std::ptr::eq(origin_message(&owned), origin_message(&context)),
    };
    observed.albums.lock().unwrap().push(album);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn every_album_argument_shares_one_allocation_of_the_collected_messages() {
    let observed = Shared::default();
    let dispatcher =
        Dispatcher::new(Router::new().media_group(any(), compare)).data(Arc::clone(&observed));
    let outcomes = tokio::join!(
        dispatcher.feed(bot(), part(1, 12)),
        dispatcher.feed(bot(), part(2, 10)),
        dispatcher.feed(bot(), part(3, 11)),
    );
    for outcome in [outcomes.0, outcomes.1, outcomes.2] {
        assert_eq!(outcome.unwrap(), RouteOutcome::Handled);
    }
    let albums = observed.albums.lock().unwrap();
    assert_eq!(
        *albums,
        [Album {
            message_ids: vec![10, 11, 12],
            shares_the_messages: true,
            shares_the_origin: true,
        }]
    );
}

#[tokio::test(start_paused = true)]
async fn cloning_an_album_shares_its_messages_instead_of_copying_them() {
    async fn clone_twice(group: MediaGroup, observed: Data<Shared>) -> HandlerResult {
        let twin = group.clone();
        let album = Album {
            message_ids: twin
                .messages
                .iter()
                .map(|message| message.message_id)
                .collect(),
            shares_the_messages: Arc::ptr_eq(&group.messages, &twin.messages),
            shares_the_origin: std::ptr::eq(origin_message(&group), origin_message(&twin)),
        };
        observed.albums.lock().unwrap().push(album);
        Ok(())
    }

    let observed = Shared::default();
    let dispatcher =
        Dispatcher::new(Router::new().media_group(any(), clone_twice)).data(Arc::clone(&observed));
    assert_eq!(
        dispatcher.feed(bot(), part(1, 10)).await.unwrap(),
        RouteOutcome::Handled
    );
    let albums = observed.albums.lock().unwrap();
    assert_eq!(
        *albums,
        [Album {
            message_ids: vec![10],
            shares_the_messages: true,
            shares_the_origin: true,
        }]
    );
}
