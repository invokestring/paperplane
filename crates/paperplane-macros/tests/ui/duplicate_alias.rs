#[derive(Clone, paperplane_macros::BotCommands)]
enum Command {
    #[command(description = "begin", aliases("help"))]
    Start,
    #[command(description = "help")]
    Help,
}

fn main() {}
