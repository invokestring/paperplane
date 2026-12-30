mod live_support;

use std::time::Duration;

use paperplane_client::{
    Bot, DeleteMessage, EditMessageText, Error, GetMe, HttpBody, Retry, SendMediaGroup,
    SendMessage, SendPhoto,
};
use paperplane_test::{Journal, MockResponse, MockTransport, RecordedRequest};
use paperplane_types::{ChatId, Message, Recipient, UploadSource, User};
use serde_json::json;

const TOKEN: &str = "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw";

fn user() -> User {
    serde_json::from_value(json!({"id":42,"is_bot":true,"first_name":"bot"})).unwrap()
}

fn message(id: i64, text: &str) -> Message {
    serde_json::from_value(json!({"message_id":id,"date":1_700_000_000,"chat":{"id":42,"type":"private","first_name":"user"},"text":text})).unwrap()
}

fn script() -> Vec<MockResponse> {
    vec![
        MockResponse::ok::<GetMe>(&user()).unwrap(),
        MockResponse::ok::<SendMessage>(&message(11, "paperplane live smoke")).unwrap(),
        MockResponse::ok::<SendPhoto>(&message(12, "paperplane live smoke photo")).unwrap(),
        MockResponse::json::<EditMessageText>(
            200,
            &json!({"ok":true,"result":message(11, "paperplane live smoke edited")}),
        )
        .unwrap(),
        MockResponse::ok::<DeleteMessage>(&true).unwrap(),
        MockResponse::ok::<SendMediaGroup>(&vec![message(13, "album"), message(14, "album")])
            .unwrap(),
    ]
}

fn bot(responses: Vec<MockResponse>) -> (Bot, MockTransport, Journal) {
    let transport = MockTransport::new(responses);
    let journal = transport.journal();
    let bot = Bot::with_transport(TOKEN.parse().unwrap(), transport.clone())
        .retry(Retry::disabled())
        .timeout(Duration::from_secs(5))
        .build();
    (bot, transport, journal)
}

#[tokio::test]
async fn the_live_journey_exercises_all_six_methods_and_removes_its_messages() {
    let mut responses = script();
    responses.extend((0..3).map(|_| MockResponse::ok::<DeleteMessage>(&true).unwrap()));
    let (bot, transport, journal) = bot(responses);
    live_support::run(&bot, ChatId(42)).await.unwrap();
    journal.expect::<GetMe>();
    let text = journal.expect::<SendMessage>();
    assert_eq!(text.chat_id, Some(Recipient::Id(ChatId(42))));
    assert_eq!(text.text, "paperplane live smoke");
    assert_eq!(text.disable_notification, Some(true));
    let photo = journal.expect::<SendPhoto>();
    assert_eq!(photo.disable_notification, Some(true));
    let edit = journal.expect::<EditMessageText>();
    assert_eq!(edit.chat_id, Some(Recipient::Id(ChatId(42))));
    assert_eq!(edit.message_id, Some(11));
    assert_eq!(edit.text.as_deref(), Some("paperplane live smoke edited"));
    assert_eq!(journal.expect::<DeleteMessage>().message_id, 11);
    let album = journal.expect::<SendMediaGroup>();
    assert_eq!(album.media.len(), 2);
    assert_eq!(album.disable_notification, Some(true));
    for id in [12, 13, 14] {
        let deleted = journal.expect::<DeleteMessage>();
        assert_eq!(deleted.chat_id, Recipient::Id(ChatId(42)));
        assert_eq!(deleted.message_id, id);
    }
    let snapshot = journal.snapshot().unwrap();
    for (index, files) in [(2, 1), (5, 2)] {
        let RecordedRequest::Api {
            body: HttpBody::Multipart(form),
            ..
        } = &snapshot[index]
        else {
            panic!("expected smoke upload")
        };
        assert_eq!(form.files.len(), files);
        for file in &form.files {
            let UploadSource::Bytes(bytes) = &file.source else {
                panic!("expected embedded smoke PNG")
            };
            assert_eq!(bytes.as_ref(), live_support::IMAGE_BYTES);
        }
    }
    assert_eq!(journal.remaining_requests().unwrap(), 0);
    transport.assert_finished();
}

#[tokio::test]
async fn the_live_journey_cleans_earlier_messages_after_a_failed_upload() {
    let (bot, transport, journal) = bot(vec![
        MockResponse::ok::<GetMe>(&user()).unwrap(),
        MockResponse::ok::<SendMessage>(&message(11, "paperplane live smoke")).unwrap(),
        MockResponse::json::<SendPhoto>(
            400,
            &json!({"ok":false,"error_code":400,"description":"Bad Request: invalid photo"}),
        )
        .unwrap(),
        MockResponse::ok::<DeleteMessage>(&true).unwrap(),
    ]);
    let error = live_support::run(&bot, ChatId(42)).await.unwrap_err();
    assert!(matches!(
        std::error::Error::source(&error)
            .unwrap()
            .downcast_ref::<Error>(),
        Some(Error::Api {
            method: "sendPhoto",
            ..
        })
    ));
    journal.expect::<GetMe>();
    journal.expect::<SendMessage>();
    journal.expect::<SendPhoto>();
    assert_eq!(journal.expect::<DeleteMessage>().message_id, 11);
    assert!(!format!("{error:?}{error}").contains(TOKEN));
    transport.assert_finished();
}

#[tokio::test]
async fn cleanup_keeps_trying_and_reports_every_failed_deletion() {
    let mut responses = script();
    responses.extend([
        MockResponse::json::<DeleteMessage>(403, &json!({"ok":false,"error_code":403,"description":"Forbidden: not enough rights"})).unwrap(),
        MockResponse::ok::<DeleteMessage>(&true).unwrap(),
        MockResponse::json::<DeleteMessage>(400, &json!({"ok":false,"error_code":400,"description":"Bad Request: message to delete not found"})).unwrap(),
    ]);
    let (bot, transport, journal) = bot(responses);
    let error = live_support::run(&bot, ChatId(42)).await.unwrap_err();
    let output = format!("{error:?}{error}");
    assert!(
        output.contains("additional cleanup failures: 1"),
        "{output}"
    );
    assert!(output.contains("12"), "{output}");
    assert!(output.contains("14"), "{output}");
    assert!(!output.contains(TOKEN));
    let snapshot = journal.snapshot().unwrap();
    assert_eq!(snapshot.len(), 9);
    transport.assert_finished();
}

#[test]
fn the_embedded_png_has_a_complete_signature_and_reasonable_dimensions() {
    let bytes = live_support::IMAGE_BYTES;
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(&bytes[12..16], b"IHDR");
    assert_eq!(u32::from_be_bytes(bytes[16..20].try_into().unwrap()), 128);
    assert_eq!(u32::from_be_bytes(bytes[20..24].try_into().unwrap()), 128);
    assert_eq!(&bytes[bytes.len() - 8..bytes.len() - 4], b"IEND");
}
