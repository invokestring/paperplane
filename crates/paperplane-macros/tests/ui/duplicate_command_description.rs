#[derive(Clone, paperplane_macros::BotCommands)]
enum Command {
    #[command(description = "begin", description_for(scope = "default", text = "again"))]
    Start,
}

fn main() {}
