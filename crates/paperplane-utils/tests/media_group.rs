use paperplane_client::SendMediaGroupMedia;
use paperplane_types::{Html, InputFile, InputMediaVideo};
use paperplane_utils::MediaGroupBuilder;
use paperplane_utils::formatting::*;
use serde_json::{Value, json};

fn media_json(builder: MediaGroupBuilder) -> Value {
    serde_json::to_value(builder.into_iter().collect::<Vec<SendMediaGroupMedia>>()).unwrap()
}

#[test]
fn items_keep_their_order_and_the_caption_goes_to_the_first_one() {
    let builder = MediaGroupBuilder::new()
        .photo(InputFile::url("https://example.com/cat.jpg"))
        .video(InputFile::url("https://example.com/dog.mp4"))
        .caption(text![bold("Котики"), " и собачки <3"]);
    assert_eq!(builder.len(), 2);
    assert_eq!(
        media_json(builder),
        json!([
            {
                "type": "photo",
                "media": "https://example.com/cat.jpg",
                "caption": "Котики и собачки <3",
                "caption_entities": [{"type": "bold", "offset": 0, "length": 6}]
            },
            {"type": "video", "media": "https://example.com/dog.mp4"}
        ])
    );
}

#[test]
fn every_album_kind_has_a_shortcut_and_configured_items_are_accepted_as_is() {
    let builder = MediaGroupBuilder::new()
        .document(InputFile::file_id("doc-1"))
        .audio(InputFile::file_id("audio-1"))
        .media(
            InputMediaVideo::new(InputFile::file_id("video-1"))
                .has_spoiler(true)
                .caption("своя подпись"),
        )
        .photo(InputFile::file_id("photo-1"));
    assert_eq!(
        media_json(builder),
        json!([
            {"type": "document", "media": "doc-1"},
            {"type": "audio", "media": "audio-1"},
            {"type": "video", "media": "video-1", "has_spoiler": true, "caption": "своя подпись"},
            {"type": "photo", "media": "photo-1"}
        ])
    );
}

#[test]
fn the_caption_can_be_set_before_the_items_and_the_last_one_wins() {
    let builder = MediaGroupBuilder::new()
        .caption("первая")
        .caption(Html("<b>вторая</b>"))
        .audio(InputFile::file_id("a"))
        .audio(InputFile::file_id("b"));
    assert_eq!(
        media_json(builder),
        json!([
            {"type": "audio", "media": "a", "caption": "<b>вторая</b>", "parse_mode": "HTML"},
            {"type": "audio", "media": "b"}
        ])
    );
    let own = MediaGroupBuilder::new()
        .media(InputMediaVideo::new(InputFile::file_id("v")).caption("своя"))
        .caption("общая");
    assert_eq!(media_json(own)[0]["caption"], "общая");
}

#[test]
fn an_empty_builder_yields_no_items_even_with_a_caption() {
    let builder = MediaGroupBuilder::new().caption("подпись");
    assert!(builder.is_empty());
    assert_eq!(media_json(builder), json!([]));
    assert_eq!(MediaGroupBuilder::default().len(), 0);
}
