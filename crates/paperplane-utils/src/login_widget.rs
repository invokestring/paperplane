use std::time::Duration;

use paperplane_client::Token;
use paperplane_types::{UnixTime, UserId};
use sha2::{Digest, Sha256};

use crate::signing::{Fields, hmac_sha256, is_expired, verify_hash};

pub use crate::signing::ValidationError;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct LoginWidgetData {
    pub id: UserId,
    pub first_name: String,
    pub last_name: Option<String>,
    pub username: Option<String>,
    pub photo_url: Option<String>,
    pub auth_date: UnixTime,
    pub hash: String,
}

impl LoginWidgetData {
    pub fn is_expired(&self, now: UnixTime, max_age: Duration) -> bool {
        is_expired(self.auth_date, now, max_age)
    }
}

pub fn validate<K: AsRef<str>, V: AsRef<str>>(
    fields: impl IntoIterator<Item = (K, V)>,
    token: &Token,
) -> Result<LoginWidgetData, ValidationError> {
    let mut fields = Fields::collect(fields);
    let hash = fields.require("hash")?;
    let secret = Sha256::digest(token.expose_secret().as_bytes());
    let mac = hmac_sha256(&secret, fields.check_string().as_bytes());
    verify_hash(mac, &hash)?;
    Ok(LoginWidgetData {
        id: UserId(fields.parse("id")?),
        first_name: fields.require("first_name")?,
        last_name: fields.take("last_name"),
        username: fields.take("username"),
        photo_url: fields.take("photo_url"),
        auth_date: UnixTime(fields.parse("auth_date")?),
        hash,
    })
}
