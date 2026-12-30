#![cfg(feature = "reqwest")]

mod http_support;

use http_support::error_chain;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use paperplane_client::{
    Bot, Defaults, Error, HttpRequest, ReqwestTransport, Retry, Transport, TransportFuture,
};
use paperplane_types::{ChatId, ParseMode};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const TOKEN: &str = "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw";

fn message() -> Value {
    json!({"message_id":7,"date":1_700_000_000,"chat":{"id":42,"type":"private","first_name":"user"},"text":"hello"})
}

#[tokio::test]
async fn json_flood_wait_retries_the_same_defaulted_payload_and_decodes_a_message() {
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&calls);
    Mock::given(method("POST")).and(path(format!("/bot{TOKEN}/sendMessage")))
        .respond_with(move |_: &wiremock::Request| {
            if seen.fetch_add(1, Ordering::SeqCst) == 0 {
                ResponseTemplate::new(429).set_body_json(json!({"ok":false,"error_code":429,"description":"Too Many Requests: retry after 0","parameters":{"retry_after":0}}))
            } else {
                ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":message()}))
            }
        }).expect(2).mount(&server).await;
    let bot = Bot::builder(TOKEN.parse().unwrap())
        .api_url(server.uri())
        .defaults(
            Defaults::new()
                .parse_mode(ParseMode::Html)
                .protect_content(true)
                .disable_notification(true),
        )
        .build();
    let result = bot
        .send_message(ChatId(42), "hello")
        .disable_notification(false)
        .await
        .unwrap();
    assert_eq!(result.message_id, 7);
    assert_eq!(result.chat.id, ChatId(42));
    assert_eq!(result.text.as_deref(), Some("hello"));
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].body, requests[1].body);
    for request in requests {
        assert_eq!(request.headers["content-type"], "application/json");
        assert_eq!(
            request.body_json::<Value>().unwrap(),
            json!({"chat_id":42,"text":"hello","parse_mode":"HTML","protect_content":true,"disable_notification":false})
        );
    }
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn html_bad_gateway_is_a_decode_error_with_the_original_body_and_no_retry() {
    const HTML: &str = "<html>proxy unavailable</html>";
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!("/bot{TOKEN}/getMe")))
        .respond_with(ResponseTemplate::new(502).set_body_string(HTML))
        .expect(1)
        .mount(&server)
        .await;
    let bot = Bot::builder(TOKEN.parse().unwrap())
        .api_url(server.uri())
        .retry(
            Retry::default()
                .max_attempts(5)
                .initial_backoff(Duration::ZERO),
        )
        .build();
    let error = bot.get_me().await.unwrap_err();
    assert!(
        matches!(&error, Error::Decode { method:"getMe", status:502, body, .. } if body == HTML)
    );
    assert!(std::error::Error::source(&error).is_some());
    let output = format!("{error:?}{}", error_chain(&error));
    assert!(!output.contains(TOKEN));
    assert!(!output.contains(&server.uri()));
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn a_response_that_echoes_the_request_token_keeps_it_out_of_errors_and_sources() {
    let escaped = TOKEN.replace(':', r"\u003a");
    for (status, body) in [
        (
            502,
            format!("<html>upstream /bot{TOKEN}/getMe failed</html>"),
        ),
        (200, json!({"ok":TOKEN,"result":{}}).to_string()),
        (200, format!(r#"{{"ok":"{escaped}","result":{{}}}}"#)),
        (
            400,
            json!({"ok":false,"error_code":400,"description":format!("invalid /bot{TOKEN}/getMe")})
                .to_string(),
        ),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(format!("/bot{TOKEN}/getMe")))
            .respond_with(ResponseTemplate::new(status).set_body_string(body))
            .expect(1)
            .mount(&server)
            .await;
        let bot = Bot::builder(TOKEN.parse().unwrap())
            .api_url(server.uri())
            .retry(Retry::disabled())
            .build();
        let error = bot.get_me().await.unwrap_err();
        let printed = format!("{error:?} {}", error_chain(&error));
        assert!(!printed.contains(TOKEN), "{printed}");
        match &error {
            Error::Decode { body, .. } => assert_eq!(body, "<redacted>"),
            Error::Api { source, .. } => assert_eq!(source.description, "<redacted>"),
            other => panic!("expected a response error, got {other:?}"),
        }
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
}

#[derive(Debug)]
struct CountedTransport {
    inner: ReqwestTransport,
    calls: Arc<AtomicUsize>,
}

impl Transport for CountedTransport {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.inner.send(request)
    }
}

fn counted_bot(address: std::net::SocketAddr, calls: &Arc<AtomicUsize>) -> Bot {
    Bot::with_transport(
        TOKEN.parse().unwrap(),
        CountedTransport {
            inner: ReqwestTransport::default(),
            calls: Arc::clone(calls),
        },
    )
    .api_url(format!("http://{address}"))
    .timeout(Duration::from_secs(2))
    .retry(
        Retry::default()
            .max_attempts(2)
            .initial_backoff(Duration::ZERO),
    )
    .build()
}

async fn read_json_request(connection: &mut TcpStream) -> (String, Value) {
    let headers = http_support::read_headers(connection).await;
    let length = headers
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse::<usize>().unwrap())
        })
        .expect("JSON requests must declare their buffered body length");
    let mut body = vec![0; length];
    connection.read_exact(&mut body).await.unwrap();
    (
        headers.lines().next().unwrap().to_owned(),
        serde_json::from_slice(&body).unwrap(),
    )
}

async fn reply_with_user(connection: &mut TcpStream) {
    let body =
        serde_json::to_vec(&json!({"ok":true,"result":{"id":42,"is_bot":true,"first_name":"bot"}}))
            .unwrap();
    let headers = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    connection.write_all(headers.as_bytes()).await.unwrap();
    connection.write_all(&body).await.unwrap();
}

#[tokio::test]
async fn a_disconnected_get_request_is_retried_through_the_real_reqwest_transport() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let mut requests = Vec::new();
        for attempt in 0..2 {
            let (mut connection, _) = listener.accept().await.unwrap();
            requests.push(read_json_request(&mut connection).await);
            if attempt == 1 {
                reply_with_user(&mut connection).await;
            }
        }
        requests
    });
    let calls = Arc::new(AtomicUsize::new(0));
    let bot = counted_bot(address, &calls);
    let user = tokio::time::timeout(Duration::from_secs(5), async { bot.get_me().await })
        .await
        .expect("a disconnected request must finish within its attempt limit")
        .unwrap();
    assert_eq!(user.id.0, 42);
    assert!(user.is_bot);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    let requests = server.await.unwrap();
    assert_eq!(
        requests,
        [
            (format!("POST /bot{TOKEN}/getMe HTTP/1.1"), json!({})),
            (format!("POST /bot{TOKEN}/getMe HTTP/1.1"), json!({}))
        ]
    );
}

#[tokio::test]
async fn a_disconnected_send_request_keeps_the_network_source_and_is_not_retried() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (mut connection, _) = listener.accept().await.unwrap();
        read_json_request(&mut connection).await
    });
    let calls = Arc::new(AtomicUsize::new(0));
    let bot = counted_bot(address, &calls);
    let error = bot.send_message(ChatId(42), "once").await.unwrap_err();
    assert!(
        matches!(&error, Error::Transport { method:"sendMessage", source } if source.is_retryable())
    );
    assert!(std::error::Error::source(&error).is_some());
    let output = format!("{error:?}{}", error_chain(&error));
    assert!(!output.contains(TOKEN));
    assert!(!output.contains(&format!("http://{address}")));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        server.await.unwrap(),
        (
            format!("POST /bot{TOKEN}/sendMessage HTTP/1.1"),
            json!({"chat_id":42,"text":"once"})
        )
    );
}
