#![cfg(feature = "record")]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use paperplane_client::{Bot, HttpRequest, HttpResponse, Token, Transport, TransportFuture};
use serde_json::Value;
use xtask::fixtures::record::{anonymize, record};
use xtask::spec::ir::Spec;

const SECRET: &str = "123:test-secret";

#[derive(Debug)]
struct Responses {
    response: HttpResponse,
    requests: Arc<Mutex<Vec<HttpRequest>>>,
}

impl Transport for Responses {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        self.requests.lock().unwrap().push(request);
        let response = self.response.clone();
        Box::pin(async move { Ok(response) })
    }
}

fn bot(body: &Value) -> (Bot, Arc<Mutex<Vec<HttpRequest>>>) {
    let requests = Arc::new(Mutex::new(vec![]));
    let bot = Bot::with_transport(
        Token::parse(SECRET).unwrap(),
        Responses {
            response: HttpResponse {
                status: 200,
                body: serde_json::to_vec(body).unwrap(),
            },
            requests: requests.clone(),
        },
    )
    .build();
    (bot, requests)
}

fn spec() -> Spec {
    xtask::spec::snapshot::load(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap())
        .unwrap()
        .spec
}

fn root(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("target/record-tests")
        .join(format!(
            "{}-{}-{name}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn update(id: i64) -> Value {
    serde_json::json!({
        "update_id":id,
        "message":{
            "message_id":501,
            "date":1_700_000_000,
            "chat":{"id":-1_001_234,"type":"supergroup","title":"PrivateGroup"},
            "from":{"id":9876,"is_bot":false,"first_name":"Alice","username":"alice_private"},
            "text":SECRET,
            "reply_to_message":{
                "message_id":500,"date":1_700_000_000,
                "chat":{"id":-1_001_234,"type":"supergroup","title":"PrivateGroup"},
                "from":{"id":9876,"is_bot":false,"first_name":"Alice","username":"alice_private"}
            }
        }
    })
}

#[test]
fn anonymization_preserves_references_signs_tags_and_future_fields_without_credentials() {
    let mut values = [
        update(71),
        serde_json::json!({
            "update_id":72,"future":{"user_ids":[9876,0],"opaque_id":"private-opaque","name":"PrivateName",
                "url":"https://example.org/bot123%3Atest-secret/path","new_field":true}
        }),
    ];
    anonymize(&mut values, SECRET).unwrap();
    let message = &values[0]["message"];
    assert_eq!(
        message["from"]["id"],
        message["reply_to_message"]["from"]["id"]
    );
    assert_eq!(
        message["chat"]["id"],
        message["reply_to_message"]["chat"]["id"]
    );
    assert!(message["chat"]["id"].as_i64().unwrap() < 0);
    assert!(message["from"]["id"].as_i64().unwrap() > 0);
    assert_eq!(values[1]["future"]["user_ids"][0], message["from"]["id"]);
    assert_eq!(values[1]["future"]["user_ids"][1], 0);
    assert_eq!(values[1]["future"]["new_field"], true);
    assert_eq!(message["chat"]["type"], "supergroup");
    assert_eq!(message["date"], 1_700_000_000);
    let json = serde_json::to_string(&values).unwrap();
    for private in [
        SECRET,
        "123%3Atest-secret",
        "Alice",
        "alice_private",
        "PrivateGroup",
        "PrivateName",
        "private-opaque",
    ] {
        assert!(!json.contains(private), "{private}");
    }
    for value in values {
        serde_json::from_value::<paperplane_types::Update>(value).unwrap();
    }
}

#[tokio::test]
async fn recorder_requests_every_kind_once_and_appends_parseable_anonymous_updates() {
    let root = root("append");
    let output = root.join("fixtures/updates/recorded");
    std::fs::create_dir_all(&output).unwrap();
    let original = r#"{"update_id":1,"owner":true}"#;
    std::fs::write(output.join("update_000001.json"), original).unwrap();
    let (bot, requests) = bot(&serde_json::json!({"ok":true,"result":[update(71),update(70)]}));
    let report = record(&bot, &spec(), &root, Some(60), SECRET)
        .await
        .unwrap();
    assert_eq!(report.files.len(), 2);
    assert_eq!(report.next_offset, Some(72));
    assert_eq!(
        std::fs::read_to_string(output.join("update_000001.json")).unwrap(),
        original
    );
    for (index, path) in report.files.iter().enumerate() {
        let json = std::fs::read_to_string(path).unwrap();
        assert!(!json.contains(SECRET));
        assert!(!json.contains("Alice"));
        let update: paperplane_types::Update = serde_json::from_str(&json).unwrap();
        assert_eq!(update.update_id, i64::try_from(index).unwrap() + 2);
        assert!(matches!(
            update.kind,
            paperplane_types::UpdateKind::Message(_)
        ));
    }
    let requests = requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, "getUpdates");
    let payload: Value = serde_json::from_slice(requests[0].body.as_json().unwrap()).unwrap();
    assert_eq!(payload["offset"], 60);
    assert_eq!(payload["limit"], 100);
    assert_eq!(payload["timeout"], 0);
    assert_eq!(payload["allowed_updates"].as_array().unwrap().len(), 29);
    for kind in ["widget_query", "shared_widget_query"] {
        assert!(
            payload["allowed_updates"]
                .as_array()
                .unwrap()
                .contains(&Value::String(kind.into()))
        );
    }
    assert!(
        payload["allowed_updates"]
            .as_array()
            .unwrap()
            .contains(&Value::String("chat_member".into()))
    );
    assert!(
        payload["allowed_updates"]
            .as_array()
            .unwrap()
            .contains(&Value::String("message_reaction".into()))
    );
}

#[tokio::test]
async fn empty_success_records_no_files_and_preserves_the_requested_offset() {
    let root = root("empty");
    let (bot, requests) = bot(&serde_json::json!({"ok":true,"result":[]}));
    let report = record(&bot, &spec(), &root, Some(8), SECRET).await.unwrap();
    assert_eq!(report.files, Vec::<std::path::PathBuf>::new());
    assert_eq!(report.next_offset, Some(8));
    assert_eq!(requests.lock().unwrap().len(), 1);
    assert!(!root.join("fixtures").exists());
}

#[tokio::test]
async fn malformed_updates_and_api_errors_leave_no_recorded_data() {
    use std::error::Error;

    let root = root("failures");
    for body in [
        serde_json::json!({"ok":true,"result":[{"update_id":7},{"update_id":"wrong"}]}),
        serde_json::json!({"ok":true,"result":[{"update_id":i64::MAX}]}),
        serde_json::json!({"ok":true,"result":[{"update_id":7,"message":{
            "message_id":1,"date":1,"chat":{"id":2,"type":"private"},"text":false
        }}]}),
        serde_json::json!({"ok":false,"error_code":409,"description":"Conflict: webhook is active"}),
    ] {
        let (bot, _) = bot(&body);
        let error = record(&bot, &spec(), &root, None, SECRET)
            .await
            .unwrap_err();
        assert!(!format!("{error:?}").contains(SECRET));
        assert!(!root.join("fixtures").exists());
        if error.to_string().contains("Conflict") {
            assert!(error.source().is_some());
        }
    }
}

#[tokio::test(start_paused = true)]
async fn a_stalled_transport_times_out_without_creating_recorded_files() {
    #[derive(Debug)]
    struct PendingTransport;
    impl Transport for PendingTransport {
        fn send(&self, _: HttpRequest) -> TransportFuture<'_> {
            Box::pin(std::future::pending())
        }
    }
    let bot = Bot::with_transport(Token::parse(SECRET).unwrap(), PendingTransport).build();
    let root = root("timeout");
    let started = tokio::time::Instant::now();
    let error = record(&bot, &spec(), &root, None, SECRET)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("timed out"));
    assert_eq!(started.elapsed(), std::time::Duration::from_secs(30));
    assert!(!root.join("fixtures").exists());
}

#[test]
fn cli_requires_an_explicit_test_token_and_does_not_fall_back_to_bot_token() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["fixtures", "record"])
        .env_remove("PAPERPLANE_TEST_TOKEN")
        .env("BOT_TOKEN", SECRET)
        .output()
        .unwrap();
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("PAPERPLANE_TEST_TOKEN"));
    assert!(!error.contains(SECRET));
}

#[tokio::test]
async fn filesystem_failure_preserves_existing_data_and_exposes_its_source() {
    use std::error::Error;

    let root = root("io");
    let occupied = root.join("occupied");
    std::fs::write(&occupied, "owner data").unwrap();
    let (bot, _) = bot(&serde_json::json!({"ok":true,"result":[update(71)]}));
    let error = record(&bot, &spec(), &occupied, None, SECRET)
        .await
        .unwrap_err();
    assert!(error.source().is_some());
    assert_eq!(std::fs::read_to_string(occupied).unwrap(), "owner data");
}
