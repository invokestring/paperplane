#![cfg(feature = "fsm")]

use std::sync::{Arc, Mutex};

use paperplane_client::Bot;
use paperplane_dispatch::filters::{any, command};
use paperplane_dispatch::{Data, Dispatcher, HandlerResult, Router};
use paperplane_fsm::{MemoryStorage, Storage, StorageKey};
use paperplane_i18n::{Argument, I18n, I18nError};
use paperplane_test::MockTransport;
use paperplane_types::{Update, UserId};
use serde_json::json;

const RU: &str = "hello = Привет, { $name }\n";
const EN: &str = "hello = Hello, { $name }\n";

fn bot() -> Bot {
    Bot::with_transport("42:locale-secret".parse().unwrap(), MockTransport::new([])).build()
}

fn message(update_id: i64, text: &str, language_code: &str) -> Update {
    serde_json::from_value(json!({
        "update_id": update_id,
        "message": {
            "message_id": update_id,
            "date": 1,
            "chat": {"id": 7, "type": "private"},
            "from": {"id": 7, "is_bot": false, "first_name": "Анна", "language_code": language_code},
            "text": text
        }
    }))
    .unwrap()
}

type Seen = Arc<Mutex<Vec<String>>>;

async fn greet(i18n: I18n, seen: Data<Seen>) -> HandlerResult {
    let line = i18n.message("hello", &[("name", Argument::from("Анна"))]);
    seen.lock().unwrap().push(line);
    Ok(())
}

async fn english(mut i18n: I18n, seen: Data<Seen>) -> HandlerResult {
    i18n.set_locale("en-US").await?;
    seen.lock()
        .unwrap()
        .push(format!("switched to {}", i18n.locale()));
    Ok(())
}

fn catalog() -> I18n {
    I18n::from_sources([("ru", RU), ("en", EN)])
        .unwrap()
        .default_locale("ru")
}

#[tokio::test]
async fn a_chosen_locale_is_stored_per_user_and_wins_over_the_language_code() {
    let storage = Arc::new(MemoryStorage::new());
    let seen = Seen::default();
    let router = Router::new()
        .message(command("english"), english)
        .message(any(), greet);
    let dispatcher = Dispatcher::new(router)
        .data(Arc::clone(&seen))
        .extension(catalog().locale_storage(Arc::clone(&storage)));
    for (update_id, text) in [(1, "hi"), (2, "/english"), (3, "hi")] {
        dispatcher
            .feed(bot(), message(update_id, text, "ru"))
            .await
            .unwrap();
    }
    assert_eq!(
        *seen.lock().unwrap(),
        ["Привет, Анна", "switched to en", "Hello, Анна"]
    );
    let key = StorageKey::new(UserId(42))
        .user_id(UserId(7))
        .destiny("locale");
    assert_eq!(storage.get_data(&key).await.unwrap(), Some(json!("en")));
}

#[tokio::test]
async fn a_custom_function_still_comes_before_the_stored_locale() {
    let storage = Arc::new(MemoryStorage::new());
    let key = StorageKey::new(UserId(42))
        .user_id(UserId(7))
        .destiny("locale");
    storage.set_data(&key, Some(json!("en"))).await.unwrap();
    let seen = Seen::default();
    let i18n = catalog()
        .locale_storage(Arc::clone(&storage))
        .locale_with(|_: &Update| Some("ru".to_owned()));
    let dispatcher = Dispatcher::new(Router::new().message(any(), greet))
        .data(Arc::clone(&seen))
        .extension(i18n);
    dispatcher
        .feed(bot(), message(1, "hi", "en"))
        .await
        .unwrap();
    let stored_only = Dispatcher::new(Router::new().message(any(), greet))
        .data(Arc::clone(&seen))
        .extension(catalog().locale_storage(Arc::clone(&storage)));
    stored_only
        .feed(bot(), message(2, "hi", "ru"))
        .await
        .unwrap();
    assert_eq!(*seen.lock().unwrap(), ["Привет, Анна", "Hello, Анна"]);
}

#[tokio::test]
async fn setting_a_locale_needs_storage_a_user_and_a_known_locale() {
    let mut without_storage = catalog();
    assert!(matches!(
        without_storage.set_locale("en").await,
        Err(I18nError::NoLocaleStorage)
    ));
    let mut detached = catalog().locale_storage(MemoryStorage::new());
    assert!(matches!(
        detached.set_locale("en").await,
        Err(I18nError::NoUser)
    ));
    let mut unknown = catalog().locale_storage(MemoryStorage::new());
    assert!(matches!(
        unknown.set_locale("de").await,
        Err(I18nError::UnknownLocale { ref locale }) if locale == "de"
    ));
}

#[tokio::test]
async fn a_stored_locale_that_is_no_longer_in_the_catalog_is_ignored() {
    let storage = Arc::new(MemoryStorage::new());
    let key = StorageKey::new(UserId(42))
        .user_id(UserId(7))
        .destiny("locale");
    storage.set_data(&key, Some(json!("fr"))).await.unwrap();
    let seen = Seen::default();
    let dispatcher = Dispatcher::new(Router::new().message(any(), greet))
        .data(Arc::clone(&seen))
        .extension(catalog().locale_storage(Arc::clone(&storage)));
    dispatcher
        .feed(bot(), message(1, "hi", "en"))
        .await
        .unwrap();
    assert_eq!(*seen.lock().unwrap(), ["Hello, Анна"]);
}
