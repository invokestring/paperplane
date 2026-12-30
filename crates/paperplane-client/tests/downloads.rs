mod http_support;

use http_support::error_chain;

use std::io;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

use paperplane_client::{
    Bot, DownloadFuture, DownloadRequest, Error, HttpRequest, HttpResponse, Transport,
    TransportError, TransportFuture,
};
use paperplane_types::File;
use serde_json::json;
use tokio::io::{AsyncWrite, AsyncWriteExt};
use tokio::sync::Notify;

const TOKEN: &str = "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw";

fn file(path: Option<&str>) -> File {
    serde_json::from_value(
        json!({"file_id":"file-id","file_unique_id":"unique-id","file_path":path}),
    )
    .unwrap()
}

#[derive(Debug, Default)]
struct State {
    urls: Mutex<Vec<String>>,
    requests: Mutex<Vec<HttpRequest>>,
    fail: bool,
    pending: bool,
    api_failure: bool,
    wrote: Notify,
}

#[derive(Debug)]
struct DownloadTransport(Arc<State>);

impl Transport for DownloadTransport {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        self.0.requests.lock().unwrap().push(request);
        let failed = self.0.api_failure;
        Box::pin(async move {
            Ok(HttpResponse {
                status: if failed { 400 } else { 200 },
                body: serde_json::to_vec(&if failed {
                    json!({"ok":false,"error_code":400,"description":"Bad Request: invalid file"})
                } else {
                    json!({"ok":true,"result":file(Some("documents/blob.bin"))})
                })
                .unwrap(),
            })
        })
    }

    fn download<'a>(
        &'a self,
        request: DownloadRequest,
        writer: &'a mut (dyn AsyncWrite + Unpin + Send),
    ) -> DownloadFuture<'a> {
        self.0.urls.lock().unwrap().push(request.url);
        Box::pin(async move {
            writer
                .write_all(b"first-")
                .await
                .map_err(TransportError::permanent)?;
            self.0.wrote.notify_one();
            if self.0.pending {
                return std::future::pending().await;
            }
            if self.0.fail {
                return Err(TransportError::new(io::Error::other(
                    "download failed after prefix",
                )));
            }
            writer
                .write_all(b"second")
                .await
                .map_err(TransportError::permanent)
        })
    }
}

fn bot(state: &Arc<State>) -> Bot {
    Bot::with_transport(TOKEN.parse().unwrap(), DownloadTransport(Arc::clone(state)))
        .api_url("https://example.org/prefix/")
        .build()
}

#[tokio::test]
async fn downloads_use_the_configured_transport_and_encode_file_path_segments() {
    let state = Arc::new(State::default());
    let mut writer = Vec::new();
    bot(&state)
        .download(&file(Some("documents/a b#?.bin")), &mut writer)
        .await
        .unwrap();
    assert_eq!(writer, b"first-second");
    assert_eq!(
        *state.urls.lock().unwrap(),
        [format!(
            "https://example.org/prefix/file/bot{TOKEN}/documents/a%20b%23%3F.bin"
        )]
    );
    assert!(state.requests.lock().unwrap().is_empty());
}

#[tokio::test]
async fn invalid_or_missing_file_paths_fail_without_touching_the_writer_or_transport() {
    for path in [None, Some(""), Some("."), Some("documents/../secret.bin")] {
        let state = Arc::new(State::default());
        let mut writer = b"existing".to_vec();
        let error = bot(&state)
            .download(&file(path), &mut writer)
            .await
            .unwrap_err();
        assert_eq!(error.method(), "download");
        assert_eq!(writer, b"existing");
        assert!(state.urls.lock().unwrap().is_empty());
        assert!(!format!("{error:?}{}", error_chain(&error)).contains(TOKEN));
    }
}

#[tokio::test]
async fn absolute_local_api_paths_are_read_from_disk_without_network_access() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("local file.bin");
    let bytes: Vec<u8> = (0..=255).cycle().take(200_003).collect();
    tokio::fs::write(&path, &bytes).await.unwrap();
    let state = Arc::new(State::default());
    let bot = Bot::with_transport(
        TOKEN.parse().unwrap(),
        DownloadTransport(Arc::clone(&state)),
    )
    .api_url("invalid URL")
    .build();
    let mut writer = Vec::new();
    bot.download(&file(Some(path.to_str().unwrap())), &mut writer)
        .await
        .unwrap();
    assert_eq!(writer, bytes);
    assert!(state.urls.lock().unwrap().is_empty());
    assert!(state.requests.lock().unwrap().is_empty());
}

#[tokio::test]
async fn an_absolute_path_is_read_from_disk_only_for_a_local_bot_api_server() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("local secret.bin");
    tokio::fs::write(&path, b"local secret").await.unwrap();
    let absolute = file(Some(path.to_str().unwrap()));
    let state = Arc::new(State::default());
    let transport = || DownloadTransport(Arc::clone(&state));

    let production = Bot::with_transport(TOKEN.parse().unwrap(), transport()).build();
    let mut writer = Vec::new();
    let error = production
        .download(&absolute, &mut writer)
        .await
        .unwrap_err();
    assert_eq!(error.method(), "download");
    assert_eq!(writer, Vec::<u8>::new());

    let local = Bot::with_transport(TOKEN.parse().unwrap(), transport())
        .api_url("http://127.0.0.1:8081")
        .build();
    local.download(&absolute, &mut writer).await.unwrap();
    assert_eq!(writer, b"local secret");

    assert!(state.urls.lock().unwrap().is_empty());
    assert!(state.requests.lock().unwrap().is_empty());
}

#[tokio::test]
async fn successful_path_downloads_atomically_replace_the_destination_and_leave_no_staging_file() {
    let directory = tempfile::tempdir().unwrap();
    let destination = directory.path().join("download.bin");
    tokio::fs::write(&destination, b"old content")
        .await
        .unwrap();
    let state = Arc::new(State::default());
    bot(&state)
        .download_to_path(&file(Some("documents/blob.bin")), &destination)
        .await
        .unwrap();
    assert_eq!(
        tokio::fs::read(&destination).await.unwrap(),
        b"first-second"
    );
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[tokio::test]
async fn a_failed_path_download_preserves_the_previous_file_and_removes_staging() {
    let directory = tempfile::tempdir().unwrap();
    let destination = directory.path().join("download.bin");
    tokio::fs::write(&destination, b"old content")
        .await
        .unwrap();
    let state = Arc::new(State {
        fail: true,
        ..State::default()
    });
    let error = bot(&state)
        .download_to_path(&file(Some("documents/blob.bin")), &destination)
        .await
        .unwrap_err();
    assert!(error_chain(&error).contains("download failed after prefix"));
    assert_eq!(tokio::fs::read(&destination).await.unwrap(), b"old content");
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
    assert_eq!(state.urls.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn cancellation_preserves_the_previous_file_and_removes_staging() {
    let directory = tempfile::tempdir().unwrap();
    let destination = directory.path().join("download.bin");
    tokio::fs::write(&destination, b"old content")
        .await
        .unwrap();
    let state = Arc::new(State {
        pending: true,
        ..State::default()
    });
    let task = tokio::spawn({
        let bot = bot(&state);
        let destination = destination.clone();
        async move {
            bot.download_to_path(&file(Some("documents/blob.bin")), destination)
                .await
        }
    });
    state.wrote.notified().await;
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    assert_eq!(tokio::fs::read(&destination).await.unwrap(), b"old content");
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[tokio::test]
async fn downloading_by_file_id_fetches_metadata_then_streams_the_file_to_the_path() {
    let directory = tempfile::tempdir().unwrap();
    let destination = directory.path().join("download.bin");
    let state = Arc::new(State::default());
    bot(&state)
        .download_by_id("file-id", &destination)
        .await
        .unwrap();
    assert_eq!(
        tokio::fs::read(&destination).await.unwrap(),
        b"first-second"
    );
    let requests = state.requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, "getFile");
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(requests[0].body.as_json().unwrap()).unwrap(),
        json!({"file_id":"file-id"})
    );
    assert_eq!(
        *state.urls.lock().unwrap(),
        [format!(
            "https://example.org/prefix/file/bot{TOKEN}/documents/blob.bin"
        )]
    );
}

struct FailedWriter {
    bytes: Vec<u8>,
    fail_write: bool,
}

impl AsyncWrite for FailedWriter {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        if self.fail_write {
            Poll::Ready(Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "destination failed",
            )))
        } else {
            Pin::new(&mut self.bytes).poll_write(context, bytes)
        }
    }

    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "flush failed",
        )))
    }

    fn poll_shutdown(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.poll_flush(context)
    }
}

#[tokio::test]
async fn destination_write_errors_keep_the_original_cause_without_retrying() {
    let state = Arc::new(State::default());
    let error = bot(&state)
        .download(
            &file(Some("documents/blob.bin")),
            FailedWriter {
                bytes: Vec::new(),
                fail_write: true,
            },
        )
        .await
        .unwrap_err();
    assert!(error_chain(&error).contains("destination failed"));
    assert_eq!(state.urls.lock().unwrap().len(), 1);
    assert!(!format!("{error:?}{}", error_chain(&error)).contains(TOKEN));
}

#[test]
fn download_request_debug_redacts_the_token_and_url() {
    let request = DownloadRequest::new(format!("https://example.org/file/bot{TOKEN}/file.bin"));
    let output = format!("{request:?}");
    assert!(!output.contains(TOKEN));
    assert!(!output.contains("https://"));
}

#[tokio::test]
async fn a_flush_failure_is_returned_after_all_bytes_have_been_written() {
    let state = Arc::new(State::default());
    let mut writer = FailedWriter {
        bytes: Vec::new(),
        fail_write: false,
    };
    let error = bot(&state)
        .download(&file(Some("documents/blob.bin")), &mut writer)
        .await
        .unwrap_err();
    assert_eq!(writer.bytes, b"first-second");
    assert!(error_chain(&error).contains("flush failed"));
    assert_eq!(state.urls.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn a_get_file_api_error_leaves_the_destination_untouched() {
    let directory = tempfile::tempdir().unwrap();
    let destination = directory.path().join("download.bin");
    tokio::fs::write(&destination, b"old content")
        .await
        .unwrap();
    let state = Arc::new(State {
        api_failure: true,
        ..State::default()
    });
    let error = bot(&state)
        .download_by_id("file-id", &destination)
        .await
        .unwrap_err();
    assert_eq!(error.method(), "getFile");
    assert_eq!(error.as_api().unwrap().code, 400);
    assert!(state.urls.lock().unwrap().is_empty());
    assert_eq!(tokio::fs::read(&destination).await.unwrap(), b"old content");
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[tokio::test]
async fn invalid_destination_directories_fail_before_starting_the_download() {
    let directory = tempfile::tempdir().unwrap();
    let state = Arc::new(State::default());
    let destination = directory.path().join("missing").join("download.bin");
    assert!(
        bot(&state)
            .download_to_path(&file(Some("documents/blob.bin")), destination)
            .await
            .is_err()
    );
    assert!(state.urls.lock().unwrap().is_empty());
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 0);
}

#[derive(Debug)]
struct MethodOnlyTransport;

impl Transport for MethodOnlyTransport {
    fn send(&self, _: HttpRequest) -> TransportFuture<'_> {
        panic!("download must not call the method transport")
    }
}

#[tokio::test]
async fn existing_method_only_transports_report_unsupported_downloads_explicitly() {
    let bot = Bot::with_transport(TOKEN.parse().unwrap(), MethodOnlyTransport).build();
    let mut writer = Vec::new();
    let error = bot
        .download(&file(Some("documents/blob.bin")), &mut writer)
        .await
        .unwrap_err();
    assert!(error_chain(&error).contains("transport does not support file downloads"));
    assert_eq!(writer, Vec::<u8>::new());
}

#[tokio::test]
async fn local_source_errors_keep_the_original_io_error() {
    let directory = tempfile::tempdir().unwrap();
    let missing = directory.path().join("missing.bin");
    let state = Arc::new(State::default());
    let mut writer = Vec::new();
    let error = bot(&state)
        .download(&file(Some(missing.to_str().unwrap())), &mut writer)
        .await
        .unwrap_err();
    let Error::Transport { source, .. } = error else {
        panic!("expected download I/O error")
    };
    assert_eq!(
        std::error::Error::source(&source)
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::NotFound
    );
    assert!(state.urls.lock().unwrap().is_empty());
    assert_eq!(writer, Vec::<u8>::new());
}

#[tokio::test]
async fn local_download_to_the_same_path_reads_the_source_before_replacing_it() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("local.bin");
    tokio::fs::write(&source, b"original bytes").await.unwrap();
    let state = Arc::new(State::default());
    bot(&state)
        .download_to_path(&file(Some(source.to_str().unwrap())), &source)
        .await
        .unwrap();
    assert_eq!(tokio::fs::read(&source).await.unwrap(), b"original bytes");
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[tokio::test]
async fn invalid_api_urls_are_reported_without_exposing_the_token() {
    for api_url in [format!("data:opaque-{TOKEN}"), String::from("not a URL")] {
        let state = Arc::new(State::default());
        let bot = Bot::with_transport(
            TOKEN.parse().unwrap(),
            DownloadTransport(Arc::clone(&state)),
        )
        .api_url(api_url)
        .build();
        let error = bot
            .download(&file(Some("documents/blob.bin")), Vec::new())
            .await
            .unwrap_err();
        assert!(state.urls.lock().unwrap().is_empty());
        assert!(!format!("{error:?}{}", error_chain(&error)).contains(TOKEN));
    }
}

#[cfg(feature = "reqwest")]
mod http {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    struct ObservedWriter {
        bytes: Vec<u8>,
        wrote: Arc<Notify>,
    }

    impl AsyncWrite for ObservedWriter {
        fn poll_write(
            mut self: Pin<&mut Self>,
            context: &mut Context<'_>,
            bytes: &[u8],
        ) -> Poll<io::Result<usize>> {
            let result = Pin::new(&mut self.bytes).poll_write(context, bytes);
            if matches!(result, Poll::Ready(Ok(count)) if count > 0) {
                self.wrote.notify_one();
            }
            result
        }

        fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
            Pin::new(&mut self.bytes).poll_flush(context)
        }

        fn poll_shutdown(
            mut self: Pin<&mut Self>,
            context: &mut Context<'_>,
        ) -> Poll<io::Result<()>> {
            Pin::new(&mut self.bytes).poll_shutdown(context)
        }
    }

    #[tokio::test]
    async fn http_bytes_reach_the_writer_before_the_server_finishes_the_body() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let wrote = Arc::new(Notify::new());
        let received = Arc::clone(&wrote);
        let server = tokio::spawn(async move {
            let (mut connection, _) = listener.accept().await.unwrap();
            let request = http_support::read_headers(&mut connection).await;
            assert!(request.starts_with(&format!(
                "GET /file/bot{TOKEN}/documents/blob.bin HTTP/1.1\r\n"
            )));
            connection
                .write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 12\r\nConnection: close\r\n\r\nfirst-",
                )
                .await
                .unwrap();
            received.notified().await;
            connection.write_all(b"second").await.unwrap();
        });
        let bot = Bot::builder(TOKEN.parse().unwrap())
            .api_url(format!("http://{address}"))
            .build();
        let mut writer = ObservedWriter {
            bytes: Vec::new(),
            wrote,
        };
        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            bot.download(&file(Some("documents/blob.bin")), &mut writer),
        )
        .await
        .expect("download must write the prefix before waiting for the remainder")
        .unwrap();
        server.await.unwrap();
        assert_eq!(writer.bytes, b"first-second");
    }

    #[tokio::test]
    async fn reqwest_downloads_binary_data_with_get_and_the_exact_file_endpoint() {
        let server = MockServer::start().await;
        let data: Vec<u8> = (0..=255).cycle().take(100_003).collect();
        Mock::given(method("GET"))
            .and(path(format!("/file/bot{TOKEN}/documents/blob.bin")))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(data.clone()))
            .expect(1)
            .mount(&server)
            .await;
        let bot = Bot::builder(TOKEN.parse().unwrap())
            .api_url(server.uri())
            .build();
        let mut writer = Vec::new();
        bot.download(&file(Some("documents/blob.bin")), &mut writer)
            .await
            .unwrap();
        assert_eq!(writer, data);
    }

    #[tokio::test]
    async fn failed_http_statuses_preserve_the_writer_and_redact_token_from_every_error() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(404).set_body_string("missing file"))
            .expect(1)
            .mount(&server)
            .await;
        let bot = Bot::builder(TOKEN.parse().unwrap())
            .api_url(server.uri())
            .build();
        let mut writer = b"existing".to_vec();
        let error = bot
            .download(&file(Some("documents/blob.bin")), &mut writer)
            .await
            .unwrap_err();
        assert_eq!(writer, b"existing");
        let display = format!("{error:?}{}", error_chain(&error));
        assert!(!display.contains(TOKEN));
        assert!(!display.contains(&server.uri()));
        assert!(display.contains("404"));
    }
}
