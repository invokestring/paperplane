use std::str::FromStr;

use crate::{CommandMatch, HandlerError};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CommandParseError {
    #[error("command `{command}` requires argument `{argument}`")]
    MissingArgument {
        command: String,
        argument: &'static str,
    },
    #[error("command `{command}` has an unexpected argument at byte {position}")]
    UnexpectedArgument { command: String, position: usize },
    #[error("command `{command}` has an unclosed quote at byte {position}")]
    UnclosedQuote { command: String, position: usize },
    #[error("command `{command}` has a dangling escape at byte {position}")]
    DanglingEscape { command: String, position: usize },
    #[error("command `{command}` has an invalid argument `{argument}`: {source}")]
    InvalidArgument {
        command: String,
        argument: &'static str,
        #[source]
        source: HandlerError,
    },
}

#[derive(Debug, Clone)]
#[must_use = "arguments are read with parse or rest and checked by finish"]
pub struct CommandArguments<'a> {
    command: &'a str,
    input: &'a str,
    position: usize,
}

impl<'a> CommandArguments<'a> {
    pub fn new(command: &'a CommandMatch) -> Self {
        Self {
            command: &command.name,
            input: &command.args,
            position: 0,
        }
    }

    pub fn parse<T: FromStr>(&mut self, argument: &'static str) -> Result<T, CommandParseError>
    where
        T::Err: Into<HandlerError>,
    {
        let value = self.word()?.ok_or_else(|| self.missing(argument))?;
        self.convert(argument, &value)
    }

    pub fn rest<T: FromStr>(&mut self, argument: &'static str) -> Result<T, CommandParseError>
    where
        T::Err: Into<HandlerError>,
    {
        self.skip_whitespace();
        if self.position == self.input.len() {
            return Err(self.missing(argument));
        }
        let value = &self.input[self.position..];
        self.position = self.input.len();
        self.convert(argument, value)
    }

    pub fn finish(mut self) -> Result<(), CommandParseError> {
        self.skip_whitespace();
        if self.position == self.input.len() {
            Ok(())
        } else {
            Err(CommandParseError::UnexpectedArgument {
                command: self.command.into(),
                position: self.position,
            })
        }
    }

    fn convert<T: FromStr>(
        &self,
        argument: &'static str,
        value: &str,
    ) -> Result<T, CommandParseError>
    where
        T::Err: Into<HandlerError>,
    {
        value
            .parse()
            .map_err(|source: T::Err| CommandParseError::InvalidArgument {
                command: self.command.into(),
                argument,
                source: source.into(),
            })
    }

    fn missing(&self, argument: &'static str) -> CommandParseError {
        CommandParseError::MissingArgument {
            command: self.command.into(),
            argument,
        }
    }

    fn peek(&self) -> Option<char> {
        self.input[self.position..].chars().next()
    }

    fn read(&mut self) -> Option<char> {
        let character = self.peek()?;
        self.position += character.len_utf8();
        Some(character)
    }

    fn skip_whitespace(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.read();
        }
    }

    fn word(&mut self) -> Result<Option<String>, CommandParseError> {
        self.skip_whitespace();
        if self.position == self.input.len() {
            return Ok(None);
        }
        let mut value = String::new();
        let mut quote = None;
        while let Some(character) = self.peek() {
            if quote.is_none() && character.is_whitespace() {
                break;
            }
            let position = self.position;
            self.position += character.len_utf8();
            match quote {
                Some((delimiter, _)) if character == delimiter => quote = None,
                Some(('\'', _)) => value.push(character),
                _ if character == '\\' => {
                    value.push(
                        self.read()
                            .ok_or_else(|| CommandParseError::DanglingEscape {
                                command: self.command.into(),
                                position,
                            })?,
                    );
                }
                None if character == '\'' || character == '"' => {
                    quote = Some((character, position));
                }
                _ => value.push(character),
            }
        }
        if let Some((_, position)) = quote {
            return Err(CommandParseError::UnclosedQuote {
                command: self.command.into(),
                position,
            });
        }
        Ok(Some(value))
    }
}
