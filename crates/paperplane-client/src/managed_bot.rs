use paperplane_types::UserId;

use crate::{Bot, Error, InvalidToken, Token};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ManagedBotError {
    #[error("failed to get the token of managed bot {bot_id}: {source}")]
    Token {
        bot_id: UserId,
        #[source]
        source: Error,
    },
    #[error("telegram returned an invalid token for managed bot {bot_id}: {source}")]
    InvalidToken {
        bot_id: UserId,
        #[source]
        source: InvalidToken,
    },
    #[error("telegram returned the token of bot {actual} for managed bot {expected}")]
    UnexpectedBot { expected: UserId, actual: UserId },
}

impl Bot {
    pub async fn managed_bot(&self, user_id: impl Into<UserId>) -> Result<Self, ManagedBotError> {
        let bot_id = user_id.into();
        let raw = self
            .get_managed_bot_token(bot_id)
            .await
            .map_err(|source| ManagedBotError::Token { bot_id, source })?;
        let token =
            Token::parse(raw).map_err(|source| ManagedBotError::InvalidToken { bot_id, source })?;
        if token.bot_id() != bot_id {
            return Err(ManagedBotError::UnexpectedBot {
                expected: bot_id,
                actual: token.bot_id(),
            });
        }
        Ok(self.with_token(token))
    }
}
