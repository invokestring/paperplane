use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new().message(content(ContentType::Document), inspect)
}

async fn inspect(msg: Ctx<Message>, document: Document, bot: Bot) -> HandlerResult {
    let file = bot.get_file(&document.file_id).await?;
    let mut content = Vec::new();
    bot.download(&file, &mut content).await?;
    let lines = content
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
        .count();
    msg.reply(format!(
        "{}: {} байт, строк — {lines}",
        document.file_name.as_deref().unwrap_or("файл"),
        content.len()
    ))
    .await?;
    Ok(())
}
