use std::env;
use std::fmt;
use std::str::FromStr;

use paperplane_types::UserId;

use crate::TOKEN_ENV_VAR;
use crate::bot::{BotFromEnvError, token_from_env};

#[derive(Clone, PartialEq, Eq)]
pub struct Token {
    raw: Box<str>,
    bot_id: UserId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum InvalidToken {
    #[error("bot token must look like `<bot id>:<secret>`")]
    MissingSeparator,
    #[error("bot id part of the token must be a positive integer")]
    InvalidBotId,
    #[error(
        "secret part of the token must be non-empty and contain only A-Z, a-z, 0-9, `_` and `-`"
    )]
    InvalidSecret,
}

impl Token {
    pub fn parse(raw: impl Into<String>) -> Result<Self, InvalidToken> {
        let raw = raw.into();
        let (id, secret) = raw.split_once(':').ok_or(InvalidToken::MissingSeparator)?;
        let bot_id = parse_bot_id(id)?;
        validate_secret(secret)?;
        Ok(Self {
            raw: raw.into_boxed_str(),
            bot_id,
        })
    }

    pub fn from_env() -> Result<Self, BotFromEnvError> {
        token_from_env(env::var(TOKEN_ENV_VAR))
    }

    pub fn bot_id(&self) -> UserId {
        self.bot_id
    }

    pub fn expose_secret(&self) -> &str {
        &self.raw
    }
}

fn parse_bot_id(id: &str) -> Result<UserId, InvalidToken> {
    if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(InvalidToken::InvalidBotId);
    }
    match id.parse::<i64>() {
        Ok(value) if value > 0 => Ok(UserId(value)),
        _ => Err(InvalidToken::InvalidBotId),
    }
}

fn validate_secret(secret: &str) -> Result<(), InvalidToken> {
    let allowed = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-';
    if secret.is_empty() || !secret.bytes().all(allowed) {
        return Err(InvalidToken::InvalidSecret);
    }
    Ok(())
}

impl FromStr for Token {
    type Err = InvalidToken;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Self::parse(raw)
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Token({}:<redacted>)", self.bot_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw";

    #[test]
    fn parses_bot_id_from_valid_token() {
        let token = Token::parse(format!("123456:{SECRET}")).unwrap();
        assert_eq!(token.bot_id(), UserId(123_456));
    }

    #[test]
    fn rejects_malformed_tokens() {
        assert_eq!(
            Token::parse("no-separator"),
            Err(InvalidToken::MissingSeparator)
        );
        assert_eq!(
            Token::parse(format!(":{SECRET}")),
            Err(InvalidToken::InvalidBotId)
        );
        assert_eq!(
            Token::parse(format!("-1:{SECRET}")),
            Err(InvalidToken::InvalidBotId)
        );
        assert_eq!(
            Token::parse(format!("0:{SECRET}")),
            Err(InvalidToken::InvalidBotId)
        );
        assert_eq!(Token::parse("1:"), Err(InvalidToken::InvalidSecret));
        assert_eq!(
            Token::parse("1:bad secret"),
            Err(InvalidToken::InvalidSecret)
        );
    }

    #[test]
    fn from_env_matches_parsing_the_bot_token_variable() {
        let outcome = Token::from_env();
        match env::var(TOKEN_ENV_VAR) {
            Ok(raw) => match Token::parse(raw) {
                Ok(expected) => assert_eq!(outcome.unwrap(), expected),
                Err(expected) => assert!(matches!(
                    outcome,
                    Err(BotFromEnvError::Invalid(actual)) if actual == expected
                )),
            },
            Err(env::VarError::NotPresent) => assert!(matches!(
                outcome,
                Err(BotFromEnvError::Missing(env::VarError::NotPresent))
            )),
            Err(env::VarError::NotUnicode(_)) => {
                assert!(matches!(outcome, Err(BotFromEnvError::NotUnicode)));
            }
        }
    }

    #[test]
    fn empty_and_short_token_values_report_the_expected_error_chain() {
        for raw in ["", "token"] {
            let error = token_from_env(Ok(raw.to_owned())).unwrap_err();
            assert!(matches!(
                &error,
                BotFromEnvError::Invalid(InvalidToken::MissingSeparator)
            ));
            assert_eq!(
                error.to_string(),
                "environment variable BOT_TOKEN does not hold a valid bot token"
            );
            assert_eq!(format!("{error:?}"), "Invalid(MissingSeparator)");
            let source = std::error::Error::source(&error).unwrap();
            assert_eq!(
                source.to_string(),
                "bot token must look like `<bot id>:<secret>`"
            );
            assert_eq!(format!("{source:?}"), "MissingSeparator");
            assert!(source.source().is_none());
        }
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn from_env_reports_the_same_outcome_as_bot_from_env() {
        match (Token::from_env(), crate::Bot::from_env()) {
            (Ok(token), Ok(bot)) => assert_eq!(token.bot_id(), bot.id()),
            (Err(direct), Err(through_bot)) => assert_eq!(
                std::mem::discriminant(&direct),
                std::mem::discriminant(&through_bot)
            ),
            (direct, through_bot) => {
                panic!("{direct:?} does not match {through_bot:?}")
            }
        }
    }

    #[test]
    fn debug_output_never_contains_secret() {
        let token = Token::parse(format!("42:{SECRET}")).unwrap();
        let printed = format!("{token:?}");
        assert!(!printed.contains(SECRET));
        assert_eq!(printed, "Token(42:<redacted>)");
    }

    #[test]
    fn the_secret_is_returned_only_through_the_explicit_accessor() {
        let raw = format!("42:{SECRET}");
        let token = Token::parse(raw.clone()).unwrap();
        assert_eq!(token.expose_secret(), raw);
        assert!(!format!("{:?}", token.clone()).contains(SECRET));
    }
}
