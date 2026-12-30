use paperplane_client::{
    CreateNewStickerSet, EditMessageMedia, HttpBody, Method, Multipart, PostStory, SendMediaGroup,
    SendMediaGroupMedia, SendPaidMedia, SendPhoto, SendRichMessage, SetMyProfilePhoto,
};
use paperplane_types::{
    ChatId, Html, InputFile, InputMediaAnimation, InputMediaDocument, InputMediaPhoto,
    InputMediaVideo, InputPaidMedia, InputPaidMediaPhoto, InputPaidMediaVideo,
    InputProfilePhotoAnimated, InputRichBlock, InputRichBlockBlockQuotation,
    InputRichBlockDocument, InputRichBlockExpandableBlockQuotation, InputRichMessage,
    InputRichMessageMedia, InputSticker, InputStoryContentVideo, UploadSource, UserId,
};
use serde_json::{Value, json};

fn upload(name: &str) -> InputFile {
    InputFile::bytes(name, name.as_bytes().to_vec())
}

fn form(method: &impl Method) -> Multipart {
    let HttpBody::Multipart(form) = method.prepare_body().unwrap() else {
        panic!("upload methods must prepare multipart")
    };
    form
}

fn field<'a>(form: &'a Multipart, name: &str) -> &'a str {
    &form.fields.iter().find(|(key, _)| key == name).unwrap().1
}

fn attachment(form: &Multipart, filename: &str) -> String {
    let file = form
        .files
        .iter()
        .find(|file| file.filename == filename)
        .unwrap();
    format!("attach://{}", file.name)
}

#[test]
fn file_ids_and_urls_keep_json_without_creating_upload_parts() {
    for file in [
        "file-id",
        "https://example.com/photo.jpg",
        "attach://explicit",
    ] {
        let payload = SendPhoto::new(file).chat_id(ChatId(42)).caption("caption");
        let body = payload.prepare_body().unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(body.as_json().unwrap()).unwrap(),
            json!({"chat_id":42,"photo":file,"caption":"caption"})
        );
    }
}

#[test]
fn direct_uploads_prepare_form_fields_without_changing_the_original_payload() {
    let payload = SendPhoto::new(upload("photo.bin"))
        .chat_id(ChatId(42))
        .caption(Html("<b>caption</b>"))
        .disable_notification(false);
    let prepared = form(&payload);
    assert_eq!(prepared.files.len(), 1);
    assert_eq!(
        field(&prepared, "photo"),
        attachment(&prepared, "photo.bin")
    );
    assert_eq!(field(&prepared, "chat_id"), "42");
    assert_eq!(field(&prepared, "caption"), "<b>caption</b>");
    assert_eq!(field(&prepared, "parse_mode"), "HTML");
    assert_eq!(field(&prepared, "disable_notification"), "false");
    let UploadSource::Bytes(bytes) = &prepared.files[0].source else {
        panic!("expected byte source")
    };
    assert_eq!(bytes.as_ref(), b"photo.bin");
    assert!(matches!(payload.photo, InputFile::Upload { .. }));
    assert!(serde_json::to_value(payload).is_err());
}

#[test]
fn media_groups_visit_the_parameter_union_and_keep_future_variants_opaque() {
    let media: Vec<SendMediaGroupMedia> = vec![
        InputMediaPhoto::new(upload("photo.bin")).into(),
        InputMediaVideo::new(upload("video.bin"))
            .thumbnail(upload("thumb.bin"))
            .into(),
        SendMediaGroupMedia::Unknown(
            json!({"type":"future","data":{"upload":"opaque","bytes":[1,2,3]}}),
        ),
    ];
    let prepared = form(&SendMediaGroup::new(ChatId(42), media));
    assert_eq!(prepared.files.len(), 3);
    let media: Value = serde_json::from_str(field(&prepared, "media")).unwrap();
    assert_eq!(media[0]["media"], attachment(&prepared, "photo.bin"));
    assert_eq!(media[1]["media"], attachment(&prepared, "video.bin"));
    assert_eq!(media[1]["thumbnail"], attachment(&prepared, "thumb.bin"));
    assert_eq!(
        media[2],
        json!({"type":"future","data":{"upload":"opaque","bytes":[1,2,3]}})
    );
}

#[tokio::test]
async fn cloned_readers_share_one_part_and_are_not_consumed_during_preparation() {
    use tokio::io::AsyncReadExt as _;

    let reader = InputFile::reader("reader.bin", &b"stream contents"[..]);
    let prepared = form(&SendMediaGroup::new(
        ChatId(42),
        [
            InputMediaPhoto::new(reader.clone()),
            InputMediaPhoto::new(reader),
        ],
    ));
    assert_eq!(prepared.files.len(), 1);
    let media: Value = serde_json::from_str(field(&prepared, "media")).unwrap();
    assert_eq!(media[0]["media"], media[1]["media"]);
    let UploadSource::Reader(reader) = &prepared.files[0].source else {
        panic!("expected reader source")
    };
    let mut bytes = Vec::new();
    reader
        .take()
        .await
        .unwrap()
        .read_to_end(&mut bytes)
        .await
        .unwrap();
    assert_eq!(bytes, b"stream contents");
}

#[test]
fn paid_media_visits_nested_video_thumbnails_and_covers() {
    let media: Vec<InputPaidMedia> = vec![
        InputPaidMediaPhoto::new(upload("paid-photo.bin")).into(),
        InputPaidMediaVideo::new(upload("paid-video.bin"))
            .thumbnail(upload("paid-thumb.bin"))
            .cover(upload("paid-cover.bin"))
            .into(),
    ];
    let prepared = form(&SendPaidMedia::new(ChatId(42), 5, media));
    assert_eq!(prepared.files.len(), 4);
    let media: Value = serde_json::from_str(field(&prepared, "media")).unwrap();
    for (key, filename) in [
        ("media", "paid-video.bin"),
        ("thumbnail", "paid-thumb.bin"),
        ("cover", "paid-cover.bin"),
    ] {
        assert_eq!(media[1][key], attachment(&prepared, filename));
    }
}

#[test]
fn stickers_profile_photos_stories_and_edit_media_prepare_their_nested_uploads() {
    let stickers = CreateNewStickerSet::new(
        UserId(42),
        "set",
        "title",
        [InputSticker::new(upload("sticker.bin"), "static", ["😀"])],
    );
    let prepared = form(&stickers);
    assert_eq!(prepared.files.len(), 1);
    let stickers: Value = serde_json::from_str(field(&prepared, "stickers")).unwrap();
    assert_eq!(stickers[0]["sticker"], attachment(&prepared, "sticker.bin"));
    let prepared = form(&SetMyProfilePhoto::new(InputProfilePhotoAnimated::new(
        upload("profile.bin"),
    )));
    let photo: Value = serde_json::from_str(field(&prepared, "photo")).unwrap();
    assert_eq!(photo["animation"], attachment(&prepared, "profile.bin"));
    let prepared = form(&PostStory::new(
        "business",
        InputStoryContentVideo::new(upload("story.bin")),
        86400,
    ));
    let content: Value = serde_json::from_str(field(&prepared, "content")).unwrap();
    assert_eq!(content["video"], attachment(&prepared, "story.bin"));
    let prepared = form(&EditMessageMedia::new(InputMediaAnimation::new(upload(
        "animation.bin",
    ))));
    let media: Value = serde_json::from_str(field(&prepared, "media")).unwrap();
    assert_eq!(media["media"], attachment(&prepared, "animation.bin"));
}

#[test]
fn expandable_quotations_upload_nested_files_and_preserve_the_credit() {
    let quote = InputRichBlockExpandableBlockQuotation::from_blocks([InputRichBlockDocument::new(
        InputMediaDocument::new(upload("quote.bin")),
    )])
    .credit("author");
    let request = SendRichMessage::new(InputRichMessage::new().blocks([quote])).chat_id(ChatId(42));
    let prepared = form(&request);
    assert_eq!(prepared.files.len(), 1);
    let rich: Value = serde_json::from_str(field(&prepared, "rich_message")).unwrap();
    let block = &rich["blocks"][0];
    assert_eq!(block["type"], "expandable_blockquote");
    assert_eq!(block["credit"], "author");
    assert_eq!(
        block["blocks"][0]["document"]["media"],
        attachment(&prepared, "quote.bin")
    );
}

#[test]
fn rich_documents_visit_recursive_blocks_and_the_synthetic_media_union() {
    let mut block: InputRichBlock =
        InputRichBlockDocument::new(InputMediaDocument::new(upload("document.bin"))).into();
    for _ in 0..40 {
        block = InputRichBlockBlockQuotation::new([block]).into();
    }
    let rich = InputRichMessage::new()
        .blocks([block])
        .media([InputRichMessageMedia::new(
            "asset",
            InputMediaPhoto::new(upload("asset.bin")),
        )]);
    let prepared = form(&SendRichMessage::new(rich).chat_id(ChatId(42)));
    assert_eq!(prepared.files.len(), 2);
    let rich: Value = serde_json::from_str(field(&prepared, "rich_message")).unwrap();
    let mut block = &rich["blocks"][0];
    for _ in 0..40 {
        block = &block["blocks"][0];
    }
    assert_eq!(
        block["document"]["media"],
        attachment(&prepared, "document.bin")
    );
    assert_eq!(
        rich["media"][0]["media"]["media"],
        attachment(&prepared, "asset.bin")
    );
}
