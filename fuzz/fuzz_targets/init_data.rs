#![no_main]

use std::collections::BTreeMap;
use std::sync::LazyLock;

use arbitrary::Unstructured;
use hmac::{Hmac, KeyInit, Mac};
use libfuzzer_sys::fuzz_target;
use paperplane_client::{Environment, Token};
use paperplane_fuzz::word;
use paperplane_types::UserId;
use paperplane_utils::{ValidationError, login_widget, web_app};
use sha2::{Digest, Sha256};

const SIGNED_FIELDS: [&str; 12] = [
    "query_id",
    "user",
    "receiver",
    "chat",
    "chat_type",
    "chat_instance",
    "start_param",
    "can_send_after",
    "auth_date",
    "signature",
    "id",
    "first_name",
];

static TOKEN: LazyLock<Token> = LazyLock::new(|| {
    "42:fuzz-init-data"
        .parse()
        .expect("the fuzzing token is well formed")
});

fuzz_target!(|data: &[u8]| {
    let mut source = Unstructured::new(data);
    let Ok(init_data) = word(&mut source) else {
        return;
    };
    accepts_any_init_data(&init_data);
    let Ok(fields) = fields(&mut source) else {
        return;
    };
    web_app_reads_what_it_verified(&fields);
    login_widget_reads_what_it_verified(&fields);
});

fn accepts_any_init_data(init_data: &str) {
    let _ = web_app::validate(init_data, &TOKEN);
    let _ = web_app::validate_signature(init_data, UserId(42), Environment::Production);
    let _ = web_app::validate_signature(init_data, UserId(42), Environment::Test);
    let _ = login_widget::validate(url::form_urlencoded::parse(init_data.as_bytes()), &TOKEN);
}

fn web_app_reads_what_it_verified(fields: &BTreeMap<String, String>) {
    let secret = mac(b"WebAppData", TOKEN.expose_secret().as_bytes());
    let init_data = signed(fields, &secret);
    let data = match web_app::validate(&init_data, &TOKEN) {
        Ok(data) => data,
        Err(error) => {
            assert!(
                !matches!(error, ValidationError::InvalidHash),
                "a correctly hashed init data must pass verification: {init_data:?}"
            );
            return;
        }
    };
    for (field, value) in [
        ("query_id", &data.query_id),
        ("chat_type", &data.chat_type),
        ("chat_instance", &data.chat_instance),
        ("start_param", &data.start_param),
        ("signature", &data.signature),
    ] {
        assert_eq!(
            value.as_deref(),
            fields.get(field).map(String::as_str),
            "`{field}` must be read back exactly as it was signed: {init_data:?}"
        );
    }
    assert_eq!(
        fields
            .get("auth_date")
            .and_then(|value| value.parse::<i64>().ok()),
        Some(data.auth_date.0),
        "`auth_date` must be read back exactly as it was signed: {init_data:?}"
    );
}

fn login_widget_reads_what_it_verified(fields: &BTreeMap<String, String>) {
    let secret = Sha256::digest(TOKEN.expose_secret().as_bytes());
    let init_data = signed(fields, &secret);
    let pairs = url::form_urlencoded::parse(init_data.as_bytes());
    let data = match login_widget::validate(pairs, &TOKEN) {
        Ok(data) => data,
        Err(error) => {
            assert!(
                !matches!(error, ValidationError::InvalidHash),
                "a correctly hashed login widget payload must pass verification: {init_data:?}"
            );
            return;
        }
    };
    assert_eq!(
        fields.get("first_name").map(String::as_str),
        Some(data.first_name.as_str()),
        "`first_name` must be read back exactly as it was signed: {init_data:?}"
    );
    assert_eq!(
        fields.get("id").and_then(|value| value.parse::<i64>().ok()),
        Some(data.id.0),
        "`id` must be read back exactly as it was signed: {init_data:?}"
    );
}

fn signed(fields: &BTreeMap<String, String>, secret: &[u8]) -> String {
    let check = fields
        .iter()
        .map(|(field, value)| format!("{field}={value}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut query = url::form_urlencoded::Serializer::new(String::new());
    for (field, value) in fields {
        query.append_pair(field, value);
    }
    query.append_pair("hash", &hex(&mac(secret, check.as_bytes())));
    query.finish()
}

fn fields(source: &mut Unstructured<'_>) -> arbitrary::Result<BTreeMap<String, String>> {
    let mut fields = BTreeMap::new();
    for _ in 0..source.int_in_range(0..=6)? {
        fields.insert((*source.choose(&SIGNED_FIELDS)?).to_owned(), word(source)?);
    }
    Ok(fields)
}

fn mac(key: &[u8], message: &[u8]) -> Vec<u8> {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key)
        .expect("HMAC-SHA256 accepts a key of any length");
    mac.update(message);
    mac.finalize().into_bytes().to_vec()
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: [u8; 16] = *b"0123456789abcdef";
    let mut hex = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        hex.push(char::from(DIGITS[usize::from(byte >> 4)]));
        hex.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    hex
}
