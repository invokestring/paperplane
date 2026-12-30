use std::sync::{Arc, Mutex};

use paperplane_client::Bot;
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{
    BotCommands, CommandMatch, Dispatcher, HandlerError, HandlerResult, Router,
};
use paperplane_i18n::{Argument, I18n, I18nError};
use paperplane_test::MockTransport;
use paperplane_types::{BotCommand, Update};
use serde_json::json;

const RU: &str = "greeting = Привет, { $name }!\nunread = Непрочитанных: { $count }\nonly-ru = Только по-русски\ncommand-start = Начать заново\n";
const EN: &str =
    "greeting = Hello, { $name }!\nunread = Unread: { $count }\ncommand-start = Start over\n";

fn catalog() -> I18n {
    I18n::from_sources([("ru", RU), ("en", EN)])
        .unwrap()
        .default_locale("ru")
}

fn bot() -> Bot {
    Bot::with_transport("42:i18n-secret".parse().unwrap(), MockTransport::new([])).build()
}

fn message(language_code: Option<&str>) -> Update {
    let mut from = json!({"id": 7, "is_bot": false, "first_name": "Анна"});
    if let Some(code) = language_code {
        from["language_code"] = json!(code);
    }
    serde_json::from_value(json!({
        "update_id": 1,
        "message": {"message_id": 1, "date": 1, "chat": {"id": 7, "type": "private"}, "from": from, "text": "hi"}
    }))
    .unwrap()
}

type Seen = Arc<Mutex<Vec<String>>>;

async fn greet(i18n: I18n, seen: paperplane_dispatch::Data<Seen>) -> HandlerResult {
    let line = format!(
        "{} {}",
        i18n.locale(),
        i18n.message("greeting", &[("name", Argument::from("Анна"))])
    );
    seen.lock().unwrap().push(line);
    Ok(())
}

async fn greetings(i18n: I18n, codes: &[Option<&str>]) -> Vec<String> {
    let seen = Seen::default();
    let dispatcher = Dispatcher::new(Router::new().message(any(), greet))
        .data(Arc::clone(&seen))
        .extension(i18n);
    for code in codes {
        dispatcher.feed(bot(), message(*code)).await.unwrap();
    }
    seen.lock().unwrap().clone()
}

#[tokio::test]
async fn the_locale_follows_the_users_language_with_a_regional_and_a_default_fallback() {
    let lines = greetings(
        catalog(),
        &[Some("en"), Some("en-US"), Some("EN_gb"), Some("de"), None],
    )
    .await;
    assert_eq!(
        lines,
        [
            "en Hello, Анна!",
            "en Hello, Анна!",
            "en Hello, Анна!",
            "ru Привет, Анна!",
            "ru Привет, Анна!",
        ]
    );
}

#[tokio::test]
async fn a_custom_function_chooses_the_locale_before_the_users_language() {
    let i18n =
        catalog().locale_with(|update: &Update| (update.update_id == 1).then(|| "en".to_owned()));
    assert_eq!(greetings(i18n, &[Some("ru")]).await, ["en Hello, Анна!"]);
    let unknown = catalog().locale_with(|_: &Update| Some("fr".to_owned()));
    assert_eq!(greetings(unknown, &[Some("en")]).await, ["en Hello, Анна!"]);
}

#[test]
fn arguments_are_inserted_without_unicode_isolation_marks() {
    let english = catalog().with_locale("en");
    assert_eq!(
        english.message("unread", &[("count", Argument::from(3))]),
        "Unread: 3"
    );
    assert_eq!(
        english.message("greeting", &[("name", Argument::from(String::from("Bob")))]),
        "Hello, Bob!"
    );
}

#[test]
fn a_message_missing_in_the_chosen_locale_comes_from_the_default_and_then_the_key() {
    let english = catalog().with_locale("en");
    assert_eq!(english.message("only-ru", &[]), "Только по-русски");
    assert_eq!(
        english.message("missing-everywhere", &[]),
        "missing-everywhere"
    );
    assert_eq!(catalog().with_locale("xx").locale(), "ru");
}

#[test]
fn locales_are_listed_and_an_unknown_default_keeps_the_first_loaded_locale() {
    let i18n = catalog();
    assert_eq!(i18n.locales().collect::<Vec<_>>(), ["en", "ru"]);
    assert_eq!(i18n.locale(), "ru");
    let first = I18n::from_sources([("ru", RU), ("en", EN)]).unwrap();
    assert_eq!(first.locale(), "en");
    assert_eq!(first.default_locale("de").locale(), "en");
}

#[test]
fn broken_sources_are_errors_that_name_the_locale() {
    let broken = I18n::from_sources([("ru", "greeting = {")]).unwrap_err();
    assert!(matches!(broken, I18nError::Syntax { ref locale, .. } if locale == "ru"));
    let duplicate = I18n::from_sources([("ru", "a = 1"), ("ru", "a = 2")]).unwrap_err();
    assert!(
        matches!(duplicate, I18nError::Duplicate { ref locale, ref key, .. } if locale == "ru" && key == "a")
    );
    let invalid = I18n::from_sources([("not a locale!", "a = 1")]).unwrap_err();
    assert!(matches!(invalid, I18nError::InvalidLocale { .. }));
    assert!(matches!(
        I18n::from_sources(Vec::<(&str, &str)>::new()).unwrap_err(),
        I18nError::Empty
    ));
}

#[test]
fn a_directory_holds_one_folder_or_file_per_locale() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("ru")).unwrap();
    std::fs::write(
        root.path().join("ru/main.ftl"),
        "greeting = Привет, { $name }!\n",
    )
    .unwrap();
    std::fs::write(root.path().join("ru/extra.ftl"), "bye = Пока\n").unwrap();
    std::fs::write(root.path().join("ru/notes.txt"), "not fluent").unwrap();
    std::fs::write(root.path().join("en.ftl"), "greeting = Hello, { $name }!\n").unwrap();
    let i18n = I18n::from_dir(root.path()).unwrap().default_locale("ru");
    assert_eq!(i18n.locales().collect::<Vec<_>>(), ["en", "ru"]);
    assert_eq!(i18n.message("bye", &[]), "Пока");
    assert_eq!(
        i18n.with_locale("en")
            .message("greeting", &[("name", Argument::from("Bob"))]),
        "Hello, Bob!"
    );
    std::fs::write(root.path().join("ru/broken.ftl"), "oops = {").unwrap();
    let error = I18n::from_dir(root.path()).unwrap_err();
    assert!(matches!(error, I18nError::Syntax { ref locale, .. } if locale == "ru"));
    assert!(error.to_string().contains("broken.ftl"), "{error}");
    assert!(matches!(
        I18n::from_dir(root.path().join("absent")).unwrap_err(),
        I18nError::Read { .. }
    ));
}

enum Menu {
    Start,
    Help,
}

impl BotCommands for Menu {
    fn parse(command: &CommandMatch, _ignore_case: bool) -> Result<Option<Self>, HandlerError> {
        Ok(match command.name.as_str() {
            "start" => Some(Self::Start),
            "help" => Some(Self::Help),
            _ => None,
        })
    }

    fn commands() -> Vec<BotCommand> {
        vec![
            BotCommand::new("start", "Start"),
            BotCommand::new("help", "Show help"),
        ]
    }
}

type RenderedSet<'a> = (Option<&'a str>, Vec<(&'a str, &'a str)>);

#[test]
fn command_descriptions_are_localized_for_every_locale() {
    let sets = catalog().command_sets::<Menu>();
    let rendered: Vec<RenderedSet<'_>> = sets
        .iter()
        .map(|set| {
            (
                set.language_code.as_deref(),
                set.commands
                    .iter()
                    .map(|command| (command.command.as_str(), command.description.as_str()))
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        rendered,
        [
            (
                None,
                vec![("start", "Начать заново"), ("help", "Show help")]
            ),
            (
                Some("en"),
                vec![("start", "Start over"), ("help", "Show help")]
            ),
            (
                Some("ru"),
                vec![("start", "Начать заново"), ("help", "Show help")]
            ),
        ]
    );
}

#[tokio::test]
async fn without_the_extension_the_extractor_reports_the_missing_extension() {
    let failed = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&failed);
    let router = Router::new().message(any(), move |i18n: Option<I18n>| {
        let log = Arc::clone(&log);
        async move {
            log.lock().unwrap().push(i18n.is_none());
            Ok(()) as HandlerResult
        }
    });
    Dispatcher::new(router)
        .feed(bot(), message(Some("en")))
        .await
        .unwrap();
    assert_eq!(*failed.lock().unwrap(), [true]);
}
