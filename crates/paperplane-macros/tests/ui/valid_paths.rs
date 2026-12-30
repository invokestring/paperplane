use paperplane as renamed;

#[derive(Clone, paperplane_macros::BotCommands)]
enum DefaultPath {
    #[command(description = "begin")]
    Start,
}

#[derive(Clone, paperplane_macros::BotCommands)]
#[paperplane(crate = "renamed")]
enum AliasPath {
    #[command(description = "help")]
    Help,
}

#[derive(Clone, paperplane_macros::BotCommands)]
#[paperplane(crate = "::paperplane_dispatch")]
enum DirectPath {
    #[command(description = "begin")]
    Start,
}

fn main() {
    assert_eq!(<DefaultPath as paperplane::BotCommands>::commands()[0].command, "start");
    assert_eq!(<AliasPath as renamed::BotCommands>::commands()[0].command, "help");
    assert_eq!(<DirectPath as paperplane_dispatch::BotCommands>::commands()[0].command, "start");
}
