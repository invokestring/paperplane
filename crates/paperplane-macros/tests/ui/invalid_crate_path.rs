#[derive(Clone, paperplane_macros::BotCommands)]
#[paperplane(crate = "not a Rust path")]
enum Command {
    #[command(description = "begin")]
    Start,
}

fn main() {}
