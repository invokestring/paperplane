use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new().media_group(any(), describe)
}

async fn describe(group: Ctx<MediaGroup>) -> HandlerResult {
    let photos = group
        .messages
        .iter()
        .filter(|part| !part.photo.is_empty())
        .count();
    let videos = group
        .messages
        .iter()
        .filter(|part| part.video.is_some())
        .count();
    group
        .reply(format!(
            "В альбоме {} файлов: фото — {photos}, видео — {videos}",
            group.messages.len()
        ))
        .await?;
    Ok(())
}
