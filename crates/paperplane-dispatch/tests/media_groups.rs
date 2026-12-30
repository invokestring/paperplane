use std::future::Future;
use std::sync::{Arc, Mutex};
use std::task::{Context as TaskContext, Waker};
use std::time::Duration;

use paperplane_client::{
    Bot, DeleteWebhook, GetUpdates, HttpBody, HttpRequest, SendMediaGroup, SendMessage, Transport,
    TransportFuture,
};
use paperplane_dispatch::filters::{any, in_chats};
use paperplane_dispatch::{
    Concurrency, Ctx, Data, Dispatcher, DispatcherError, HandlerResult, MediaGroup, Polling,
    RouteOutcome, Router, UpdateExecutor,
};
use paperplane_test::{MockResponse, MockTransport, fake};
use paperplane_types::{ChatId, InputFile, InputMediaPhoto, Message, Update};
use serde_json::json;
use tokio::sync::Notify;
use tokio::time::Instant;

type Seen = Arc<Mutex<Vec<String>>>;

fn bot() -> Bot {
    Bot::with_transport("42:album-secret".parse().unwrap(), MockTransport::new([])).build()
}

fn part(update_id: i64, chat: i64, message_id: i64, group: Option<&str>) -> Update {
    let mut message = json!({
        "message_id": message_id,
        "date": 1,
        "chat": {"id": chat, "type": "private"},
        "from": {"id": chat, "is_bot": false, "first_name": "actor"},
        "photo": [{"file_id": format!("photo-{message_id}"), "file_unique_id": "u", "width": 1, "height": 1}]
    });
    if let Some(group) = group {
        message["media_group_id"] = json!(group);
    }
    serde_json::from_value(json!({"update_id": update_id, "message": message})).unwrap()
}

async fn record_group(group: Ctx<MediaGroup>, seen: Data<Seen>) -> HandlerResult {
    let ids: Vec<String> = group
        .messages
        .iter()
        .map(|message| message.message_id.to_string())
        .collect();
    seen.lock()
        .unwrap()
        .push(format!("album {}: {}", group.media_group_id, ids.join(",")));
    Ok(())
}

async fn record_message(message: Ctx<Message>, seen: Data<Seen>) -> HandlerResult {
    seen.lock()
        .unwrap()
        .push(format!("message {}", message.message_id));
    Ok(())
}

fn dispatcher(router: Router) -> (Dispatcher, Seen) {
    let seen = Seen::default();
    (Dispatcher::new(router).data(Arc::clone(&seen)), seen)
}

fn recorded(seen: &Seen) -> Vec<String> {
    seen.lock().unwrap().clone()
}

#[tokio::test(start_paused = true)]
async fn parts_of_an_album_reach_the_media_group_observer_once_in_message_order() {
    let router = Router::new()
        .message(any(), record_message)
        .media_group(any(), record_group);
    let (dispatcher, seen) = dispatcher(router);
    let started = Instant::now();
    let outcomes = tokio::join!(
        dispatcher.feed(bot(), part(1, 7, 12, Some("g"))),
        dispatcher.feed(bot(), part(2, 7, 10, Some("g"))),
        dispatcher.feed(bot(), part(3, 7, 11, Some("g"))),
    );
    assert_eq!(started.elapsed(), Duration::from_millis(500));
    for outcome in [outcomes.0, outcomes.1, outcomes.2] {
        assert_eq!(outcome.unwrap(), RouteOutcome::Handled);
    }
    assert_eq!(recorded(&seen), ["album g: 10,11,12"]);
    assert_eq!(
        dispatcher.feed(bot(), part(4, 7, 13, None)).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(started.elapsed(), Duration::from_millis(500));
    assert_eq!(recorded(&seen), ["album g: 10,11,12", "message 13"]);
}

#[derive(Debug)]
struct SplitAlbum {
    inner: MockTransport,
}

impl Transport for SplitAlbum {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        Box::pin(async move {
            if request.method == "getUpdates" && self.inner.journal().snapshot().unwrap().len() >= 3
            {
                let HttpBody::Json(body) = &request.body else {
                    panic!("expected a JSON request")
                };
                let request: GetUpdates = serde_json::from_slice(body).unwrap();
                if request.limit != Some(1) {
                    return std::future::pending().await;
                }
            }
            self.inner.send(request).await
        })
    }
}

#[tokio::test(start_paused = true)]
async fn polling_combines_album_parts_from_successive_responses_without_confirming_early() {
    let transport = MockTransport::new([
        MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
        MockResponse::ok::<GetUpdates>(&vec![part(1, 7, 10, Some("g"))]).unwrap(),
        MockResponse::ok::<GetUpdates>(&vec![
            part(1, 7, 10, Some("g")),
            part(2, 7, 11, Some("g")),
            part(3, 7, 12, None),
        ])
        .unwrap(),
        MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
    ]);
    let bot = Bot::with_transport(
        "42:album-secret".parse().unwrap(),
        SplitAlbum {
            inner: transport.clone(),
        },
    )
    .build();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let delivered = Arc::clone(&seen);
    let after_album = Arc::clone(&seen);
    let stop = Arc::new(Notify::new());
    let done = Arc::clone(&stop);
    let router = Router::new()
        .media_group(any(), move |group: MediaGroup| {
            let delivered = Arc::clone(&delivered);
            async move {
                delivered.lock().unwrap().push(
                    group
                        .messages
                        .iter()
                        .map(|message| message.message_id)
                        .collect::<Vec<_>>(),
                );
                Ok(()) as HandlerResult
            }
        })
        .message(any(), move |message: Message| {
            let after_album = Arc::clone(&after_album);
            let done = Arc::clone(&done);
            async move {
                after_album.lock().unwrap().push(vec![message.message_id]);
                done.notify_one();
                Ok(()) as HandlerResult
            }
        });
    let executor = UpdateExecutor::new(router.clone(), Concurrency::Sequential).unwrap();
    tokio::time::timeout(
        Duration::from_secs(3),
        Polling::new(bot, &router).run_until(&executor, stop.notified()),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(*seen.lock().unwrap(), [vec![10, 11], vec![12]]);
    let journal = transport.journal();
    journal.expect::<DeleteWebhook>();
    assert_eq!(journal.expect::<GetUpdates>().offset, None);
    assert_eq!(journal.expect::<GetUpdates>().offset, None);
    assert_eq!(journal.expect::<GetUpdates>().offset, Some(4));
    transport.assert_finished();
}

#[tokio::test(start_paused = true)]
async fn without_a_media_group_observer_parts_stay_ordinary_messages_without_delay() {
    let (dispatcher, seen) = dispatcher(Router::new().message(any(), record_message));
    let started = Instant::now();
    for (update_id, message_id) in [(1, 10), (2, 11)] {
        assert_eq!(
            dispatcher
                .feed(bot(), part(update_id, 7, message_id, Some("g")))
                .await
                .unwrap(),
            RouteOutcome::Handled
        );
    }
    assert_eq!(started.elapsed(), Duration::ZERO);
    assert_eq!(recorded(&seen), ["message 10", "message 11"]);
    assert_eq!(
        Router::new()
            .media_group(any(), record_group)
            .allowed_updates(),
        ["message"]
    );
}

#[tokio::test(start_paused = true)]
async fn an_album_nobody_handled_falls_back_to_message_observers_part_by_part() {
    let router = Router::new()
        .include(Router::new().media_group(in_chats([ChatId(99)]), record_group))
        .message(any(), record_message);
    let (dispatcher, seen) = dispatcher(router);
    let outcomes = tokio::join!(
        dispatcher.feed(bot(), part(1, 7, 11, Some("g"))),
        dispatcher.feed(bot(), part(2, 7, 10, Some("g"))),
        dispatcher.feed(bot(), part(3, 99, 20, Some("h"))),
        dispatcher.feed(bot(), part(4, 99, 21, Some("h"))),
    );
    for outcome in [outcomes.0, outcomes.1, outcomes.2, outcomes.3] {
        assert_eq!(outcome.unwrap(), RouteOutcome::Handled);
    }
    let mut seen = recorded(&seen);
    seen.sort();
    assert_eq!(seen, ["album h: 20,21", "message 10", "message 11"]);
}

#[tokio::test(start_paused = true)]
async fn every_new_part_restarts_the_wait_and_albums_are_kept_apart_by_chat_and_id() {
    let router = Router::new().media_group(any(), record_group);
    let (dispatcher, seen) = dispatcher(router);
    let dispatcher = dispatcher.media_group_timeout(Duration::from_secs(2));
    let started = Instant::now();
    let late = async {
        tokio::time::sleep(Duration::from_millis(1_500)).await;
        dispatcher.feed(bot(), part(5, 7, 12, Some("a"))).await
    };
    let outcomes = tokio::join!(
        dispatcher.feed(bot(), part(1, 7, 10, Some("a"))),
        dispatcher.feed(bot(), part(2, 7, 11, Some("a"))),
        dispatcher.feed(bot(), part(3, 7, 30, Some("b"))),
        dispatcher.feed(bot(), part(4, 8, 40, Some("a"))),
        late,
    );
    assert_eq!(started.elapsed(), Duration::from_millis(3_500));
    for outcome in [outcomes.0, outcomes.1, outcomes.2, outcomes.3, outcomes.4] {
        assert_eq!(outcome.unwrap(), RouteOutcome::Handled);
    }
    let mut seen = recorded(&seen);
    seen.sort();
    assert_eq!(seen, ["album a: 10,11,12", "album a: 40", "album b: 30"]);
}

#[tokio::test(start_paused = true)]
async fn a_full_album_of_ten_parts_is_dispatched_without_waiting() {
    let (dispatcher, seen) = dispatcher(Router::new().media_group(any(), record_group));
    let started = Instant::now();
    let feeds = (0..10).map(|index| dispatcher.feed(bot(), part(index, 7, 100 + index, Some("g"))));
    for outcome in futures_util::future::join_all(feeds).await {
        assert_eq!(outcome.unwrap(), RouteOutcome::Handled);
    }
    assert_eq!(started.elapsed(), Duration::ZERO);
    assert_eq!(
        recorded(&seen),
        ["album g: 100,101,102,103,104,105,106,107,108,109"]
    );
}

#[tokio::test(start_paused = true)]
async fn a_failed_album_handler_is_reported_once_on_the_first_part() {
    async fn fail(_group: MediaGroup) -> HandlerResult {
        Err("album failed".into())
    }
    let (dispatcher, _seen) = dispatcher(Router::new().media_group(any(), fail));
    let outcomes = tokio::join!(
        dispatcher.feed(bot(), part(1, 7, 11, Some("g"))),
        dispatcher.feed(bot(), part(2, 7, 10, Some("g"))),
    );
    assert_eq!(outcomes.0.unwrap(), RouteOutcome::Handled);
    let error = outcomes.1.unwrap_err();
    assert!(matches!(
        error,
        DispatcherError::Handler { update_id: 2, .. }
    ));
    assert!(error.to_string().contains("album failed"), "{error}");
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_part_is_left_out_of_the_album() {
    let (dispatcher, seen) = dispatcher(Router::new().media_group(any(), record_group));
    {
        let cancelled = dispatcher.feed(bot(), part(1, 7, 10, Some("g")));
        tokio::pin!(cancelled);
        assert!(
            cancelled
                .as_mut()
                .poll(&mut TaskContext::from_waker(Waker::noop()))
                .is_pending()
        );
        tokio::task::yield_now().await;
    }
    let outcomes = tokio::join!(
        dispatcher.feed(bot(), part(2, 7, 11, Some("g"))),
        dispatcher.feed(bot(), part(3, 7, 12, Some("g"))),
    );
    assert_eq!(outcomes.0.unwrap(), RouteOutcome::Handled);
    assert_eq!(outcomes.1.unwrap(), RouteOutcome::Handled);
    assert_eq!(recorded(&seen), ["album g: 11,12"]);
}

#[tokio::test(start_paused = true)]
async fn the_album_context_answers_into_the_chat_of_its_first_message() {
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
            .answer_media_group([InputMediaPhoto::new(InputFile::file_id("cat"))])
            .await?;
        group.reply("получено").await?;
        assert_eq!(group.origin().message_id, 10);
        Ok(())
    }
    let transport = MockTransport::new([
        MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap(),
        MockResponse::ok::<SendMediaGroup>(&vec![fake::message().build()]).unwrap(),
        MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap(),
    ]);
    let journal = transport.journal();
    let bot = Bot::with_transport("42:album-secret".parse().unwrap(), transport.clone()).build();
    let dispatcher = Dispatcher::new(Router::new().media_group(any(), album));
    let outcomes = tokio::join!(
        dispatcher.feed(bot.clone(), part(1, 7, 11, Some("g"))),
        dispatcher.feed(bot.clone(), part(2, 7, 10, Some("g"))),
    );
    assert_eq!(outcomes.0.unwrap(), RouteOutcome::Handled);
    assert_eq!(outcomes.1.unwrap(), RouteOutcome::Handled);
    assert_eq!(
        serde_json::to_value(journal.expect::<SendMessage>()).unwrap(),
        json!({"chat_id": 7, "text": "Альбом из 2 файлов, фото: 2"})
    );
    assert_eq!(
        serde_json::to_value(journal.expect::<SendMediaGroup>()).unwrap(),
        json!({"chat_id": 7, "media": [{"type": "photo", "media": "cat"}]})
    );
    assert_eq!(
        serde_json::to_value(journal.expect::<SendMessage>()).unwrap(),
        json!({"chat_id": 7, "text": "получено", "reply_parameters": {"message_id": 10}})
    );
    transport.assert_finished();
}
