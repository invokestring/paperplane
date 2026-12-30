#[derive(Clone, paperplane_macros::BotCommands)]
#[paperplane(crate = true)]
enum Command {
    #[command(description = "begin")]
    Start,
}

fn main() {}
