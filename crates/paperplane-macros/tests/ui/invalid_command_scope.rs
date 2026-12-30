#[derive(Clone, paperplane_macros::BotCommands)]
enum Command {
    #[command(description_for(scope = "channel", text = "begin"))]
    Start,
}

fn main() {}
