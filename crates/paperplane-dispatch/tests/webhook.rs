#![cfg(feature = "webhook")]

use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Method, Request, StatusCode};
use paperplane_client::{Bot, GetManagedBotToken, GetMe, SendMessage, SetWebhook};
use paperplane_dispatch::filters::{any, command};
use paperplane_dispatch::{
    Bots, BotsError, Ctx, Data, Dispatcher, DispatcherError, HandlerResult, RouteOutcome, Router,
    Webhook, WebhookError, WebhookReply,
};
use paperplane_test::{MockResponse, MockTransport, fake};
use paperplane_types::{ManagedBotUpdated, Message, Update, UserId};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;
use tower::ServiceExt;

const SECRET_HEADER: &str = "X-Telegram-Bot-Api-Secret-Token";

type Counter = Arc<AtomicUsize>;

fn bot(responses: impl IntoIterator<Item = MockResponse>) -> (Bot, MockTransport) {
    let transport = MockTransport::new(responses);
    let bot = Bot::with_transport("42:webhook-secret".parse().unwrap(), transport.clone()).build();
    (bot, transport)
}

async fn count(counter: Data<Counter>) -> HandlerResult {
    counter.fetch_add(1, Ordering::SeqCst);
    Ok(())
}

async fn fail() -> HandlerResult {
    Err("handler failed".into())
}

fn dispatcher(router: Router) -> (Dispatcher, Counter) {
    let counter = Counter::default();
    (Dispatcher::new(router).data(Arc::clone(&counter)), counter)
}

fn update(text: &str) -> String {
    json!({
        "update_id": 1,
        "message": {"message_id": 1, "date": 1, "chat": {"id": 7, "type": "private"}, "text": text}
    })
    .to_string()
}

fn post(uri: &str, secret: Option<&str>, body: impl Into<Body>) -> Request<Body> {
    let mut request = Request::builder().method(Method::POST).uri(uri);
    if let Some(secret) = secret {
        request = request.header(SECRET_HEADER, secret);
    }
    request.body(body.into()).unwrap()
}

#[tokio::test]
async fn registration_sends_the_url_secret_allowed_updates_and_drop_flag() {
    let (bot, transport) = bot([MockResponse::ok::<SetWebhook>(&true).unwrap()]);
    let router = Router::new()
        .message(any(), count)
        .callback_query(any(), count);
    let (dispatcher, _counter) = dispatcher(router);
    dispatcher
        .webhook(bot, "https://bot.example.com/telegram")
        .secret_token("s3cret_Token-1")
        .drop_pending_updates(true)
        .max_connections(20)
        .register()
        .await
        .unwrap();
    assert_eq!(
        serde_json::to_value(transport.journal().expect::<SetWebhook>()).unwrap(),
        json!({
            "url": "https://bot.example.com/telegram",
            "secret_token": "s3cret_Token-1",
            "drop_pending_updates": true,
            "max_connections": 20,
            "allowed_updates": ["callback_query", "message"]
        })
    );
    transport.assert_finished();
}

#[tokio::test]
async fn a_registered_webhook_matches_addressed_commands_using_its_own_bot_name() {
    let user = fake::user().id(UserId(42)).is_bot(true).username("mybot");
    let (bot, transport) = bot([
        registered(),
        MockResponse::ok::<GetMe>(&user.build()).unwrap(),
    ]);
    let (dispatcher, counter) = dispatcher(Router::new().message(command("start"), count));
    let app = dispatcher
        .webhook(bot, "https://bot.example.com/telegram")
        .register()
        .await
        .unwrap()
        .into_router();
    for text in ["/start", "/start@mybot", "/start@otherbot", "/start@MYBOT"] {
        let body = json!({
            "update_id": 1,
            "message": {"message_id": 1, "date": 1, "chat": {"id": -7, "type": "group"}, "text": text}
        });
        let response = app
            .clone()
            .oneshot(post("/", None, body.to_string()))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{text}");
    }
    assert_eq!(counter.load(Ordering::SeqCst), 3);
    transport.assert_finished();
}

#[tokio::test]
async fn registration_failures_and_invalid_secrets_are_errors() {
    let rejected = MockResponse::json::<SetWebhook>(
        400,
        &json!({"ok": false, "error_code": 400, "description": "Bad Request: bad webhook"}),
    )
    .unwrap();
    let (bot, transport) = bot([rejected, MockResponse::ok::<SetWebhook>(&false).unwrap()]);
    let (dispatcher, _counter) = dispatcher(Router::new().message(any(), count));
    let url = "https://bot.example.com/telegram";
    assert!(matches!(
        dispatcher.webhook(bot.clone(), url).register().await,
        Err(WebhookError::Register { .. })
    ));
    assert!(matches!(
        dispatcher.webhook(bot.clone(), url).register().await,
        Err(WebhookError::NotConfirmed)
    ));
    for secret in ["", "пароль", "with space", &"a".repeat(257)] {
        let error = dispatcher
            .webhook(bot.clone(), url)
            .secret_token(secret)
            .register()
            .await
            .unwrap_err();
        assert!(matches!(error, WebhookError::InvalidSecretToken));
        assert!(!error.to_string().contains(secret) || secret.is_empty());
    }
    transport.assert_finished();
}

#[tokio::test]
async fn an_update_with_the_right_secret_is_dispatched_and_acknowledged() {
    let (bot, _transport) = bot([]);
    let (dispatcher, counter) = dispatcher(Router::new().message(any(), count));
    let app = dispatcher
        .webhook(bot, "https://bot.example.com/telegram")
        .secret_token("s3cret")
        .prepare()
        .unwrap()
        .into_router();
    let response = app
        .clone()
        .oneshot(post("/", Some("s3cret"), update("привет")))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(counter.load(Ordering::SeqCst), 1);
    let nested = axum::Router::new().nest("/telegram", app);
    let response = nested
        .oneshot(post("/telegram", Some("s3cret"), update("ещё")))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(counter.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_missing_or_wrong_secret_is_rejected_before_the_update_is_read() {
    let (bot, _transport) = bot([]);
    let (dispatcher, counter) = dispatcher(Router::new().message(any(), count));
    let app = dispatcher
        .webhook(bot.clone(), "https://bot.example.com/telegram")
        .secret_token("s3cret")
        .prepare()
        .unwrap()
        .into_router();
    for secret in [
        None,
        Some("s3cre"),
        Some("s3cretX"),
        Some("S3CRET"),
        Some(""),
    ] {
        let response = app
            .clone()
            .oneshot(post("/", secret, "not even json"))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{secret:?}");
    }
    assert_eq!(counter.load(Ordering::SeqCst), 0);
    let open = dispatcher
        .webhook(bot, "https://bot.example.com/telegram")
        .prepare()
        .unwrap()
        .into_router();
    for secret in [None, Some("anything")] {
        let response = open
            .clone()
            .oneshot(post("/", secret, update("x")))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }
    assert_eq!(counter.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn malformed_requests_get_precise_statuses_and_never_reach_handlers() {
    let (bot, _transport) = bot([]);
    let (dispatcher, counter) = dispatcher(Router::new().message(any(), count));
    let app = dispatcher
        .webhook(bot, "https://bot.example.com/telegram")
        .body_limit(256)
        .prepare()
        .unwrap()
        .into_router();
    let get = Request::builder()
        .method(Method::GET)
        .uri("/")
        .body(Body::empty())
        .unwrap();
    let cases = [
        (get, StatusCode::METHOD_NOT_ALLOWED),
        (post("/", None, "{not json"), StatusCode::BAD_REQUEST),
        (post("/", None, "[]"), StatusCode::BAD_REQUEST),
        (
            post("/", None, update(&"я".repeat(300))),
            StatusCode::PAYLOAD_TOO_LARGE,
        ),
        (post("/other", None, update("x")), StatusCode::NOT_FOUND),
    ];
    for (request, expected) in cases {
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), expected);
    }
    assert_eq!(counter.load(Ordering::SeqCst), 0);
    let future_update = json!({"update_id": 9, "future_kind": {"x": 1}}).to_string();
    let response = app.oneshot(post("/", None, future_update)).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn unhandled_failures_ask_telegram_to_retry_and_handled_ones_are_acknowledged() {
    let (bot, _transport) = bot([]);
    let router = Router::new().message(any(), fail);
    let (dispatcher, _counter) = dispatcher(router);
    let app = dispatcher
        .webhook(bot.clone(), "https://bot.example.com/telegram")
        .prepare()
        .unwrap()
        .into_router();
    let failed = app
        .clone()
        .oneshot(post("/", None, update("x")))
        .await
        .unwrap();
    assert_eq!(failed.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let observed = Router::new().message(any(), fail).error(any(), count);
    let (observing, counter) = self::dispatcher(observed);
    let recovered = observing
        .webhook(bot, "https://bot.example.com/telegram")
        .prepare()
        .unwrap()
        .into_router()
        .oneshot(post("/", None, update("x")))
        .await
        .unwrap();
    assert_eq!(recovered.status(), StatusCode::OK);
    assert_eq!(counter.load(Ordering::SeqCst), 1);
    let unhandled = json!({
        "update_id": 2,
        "edited_message": {"message_id": 1, "date": 1, "chat": {"id": 7, "type": "private"}}
    })
    .to_string();
    let response = app.oneshot(post("/", None, unhandled)).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn a_dispatcher_that_is_shutting_down_refuses_new_updates() {
    let (bot, _transport) = bot([]);
    let (dispatcher, counter) = dispatcher(Router::new().message(any(), count));
    let app = dispatcher
        .webhook(bot, "https://bot.example.com/telegram")
        .prepare()
        .unwrap()
        .into_router();
    dispatcher.shutdown();
    let response = app.oneshot(post("/", None, update("x"))).await.unwrap();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(counter.load(Ordering::SeqCst), 0);
}

fn from_address(mut request: Request<Body>, address: &str) -> Request<Body> {
    let peer = SocketAddr::new(address.parse().unwrap(), 4_000);
    request.extensions_mut().insert(ConnectInfo(peer));
    request
}

#[tokio::test]
async fn the_ip_filter_admits_only_peers_from_telegram_networks() {
    let (bot, _transport) = bot([]);
    let (dispatcher, counter) = dispatcher(Router::new().message(any(), count));
    let url = "https://bot.example.com/telegram";
    let filtered = dispatcher
        .webhook(bot.clone(), url)
        .telegram_ips_only(true)
        .prepare()
        .unwrap()
        .into_router();
    for address in ["149.154.167.50", "91.108.6.1", "::ffff:91.108.4.9"] {
        let request = from_address(post("/", None, update("x")), address);
        let response = filtered.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{address}");
    }
    for address in ["8.8.8.8", "149.154.176.1", "127.0.0.1", "2001:db8::1"] {
        let request = from_address(post("/", None, update("x")), address);
        let response = filtered.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN, "{address}");
    }
    let unknown_peer = filtered
        .oneshot(post("/", None, update("x")))
        .await
        .unwrap();
    assert_eq!(unknown_peer.status(), StatusCode::FORBIDDEN);
    assert_eq!(counter.load(Ordering::SeqCst), 3);
    let open = dispatcher
        .webhook(bot, url)
        .prepare()
        .unwrap()
        .into_router();
    let request = from_address(post("/", None, update("x")), "8.8.8.8");
    assert_eq!(
        open.oneshot(request).await.unwrap().status(),
        StatusCode::OK
    );
}

#[tokio::test]
async fn background_mode_acknowledges_the_update_before_its_handler_finishes() {
    async fn wait_then_count(gate: Data<Arc<Notify>>, counter: Data<Counter>) -> HandlerResult {
        gate.notified().await;
        counter.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
    let (bot, _transport) = bot([]);
    let gate = Arc::new(Notify::new());
    let router = Router::new()
        .message(any(), wait_then_count)
        .edited_message(any(), fail);
    let (dispatcher, counter) = dispatcher(router);
    let dispatcher = dispatcher.data(Arc::clone(&gate));
    let app = dispatcher
        .webhook(bot, "https://bot.example.com/telegram")
        .background(true)
        .prepare()
        .unwrap()
        .into_router();
    let response = app
        .clone()
        .oneshot(post("/", None, update("x")))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(counter.load(Ordering::SeqCst), 0);
    gate.notify_one();
    for _ in 0..100 {
        if counter.load(Ordering::SeqCst) == 1 {
            break;
        }
        tokio::task::yield_now().await;
    }
    assert_eq!(counter.load(Ordering::SeqCst), 1);
    let failing = json!({
        "update_id": 2,
        "edited_message": {"message_id": 1, "date": 1, "chat": {"id": 7, "type": "private"}}
    })
    .to_string();
    let response = app.oneshot(post("/", None, failing)).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

async fn http_post(address: SocketAddr, path: &str, secret: Option<&str>, body: &str) -> u16 {
    let mut stream = TcpStream::connect(address).await.unwrap();
    let secret = secret
        .map(|secret| format!("{SECRET_HEADER}: {secret}\r\n"))
        .unwrap_or_default();
    let request = format!(
        "POST {path} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\n{secret}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).await.unwrap();
    response.split_whitespace().nth(1).unwrap().parse().unwrap()
}

fn me() -> MockResponse {
    let user =
        serde_json::from_value(json!({"id": 42, "is_bot": true, "first_name": "bot"})).unwrap();
    MockResponse::ok::<GetMe>(&user).unwrap()
}

fn record(order: &Order, label: &'static str) -> std::future::Ready<HandlerResult> {
    order.lock().unwrap().push(label);
    std::future::ready(Ok(()))
}

type Order = Arc<Mutex<Vec<&'static str>>>;

#[tokio::test]
async fn serving_runs_the_lifecycle_answers_on_the_url_path_and_stops_on_shutdown() {
    let (bot, transport) = bot([me(), MockResponse::ok::<SetWebhook>(&true).unwrap()]);
    let order = Order::default();
    let router = Router::new()
        .on_startup(|order: Data<Order>| record(&order, "startup"))
        .on_shutdown(|order: Data<Order>| record(&order, "shutdown"))
        .message(any(), |order: Data<Order>| record(&order, "message"));
    let dispatcher = Arc::new(Dispatcher::new(router).data(Arc::clone(&order)));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let webhook = Webhook::new("https://bot.example.com/hook/path/?from=telegram")
        .secret_token("s3cret")
        .drop_pending_updates(true);
    let serving = tokio::spawn({
        let dispatcher = Arc::clone(&dispatcher);
        async move {
            dispatcher
                .serve_webhook(bot, webhook, listener, std::future::pending())
                .await
        }
    });
    assert_eq!(
        http_post(address, "/hook/path", Some("s3cret"), &update("x")).await,
        200
    );
    assert_eq!(
        http_post(address, "/hook/path", Some("wrong"), &update("x")).await,
        401
    );
    assert_eq!(
        http_post(address, "/", Some("s3cret"), &update("x")).await,
        404
    );
    dispatcher.shutdown();
    serving.await.unwrap().unwrap();
    assert_eq!(*order.lock().unwrap(), ["startup", "message", "shutdown"]);
    let journal = transport.journal();
    journal.expect::<GetMe>();
    assert_eq!(
        serde_json::to_value(journal.expect::<SetWebhook>()).unwrap(),
        json!({
            "url": "https://bot.example.com/hook/path/?from=telegram",
            "secret_token": "s3cret",
            "drop_pending_updates": true,
            "allowed_updates": ["callback_query", "message"]
        })
    );
    transport.assert_finished();
}

#[tokio::test]
async fn the_served_webhook_sees_the_peer_address_and_reports_startup_failures() {
    let (bot, _transport) = bot([me(), MockResponse::ok::<SetWebhook>(&true).unwrap()]);
    let (dispatcher, counter) = dispatcher(Router::new().message(any(), count));
    let dispatcher = Arc::new(dispatcher);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let webhook = Webhook::new("https://bot.example.com").telegram_ips_only(true);
    let serving = tokio::spawn({
        let dispatcher = Arc::clone(&dispatcher);
        async move {
            dispatcher
                .serve_webhook(bot, webhook, listener, std::future::pending())
                .await
        }
    });
    assert_eq!(http_post(address, "/", None, &update("x")).await, 403);
    dispatcher.shutdown();
    serving.await.unwrap().unwrap();
    assert_eq!(counter.load(Ordering::SeqCst), 0);

    let rejected = MockResponse::json::<SetWebhook>(
        400,
        &json!({"ok": false, "error_code": 400, "description": "Bad Request: bad webhook"}),
    )
    .unwrap();
    let (bot, transport) = self::bot([me(), rejected]);
    let (dispatcher, _counter) = self::dispatcher(Router::new().message(any(), count));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let error = dispatcher
        .serve_webhook(
            bot,
            Webhook::new("https://bot.example.com/hook"),
            listener,
            std::future::pending(),
        )
        .await
        .unwrap_err();
    assert!(matches!(error, WebhookError::Register { .. }));
    transport.assert_finished();
    let occupied = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let busy = occupied.local_addr().unwrap().to_string();
    let (bot, _transport) = self::bot([]);
    let (dispatcher, _counter) = self::dispatcher(Router::new().message(any(), count));
    let error = dispatcher
        .run_webhook(
            bot,
            Webhook::new("https://bot.example.com").listen(busy.clone()),
        )
        .await
        .unwrap_err();
    assert!(matches!(error, WebhookError::Bind { ref address, .. } if *address == busy));
}

async fn pong(message: Ctx<Message>, reply: WebhookReply) -> HandlerResult {
    reply.send(message.answer("pong")).await?;
    reply.send(message.answer("second")).await?;
    Ok(())
}

fn sent_message() -> MockResponse {
    MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap()
}

#[tokio::test]
async fn the_first_reply_travels_in_the_http_response_and_later_ones_are_sent_normally() {
    let (bot, transport) = bot([sent_message()]);
    let (dispatcher, _counter) = dispatcher(Router::new().message(any(), pong));
    let app = dispatcher
        .webhook(bot, "https://bot.example.com/telegram")
        .prepare()
        .unwrap()
        .into_router();
    let response = app.oneshot(post("/", None, update("ping"))).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get("content-type").unwrap(),
        "application/json"
    );
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap(),
        json!({"method": "sendMessage", "chat_id": 7, "text": "pong"})
    );
    let sent = serde_json::to_value(transport.journal().expect::<SendMessage>()).unwrap();
    assert_eq!(sent["text"], "second");
    transport.assert_finished();
}

#[tokio::test]
async fn without_a_waiting_http_response_every_reply_is_an_ordinary_request() {
    let (bot, transport) = bot([
        sent_message(),
        sent_message(),
        sent_message(),
        sent_message(),
    ]);
    let (dispatcher, _counter) = dispatcher(Router::new().message(any(), pong));
    let fed: Update = serde_json::from_str(&update("ping")).unwrap();
    assert_eq!(
        dispatcher.feed(bot.clone(), fed).await.unwrap(),
        RouteOutcome::Handled
    );
    let background = dispatcher
        .webhook(bot, "https://bot.example.com/telegram")
        .background(true)
        .prepare()
        .unwrap()
        .into_router();
    let response = background
        .oneshot(post("/", None, update("ping")))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert!(body.is_empty());
    let journal = transport.journal();
    for _ in 0..100 {
        if journal.snapshot().unwrap().len() == 4 {
            break;
        }
        tokio::task::yield_now().await;
    }
    let texts: Vec<Value> = (0..4)
        .map(|_| serde_json::to_value(journal.expect::<SendMessage>()).unwrap()["text"].clone())
        .collect();
    assert_eq!(texts, ["pong", "second", "pong", "second"]);
    transport.assert_finished();
}

#[tokio::test]
async fn a_failed_handler_discards_its_reply_so_the_retried_update_answers_once() {
    async fn reply_then_fail(message: Ctx<Message>, reply: WebhookReply) -> HandlerResult {
        reply.send(message.answer("pong")).await?;
        Err("failed after replying".into())
    }
    let (bot, transport) = bot([]);
    let (dispatcher, _counter) = dispatcher(Router::new().message(any(), reply_then_fail));
    let app = dispatcher
        .webhook(bot, "https://bot.example.com/telegram")
        .prepare()
        .unwrap()
        .into_router();
    let response = app.oneshot(post("/", None, update("ping"))).await.unwrap();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert!(body.is_empty());
    assert_eq!(transport.journal().snapshot().unwrap(), []);
}

fn numbered_bot(
    id: i64,
    responses: impl IntoIterator<Item = MockResponse>,
) -> (Bot, MockTransport) {
    let transport = MockTransport::new(responses);
    let bot = Bot::with_transport(
        format!("{id}:webhook-secret").parse().unwrap(),
        transport.clone(),
    )
    .build();
    (bot, transport)
}

fn numbered_me(id: i64) -> MockResponse {
    let user =
        serde_json::from_value(json!({"id": id, "is_bot": true, "first_name": "bot"})).unwrap();
    MockResponse::ok::<GetMe>(&user).unwrap()
}

fn registered() -> MockResponse {
    MockResponse::ok::<SetWebhook>(&true).unwrap()
}

struct Shop(&'static str);

type Visits = Arc<Mutex<Vec<String>>>;

fn visit(
    event: &'static str,
) -> impl Fn(Bot, Data<Shop>, Data<Visits>) -> std::future::Ready<HandlerResult>
+ Clone
+ Send
+ Sync
+ 'static {
    move |bot, shop, visits| {
        visits
            .lock()
            .unwrap()
            .push(format!("{event} {} {}", bot.id().0, shop.0.0));
        std::future::ready(Ok(()))
    }
}

fn shops(router: Router) -> (Dispatcher, Visits) {
    let visits = Visits::default();
    let dispatcher = Dispatcher::new(router)
        .data(Arc::clone(&visits))
        .bot_data(UserId(42), Shop("books"))
        .bot_data(UserId(43), Shop("games"));
    (dispatcher, visits)
}

fn registered_url(transport: &MockTransport) -> Value {
    serde_json::to_value(transport.journal().expect::<SetWebhook>()).unwrap()["url"].clone()
}

#[tokio::test]
async fn every_bot_of_a_shared_webhook_is_registered_under_its_own_id() {
    let (first, first_transport) = numbered_bot(42, [registered()]);
    let (second, second_transport) = numbered_bot(43, [registered()]);
    let (alone, alone_transport) = numbered_bot(44, [registered()]);
    let (dispatcher, _counter) = dispatcher(Router::new().message(any(), count));
    dispatcher
        .webhooks(
            [first, second],
            "https://bot.example.com/hook/?from=telegram",
        )
        .secret_token("s3cret")
        .register()
        .await
        .unwrap();
    dispatcher
        .webhooks(alone, "https://bot.example.com")
        .register()
        .await
        .unwrap();
    assert_eq!(
        registered_url(&first_transport),
        "https://bot.example.com/hook/42?from=telegram"
    );
    assert_eq!(
        registered_url(&second_transport),
        "https://bot.example.com/hook/43?from=telegram"
    );
    assert_eq!(
        registered_url(&alone_transport),
        "https://bot.example.com/44"
    );
    for transport in [first_transport, second_transport, alone_transport] {
        transport.assert_finished();
    }
}

#[tokio::test]
async fn an_update_reaches_the_bot_named_in_the_path_with_that_bots_data() {
    let (first, _first_transport) = numbered_bot(42, []);
    let (second, _second_transport) = numbered_bot(43, []);
    let (dispatcher, visits) = shops(Router::new().message(any(), visit("message")));
    let app = dispatcher
        .webhooks([first, second], "https://bot.example.com/hook")
        .secret_token("s3cret")
        .prepare()
        .unwrap()
        .into_router();
    for (path, secret, status) in [
        ("/43", "s3cret", StatusCode::OK),
        ("/42", "s3cret", StatusCode::OK),
        ("/44", "s3cret", StatusCode::NOT_FOUND),
        ("/first", "s3cret", StatusCode::NOT_FOUND),
        ("/", "s3cret", StatusCode::NOT_FOUND),
        ("/42/extra", "s3cret", StatusCode::NOT_FOUND),
        ("/44", "wrong", StatusCode::UNAUTHORIZED),
        ("/42", "wrong", StatusCode::UNAUTHORIZED),
    ] {
        let response = app
            .clone()
            .oneshot(post(path, Some(secret), update("x")))
            .await
            .unwrap();
        assert_eq!(response.status(), status, "{path} {secret}");
    }
    assert_eq!(
        *visits.lock().unwrap(),
        ["message 43 games", "message 42 books"]
    );
}

#[tokio::test]
async fn several_bots_are_served_together_and_each_gets_its_own_lifecycle() {
    let (first, first_transport) = numbered_bot(42, [numbered_me(42), registered()]);
    let (second, second_transport) = numbered_bot(43, [numbered_me(43), registered()]);
    let router = Router::new()
        .on_startup(visit("startup"))
        .on_shutdown(visit("shutdown"))
        .message(any(), visit("message"));
    let (dispatcher, visits) = shops(router);
    let dispatcher = Arc::new(dispatcher);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let serving = tokio::spawn({
        let dispatcher = Arc::clone(&dispatcher);
        async move {
            dispatcher
                .serve_webhook(
                    [first, second],
                    Webhook::new("https://bot.example.com/hook"),
                    listener,
                    std::future::pending(),
                )
                .await
        }
    });
    for (path, status) in [
        ("/hook/43", 200),
        ("/hook/42", 200),
        ("/hook/44", 404),
        ("/hook", 404),
    ] {
        assert_eq!(
            http_post(address, path, None, &update("x")).await,
            status,
            "{path}"
        );
    }
    dispatcher.shutdown();
    serving.await.unwrap().unwrap();
    assert_eq!(
        *visits.lock().unwrap(),
        [
            "startup 42 books",
            "startup 43 games",
            "message 43 games",
            "message 42 books",
            "shutdown 42 books",
            "shutdown 43 games",
        ]
    );
    for (transport, url) in [
        (first_transport, "https://bot.example.com/hook/42"),
        (second_transport, "https://bot.example.com/hook/43"),
    ] {
        transport.journal().expect::<GetMe>();
        assert_eq!(registered_url(&transport), url);
        transport.assert_finished();
    }
}

#[tokio::test]
async fn a_single_bot_can_be_served_under_its_id() {
    let (bot, transport) = bot([me(), registered()]);
    let (dispatcher, counter) = dispatcher(Router::new().message(any(), count));
    let dispatcher = Arc::new(dispatcher);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let serving = tokio::spawn({
        let dispatcher = Arc::clone(&dispatcher);
        async move {
            dispatcher
                .serve_webhook(
                    bot,
                    Webhook::new("https://bot.example.com").bot_id_in_path(true),
                    listener,
                    std::future::pending(),
                )
                .await
        }
    });
    assert_eq!(http_post(address, "/42", None, &update("x")).await, 200);
    assert_eq!(http_post(address, "/", None, &update("x")).await, 404);
    dispatcher.shutdown();
    serving.await.unwrap().unwrap();
    assert_eq!(counter.load(Ordering::SeqCst), 1);
    transport.journal().expect::<GetMe>();
    assert_eq!(registered_url(&transport), "https://bot.example.com/42");
    transport.assert_finished();
}

#[tokio::test]
async fn bot_sets_are_validated_before_the_webhook_touches_the_network() {
    let (bot, transport) = bot([]);
    let (dispatcher, _counter) = dispatcher(Router::new().message(any(), count));
    let url = "https://bot.example.com/hook";
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    assert!(matches!(
        dispatcher
            .serve_webhook(
                Vec::<Bot>::new(),
                Webhook::new(url),
                listener,
                std::future::pending()
            )
            .await,
        Err(WebhookError::Dispatcher {
            source: DispatcherError::NoBots
        })
    ));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    assert!(matches!(
        dispatcher
            .serve_webhook(
                [bot.clone(), bot.clone()],
                Webhook::new(url),
                listener,
                std::future::pending()
            )
            .await,
        Err(WebhookError::Dispatcher {
            source: DispatcherError::DuplicateBot { bot_id }
        }) if bot_id == UserId(42)
    ));
    assert!(matches!(
        dispatcher
            .webhooks([bot.clone(), bot], url)
            .register()
            .await,
        Err(WebhookError::Dispatcher {
            source: DispatcherError::DuplicateBot { .. }
        })
    ));
    assert!(matches!(
        dispatcher.webhooks(Vec::<Bot>::new(), url).prepare(),
        Err(WebhookError::Dispatcher {
            source: DispatcherError::NoBots
        })
    ));
    assert_eq!(transport.journal().snapshot().unwrap(), []);
}

type Spare = Mutex<Vec<Bot>>;

async fn manage(
    message: Ctx<Message>,
    bot: Bot,
    bots: Bots,
    spare: Data<Spare>,
    shop: Data<Shop>,
    visits: Data<Visits>,
) -> HandlerResult {
    let text = message.text.clone().unwrap_or_default();
    visits
        .lock()
        .unwrap()
        .push(format!("{text} {} {}", bot.id().0, shop.0.0));
    match text.as_str() {
        "add" => {
            let newcomer = spare.lock().unwrap().pop().unwrap();
            bots.add(newcomer).await?;
        }
        "remove" => assert!(bots.remove(UserId(43)).await?),
        _ => {}
    }
    Ok(())
}

#[tokio::test]
async fn bots_join_and_leave_a_served_webhook() {
    let (manager, _manager_transport) = numbered_bot(42, [numbered_me(42), registered()]);
    let (newcomer, newcomer_transport) = numbered_bot(43, [numbered_me(43), registered()]);
    let (duplicate, duplicate_transport) = numbered_bot(43, []);
    let router = Router::new()
        .on_startup(visit("startup"))
        .on_shutdown(visit("shutdown"))
        .message(any(), manage);
    let (dispatcher, visits) = shops(router);
    let dispatcher = Arc::new(dispatcher.data(Spare::new(vec![duplicate, newcomer])));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let serving = tokio::spawn({
        let dispatcher = Arc::clone(&dispatcher);
        async move {
            let webhook = Webhook::new("https://bot.example.com/hook")
                .bot_id_in_path(true)
                .secret_token("s3cret");
            dispatcher
                .serve_webhook(manager, webhook, listener, std::future::pending())
                .await
        }
    });
    for (path, text, status) in [
        ("/hook/43", "x", 404),
        ("/hook/42", "add", 200),
        ("/hook/43", "x", 200),
        ("/hook/42", "add", 500),
        ("/hook/42", "remove", 200),
        ("/hook/43", "x", 404),
    ] {
        assert_eq!(
            http_post(address, path, Some("s3cret"), &update(text)).await,
            status,
            "{path} {text}"
        );
    }
    dispatcher.shutdown();
    serving.await.unwrap().unwrap();
    assert_eq!(
        *visits.lock().unwrap(),
        [
            "startup 42 books",
            "add 42 books",
            "startup 43 games",
            "x 43 games",
            "add 42 books",
            "remove 42 books",
            "shutdown 43 games",
            "shutdown 42 books",
        ]
    );
    newcomer_transport.journal().expect::<GetMe>();
    assert_eq!(
        serde_json::to_value(newcomer_transport.journal().expect::<SetWebhook>()).unwrap(),
        json!({
            "url": "https://bot.example.com/hook/43",
            "secret_token": "s3cret",
            "drop_pending_updates": false,
            "allowed_updates": ["callback_query", "message"]
        })
    );
    newcomer_transport.assert_finished();
    assert_eq!(duplicate_transport.journal().snapshot().unwrap(), []);
}

#[tokio::test]
async fn a_webhook_without_bot_ids_in_the_path_refuses_membership_changes() {
    async fn grow(bots: Bots, spare: Data<Spare>, counter: Data<Counter>) -> HandlerResult {
        let newcomer = spare.lock().unwrap().pop().unwrap();
        assert!(matches!(
            bots.add(newcomer).await,
            Err(BotsError::Webhook {
                source: WebhookError::BotIdNotInPath
            })
        ));
        assert!(matches!(
            bots.remove(UserId(42)).await,
            Err(BotsError::Webhook {
                source: WebhookError::BotIdNotInPath
            })
        ));
        counter.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
    let (bot, _transport) = bot([me(), registered()]);
    let (newcomer, newcomer_transport) = numbered_bot(43, []);
    let (dispatcher, counter) = dispatcher(Router::new().message(any(), grow));
    let dispatcher = Arc::new(dispatcher.data(Spare::new(vec![newcomer])));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let serving = tokio::spawn({
        let dispatcher = Arc::clone(&dispatcher);
        async move {
            dispatcher
                .serve_webhook(
                    bot,
                    Webhook::new("https://bot.example.com/hook"),
                    listener,
                    std::future::pending(),
                )
                .await
        }
    });
    assert_eq!(http_post(address, "/hook", None, &update("x")).await, 200);
    dispatcher.shutdown();
    serving.await.unwrap().unwrap();
    assert_eq!(counter.load(Ordering::SeqCst), 1);
    assert_eq!(newcomer_transport.journal().snapshot().unwrap(), []);
}

#[tokio::test]
async fn a_startup_handler_adds_bots_before_the_webhook_starts_serving() {
    async fn invite(bots: Bots, spare: Data<Spare>) -> HandlerResult {
        let newcomer = spare.lock().unwrap().pop();
        if let Some(newcomer) = newcomer {
            bots.add(newcomer).await?;
        }
        Ok(())
    }
    let (manager, manager_transport) = numbered_bot(42, [numbered_me(42), registered()]);
    let (newcomer, newcomer_transport) = numbered_bot(43, [numbered_me(43), registered()]);
    let router = Router::new().on_startup(invite).message(any(), count);
    let (dispatcher, counter) = dispatcher(router);
    let dispatcher = Arc::new(dispatcher.data(Spare::new(vec![newcomer])));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let serving = tokio::spawn({
        let dispatcher = Arc::clone(&dispatcher);
        async move {
            dispatcher
                .serve_webhook(
                    manager,
                    Webhook::new("https://bot.example.com/hook").bot_id_in_path(true),
                    listener,
                    std::future::pending(),
                )
                .await
        }
    });
    for path in ["/hook/43", "/hook/42"] {
        assert_eq!(
            http_post(address, path, None, &update("x")).await,
            200,
            "{path}"
        );
    }
    dispatcher.shutdown();
    serving.await.unwrap().unwrap();
    assert_eq!(counter.load(Ordering::SeqCst), 2);
    newcomer_transport.journal().expect::<GetMe>();
    assert_eq!(
        registered_url(&newcomer_transport),
        "https://bot.example.com/hook/43"
    );
    manager_transport.assert_finished();
    newcomer_transport.assert_finished();
}

#[tokio::test]
async fn a_managed_bot_update_brings_the_managed_bot_under_the_same_webhook() {
    async fn adopt(event: Ctx<ManagedBotUpdated>, bot: Bot, bots: Bots) -> HandlerResult {
        let newcomer = bot.managed_bot(event.bot.id).await?;
        bots.remove(newcomer.id()).await?;
        bots.add(newcomer).await?;
        Ok(())
    }
    let token = MockResponse::ok::<GetManagedBotToken>(&"43:managed-secret".to_owned()).unwrap();
    let (manager, transport) = numbered_bot(
        42,
        [
            numbered_me(42),
            registered(),
            token,
            numbered_me(43),
            registered(),
        ],
    );
    let router = Router::new()
        .managed_bot(any(), adopt)
        .message(any(), visit("message"));
    let (dispatcher, visits) = shops(router);
    let dispatcher = Arc::new(dispatcher);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let serving = tokio::spawn({
        let dispatcher = Arc::clone(&dispatcher);
        async move {
            dispatcher
                .serve_webhook(
                    manager,
                    Webhook::new("https://bot.example.com/hook").bot_id_in_path(true),
                    listener,
                    std::future::pending(),
                )
                .await
        }
    });
    let created = json!({
        "update_id": 2,
        "managed_bot": {
            "user": {"id": 7, "is_bot": false, "first_name": "owner"},
            "bot": {"id": 43, "is_bot": true, "first_name": "newcomer", "username": "managed_bot"}
        }
    })
    .to_string();
    assert_eq!(http_post(address, "/hook/42", None, &created).await, 200);
    assert_eq!(
        http_post(address, "/hook/43", None, &update("x")).await,
        200
    );
    dispatcher.shutdown();
    serving.await.unwrap().unwrap();
    assert_eq!(*visits.lock().unwrap(), ["message 43 games"]);
    let journal = transport.journal();
    journal.expect::<GetMe>();
    journal.expect::<SetWebhook>();
    assert_eq!(journal.expect::<GetManagedBotToken>().user_id, UserId(43));
    journal.expect::<GetMe>();
    assert_eq!(
        journal.expect::<SetWebhook>().url,
        "https://bot.example.com/hook/43"
    );
    transport.assert_finished();
}
