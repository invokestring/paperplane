#[derive(Clone, paperplane_macros::BotCommands)]
#[paperplane(crate = "paperplane", crate = "paperplane_dispatch")]
enum Command {
    #[command(description = "begin")]
    Start,
}

fn main() {}
