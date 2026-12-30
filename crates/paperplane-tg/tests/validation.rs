#![cfg(feature = "utils")]

use paperplane::prelude::*;

#[test]
fn the_prelude_validates_web_app_and_login_widget_data_with_the_bot_token() {
    let token: Token = "42:AAbbCC_secret-token".parse().unwrap();
    let init_data = "auth_date=1700000000&user=not+json&hash=9a8f30a3e02c2669863f3c2544a6634d6a41942d2d0dfdedce78faec5a21474d";
    assert!(matches!(
        web_app::validate(init_data, &token),
        Err(ValidationError::InvalidField { field: "user", .. })
    ));
    assert!(matches!(
        web_app::validate_signature(
            init_data,
            token.bot_id(),
            paperplane::client::Environment::Test
        ),
        Err(ValidationError::MissingField { field: "signature" })
    ));
    let widget = [
        ("id", "279058397"),
        ("first_name", "Анна"),
        ("username", "anna"),
        ("photo_url", "https://t.me/i/userpic/320/anna.jpg"),
        ("auth_date", "1700000000"),
        (
            "hash",
            "f5b4733d38fd32552ff672959032cd7c6d9ba2566b29ed52f8ee475dbcbae1f8",
        ),
    ];
    let login = login_widget::validate(widget, &token).unwrap();
    assert_eq!(login.id, UserId(279_058_397));
    assert!(login.is_expired(UnixTime(1_700_090_000), std::time::Duration::from_hours(24)));
    let failure = propagate(&token).unwrap_err();
    assert!(failure.is::<ValidationError>());
    assert!(!failure.to_string().contains("secret"));
}

fn propagate(token: &Token) -> paperplane::Result<UserId> {
    let data = web_app::validate("auth_date=1&hash=00", token)?;
    Ok(data.user.ok_or("no user")?.id)
}
