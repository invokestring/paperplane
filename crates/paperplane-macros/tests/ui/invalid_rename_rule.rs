#[derive(Clone, paperplane_macros::BotCommands)]
#[commands(rename_all = "kebab-case")]
enum Command {
    #[command(description = "begin")]
    Start,
}

fn main() {}
