#[derive(Clone, paperplane_macros::BotCommands)]
enum Command {
    #[command(description = "send")]
    Send(#[command(rest)] String, u32),
}

fn main() {}
