use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new().message(command("album"), album)
}

async fn album(msg: Ctx<Message>) -> HandlerResult {
    msg.answer_media_group(
        MediaGroupBuilder::new()
            .photo(InputFile::url("https://example.com/one.jpg"))
            .photo(InputFile::url("https://example.com/two.jpg"))
            .video(InputFile::url("https://example.com/clip.mp4"))
            .caption(text![bold("Фотоотчёт"), " за неделю"]),
    )
    .await?;
    Ok(())
}
