use paperplane_types::{
    InputFile, InputMediaLivePhoto, InputMediaPhoto, InputMediaSticker, InputMediaVideo,
    InputPaidMediaLivePhoto, InputProfilePhotoAnimated, InputProfilePhotoStatic, InputSticker,
    InputStoryContentPhoto, InputStoryContentVideo,
};
use serde_json::json;

#[test]
fn nested_media_files_accept_upload_sources_and_keep_them_until_multipart_preparation() {
    let file = InputFile::bytes("upload.bin", vec![0, 1, 255]);
    let photo = InputMediaPhoto::new(file.clone());
    let video = InputMediaVideo::new(file.clone())
        .thumbnail(file.clone())
        .cover(file.clone());
    let live = InputMediaLivePhoto::new(file.clone(), file.clone());
    let paid = InputPaidMediaLivePhoto::new(file.clone(), file.clone());
    assert_eq!(photo.media, file);
    assert_eq!(video.media, file);
    assert_eq!(video.thumbnail.as_ref(), Some(&file));
    assert_eq!(video.cover.as_ref(), Some(&file));
    assert_eq!(live.media, file);
    assert_eq!(live.photo, file);
    assert_eq!(paid.media, file);
    assert_eq!(paid.photo, file);
    assert!(
        serde_json::to_value(photo)
            .unwrap_err()
            .to_string()
            .contains("multipart preparation")
    );
}

#[test]
fn story_profile_photo_and_sticker_inputs_preserve_uploads() {
    let file = InputFile::bytes("upload.bin", vec![0, 1, 255]);
    assert_eq!(InputProfilePhotoStatic::new(file.clone()).photo, file);
    assert_eq!(InputProfilePhotoAnimated::new(file.clone()).animation, file);
    assert_eq!(InputStoryContentPhoto::new(file.clone()).photo, file);
    assert_eq!(InputStoryContentVideo::new(file.clone()).video, file);
    assert_eq!(
        InputSticker::new(file.clone(), "static", ["😀"]).sticker,
        file
    );
    assert_eq!(InputMediaSticker::new(file.clone()).media, file);
}

#[test]
fn file_ids_and_urls_keep_the_same_nested_json_representation() {
    let file_id = String::from("borrowed-id");
    assert_eq!(
        serde_json::to_value(InputMediaPhoto::new(&file_id)).unwrap(),
        json!({"type":"photo","media":"borrowed-id"})
    );
    assert_eq!(
        serde_json::to_value(InputMediaPhoto::new("file-id")).unwrap(),
        json!({"type":"photo","media":"file-id"})
    );
    assert_eq!(
        serde_json::to_value(InputStoryContentPhoto::new("https://example.com/photo.jpg")).unwrap(),
        json!({"type":"photo","photo":"https://example.com/photo.jpg"})
    );
}
