use paperplane_i18n::{Argument, I18n, I18nError};

const RU: &str = "greeting = Привет, { $name }!\n";
const EN: &str = "greeting = Hello, { $name }!\n";

fn catalog() -> I18n {
    I18n::from_sources([("ru", RU), ("en", EN)])
        .unwrap()
        .default_locale("ru")
}

#[test]
fn try_default_locale_reports_an_unknown_locale_instead_of_keeping_the_previous_one() {
    let chosen = catalog().try_default_locale("en").unwrap();
    assert_eq!(chosen.locale(), "en");
    let error = catalog().try_default_locale("de").unwrap_err();
    assert!(matches!(error, I18nError::UnknownLocale { ref locale } if locale == "de"));
    assert_eq!(catalog().default_locale("de").locale(), "ru");
}

#[test]
fn try_with_locale_reports_an_unknown_locale_instead_of_falling_back() {
    let i18n = catalog();
    assert_eq!(i18n.try_with_locale("en").unwrap().locale(), "en");
    assert_eq!(i18n.try_with_locale("en-US").unwrap().locale(), "en");
    let error = i18n.try_with_locale("xx").unwrap_err();
    assert!(matches!(error, I18nError::UnknownLocale { ref locale } if locale == "xx"));
    assert_eq!(i18n.with_locale("xx").locale(), "ru");
}

#[test]
fn html_arguments_are_escaped_while_plain_arguments_stay_verbatim() {
    let english = catalog().try_with_locale("en").unwrap();
    assert_eq!(
        english.message("greeting", &[("name", Argument::html("<b>Bob</b>"))]),
        "Hello, &lt;b&gt;Bob&lt;/b&gt;!"
    );
    assert_eq!(
        english.message("greeting", &[("name", Argument::from("<b>Bob</b>"))]),
        "Hello, <b>Bob</b>!"
    );
}
