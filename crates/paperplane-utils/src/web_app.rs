use std::time::Duration;

use base64::Engine as _;
use ed25519_dalek::{Signature, VerifyingKey};
use hmac::Mac;
use paperplane_client::{Environment, Token};
use paperplane_types::{ChatId, UnixTime, UserId};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::signing::{BASE64_URL, Fields, hmac_sha256, is_expired, parse_field, verify_hash};

pub use crate::signing::ValidationError;

const PRODUCTION_PUBLIC_KEY: [u8; 32] = [
    0xe7, 0xbf, 0x03, 0xa2, 0xfa, 0x46, 0x02, 0xaf, 0x45, 0x80, 0x70, 0x3d, 0x88, 0xdd, 0xa5, 0xbb,
    0x59, 0xf3, 0x2e, 0xd8, 0xb0, 0x2a, 0x56, 0xc1, 0x87, 0xfe, 0x7d, 0x34, 0xca, 0xed, 0x24, 0x2d,
];
const TEST_PUBLIC_KEY: [u8; 32] = [
    0x40, 0x05, 0x50, 0x58, 0xa4, 0xee, 0x38, 0x15, 0x6a, 0x06, 0x56, 0x2e, 0x52, 0xee, 0xce, 0x92,
    0xa7, 0x71, 0xbc, 0xd8, 0x34, 0x6a, 0x8c, 0x46, 0x15, 0xcb, 0x73, 0x76, 0xed, 0xdf, 0x72, 0xec,
];

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WebAppInitData {
    pub query_id: Option<String>,
    pub user: Option<WebAppUser>,
    pub receiver: Option<WebAppUser>,
    pub chat: Option<WebAppChat>,
    pub chat_type: Option<String>,
    pub chat_instance: Option<String>,
    pub start_param: Option<String>,
    pub can_send_after: Option<i64>,
    pub auth_date: UnixTime,
    pub hash: Option<String>,
    pub signature: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct WebAppUser {
    pub id: UserId,
    pub is_bot: Option<bool>,
    pub first_name: String,
    pub last_name: Option<String>,
    pub username: Option<String>,
    pub language_code: Option<String>,
    pub is_premium: Option<bool>,
    pub added_to_attachment_menu: Option<bool>,
    pub allows_write_to_pm: Option<bool>,
    pub photo_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct WebAppChat {
    pub id: ChatId,
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    pub username: Option<String>,
    pub photo_url: Option<String>,
}

impl WebAppInitData {
    pub fn is_expired(&self, now: UnixTime, max_age: Duration) -> bool {
        is_expired(self.auth_date, now, max_age)
    }
}

pub fn validate(init_data: &str, token: &Token) -> Result<WebAppInitData, ValidationError> {
    let mut fields = received(init_data);
    let hash = fields.require("hash")?;
    let secret = hmac_sha256(b"WebAppData", token.expose_secret().as_bytes())
        .finalize()
        .into_bytes();
    let mac = hmac_sha256(&secret, fields.check_string().as_bytes());
    verify_hash(mac, &hash)?;
    init_data_from(fields, Some(hash))
}

pub fn validate_signature(
    init_data: &str,
    bot_id: UserId,
    environment: Environment,
) -> Result<WebAppInitData, ValidationError> {
    let public_key = match environment {
        Environment::Production => &PRODUCTION_PUBLIC_KEY,
        Environment::Test => &TEST_PUBLIC_KEY,
        _ => return Err(ValidationError::InvalidSignature),
    };
    validate_signature_with_key(init_data, bot_id, public_key)
}

pub fn validate_signature_with_key(
    init_data: &str,
    bot_id: UserId,
    public_key: &[u8; 32],
) -> Result<WebAppInitData, ValidationError> {
    let mut fields = received(init_data);
    let hash = fields.take("hash");
    let encoded = fields.require("signature")?;
    let message = format!("{bot_id}:WebAppData\n{}", fields.check_string());
    verify_signature(public_key, message.as_bytes(), &encoded)
        .ok_or(ValidationError::InvalidSignature)?;
    let mut data = init_data_from(fields, hash)?;
    data.signature = Some(encoded);
    Ok(data)
}

fn verify_signature(public_key: &[u8; 32], message: &[u8], encoded: &str) -> Option<()> {
    let signature = BASE64_URL.decode(encoded).ok()?;
    let signature = Signature::from_slice(&signature).ok()?;
    VerifyingKey::from_bytes(public_key)
        .ok()?
        .verify_strict(message, &signature)
        .ok()
}

fn received(init_data: &str) -> Fields {
    Fields::collect(url::form_urlencoded::parse(init_data.as_bytes()))
}

fn init_data_from(
    mut fields: Fields,
    hash: Option<String>,
) -> Result<WebAppInitData, ValidationError> {
    Ok(WebAppInitData {
        auth_date: UnixTime(fields.parse("auth_date")?),
        query_id: fields.take("query_id"),
        user: json(&mut fields, "user")?,
        receiver: json(&mut fields, "receiver")?,
        chat: json(&mut fields, "chat")?,
        chat_type: fields.take("chat_type"),
        chat_instance: fields.take("chat_instance"),
        start_param: fields.take("start_param"),
        can_send_after: fields
            .take("can_send_after")
            .map(|value| parse_field("can_send_after", &value))
            .transpose()?,
        signature: fields.take("signature"),
        hash,
    })
}

fn json<T: DeserializeOwned>(
    fields: &mut Fields,
    field: &'static str,
) -> Result<Option<T>, ValidationError> {
    fields
        .take(field)
        .map(|value| {
            serde_json::from_str(&value).map_err(|source| ValidationError::InvalidField {
                field,
                source: source.into(),
            })
        })
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telegram_public_keys_are_valid_ed25519_points_matching_the_published_hex() {
        let published = |hex: &str| -> Vec<u8> {
            (0..hex.len() / 2)
                .map(|index| u8::from_str_radix(&hex[2 * index..2 * index + 2], 16).unwrap())
                .collect()
        };
        assert_eq!(
            published("e7bf03a2fa4602af4580703d88dda5bb59f32ed8b02a56c187fe7d34caed242d"),
            PRODUCTION_PUBLIC_KEY
        );
        assert_eq!(
            published("40055058a4ee38156a06562e52eece92a771bcd8346a8c4615cb7376eddf72ec"),
            TEST_PUBLIC_KEY
        );
        for key in [&PRODUCTION_PUBLIC_KEY, &TEST_PUBLIC_KEY] {
            assert!(VerifyingKey::from_bytes(key).is_ok());
        }
    }

    #[test]
    fn received_fields_are_url_decoded_before_signing() {
        let fields = received("b=%D1%8F+1&a=x%3Dy&a=z");
        assert_eq!(fields.check_string(), "a=z\nb=я 1");
    }
}
