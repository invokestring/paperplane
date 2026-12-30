#[derive(Clone, paperplane_macros::BotCommands)]
enum Command {
    #[command(description_for(scope = "chat_member", text = "begin"))]
    Start,
}

fn main() {}
