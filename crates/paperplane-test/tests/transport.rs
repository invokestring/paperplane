use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::task::{Context, Poll};
use std::time::Duration;

use paperplane_client::{
    Bot, Defaults, Error, GetFile, GetMe, HttpBody, HttpResponse, Method, Retry, SendDocument,
    SendMediaGroup, SendMediaGroupMedia, SendMessage, SendPhoto, TransportError,
};
use paperplane_test::{
    Journal, JournalError, MockError, MockResponse, MockTransport, RecordedRequest,
};
use paperplane_types::{
    ChatId, File, InputFile, InputMediaPhoto, Message, ParseMode, Recipient, UploadSource, User,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::io::{AsyncRead, ReadBuf};

const TOKEN: &str = "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw";

fn user() -> User {
    serde_json::from_value(json!({"id":42,"is_bot":true,"first_name":"bot"})).unwrap()
}

fn message(text: &str) -> Message {
    serde_json::from_value(json!({"message_id":7,"date":1_700_000_000,"chat":{"id":42,"type":"private","first_name":"user"},"text":text})).unwrap()
}

fn bot(responses: Vec<MockResponse>, defaults: Defaults) -> (Bot, MockTransport, Journal) {
    let transport = MockTransport::new(responses);
    let journal = transport.journal();
    let bot = Bot::with_transport(TOKEN.parse().unwrap(), transport.clone())
        .defaults(defaults)
        .retry(
            Retry::default()
                .max_attempts(2)
                .initial_backoff(Duration::ZERO),
        )
        .build();
    (bot, transport, journal)
}

#[tokio::test]
async fn a_script_drives_real_bot_calls_and_the_journal_decodes_payloads_in_order() {
    let (bot, transport, journal) = bot(
        vec![
            MockResponse::ok::<GetMe>(&user()).unwrap(),
            MockResponse::ok::<SendMessage>(&message("hello")).unwrap(),
        ],
        Defaults::new()
            .parse_mode(ParseMode::Html)
            .protect_content(true),
    );
    assert_eq!(bot.get_me().await.unwrap(), user());
    assert_eq!(
        bot.send_message(ChatId(42), "hello")
            .disable_notification(false)
            .await
            .unwrap()
            .message_id,
        7
    );
    journal.expect::<GetMe>();
    let sent = journal.expect::<SendMessage>();
    assert_eq!(sent.chat_id, Some(Recipient::Id(ChatId(42))));
    assert_eq!(sent.text, "hello");
    assert_eq!(sent.parse_mode, Some(ParseMode::Html));
    assert_eq!(sent.protect_content, Some(true));
    assert_eq!(sent.disable_notification, Some(false));
    assert_eq!(journal.remaining_requests().unwrap(), 0);
    assert_eq!(journal.snapshot().unwrap().len(), 2);
    transport.assert_finished();
}

#[tokio::test(start_paused = true)]
async fn scripted_flood_waits_exercise_client_retries_with_identical_prepared_bodies() {
    let (bot, transport, journal) = bot(vec![
        MockResponse::json::<SendMessage>(429, &json!({"ok":false,"error_code":429,"description":"flood","parameters":{"retry_after":3}})).unwrap(),
        MockResponse::ok::<SendMessage>(&message("hello")).unwrap(),
    ], Defaults::new().disable_notification(true));
    let start = tokio::time::Instant::now();
    bot.send_message(ChatId(42), "hello").await.unwrap();
    assert_eq!(
        tokio::time::Instant::now().duration_since(start),
        Duration::from_secs(3)
    );
    let first = journal.expect::<SendMessage>();
    let second = journal.expect::<SendMessage>();
    assert_eq!(first, second);
    assert_eq!(first.disable_notification, Some(true));
    transport.assert_finished();
}

#[tokio::test]
async fn scripted_network_errors_keep_their_source_and_follow_method_idempotency() {
    let (reader, reads, read_journal) = bot(
        vec![
            MockResponse::failure::<GetMe>(TransportError::new(io::Error::new(
                io::ErrorKind::ConnectionReset,
                "read connection reset",
            ))),
            MockResponse::ok::<GetMe>(&user()).unwrap(),
        ],
        Defaults::new(),
    );
    assert_eq!(reader.get_me().await.unwrap().id.0, 42);
    assert_eq!(read_journal.snapshot().unwrap().len(), 2);
    reads.assert_finished();
    let (writer, scenario, write_journal) = bot(
        vec![MockResponse::failure::<SendMessage>(TransportError::new(
            io::Error::new(io::ErrorKind::ConnectionReset, "write connection reset"),
        ))],
        Defaults::new(),
    );
    let error = writer.send_message(ChatId(42), "once").await.unwrap_err();
    let Error::Transport { source, .. } = error else {
        panic!("expected the scripted transport error")
    };
    assert_eq!(
        std::error::Error::source(&source).unwrap().to_string(),
        "write connection reset"
    );
    assert_eq!(write_journal.snapshot().unwrap().len(), 1);
    scenario.assert_finished();
}

#[tokio::test]
async fn an_exhausted_script_is_a_permanent_error_and_still_records_the_attempt() {
    let (bot, transport, journal) = bot(vec![], Defaults::new());
    let error = bot.get_me().await.unwrap_err();
    let Error::Transport { source, .. } = error else {
        panic!("expected script exhaustion")
    };
    assert!(!source.is_retryable());
    assert!(matches!(
        std::error::Error::source(&source)
            .unwrap()
            .downcast_ref::<MockError>(),
        Some(MockError::Exhausted {
            method: "getMe",
            ..
        })
    ));
    assert_eq!(journal.snapshot().unwrap().len(), 1);
    transport.assert_finished();
}

#[tokio::test]
async fn a_script_method_mismatch_does_not_consume_the_expected_response() {
    let (bot, transport, journal) = bot(
        vec![MockResponse::ok::<SendMessage>(&message("hello")).unwrap()],
        Defaults::new(),
    );
    let error = bot.get_me().await.unwrap_err();
    let Error::Transport { source, .. } = error else {
        panic!("expected script method mismatch")
    };
    assert!(matches!(
        std::error::Error::source(&source)
            .unwrap()
            .downcast_ref::<MockError>(),
        Some(MockError::UnexpectedMethod {
            expected: "sendMessage",
            actual: "getMe",
            ..
        })
    ));
    assert_eq!(transport.remaining_responses().unwrap(), 1);
    journal.expect::<GetMe>();
    bot.send_message(ChatId(42), "hello").await.unwrap();
    journal.expect::<SendMessage>();
    transport.assert_finished();
}

#[tokio::test]
async fn typed_journal_mismatches_and_exhaustion_are_fallible_without_advancing_the_cursor() {
    let (bot, transport, journal) = bot(
        vec![MockResponse::ok::<SendMessage>(&message("hello")).unwrap()],
        Defaults::new(),
    );
    bot.send_message(ChatId(42), "hello").await.unwrap();
    assert!(matches!(
        journal.try_expect::<GetMe>(),
        Err(JournalError::UnexpectedMethod {
            expected: "getMe",
            actual: "sendMessage",
            ..
        })
    ));
    assert_eq!(journal.expect::<SendMessage>().text, "hello");
    assert!(matches!(
        journal.try_expect::<SendMessage>(),
        Err(JournalError::Exhausted {
            expected: "sendMessage",
            ..
        })
    ));
    transport.assert_finished();
}

#[derive(Debug, Serialize, Deserialize)]
struct PartialMessage {
    chat_id: ChatId,
}

impl Method for PartialMessage {
    const NAME: &'static str = "sendMessage";
    type Response = Value;
}

#[tokio::test]
async fn typed_decode_errors_preserve_the_source_and_leave_the_record_available() {
    let (bot, _, journal) = bot(
        vec![MockResponse::json::<PartialMessage>(200, &json!({"ok":true,"result":true})).unwrap()],
        Defaults::new(),
    );
    bot.execute(&PartialMessage {
        chat_id: ChatId(42),
    })
    .await
    .unwrap();
    let error = journal.try_expect::<SendMessage>().unwrap_err();
    assert!(matches!(
        &error,
        JournalError::Decode {
            method: "sendMessage",
            ..
        }
    ));
    assert!(std::error::Error::source(&error).is_some());
    assert_eq!(journal.expect::<PartialMessage>().chat_id, ChatId(42));
}

#[tokio::test]
async fn multipart_journals_preserve_json_looking_strings_false_and_file_metadata() {
    for caption in ["123", "true", "null", "\"quoted\""] {
        let (bot, transport, journal) = bot(
            vec![MockResponse::ok::<SendPhoto>(&message("photo")).unwrap()],
            Defaults::new(),
        );
        bot.send_photo(ChatId(42), InputFile::bytes("photo.bin", [0, 1, 255]))
            .caption(caption)
            .disable_notification(false)
            .await
            .unwrap();
        let sent = journal.expect::<SendPhoto>();
        assert_eq!(sent.caption.as_deref(), Some(caption));
        assert_eq!(sent.chat_id, Some(Recipient::Id(ChatId(42))));
        assert_eq!(sent.disable_notification, Some(false));
        assert_eq!(sent.photo, InputFile::file_id("attach://paperplane_file_0"));
        let snapshot = journal.snapshot().unwrap();
        let RecordedRequest::Api {
            body: HttpBody::Multipart(form),
            ..
        } = &snapshot[0]
        else {
            panic!("expected recorded multipart")
        };
        assert_eq!(form.files.len(), 1);
        assert_eq!(form.files[0].filename, "photo.bin");
        assert!(
            matches!(&form.files[0].source, UploadSource::Bytes(bytes) if bytes.as_ref() == [0, 1, 255])
        );
        transport.assert_finished();
    }
}

#[tokio::test]
async fn multipart_journals_decode_nested_media_and_unknown_string_enums_without_lexical_guesses() {
    let (bot, transport, journal) = bot(
        vec![
            MockResponse::ok::<SendMediaGroup>(&vec![message("album")]).unwrap(),
            MockResponse::ok::<SendDocument>(&message("document")).unwrap(),
        ],
        Defaults::new().parse_mode(ParseMode::Html),
    );
    let media = InputMediaPhoto::new(InputFile::bytes("photo.bin", [7])).caption("true");
    bot.send_media_group(ChatId(42), [media]).await.unwrap();
    let album = journal.expect::<SendMediaGroup>();
    let SendMediaGroupMedia::InputMediaPhoto(photo) = &album.media[0] else {
        panic!("expected photo media")
    };
    assert_eq!(photo.caption.as_deref(), Some("true"));
    assert_eq!(photo.parse_mode, Some(ParseMode::Html));
    bot.send_document(ChatId(42), InputFile::file_id("true"))
        .thumbnail(InputFile::bytes("thumbnail.bin", [8]))
        .caption("null")
        .parse_mode("true")
        .await
        .unwrap();
    let document = journal.expect::<SendDocument>();
    assert_eq!(document.document, InputFile::file_id("true"));
    assert_eq!(document.caption.as_deref(), Some("null"));
    assert_eq!(document.parse_mode, Some(ParseMode::from("true")));
    transport.assert_finished();
}

#[tokio::test]
async fn cloned_handles_share_the_script_journal_and_assertion_cursor() {
    let (bot, transport, journal) = bot(
        vec![
            MockResponse::ok::<SendMessage>(&message("first")).unwrap(),
            MockResponse::ok::<SendMessage>(&message("second")).unwrap(),
        ],
        Defaults::new(),
    );
    let first = tokio::spawn({
        let bot = bot.clone();
        async move { bot.send_message(ChatId(42), "first").await.unwrap() }
    });
    let second = tokio::spawn(async move { bot.send_message(ChatId(42), "second").await.unwrap() });
    let mut replies = vec![
        first.await.unwrap().text.unwrap(),
        second.await.unwrap().text.unwrap(),
    ];
    replies.sort();
    assert_eq!(replies, ["first", "second"]);
    let duplicate = journal.clone();
    let mut texts = vec![
        journal.expect::<SendMessage>().text,
        duplicate.expect::<SendMessage>().text,
    ];
    texts.sort();
    assert_eq!(texts, ["first", "second"]);
    assert_eq!(journal.remaining_requests().unwrap(), 0);
    transport.clone().assert_finished();
}

#[tokio::test]
async fn clearing_the_journal_resets_the_cursor_without_consuming_scripted_responses() {
    let (bot, transport, journal) = bot(
        vec![
            MockResponse::ok::<SendMessage>(&message("first")).unwrap(),
            MockResponse::ok::<SendMessage>(&message("second")).unwrap(),
        ],
        Defaults::new(),
    );
    bot.send_message(ChatId(42), "first").await.unwrap();
    let snapshot = journal.snapshot().unwrap();
    journal.expect::<SendMessage>();
    journal.clear().unwrap();
    assert_eq!(journal.snapshot().unwrap(), []);
    assert_eq!(journal.remaining_requests().unwrap(), 0);
    assert_eq!(transport.remaining_responses().unwrap(), 1);
    bot.send_message(ChatId(42), "second").await.unwrap();
    assert_eq!(journal.expect::<SendMessage>().text, "second");
    assert_eq!(snapshot.len(), 1);
    transport.assert_finished();
}

#[tokio::test]
async fn download_scripts_drive_get_file_and_atomic_downloads_with_redacted_debug() {
    let directory = tempfile::tempdir().unwrap();
    let destination = directory.path().join("download.bin");
    let file: File = serde_json::from_value(
        json!({"file_id":"file-id","file_unique_id":"unique","file_path":"documents/file.bin"}),
    )
    .unwrap();
    let (bot, transport, journal) = bot(
        vec![
            MockResponse::ok::<GetFile>(&file).unwrap(),
            MockResponse::download(b"downloaded bytes".to_vec()),
        ],
        Defaults::new(),
    );
    bot.download_by_id("file-id", &destination).await.unwrap();
    assert_eq!(
        tokio::fs::read(&destination).await.unwrap(),
        b"downloaded bytes"
    );
    assert_eq!(journal.expect::<GetFile>().file_id, "file-id");
    let download = journal.expect_download();
    assert!(download.url.ends_with("/documents/file.bin"));
    let output = format!(
        "{transport:?}{journal:?}{:?}{download:?}",
        journal.snapshot().unwrap()
    );
    assert!(!output.contains(TOKEN));
    assert!(!output.contains("https://"));
    transport.assert_finished();
}

#[tokio::test]
async fn scripted_download_failures_are_permanent_and_preserve_the_writer() {
    let (bot, transport, journal) = bot(
        vec![MockResponse::new(
            "download",
            Ok(HttpResponse {
                status: 404,
                body: b"missing".to_vec(),
            }),
        )],
        Defaults::new(),
    );
    let file: File = serde_json::from_value(
        json!({"file_id":"file-id","file_unique_id":"unique","file_path":"documents/missing.bin"}),
    )
    .unwrap();
    let mut writer = b"existing".to_vec();
    let error = bot.download(&file, &mut writer).await.unwrap_err();
    assert_eq!(writer, b"existing");
    let Error::Transport { source, .. } = error else {
        panic!("expected failed download")
    };
    assert!(matches!(
        std::error::Error::source(&source)
            .unwrap()
            .downcast_ref::<MockError>(),
        Some(MockError::HttpStatus { status: 404, .. })
    ));
    journal.expect_download();
    transport.assert_finished();
}

struct MetadataReader {
    polled: Arc<AtomicUsize>,
    dropped: Arc<AtomicBool>,
}

impl AsyncRead for MetadataReader {
    fn poll_read(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
        _: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        self.polled.fetch_add(1, Ordering::SeqCst);
        Poll::Pending
    }
}

impl Drop for MetadataReader {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::SeqCst);
    }
}

#[tokio::test]
async fn recording_prepared_upload_metadata_does_not_keep_the_original_reader_alive() {
    let polled = Arc::new(AtomicUsize::new(0));
    let dropped = Arc::new(AtomicBool::new(false));
    let (bot, transport, journal) = bot(
        vec![MockResponse::ok::<SendPhoto>(&message("photo")).unwrap()],
        Defaults::new(),
    );
    bot.send_photo(
        ChatId(42),
        InputFile::reader(
            "reader.bin",
            MetadataReader {
                polled: Arc::clone(&polled),
                dropped: Arc::clone(&dropped),
            },
        ),
    )
    .await
    .unwrap();
    assert_eq!(polled.load(Ordering::SeqCst), 0);
    assert!(dropped.load(Ordering::SeqCst));
    journal.expect::<SendPhoto>();
    journal.clear().unwrap();
    transport.assert_finished();
}

struct Unserializable;

impl Serialize for Unserializable {
    fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom(
            "script response serialization failed",
        ))
    }
}

#[test]
fn response_serialization_errors_are_returned_instead_of_panicking() {
    let error = MockResponse::json::<GetMe>(200, &Unserializable).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("script response serialization failed")
    );
}

#[test]
fn unfinished_scripts_fail_the_explicit_completion_assertion() {
    let transport = MockTransport::new([MockResponse::ok::<GetMe>(&user()).unwrap()]);
    let failure =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| transport.assert_finished()));
    assert!(failure.is_err());
    assert_eq!(transport.remaining_responses().unwrap(), 1);
}
