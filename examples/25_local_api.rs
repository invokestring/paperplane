use std::path::PathBuf;

use paperplane::prelude::*;

#[derive(Debug, Clone)]
struct Archive {
    directory: PathBuf,
}

fn router() -> Router {
    Router::new().message(any(), archive)
}

async fn archive(msg: Ctx<Message>, archive: Data<Archive>) -> HandlerResult {
    let Some(document) = msg.document.as_ref() else {
        msg.reply("Пришлите файл документом").await?;
        return Ok(());
    };
    let file = msg.bot().get_file(&document.file_id).await?;
    let destination = archive.directory.join(&document.file_unique_id);
    msg.bot().download_to_path(&file, &destination).await?;
    let size = tokio::fs::metadata(&destination).await?.len();
    msg.reply(format!("Сохранено в архив: {size} байт")).await?;
    Ok(())
}

async fn leave_cloud(token: Token) -> paperplane::Result<()> {
    Bot::new(token).log_out().await?;
    Ok(())
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    let token: Token = std::env::var("BOT_TOKEN")?.parse()?;
    if std::env::var_os("LEAVE_CLOUD_API").is_some() {
        leave_cloud(token.clone()).await?;
    }
    let bot = Bot::builder(token)
        .api_url(std::env::var("BOT_API_URL")?)
        .build();
    let archive = Archive {
        directory: PathBuf::from(std::env::var("ARCHIVE_DIR")?),
    };
    Dispatcher::new(router())
        .data(archive)
        .run_polling(bot)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use paperplane::client::GetFile;
    use paperplane_test::prelude::*;
    use serde_json::json;

    use super::*;

    #[tokio::test]
    async fn a_document_is_copied_from_the_local_server_into_the_archive() {
        let server = tempfile::tempdir().unwrap();
        let archive = tempfile::tempdir().unwrap();
        let stored = server.path().join("documents").join("file_7.pdf");
        tokio::fs::create_dir_all(stored.parent().unwrap())
            .await
            .unwrap();
        tokio::fs::write(&stored, b"payload").await.unwrap();

        let bot = TestBot::new(router())
            .configure_bot(|bot| bot.api_url("http://127.0.0.1:8081"))
            .data(Archive {
                directory: archive.path().to_path_buf(),
            });
        let file: File = serde_json::from_value(json!({
            "file_id": "document-1",
            "file_unique_id": "unique-1",
            "file_path": stored
        }))
        .unwrap();
        let scripted = MockResponse::ok::<GetFile>(&file);
        bot.telegram().script(scripted.unwrap()).unwrap();

        let document: Document = serde_json::from_value(json!({
            "file_id": "document-1",
            "file_unique_id": "unique-1",
            "file_name": "report.pdf"
        }))
        .unwrap();
        let mut chat = bot.private_chat(fake::user());
        chat.send_message(fake::message().document(document)).await;

        chat.expect_message()
            .text("Сохранено в архив: 7 байт")
            .replies_to_last();
        let saved = tokio::fs::read(archive.path().join("unique-1")).await;
        assert_eq!(saved.unwrap(), b"payload");

        chat.send("привет").await;
        chat.expect_message().text("Пришлите файл документом");
    }
}
