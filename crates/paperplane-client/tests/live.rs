#![cfg(feature = "reqwest")]

mod live_support;

use paperplane_client::{Bot, Token};
use paperplane_types::ChatId;

#[tokio::test]
#[ignore = "requires PAPERPLANE_TEST_TOKEN"]
async fn telegram_live_smoke() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let token = Token::parse(required_environment("PAPERPLANE_TEST_TOKEN")?)?;
    let chat_id = ChatId(required_environment("PAPERPLANE_TEST_CHAT_ID")?.parse()?);
    let bot = Bot::builder(token).build();
    live_support::run(&bot, chat_id).await?;
    Ok(())
}

fn required_environment(name: &'static str) -> std::io::Result<String> {
    std::env::var_os(name)
        .ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::NotFound, format!("{name} is required"))
        })?
        .into_string()
        .map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{name} must be valid Unicode"),
            )
        })
}
