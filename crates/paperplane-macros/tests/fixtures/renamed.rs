use renamed::BotCommands;

#[derive(Debug, Clone, PartialEq, Eq, paperplane_macros::BotCommands)]
#[paperplane(crate = "::renamed")]
enum Menu {
    #[command(description = "begin")]
    Start,
}

#[test]
fn commands_use_the_renamed_facade() {
    assert_eq!(Menu::commands()[0].command, "start");
    let command = renamed::CommandMatch {
        prefix: '/',
        name: "start".into(),
        mention: None,
        args: String::new(),
    };
    assert_eq!(Menu::parse(&command, false).unwrap(), Some(Menu::Start));
    let _router = renamed::Router::new()
        .message(renamed::filters::commands::<Menu>(), |_: Menu| async {
            Ok(()) as renamed::HandlerResult
        });
}

#[derive(Debug, Clone, PartialEq, Eq, paperplane_macros::CallbackData)]
#[paperplane(crate = "::renamed")]
#[callback(prefix = "payload", separator = "|")]
struct Payload { id: u32 }

#[test]
fn callbacks_use_the_renamed_facade() {
    use renamed::CallbackData;

    assert_eq!(Payload { id: 7 }.pack().unwrap(), "payload|7");
    assert_eq!(Payload::unpack("payload|7").unwrap(), Some(Payload { id: 7 }));
    let _router = renamed::Router::new().callback_query(renamed::filters::callback::<Payload>(), |_: Payload| async { Ok(()) as renamed::HandlerResult });
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, paperplane_macros::States)]
#[paperplane(crate = "::renamed")]
enum Survey { Name, Age }

#[test]
fn states_use_the_renamed_facade() {
    use renamed::States;

    assert_eq!(Survey::Name.state_name(),"Survey:Name");
    assert_eq!(Survey::from_state_name("Survey:Age"),Some(Survey::Age));
    let _router = renamed::Router::new().message(renamed::fsm::state(Survey::Name),|_:renamed::Fsm<Survey>|async {Ok(()) as renamed::HandlerResult});
}
