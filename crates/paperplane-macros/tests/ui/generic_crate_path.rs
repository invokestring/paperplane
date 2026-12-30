#[derive(Clone, paperplane_macros::BotCommands)]
#[paperplane(crate = "paperplane::<u8>")]
enum Command {
    #[command(description = "begin")]
    Start,
}

fn main() {}
