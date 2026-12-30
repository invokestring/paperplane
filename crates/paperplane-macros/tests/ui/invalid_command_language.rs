#[derive(Clone, paperplane_macros::BotCommands)]
enum Command {
    #[command(description_for(language_code = "rus", text = "begin"))]
    Start,
}

fn main() {}
