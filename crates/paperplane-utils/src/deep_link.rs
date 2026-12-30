use base64::Engine as _;

use crate::signing::BASE64_URL;

const START_PAYLOAD_LIMIT: usize = 64;
const STARTAPP_PAYLOAD_LIMIT: usize = 512;
const USERNAME_LIMIT: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum DeepLinkError {
    #[error("bot username `{username}` must contain 1 to 32 characters from A-Z, a-z, 0-9 and _")]
    InvalidUsername { username: String },
    #[error("deep link payload contains {length} characters, exceeding the limit of {limit}")]
    PayloadTooLong { length: usize, limit: usize },
    #[error("deep link payload contains `{character}`, only A-Z, a-z, 0-9, _ and - are allowed")]
    InvalidPayloadCharacter { character: char },
    #[error("deep link payload is not valid base64url")]
    InvalidEncoding {
        #[source]
        source: base64::DecodeError,
    },
}

pub fn start(
    bot_username: impl AsRef<str>,
    payload: impl AsRef<str>,
) -> Result<String, DeepLinkError> {
    let payload = payload.as_ref();
    if payload.is_empty() {
        bot_link(bot_username.as_ref())
    } else {
        link(bot_username.as_ref(), "start", payload, START_PAYLOAD_LIMIT)
    }
}

pub fn startgroup(
    bot_username: impl AsRef<str>,
    payload: impl AsRef<str>,
) -> Result<String, DeepLinkError> {
    link(
        bot_username.as_ref(),
        "startgroup",
        payload.as_ref(),
        START_PAYLOAD_LIMIT,
    )
}

pub fn startapp(
    bot_username: impl AsRef<str>,
    payload: impl AsRef<str>,
) -> Result<String, DeepLinkError> {
    link(
        bot_username.as_ref(),
        "startapp",
        payload.as_ref(),
        STARTAPP_PAYLOAD_LIMIT,
    )
}

#[must_use]
pub fn encode_payload(data: impl AsRef<[u8]>) -> String {
    BASE64_URL.encode(data)
}

pub fn decode_payload(payload: &str) -> Result<Vec<u8>, DeepLinkError> {
    BASE64_URL
        .decode(payload)
        .map_err(|source| DeepLinkError::InvalidEncoding { source })
}

fn bot_link(bot_username: &str) -> Result<String, DeepLinkError> {
    let username = bot_username.strip_prefix('@').unwrap_or(bot_username);
    let valid = (1..=USERNAME_LIMIT).contains(&username.len())
        && username
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
    if valid {
        Ok(format!("https://t.me/{username}"))
    } else {
        Err(DeepLinkError::InvalidUsername {
            username: username.to_owned(),
        })
    }
}

fn link(
    bot_username: &str,
    parameter: &str,
    payload: &str,
    limit: usize,
) -> Result<String, DeepLinkError> {
    let bot = bot_link(bot_username)?;
    let invalid = payload
        .chars()
        .find(|character| !character.is_ascii_alphanumeric() && !matches!(character, '_' | '-'));
    if let Some(character) = invalid {
        return Err(DeepLinkError::InvalidPayloadCharacter { character });
    }
    if payload.len() > limit {
        return Err(DeepLinkError::PayloadTooLong {
            length: payload.len(),
            limit,
        });
    }
    if payload.is_empty() {
        Ok(format!("{bot}?{parameter}"))
    } else {
        Ok(format!("{bot}?{parameter}={payload}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_username_is_validated_without_its_optional_at_sign() {
        assert_eq!(bot_link("@bot_1"), Ok("https://t.me/bot_1".to_owned()));
        assert_eq!(
            bot_link("@@bot"),
            Err(DeepLinkError::InvalidUsername {
                username: "@bot".to_owned()
            })
        );
    }

    #[test]
    fn the_character_check_comes_before_the_length_check() {
        assert_eq!(
            link("bot", "start", &"я".repeat(100), 64),
            Err(DeepLinkError::InvalidPayloadCharacter { character: 'я' })
        );
        assert_eq!(link("bot", "x", "", 0), Ok("https://t.me/bot?x".to_owned()));
    }
}
