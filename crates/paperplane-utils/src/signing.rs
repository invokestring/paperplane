use std::collections::BTreeMap;
use std::error::Error;
use std::str::FromStr;
use std::time::Duration;

use base64::alphabet::URL_SAFE;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use hmac::{Hmac, KeyInit, Mac};
use paperplane_types::UnixTime;
use sha2::Sha256;

pub(crate) const BASE64_URL: GeneralPurpose = GeneralPurpose::new(
    &URL_SAFE,
    GeneralPurposeConfig::new()
        .with_encode_padding(false)
        .with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ValidationError {
    #[error("field `{field}` is missing")]
    MissingField { field: &'static str },
    #[error("hash does not match the received data")]
    InvalidHash,
    #[error("signature does not match the received data")]
    InvalidSignature,
    #[error("field `{field}` has an invalid value")]
    InvalidField {
        field: &'static str,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}

#[derive(Debug, Default)]
pub(crate) struct Fields(BTreeMap<String, String>);

impl Fields {
    pub(crate) fn collect<K: AsRef<str>, V: AsRef<str>>(
        pairs: impl IntoIterator<Item = (K, V)>,
    ) -> Self {
        Self(
            pairs
                .into_iter()
                .map(|(key, value)| (key.as_ref().to_owned(), value.as_ref().to_owned()))
                .collect(),
        )
    }

    pub(crate) fn take(&mut self, field: &str) -> Option<String> {
        self.0.remove(field)
    }

    pub(crate) fn require(&mut self, field: &'static str) -> Result<String, ValidationError> {
        self.take(field)
            .ok_or(ValidationError::MissingField { field })
    }

    pub(crate) fn parse<T: FromStr>(&mut self, field: &'static str) -> Result<T, ValidationError>
    where
        T::Err: Error + Send + Sync + 'static,
    {
        parse_field(field, &self.require(field)?)
    }

    pub(crate) fn check_string(&self) -> String {
        self.0
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

pub(crate) fn parse_field<T: FromStr>(
    field: &'static str,
    value: &str,
) -> Result<T, ValidationError>
where
    T::Err: Error + Send + Sync + 'static,
{
    value
        .parse()
        .map_err(|source: T::Err| ValidationError::InvalidField {
            field,
            source: source.into(),
        })
}

pub(crate) fn hmac_sha256(key: &[u8], message: &[u8]) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key)
        .expect("HMAC-SHA256 accepts a key of any length, including an empty one");
    mac.update(message);
    mac
}

pub(crate) fn verify_hash(mac: Hmac<Sha256>, hash: &str) -> Result<(), ValidationError> {
    let expected = decode_hex(hash).ok_or(ValidationError::InvalidHash)?;
    mac.verify_slice(&expected)
        .map_err(|_| ValidationError::InvalidHash)
}

fn decode_hex(hex: &str) -> Option<Vec<u8>> {
    let (pairs, rest) = hex.as_bytes().as_chunks::<2>();
    if !rest.is_empty() {
        return None;
    }
    pairs
        .iter()
        .map(|[high, low]| {
            let high = char::from(*high).to_digit(16)?;
            let low = char::from(*low).to_digit(16)?;
            u8::try_from(high * 16 + low).ok()
        })
        .collect()
}

pub(crate) fn is_expired(auth_date: UnixTime, now: UnixTime, max_age: Duration) -> bool {
    i128::from(now.0) - i128::from(auth_date.0) > i128::from(max_age.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_is_decoded_in_either_case_and_rejected_when_odd_or_foreign() {
        assert_eq!(decode_hex("00ffAb"), Some(vec![0, 255, 171]));
        assert_eq!(decode_hex(""), Some(Vec::new()));
        for invalid in ["f", "0g", "яя", "0x10"] {
            assert_eq!(decode_hex(invalid), None, "{invalid}");
        }
    }

    #[test]
    fn the_check_string_lists_fields_in_key_order_on_separate_lines() {
        let mut fields = Fields::collect([("b", "2"), ("a", "1=x"), ("hash", "h"), ("c", "")]);
        assert_eq!(fields.take("hash").as_deref(), Some("h"));
        assert_eq!(fields.check_string(), "a=1=x\nb=2\nc=");
        assert_eq!(Fields::default().check_string(), "");
    }

    #[test]
    fn the_mac_matches_the_rfc_4231_reference_value() {
        let mac = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        assert!(
            verify_hash(
                mac,
                "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
            )
            .is_ok()
        );
        let mac = hmac_sha256(b"Jefe", b"what do ya want for nothing!");
        assert!(matches!(
            verify_hash(
                mac,
                "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
            ),
            Err(ValidationError::InvalidHash)
        ));
    }
}
