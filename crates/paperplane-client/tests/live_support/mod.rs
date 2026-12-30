use std::io;

use paperplane_client::{Bot, Error};
use paperplane_types::{ChatId, InputFile, InputMediaPhoto};

pub(super) const IMAGE_BYTES: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/files/live-smoke.png"
));

type Failure = Box<dyn std::error::Error + Send + Sync>;

#[derive(Debug, thiserror::Error)]
#[error("live smoke failed: {source}; additional cleanup failures: {additional}", additional = .cleanup.len())]
pub(super) struct SmokeFailure {
    #[source]
    source: Failure,
    cleanup: Vec<CleanupFailure>,
}

#[derive(Debug, thiserror::Error)]
#[error("failed to delete smoke message {message_id} in chat {chat_id}: {source}")]
struct CleanupFailure {
    chat_id: ChatId,
    message_id: i64,
    #[source]
    source: Failure,
}

pub(super) async fn run(bot: &Bot, chat_id: ChatId) -> Result<(), SmokeFailure> {
    let mut created = Vec::new();
    let result = exercise(bot, chat_id, &mut created).await;
    let mut cleanup = Vec::new();
    for (chat_id, message_id) in created {
        if let Err(error) = delete(bot, chat_id, message_id).await {
            cleanup.push(error);
        }
    }
    let mut cleanup = cleanup.into_iter();
    let source = result
        .err()
        .or_else(|| cleanup.next().map(|error| Box::new(error) as Failure));
    match source {
        Some(source) => Err(SmokeFailure {
            source,
            cleanup: cleanup.collect(),
        }),
        None => Ok(()),
    }
}

async fn exercise(
    bot: &Bot,
    chat_id: ChatId,
    created: &mut Vec<(ChatId, i64)>,
) -> Result<(), Failure> {
    let identity = bot.get_me().await?;
    if !identity.is_bot || identity.id != bot.id() {
        return Err(io::Error::other("getMe returned an unexpected bot identity").into());
    }
    let (text_chat_id, text_message_id) = {
        let message = bot
            .send_message(chat_id, "paperplane live smoke")
            .disable_notification(true)
            .await?;
        (message.chat.id, message.message_id)
    };
    created.push((text_chat_id, text_message_id));
    let photo = {
        let message = bot
            .send_photo(
                chat_id,
                InputFile::bytes("live-smoke-photo.png", IMAGE_BYTES.to_vec()),
            )
            .caption("paperplane live smoke photo")
            .disable_notification(true)
            .await?;
        (message.chat.id, message.message_id)
    };
    created.push(photo);
    bot.edit_message_text()
        .chat_id(chat_id)
        .message_id(text_message_id)
        .text("paperplane live smoke edited")
        .await?;
    delete(bot, text_chat_id, text_message_id).await?;
    created.retain(|entry| *entry != (text_chat_id, text_message_id));
    let album = bot
        .send_media_group(
            chat_id,
            [
                InputMediaPhoto::new(InputFile::bytes(
                    "live-smoke-album-left.png",
                    IMAGE_BYTES.to_vec(),
                ))
                .caption("paperplane live smoke album"),
                InputMediaPhoto::new(InputFile::bytes(
                    "live-smoke-album-right.png",
                    IMAGE_BYTES.to_vec(),
                )),
            ],
        )
        .disable_notification(true)
        .await?;
    created.extend(
        album
            .iter()
            .map(|message| (message.chat.id, message.message_id)),
    );
    if album.len() != 2 {
        return Err(io::Error::other("sendMediaGroup did not return two messages").into());
    }
    Ok(())
}

async fn delete(bot: &Bot, chat_id: ChatId, message_id: i64) -> Result<(), CleanupFailure> {
    let result = bot
        .delete_message(chat_id, message_id)
        .await
        .map_err(|source: Error| Box::new(source) as Failure)
        .and_then(|deleted| {
            deleted.then_some(()).ok_or_else(|| {
                Box::new(io::Error::other("deleteMessage returned false")) as Failure
            })
        });
    result.map_err(|source| CleanupFailure {
        chat_id,
        message_id,
        source,
    })
}
