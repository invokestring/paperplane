use paperplane::Bot;

use {{crate_name}}::{Launch, dispatcher, run};

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    tracing_subscriber::fmt().try_init()?;
    let bot = Bot::from_env()?;
    let launch = Launch::from_env()?;
    run(&dispatcher(), bot, launch).await?;
    Ok(())
}
