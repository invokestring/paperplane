#![no_main]

use arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;
use paperplane_dispatch::filters::BotCommands as _;
use paperplane_dispatch::{CommandArguments, CommandMatch, CommandParseError};
use paperplane_fuzz::{Command, text, word};

const PREFIXES: [char; 5] = ['/', '!', '.', 'я', '😀'];

fuzz_target!(|data: &[u8]| {
    let mut source = Unstructured::new(data);
    let Ok(command) = command(&mut source) else {
        return;
    };
    let Ok(operations) = source.arbitrary::<Vec<u8>>() else {
        return;
    };
    read_arguments(&command, &operations);
    for ignore_case in [false, true] {
        let parsed = Command::parse(&command, ignore_case).ok();
        assert_eq!(
            Command::parse(&command, ignore_case).ok(),
            parsed,
            "parsing the same command twice must give the same result: {command:?}"
        );
    }
});

fn command(source: &mut Unstructured<'_>) -> arbitrary::Result<CommandMatch> {
    let prefix = *source.choose(&PREFIXES)?;
    let name = word(source)?;
    let mention = if source.ratio(1, 4)? {
        Some(word(source)?)
    } else {
        None
    };
    Ok(CommandMatch {
        prefix,
        name,
        mention,
        args: text(source)?,
    })
}

fn read_arguments(command: &CommandMatch, operations: &[u8]) {
    let mut arguments = CommandArguments::new(command);
    for operation in operations {
        let outcome = match operation % 4 {
            0 => arguments.parse::<String>("word").map(|_| ()),
            1 => arguments.parse::<i64>("number").map(|_| ()),
            2 => arguments.parse::<f64>("ratio").map(|_| ()),
            _ => match arguments.rest::<String>("rest") {
                Ok(rest) => {
                    assert!(
                        arguments.clone().finish().is_ok(),
                        "reading the rest of {:?} must leave nothing behind after {rest:?}",
                        command.args
                    );
                    Ok(())
                }
                Err(error) => Err(error),
            },
        };
        if let Err(error) = outcome {
            assert_position_is_inside(&command.args, &error);
            return;
        }
    }
    if let Err(error) = arguments.finish() {
        assert_position_is_inside(&command.args, &error);
    }
}

fn assert_position_is_inside(args: &str, error: &CommandParseError) {
    let position = match error {
        CommandParseError::UnexpectedArgument { position, .. }
        | CommandParseError::UnclosedQuote { position, .. }
        | CommandParseError::DanglingEscape { position, .. } => *position,
        _ => return,
    };
    assert!(
        args.is_char_boundary(position),
        "{error} must point at a character boundary of {args:?}"
    );
}
