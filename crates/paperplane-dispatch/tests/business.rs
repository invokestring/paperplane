use std::sync::{Arc, Mutex};

use paperplane_client::{Bot, DeleteBusinessMessages, GetBusinessConnection, ReadBusinessMessage};
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{
    Business, BusinessConnections, Ctx, Data, Dispatcher, Extension, Extensions, HandlerResult,
    RouteOutcome, Router,
};
use paperplane_test::{Journal, MockResponse, MockTransport};
use paperplane_types::{BusinessConnection, Message, Update, UserId};
use serde_json::{Value, json};

const OWNER: i64 = 5;
const CLIENT: i64 = 9;

fn bot(responses: impl IntoIterator<Item = MockResponse>) -> (Bot, Journal) {
    let transport = MockTransport::new(responses);
    let journal = transport.journal();
    let bot = Bot::with_transport("42:business-secret".parse().unwrap(), transport).build();
    (bot, journal)
}

fn connection(can_reply: bool) -> Value {
    json!({
        "id": "conn-1",
        "user": {"id": OWNER, "is_bot": false, "first_name": "Owner"},
        "user_chat_id": OWNER,
        "date": 1,
        "rights": {"can_reply": can_reply, "can_read_messages": true},
        "is_enabled": true
    })
}

fn fetched(can_reply: bool) -> MockResponse {
    let connection: BusinessConnection = serde_json::from_value(connection(can_reply)).unwrap();
    MockResponse::ok::<GetBusinessConnection>(&connection).unwrap()
}

fn business_message(update_id: i64, from: i64) -> Update {
    serde_json::from_value(json!({
        "update_id": update_id,
        "business_message": {
            "message_id": update_id,
            "date": 1,
            "business_connection_id": "conn-1",
            "chat": {"id": CLIENT, "type": "private"},
            "from": {"id": from, "is_bot": false, "first_name": "Someone"},
            "text": "hello"
        }
    }))
    .unwrap()
}

fn connection_update(update_id: i64, can_reply: bool) -> Update {
    serde_json::from_value(
        json!({"update_id": update_id, "business_connection": connection(can_reply)}),
    )
    .unwrap()
}

type Seen = Arc<Mutex<Vec<(i64, bool, bool)>>>;

async fn observe(message: Ctx<Message>, business: Business, seen: Data<Seen>) -> HandlerResult {
    let from = message
        .from
        .as_ref()
        .map(|user| user.id.0)
        .unwrap_or_default();
    let can_reply = business.can(|rights| rights.can_reply);
    let is_owner = business.is_owner(message.from.as_ref());
    seen.lock().unwrap().push((from, can_reply, is_owner));
    Ok(())
}

fn dispatcher(router: Router) -> (Dispatcher, Seen) {
    let seen = Seen::default();
    let dispatcher = Dispatcher::new(router).data(Arc::clone(&seen));
    (dispatcher, seen)
}

#[tokio::test]
async fn a_connection_is_fetched_once_and_then_served_from_the_cache() {
    let (bot, journal) = bot([fetched(true)]);
    let (dispatcher, seen) = dispatcher(Router::new().business_message(any(), observe));
    let dispatcher = dispatcher.extension(BusinessConnections::new());
    for (update_id, from) in [(1, CLIENT), (2, OWNER)] {
        assert_eq!(
            dispatcher
                .feed(bot.clone(), business_message(update_id, from))
                .await
                .unwrap(),
            RouteOutcome::Handled
        );
    }
    assert_eq!(
        *seen.lock().unwrap(),
        [(CLIENT, true, false), (OWNER, true, true)]
    );
    assert_eq!(
        journal
            .expect::<GetBusinessConnection>()
            .business_connection_id,
        "conn-1"
    );
    assert_eq!(journal.remaining_requests().unwrap(), 0);
}

#[tokio::test]
async fn a_connection_update_refreshes_the_cache_and_still_reaches_the_router() {
    let (bot, journal) = bot([fetched(true)]);
    let updated = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&updated);
    let router = Router::new()
        .business_message(any(), observe)
        .business_connection(any(), move |connection: Ctx<BusinessConnection>| {
            let log = Arc::clone(&log);
            async move {
                log.lock().unwrap().push(connection.id.clone());
                Ok(()) as HandlerResult
            }
        });
    let (dispatcher, seen) = dispatcher(router);
    let dispatcher = dispatcher.extension(BusinessConnections::new());
    dispatcher
        .feed(bot.clone(), business_message(1, CLIENT))
        .await
        .unwrap();
    dispatcher
        .feed(bot.clone(), connection_update(2, false))
        .await
        .unwrap();
    dispatcher
        .feed(bot, business_message(3, CLIENT))
        .await
        .unwrap();
    assert_eq!(
        *seen.lock().unwrap(),
        [(CLIENT, true, false), (CLIENT, false, false)]
    );
    assert_eq!(*updated.lock().unwrap(), ["conn-1"]);
    journal.expect::<GetBusinessConnection>();
    assert_eq!(journal.remaining_requests().unwrap(), 0);
}

#[tokio::test]
async fn the_extension_asks_telegram_for_connection_updates() {
    let router = Router::new().business_message(any(), observe);
    assert!(!router.allowed_updates().contains(&"business_connection"));
    let extended = BusinessConnections::new().register(router, &mut Extensions::default());
    assert!(extended.allowed_updates().contains(&"business_connection"));
    let (dispatcher, _seen) = dispatcher(extended);
    let (bot, _journal) = bot([]);
    assert_eq!(
        dispatcher
            .feed(bot, connection_update(1, true))
            .await
            .unwrap(),
        RouteOutcome::Unhandled
    );
}

#[tokio::test]
async fn without_the_extension_every_extraction_asks_telegram() {
    let (bot, journal) = bot([fetched(true), fetched(false)]);
    let (dispatcher, seen) = dispatcher(Router::new().business_message(any(), observe));
    dispatcher
        .feed(bot.clone(), business_message(1, CLIENT))
        .await
        .unwrap();
    dispatcher
        .feed(bot, business_message(2, CLIENT))
        .await
        .unwrap();
    assert_eq!(
        *seen.lock().unwrap(),
        [(CLIENT, true, false), (CLIENT, false, false)]
    );
    assert_eq!(journal.snapshot().unwrap().len(), 2);
}

#[tokio::test]
async fn read_and_delete_carry_the_connection_of_the_update() {
    async fn tidy(message: Ctx<Message>, business: Business) -> HandlerResult {
        assert_eq!(business.id(), "conn-1");
        assert_eq!(business.owner().id, UserId(OWNER));
        business.read(&message).await?;
        business.delete([message.message_id]).await?;
        Ok(())
    }
    let (bot, journal) = bot([
        fetched(true),
        MockResponse::ok::<ReadBusinessMessage>(&true).unwrap(),
        MockResponse::ok::<DeleteBusinessMessages>(&true).unwrap(),
    ]);
    let dispatcher = Dispatcher::new(Router::new().business_message(any(), tidy));
    dispatcher
        .feed(bot, business_message(7, CLIENT))
        .await
        .unwrap();
    journal.expect::<GetBusinessConnection>();
    assert_eq!(
        serde_json::to_value(journal.expect::<ReadBusinessMessage>()).unwrap(),
        json!({"business_connection_id": "conn-1", "chat_id": CLIENT, "message_id": 7})
    );
    assert_eq!(
        serde_json::to_value(journal.expect::<DeleteBusinessMessages>()).unwrap(),
        json!({"business_connection_id": "conn-1", "message_ids": [7]})
    );
}

#[tokio::test]
async fn an_update_outside_a_business_chat_has_no_business_account() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let router = Router::new().message(any(), move |business: Option<Business>| {
        let log = Arc::clone(&log);
        async move {
            log.lock().unwrap().push(business.is_none());
            Ok(()) as HandlerResult
        }
    });
    let (bot, journal) = bot([]);
    let update: Update = serde_json::from_value(json!({
        "update_id": 1,
        "message": {"message_id": 1, "date": 1, "chat": {"id": 7, "type": "private"}, "text": "hi"}
    }))
    .unwrap();
    Dispatcher::new(router).feed(bot, update).await.unwrap();
    assert_eq!(*seen.lock().unwrap(), [true]);
    assert_eq!(journal.snapshot().unwrap(), []);
}
