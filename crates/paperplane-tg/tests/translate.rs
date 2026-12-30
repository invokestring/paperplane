#![cfg(feature = "i18n")]

use paperplane::prelude::*;

fn catalog() -> I18n {
    I18n::from_dir(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/locales"
    ))
    .unwrap()
    .default_locale("ru")
}

#[test]
fn t_formats_a_checked_message_with_its_arguments() {
    let i18n = catalog();
    let name = String::from("Анна");
    assert_eq!(t!(i18n, "greeting", name = name), "Привет, Анна!");
    let english = i18n.with_locale("en");
    assert_eq!(t!(english, "greeting", name = "Bob"), "Hello, Bob!");
    assert_eq!(t!(&english, "greeting", name = "Bob"), "Hello, Bob!");
}

#[test]
fn plural_forms_follow_the_rules_of_each_locale() {
    let i18n = catalog();
    let russian: Vec<String> = [1, 3, 5, 21]
        .into_iter()
        .map(|count| t!(i18n, "unread", count = count))
        .collect();
    assert_eq!(
        russian,
        [
            "1 непрочитанное сообщение",
            "3 непрочитанных сообщения",
            "5 непрочитанных сообщений",
            "21 непрочитанное сообщение",
        ]
    );
    let english = i18n.with_locale("en");
    assert_eq!(t!(english, "unread", count = 1), "1 unread message");
    assert_eq!(t!(english, "unread", count = 2), "2 unread messages");
}
