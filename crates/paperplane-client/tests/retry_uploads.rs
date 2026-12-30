use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

use paperplane_client::{
    Bot, HttpBody, HttpRequest, HttpResponse, Method, Multipart, MultipartFile, Retry, Transport,
    TransportError, TransportFuture,
};
use paperplane_types::{InputFile, UploadSource};
use serde::Serialize;
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncReadExt, ReadBuf};

#[derive(Serialize)]
struct Upload {
    #[serde(skip)]
    form: Multipart,
}

impl Method for Upload {
    const NAME: &'static str = "sendUploadTest";
    type Response = Value;

    fn prepare_body(&self) -> Result<HttpBody, serde_json::Error> {
        Ok(HttpBody::Multipart(self.form.clone()))
    }
}

struct Chunked {
    bytes: &'static [u8],
    offset: usize,
    dropped: Arc<AtomicBool>,
}

impl AsyncRead for Chunked {
    fn poll_read(
        mut self: Pin<&mut Self>,
        _: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let count = 7
            .min(buffer.remaining())
            .min(self.bytes.len() - self.offset);
        buffer.put_slice(&self.bytes[self.offset..self.offset + count]);
        self.offset += count;
        Poll::Ready(Ok(()))
    }
}

impl Drop for Chunked {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::SeqCst);
    }
}

#[derive(Debug, Default)]
struct Capture {
    calls: AtomicUsize,
    bytes: Mutex<Vec<Vec<u8>>>,
}

#[derive(Debug)]
struct PartialFlood(Arc<Capture>);

impl Transport for PartialFlood {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        Box::pin(async move {
            let attempt = self.0.calls.fetch_add(1, Ordering::SeqCst);
            let HttpBody::Multipart(form) = request.body else {
                panic!("expected multipart")
            };
            let UploadSource::Reader(reader) = &form.files[0].source else {
                panic!("expected reader")
            };
            let mut reader = reader.take().await.map_err(TransportError::permanent)?;
            let mut bytes = Vec::new();
            if attempt == 0 {
                let mut prefix = [0; 5];
                reader
                    .read_exact(&mut prefix)
                    .await
                    .map_err(TransportError::permanent)?;
                bytes.extend_from_slice(&prefix);
            } else {
                reader
                    .read_to_end(&mut bytes)
                    .await
                    .map_err(TransportError::permanent)?;
            }
            self.0.bytes.lock().unwrap().push(bytes);
            Ok(if attempt == 0 {
                HttpResponse { status:429, body:br#"{"ok":false,"error_code":429,"description":"retry","parameters":{"retry_after":1}}"#.to_vec() }
            } else {
                HttpResponse {
                    status: 200,
                    body: br#"{"ok":true,"result":true}"#.to_vec(),
                }
            })
        })
    }
}

#[tokio::test(start_paused = true)]
async fn a_partial_reader_upload_restarts_from_zero_and_keeps_its_unread_tail() {
    const DATA: &[u8] = b"prefix-and-the-entire-tail-after-a-cancelled-body";

    let dropped = Arc::new(AtomicBool::new(false));
    let file = InputFile::reader(
        "reader.bin",
        Chunked {
            bytes: DATA,
            offset: 0,
            dropped: Arc::clone(&dropped),
        },
    );
    let InputFile::Upload { name, source } = file else {
        panic!("expected upload")
    };
    let method = Upload {
        form: Multipart::new(
            [(String::from("file"), String::from("attach://blob"))],
            [MultipartFile::new("blob", name, source)],
        ),
    };
    let capture = Arc::new(Capture::default());
    let bot = Bot::with_transport(
        "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw".parse().unwrap(),
        PartialFlood(Arc::clone(&capture)),
    )
    .retry(Retry::default().max_attempts(3))
    .build();
    assert_eq!(bot.execute(&method).await.unwrap(), true);
    assert_eq!(
        *capture.bytes.lock().unwrap(),
        [DATA[..5].to_vec(), DATA.to_vec()]
    );
    assert!(dropped.load(Ordering::SeqCst));
}

#[cfg(feature = "reqwest")]
#[tokio::test]
async fn a_complete_http_reader_upload_replays_every_chunk_after_flood_wait() {
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const TOKEN: &str = "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw";
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&calls);
    Mock::given(method("POST"))
        .and(path(format!("/bot{TOKEN}/sendUploadTest")))
        .respond_with(move |_: &wiremock::Request| {
            if seen.fetch_add(1, Ordering::SeqCst) == 0 {
                ResponseTemplate::new(429).set_body_json(serde_json::json!({"ok":false,"error_code":429,"description":"flood","parameters":{"retry_after":0}}))
            } else {
                ResponseTemplate::new(200).set_body_json(serde_json::json!({"ok":true,"result":true}))
            }
        }).expect(2).mount(&server).await;
    let data: Vec<u8> = (0..=255).cycle().take(100_003).collect();
    let source = UploadSource::Reader(paperplane_types::UploadReader::new(io::Cursor::new(
        data.clone(),
    )));
    let payload = Upload {
        form: Multipart::new(
            [(String::from("file"), String::from("attach://blob"))],
            [MultipartFile::new("blob", "reader.bin", source)],
        ),
    };
    let bot = Bot::builder(TOKEN.parse().unwrap())
        .api_url(server.uri())
        .build();
    assert_eq!(bot.execute(&payload).await.unwrap(), true);
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    for request in requests {
        assert!(request.body.windows(data.len()).any(|bytes| bytes == data));
        assert!(
            request
                .body
                .windows(b"attach://blob".len())
                .any(|bytes| bytes == b"attach://blob")
        );
    }
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}
