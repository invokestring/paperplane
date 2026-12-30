#[derive(Clone, paperplane_macros::BotCommands)]
enum Command {
    #[commands(rename_all = "lowercase")]
    #[command(description = "begin")]
    Start,
}

fn main() {}
