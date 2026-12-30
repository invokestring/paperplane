use std::error::Error;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::{Signer as _, SigningKey};
use paperplane_client::{Environment, Token};
use paperplane_types::{UnixTime, UserId};
use paperplane_utils::{ValidationError, login_widget, web_app};
use proptest::prelude::*;

const TOKEN: &str = "42:AAbbCC_secret-token";
const USER: &str = "%7B%22id%22%3A279058397%2C%22first_name%22%3A%22%D0%90%D0%BD%D0%BD%D0%B0%22%2C%22last_name%22%3A%22%D0%9A%22%2C%22username%22%3A%22anna%22%2C%22language_code%22%3A%22ru%22%2C%22is_premium%22%3Atrue%2C%22allows_write_to_pm%22%3Atrue%7D";
const FULL_HASH: &str = "f1170e6dc0cbf7f2aee171719b4b8496a506edfd2a40dfbac1cfcbc5919abe8d";
const LOGIN_HASH: &str = "f5b4733d38fd32552ff672959032cd7c6d9ba2566b29ed52f8ee475dbcbae1f8";

fn token() -> Token {
    TOKEN.parse().unwrap()
}

fn full_init_data(start_param: &str, hash: &str) -> String {
    format!(
        "auth_date=1700000000&query_id=AAHdF6IQAAAAAN0XohDhrOrc&user={USER}&chat_type=private&chat_instance=-123&start_param={start_param}&hash={hash}"
    )
}

fn login_fields(first_name: &str, hash: &str) -> Vec<(String, String)> {
    [
        ("id", "279058397"),
        ("first_name", first_name),
        ("username", "anna"),
        ("photo_url", "https://t.me/i/userpic/320/anna.jpg"),
        ("auth_date", "1700000000"),
        ("hash", hash),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_owned(), value.to_owned()))
    .collect()
}

#[test]
fn init_data_signed_with_the_bot_token_is_parsed_into_typed_fields() {
    let data = web_app::validate(&full_init_data("ref_7", FULL_HASH), &token()).unwrap();
    assert_eq!(data.auth_date, UnixTime(1_700_000_000));
    assert_eq!(data.query_id.as_deref(), Some("AAHdF6IQAAAAAN0XohDhrOrc"));
    assert_eq!(data.chat_type.as_deref(), Some("private"));
    assert_eq!(data.chat_instance.as_deref(), Some("-123"));
    assert_eq!(data.start_param.as_deref(), Some("ref_7"));
    assert_eq!(data.hash.as_deref(), Some(FULL_HASH));
    assert_eq!(data.signature, None);
    assert_eq!(data.can_send_after, None);
    assert!(data.receiver.is_none() && data.chat.is_none());
    let user = data.user.unwrap();
    assert_eq!(user.id, UserId(279_058_397));
    assert_eq!(user.first_name, "Анна");
    assert_eq!(user.last_name.as_deref(), Some("К"));
    assert_eq!(user.username.as_deref(), Some("anna"));
    assert_eq!(user.language_code.as_deref(), Some("ru"));
    assert_eq!(user.is_premium, Some(true));
    assert_eq!(user.allows_write_to_pm, Some(true));
    assert_eq!(user.is_bot, None);
    assert_eq!(user.photo_url, None);
}

#[test]
fn the_signature_field_and_unknown_fields_take_part_in_the_hash() {
    let init_data = format!(
        "auth_date=1700000000&user={USER}&signature=c2lnbmF0dXJl&future_field=a+b%26c%3Dd&chat=%7B%22id%22%3A-1001234567890%2C%22type%22%3A%22supergroup%22%2C%22title%22%3A%22%D0%9A%D0%BB%D1%83%D0%B1%22%7D&can_send_after=30&hash=9470c6672d8ec7c9e5902ecd070716cbbdb82896a9b11324d6b0dce8f8b27f4a"
    );
    let data = web_app::validate(&init_data, &token()).unwrap();
    assert_eq!(data.signature.as_deref(), Some("c2lnbmF0dXJl"));
    assert_eq!(data.can_send_after, Some(30));
    let chat = data.chat.unwrap();
    assert_eq!(chat.id.0, -1_001_234_567_890);
    assert_eq!(chat.kind, "supergroup");
    assert_eq!(chat.title, "Клуб");
    let without_unknown = init_data.replace("&future_field=a+b%26c%3Dd", "");
    assert!(matches!(
        web_app::validate(&without_unknown, &token()),
        Err(ValidationError::InvalidHash)
    ));
}

#[test]
fn tampered_data_foreign_tokens_and_malformed_hashes_are_rejected() {
    let other_token: Token = "42:another-secret".parse().unwrap();
    let cases = [
        (full_init_data("ref_8", FULL_HASH), token()),
        (full_init_data("ref_7", FULL_HASH), other_token),
        (
            full_init_data("ref_7", &FULL_HASH.replace('f', "e")),
            token(),
        ),
        (full_init_data("ref_7", &FULL_HASH[..62]), token()),
        (full_init_data("ref_7", "zz"), token()),
        (full_init_data("ref_7", &"я".repeat(32)), token()),
        (full_init_data("ref_7", ""), token()),
    ];
    for (init_data, token) in cases {
        let error = web_app::validate(&init_data, &token).unwrap_err();
        assert!(matches!(error, ValidationError::InvalidHash), "{init_data}");
        for rendered in [error.to_string(), format!("{error:?}")] {
            assert!(!rendered.contains("secret"), "{rendered}");
        }
    }
    assert!(
        web_app::validate(
            &full_init_data("ref_7", &FULL_HASH.to_uppercase()),
            &token()
        )
        .is_ok()
    );
}

#[test]
fn a_repeated_field_never_smuggles_a_value_past_the_hash() {
    let evil = "%7B%22id%22%3A1%2C%22first_name%22%3A%22Evil%22%7D";
    let signed = full_init_data("ref_7", FULL_HASH);
    let ignored = web_app::validate(&format!("user={evil}&{signed}"), &token()).unwrap();
    assert_eq!(ignored.user.unwrap().first_name, "Анна");
    assert!(matches!(
        web_app::validate(&format!("{signed}&user={evil}"), &token()),
        Err(ValidationError::InvalidHash)
    ));
    let login = login_fields("Анна", LOGIN_HASH);
    let appended = login
        .iter()
        .cloned()
        .chain([("first_name".to_owned(), "Evil".to_owned())]);
    assert!(matches!(
        login_widget::validate(appended, &token()),
        Err(ValidationError::InvalidHash)
    ));
}

#[test]
fn missing_or_malformed_fields_are_reported_by_name_after_the_hash_is_verified() {
    let no_hash = full_init_data("ref_7", FULL_HASH).replace(&format!("&hash={FULL_HASH}"), "");
    assert!(matches!(
        web_app::validate(&no_hash, &token()),
        Err(ValidationError::MissingField { field: "hash" })
    ));
    assert!(matches!(
        web_app::validate("", &token()),
        Err(ValidationError::MissingField { field: "hash" })
    ));
    let without_auth_date = format!(
        "query_id=q&user={USER}&hash=0d95bedd2552c2012db02750a521eefeedf3b65c52ca335671111b4c43e16fbe"
    );
    assert!(matches!(
        web_app::validate(&without_auth_date, &token()),
        Err(ValidationError::MissingField { field: "auth_date" })
    ));
    let broken_user = "auth_date=1700000000&user=not+json&hash=9a8f30a3e02c2669863f3c2544a6634d6a41942d2d0dfdedce78faec5a21474d";
    let error = web_app::validate(broken_user, &token()).unwrap_err();
    assert!(matches!(
        error,
        ValidationError::InvalidField { field: "user", .. }
    ));
    assert!(error.source().unwrap().is::<serde_json::Error>());
    let broken_auth_date = "auth_date=%D0%B2%D1%87%D0%B5%D1%80%D0%B0&hash=a2a6199b205b207fd6a210f8ac21da3d8ee143e389d9ddce961c171f8adcbea5";
    assert!(matches!(
        web_app::validate(broken_auth_date, &token()),
        Err(ValidationError::InvalidField {
            field: "auth_date",
            ..
        })
    ));
}

fn signed_for_third_parties(key: &SigningKey, bot_id: i64, start_param: &str) -> String {
    let check_string =
        format!("{bot_id}:WebAppData\nauth_date=1700000000\nquery_id=q\nstart_param={start_param}");
    let signature = URL_SAFE_NO_PAD.encode(key.sign(check_string.as_bytes()).to_bytes());
    format!(
        "query_id=q&start_param={start_param}&auth_date=1700000000&signature={signature}&hash=ignored"
    )
}

#[test]
fn third_parties_verify_the_ed25519_signature_without_the_bot_token() {
    let key = SigningKey::from_bytes(&[7; 32]);
    let public_key = key.verifying_key().to_bytes();
    let init_data = signed_for_third_parties(&key, 42, "ref_7");
    let data = web_app::validate_signature_with_key(&init_data, UserId(42), &public_key).unwrap();
    assert_eq!(data.start_param.as_deref(), Some("ref_7"));
    assert_eq!(data.auth_date, UnixTime(1_700_000_000));
    assert_eq!(data.hash.as_deref(), Some("ignored"));
    assert!(data.signature.is_some());
    let rejected = [
        web_app::validate_signature_with_key(&init_data, UserId(43), &public_key),
        web_app::validate_signature_with_key(
            &init_data.replace("ref_7", "ref_8"),
            UserId(42),
            &public_key,
        ),
        web_app::validate_signature_with_key(
            &init_data,
            UserId(42),
            &SigningKey::from_bytes(&[8; 32]).verifying_key().to_bytes(),
        ),
        web_app::validate_signature_with_key(
            &init_data.replace("&signature=", "&signature=AAAA"),
            UserId(42),
            &public_key,
        ),
        web_app::validate_signature_with_key(
            "auth_date=1&signature=%21%21",
            UserId(42),
            &public_key,
        ),
        web_app::validate_signature_with_key(&init_data, UserId(42), &[0xff; 32]),
        web_app::validate_signature(&init_data, UserId(42), Environment::Production),
        web_app::validate_signature(&init_data, UserId(42), Environment::Test),
    ];
    for result in rejected {
        assert!(matches!(result, Err(ValidationError::InvalidSignature)));
    }
    assert!(matches!(
        web_app::validate_signature("auth_date=1&hash=x", UserId(42), Environment::Production),
        Err(ValidationError::MissingField { field: "signature" })
    ));
}

#[test]
fn login_widget_data_is_verified_with_the_sha256_of_the_token() {
    let data = login_widget::validate(login_fields("Анна", LOGIN_HASH), &token()).unwrap();
    assert_eq!(data.id, UserId(279_058_397));
    assert_eq!(data.first_name, "Анна");
    assert_eq!(data.last_name, None);
    assert_eq!(data.username.as_deref(), Some("anna"));
    assert_eq!(
        data.photo_url.as_deref(),
        Some("https://t.me/i/userpic/320/anna.jpg")
    );
    assert_eq!(data.auth_date, UnixTime(1_700_000_000));
    assert_eq!(data.hash, LOGIN_HASH);
    let borrowed = [("id", "5"), ("auth_date", "1700000000")];
    assert!(matches!(
        login_widget::validate(borrowed, &token()),
        Err(ValidationError::MissingField { field: "hash" })
    ));
    assert!(matches!(
        login_widget::validate(login_fields("Инна", LOGIN_HASH), &token()),
        Err(ValidationError::InvalidHash)
    ));
    assert!(matches!(
        login_widget::validate(
            login_fields("Анна", LOGIN_HASH),
            &"42:another-secret".parse().unwrap()
        ),
        Err(ValidationError::InvalidHash)
    ));
    let without_name = [
        ("id", "5"),
        ("auth_date", "1700000000"),
        (
            "hash",
            "ba4951f982d72bf1157b1be23cb80e339730756e769e8d150d98260625208034",
        ),
    ];
    assert!(matches!(
        login_widget::validate(without_name, &token()),
        Err(ValidationError::MissingField {
            field: "first_name"
        })
    ));
    let bad_id = [
        ("id", "five"),
        ("first_name", "A"),
        ("auth_date", "1700000000"),
        (
            "hash",
            "79445be58724e3767276b6eaebd2992dd05fd17ed875c8b62a6adc2ac52914c1",
        ),
    ];
    assert!(matches!(
        login_widget::validate(bad_id, &token()),
        Err(ValidationError::InvalidField { field: "id", .. })
    ));
}

#[test]
fn freshness_is_checked_against_an_explicit_clock() {
    let web_app = web_app::validate(&full_init_data("ref_7", FULL_HASH), &token()).unwrap();
    let login = login_widget::validate(login_fields("Анна", LOGIN_HASH), &token()).unwrap();
    let hour = Duration::from_secs(3600);
    for (now, expired) in [
        (1_700_000_000, false),
        (1_700_003_600, false),
        (1_700_003_601, true),
        (1_699_999_000, false),
        (i64::MAX, true),
        (i64::MIN, false),
    ] {
        assert_eq!(web_app.is_expired(UnixTime(now), hour), expired, "{now}");
        assert_eq!(login.is_expired(UnixTime(now), hour), expired, "{now}");
    }
    assert!(!web_app.is_expired(UnixTime(i64::MAX), Duration::MAX));
}

proptest! {
    #[test]
    fn arbitrary_input_is_rejected_without_panicking(
        init_data in prop_oneof![
            any::<String>(),
            "((auth_date|hash|signature|user|x)=[a-f0-9%{}\"+_-]{0,70}&?){0,6}",
        ],
        key in any::<[u8; 32]>(),
    ) {
        prop_assert!(web_app::validate(&init_data, &token()).is_err());
        prop_assert!(web_app::validate_signature_with_key(&init_data, UserId(42), &key).is_err());
        prop_assert!(web_app::validate_signature(&init_data, UserId(42), Environment::Test).is_err());
        let fields: Vec<(String, String)> = url_pairs(&init_data);
        prop_assert!(login_widget::validate(fields, &token()).is_err());
    }
}

fn url_pairs(query: &str) -> Vec<(String, String)> {
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect()
}
