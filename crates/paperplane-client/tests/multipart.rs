#![cfg(feature = "reqwest")]

mod http_support;

use http_support::error_chain;

use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};

use paperplane_client::{Bot, Error, HttpBody, Method, Multipart, MultipartFile};
use paperplane_types::{InputFile, UploadSource};
use serde::Serialize;
use serde_json::{Value, json};
use tokio::io::{AsyncRead, AsyncWriteExt, ReadBuf};
use tokio::sync::Notify;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const TOKEN: &str = "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw";

#[derive(Serialize)]
struct ManualUpload {
    #[serde(skip)]
    form: Multipart,
}

impl Method for ManualUpload {
    const NAME: &'static str = "upload";
    type Response = Value;

    fn prepare_body(&self) -> Result<HttpBody, serde_json::Error> {
        Ok(HttpBody::Multipart(self.form.clone()))
    }
}

fn upload(file: InputFile) -> ManualUpload {
    let InputFile::Upload { name, source } = file else {
        panic!("test requires an upload")
    };
    ManualUpload {
        form: Multipart::new(
            [
                (String::from("chat_id"), String::from("42")),
                (String::from("disable_notification"), String::from("false")),
                (String::from("caption"), String::from("hello 👋")),
                (
                    String::from("media"),
                    String::from(r#"[{"type":"photo","media":"attach://file0"}]"#),
                ),
            ],
            [MultipartFile::new("file0", name, source)],
        ),
    }
}

async fn server() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!("/bot{TOKEN}/upload")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":{"sent":true}})),
        )
        .mount(&server)
        .await;
    server
}

fn bot(server: &MockServer) -> Bot {
    Bot::builder(TOKEN.parse().unwrap())
        .api_url(server.uri())
        .build()
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

#[derive(Serialize)]
struct JsonMethod {
    chat_id: i64,
    disable_notification: bool,
}

impl Method for JsonMethod {
    const NAME: &'static str = "upload";
    type Response = Value;
}

#[tokio::test]
async fn methods_without_files_keep_the_json_content_type_and_exact_payload() {
    let server = server().await;
    let payload = JsonMethod {
        chat_id: 42,
        disable_notification: false,
    };
    bot(&server).execute(&payload).await.unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].headers["content-type"], "application/json");
    assert_eq!(
        requests[0].body_json::<Value>().unwrap(),
        json!({"chat_id":42,"disable_notification":false})
    );
}

#[tokio::test]
async fn reqwest_sends_separate_utf8_json_and_binary_form_parts() {
    let server = server().await;
    let data = [0, 1, 255, 128, b'\r', b'\n'];
    let payload = upload(InputFile::bytes("photo.bin", data));
    let response = bot(&server).execute(&payload).await.unwrap();
    assert_eq!(response, json!({"sent":true}));
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert!(
        request.headers["content-type"]
            .to_str()
            .unwrap()
            .starts_with("multipart/form-data; boundary=")
    );
    for part in [
        "name=\"chat_id\"\r\n\r\n42\r\n",
        "name=\"disable_notification\"\r\n\r\nfalse\r\n",
        "name=\"caption\"\r\n\r\nhello 👋\r\n",
        "name=\"media\"\r\n\r\n[{\"type\":\"photo\",\"media\":\"attach://file0\"}]\r\n",
        "name=\"file0\"; filename=\"photo.bin\"",
    ] {
        assert!(contains(&request.body, part.as_bytes()), "{part}");
    }
    assert!(contains(&request.body, &data));
}

#[tokio::test]
async fn disk_files_are_opened_at_send_time_and_streamed_as_binary_parts() {
    let server = server().await;
    let file_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../target/upload-{}-{}.bin",
        std::process::id(),
        server.address().port()
    ));
    let payload = upload(InputFile::path(&file_path));
    let future = bot(&server).execute(&payload);
    let data: Vec<u8> = (0_u8..=255).cycle().take(256 * 1024).collect();
    tokio::fs::write(&file_path, &data).await.unwrap();
    future.await.unwrap();
    tokio::fs::remove_file(file_path).await.unwrap();
    let requests = server.received_requests().await.unwrap();
    assert!(contains(&requests[0].body, &data));
}

#[tokio::test]
async fn async_readers_stream_without_requiring_the_entire_source_up_front() {
    let server = server().await;
    let (mut writer, reader) = tokio::io::duplex(64);
    let payload = upload(InputFile::reader("stream.bin", reader));
    let data = vec![b'x'; 128 * 1024];
    let bot = bot(&server);
    let (response, ()) = tokio::join!(bot.execute(&payload), async {
        writer.write_all(&data).await.unwrap();
        writer.shutdown().await.unwrap();
    });
    response.unwrap();
    assert!(contains(
        &server.received_requests().await.unwrap()[0].body,
        &data
    ));
    let error = bot.execute(&payload).await.unwrap_err();
    assert!(matches!(
        error,
        Error::Transport {
            method: "upload",
            ..
        }
    ));
    assert!(error_chain(&error).contains("already been consumed"));
}

struct PendingReader {
    polled: Arc<Notify>,
    dropped: Arc<AtomicBool>,
}

impl AsyncRead for PendingReader {
    fn poll_read(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
        _: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        self.polled.notify_one();
        Poll::Pending
    }
}

impl Drop for PendingReader {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::SeqCst);
    }
}

struct FailedReader;

#[tokio::test]
async fn a_timed_out_upload_releases_its_pending_reader_and_keeps_the_timeout_source() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let release = Arc::new(Notify::new());
    let finished = Arc::clone(&release);
    let server = tokio::spawn(async move {
        let (mut connection, _) = listener.accept().await.unwrap();
        let headers = http_support::read_headers(&mut connection).await;
        assert!(headers.starts_with(&format!("POST /bot{TOKEN}/upload HTTP/1.1\r\n")));
        finished.notified().await;
        drop(connection);
    });
    let polled = Arc::new(Notify::new());
    let dropped = Arc::new(AtomicBool::new(false));
    let payload = upload(InputFile::reader(
        "pending.bin",
        PendingReader {
            polled: Arc::clone(&polled),
            dropped: Arc::clone(&dropped),
        },
    ));
    let bot = Bot::builder(TOKEN.parse().unwrap())
        .api_url(format!("http://{address}"))
        .timeout(std::time::Duration::from_millis(500))
        .build();
    let error = bot.execute(&payload).await.unwrap_err();
    assert!(matches!(
        error,
        Error::Timeout {
            method: "upload",
            ..
        }
    ));
    tokio::time::timeout(std::time::Duration::ZERO, polled.notified())
        .await
        .unwrap();
    assert!(dropped.load(Ordering::SeqCst));
    assert!(!format!("{error:?}{}", error_chain(&error)).contains(TOKEN));
    release.notify_one();
    server.await.unwrap();
}

impl AsyncRead for FailedReader {
    fn poll_read(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
        _: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Poll::Ready(Err(io::Error::other("reader failed")))
    }
}

#[tokio::test]
async fn reader_errors_preserve_the_original_cause_and_redact_the_request_url() {
    let server = server().await;
    let payload = upload(InputFile::reader("failed.bin", FailedReader));
    let error = bot(&server).execute(&payload).await.unwrap_err();
    assert_eq!(error.method(), "upload");
    assert!(error_chain(&error).contains("reader failed"));
    assert!(!format!("{error:?}{}", error_chain(&error)).contains(TOKEN));
}

#[tokio::test]
async fn discarded_and_cancelled_uploads_do_not_leave_readers_or_tasks_running() {
    let server = server().await;
    let polled = Arc::new(Notify::new());
    let dropped = Arc::new(AtomicBool::new(false));
    let payload = upload(InputFile::reader(
        "pending.bin",
        PendingReader {
            polled: Arc::clone(&polled),
            dropped: Arc::clone(&dropped),
        },
    ));
    let bot = bot(&server);
    drop(bot.execute(&payload));
    assert!(!dropped.load(Ordering::SeqCst));
    let task = tokio::spawn(bot.execute(&payload));
    tokio::time::timeout(std::time::Duration::from_secs(5), polled.notified())
        .await
        .unwrap();
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    assert!(dropped.load(Ordering::SeqCst));
}

#[tokio::test]
async fn missing_files_are_transport_errors_with_the_original_io_source_and_no_token() {
    let server = server().await;
    let payload = upload(InputFile::path(format!(
        "paperplane-missing-{}.bin",
        server.address().port()
    )));
    let error = bot(&server).execute(&payload).await.unwrap_err();
    assert_eq!(error.method(), "upload");
    let Error::Transport { source, .. } = error else {
        panic!("expected a transport error")
    };
    assert_eq!(
        std::error::Error::source(&source)
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::NotFound
    );
    assert!(!format!("{source:?}{source}").contains(TOKEN));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[test]
fn multipart_is_transport_independent_and_keeps_upload_bytes_out_of_request_debug() {
    let payload = upload(InputFile::bytes(
        "photo.bin",
        b"secret upload content".to_vec(),
    ));
    assert!(matches!(
        payload.form.files[0].source,
        UploadSource::Bytes(_)
    ));
    let body = payload.prepare_body().unwrap();
    assert!(body.as_json().is_none());
    let request = paperplane_client::HttpRequest {
        method: "upload",
        url: format!("https://example.org/bot{TOKEN}/upload"),
        body,
    };
    let debug = format!("{request:?}");
    assert!(!debug.contains("secret upload content"));
    assert!(!debug.contains(TOKEN));
    assert_eq!(
        HttpBody::Json(vec![1, 2, 3]).as_json(),
        Some([1, 2, 3].as_slice())
    );
}

#[tokio::test]
async fn generated_media_groups_send_shared_readers_as_one_part_and_decode_messages() {
    use paperplane_types::{ChatId, InputMediaPhoto};

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!("/bot{TOKEN}/sendMediaGroup")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "ok":true,
            "result":[
                {"message_id":1,"date":1,"chat":{"id":42,"type":"private"}},
                {"message_id":2,"date":1,"chat":{"id":42,"type":"private"}}
            ]
        })))
        .mount(&server)
        .await;
    let reader = InputFile::reader("shared.bin", &b"one shot shared"[..]);
    let messages = bot(&server)
        .send_media_group(
            ChatId(42),
            [
                InputMediaPhoto::new(reader.clone()),
                InputMediaPhoto::new(reader),
            ],
        )
        .await
        .unwrap();
    assert_eq!(
        messages
            .iter()
            .map(|message| message.message_id)
            .collect::<Vec<_>>(),
        [1, 2]
    );
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    let content_type = requests[0].headers["content-type"].to_str().unwrap();
    let boundary = content_type.split_once("boundary=").unwrap().1;
    let body = String::from_utf8(requests[0].body.clone()).unwrap();
    let media_part = body
        .split(&format!("--{boundary}"))
        .find(|part| part.contains("name=\"media\""))
        .unwrap();
    let media: Value = serde_json::from_str(
        media_part
            .split_once("\r\n\r\n")
            .unwrap()
            .1
            .trim_end_matches("\r\n"),
    )
    .unwrap();
    assert_eq!(media[0]["media"], media[1]["media"]);
    let part = media[0]["media"]
        .as_str()
        .unwrap()
        .strip_prefix("attach://")
        .unwrap();
    assert!(body.contains(&format!("name=\"{part}\"; filename=\"shared.bin\"")));
    assert_eq!(body.matches("filename=\"shared.bin\"").count(), 1);
    assert!(body.contains("one shot shared"));
}
