#![cfg(feature = "utils")]

use paperplane::client::SendMediaGroup;
use paperplane::prelude::*;
use paperplane_test::{MockResponse, MockTransport, fake};
use serde_json::json;

#[tokio::test]
async fn the_album_from_the_contract_example_is_sent_as_one_media_group() {
    let transport = MockTransport::new([MockResponse::ok::<SendMediaGroup>(&vec![
        fake::message().build(),
        fake::message().build(),
    ])
    .unwrap()]);
    let journal = transport.journal();
    let bot = Bot::with_transport("42:album-secret".parse().unwrap(), transport.clone()).build();
    bot.send_media_group(
        ChatId(7),
        MediaGroupBuilder::new()
            .photo(InputFile::url("https://example.com/cat.jpg"))
            .photo(InputFile::url("https://example.com/dog.jpg"))
            .caption(text![bold("Котики и собачки")]),
    )
    .await
    .unwrap();
    let payload = serde_json::to_value(journal.expect::<SendMediaGroup>()).unwrap();
    assert_eq!(
        payload,
        json!({
            "chat_id": 7,
            "media": [
                {
                    "type": "photo",
                    "media": "https://example.com/cat.jpg",
                    "caption": "Котики и собачки",
                    "caption_entities": [{"type": "bold", "offset": 0, "length": 16}]
                },
                {"type": "photo", "media": "https://example.com/dog.jpg"}
            ]
        })
    );
    transport.assert_finished();
}
