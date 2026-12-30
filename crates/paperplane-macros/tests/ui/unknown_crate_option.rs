#[derive(Clone, paperplane_macros::BotCommands)]
#[paperplane(krate = "paperplane")]
enum Command {
    #[command(description = "begin")]
    Start,
}

fn main() {}
