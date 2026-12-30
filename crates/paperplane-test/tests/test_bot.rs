use paperplane_client::{ApiErrorKind, SendMessage};
use paperplane_dispatch::filters::{any, command};
use paperplane_dispatch::{
    BotUser, Ctx, Data, Dispatcher, DispatcherError, HandlerResult, RouteOutcome, Router,
};
use paperplane_fsm::{Fsm, FsmExtension, MemoryStorage, States, Storage, state};
use paperplane_test::prelude::*;
use paperplane_types::{ChatId, Message, Update};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Signup {
    Name,
}

impl States for Signup {
    fn group_name() -> &'static str {
        "Signup"
    }

    fn state_name(&self) -> &'static str {
        "Signup:Name"
    }

    fn from_state_name(name: &str) -> Option<Self> {
        (name == "Signup:Name").then_some(Self::Name)
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Profile {
    name: String,
}

struct Greeting(&'static str);

fn text(update_id: i64, text: &str) -> Update {
    fake::message()
        .message_id(update_id)
        .chat(fake::chat().id(ChatId(77)))
        .text(text)
        .update(update_id)
}

fn sent(journal: &Journal) -> Value {
    serde_json::to_value(journal.expect::<SendMessage>()).unwrap()
}

async fn echo(msg: Ctx<Message>) -> HandlerResult {
    msg.answer(msg.text.clone().unwrap_or_default()).await?;
    Ok(())
}

async fn greet(msg: Ctx<Message>, greeting: Data<Greeting>, me: Data<BotUser>) -> HandlerResult {
    let name = me.0.0.first_name.clone();
    msg.answer(format!("{} от {name}", greeting.0.0)).await?;
    Ok(())
}

async fn ask_name(msg: Ctx<Message>, fsm: Fsm<Signup, Profile>) -> HandlerResult {
    fsm.set(Signup::Name).await?;
    msg.answer("Как тебя зовут?").await?;
    Ok(())
}

async fn save_name(msg: Ctx<Message>, fsm: Fsm<Signup, Profile>) -> HandlerResult {
    let name = msg.text.clone().unwrap_or_default();
    fsm.update(|profile| profile.name = name).await?;
    let profile = fsm.data().await?;
    fsm.clear().await?;
    msg.answer(format!("Готово, {}", profile.name)).await?;
    Ok(())
}

fn signup() -> Router {
    Router::new()
        .message(command("signup"), ask_name)
        .message(state(Signup::Name), save_name)
}

#[tokio::test]
async fn handlers_talk_to_the_fake_telegram_and_requests_land_in_the_journal() {
    let bot = TestBot::new(Router::new().message(any(), echo));
    assert_eq!(
        bot.feed(text(1, "привет")).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        bot.feed(text(2, "ещё раз")).await.unwrap(),
        RouteOutcome::Handled
    );
    let journal = bot.journal();
    assert_eq!(sent(&journal), json!({"chat_id":77,"text":"привет"}));
    assert_eq!(sent(&journal), json!({"chat_id":77,"text":"ещё раз"}));
    assert_eq!(journal.remaining_requests().unwrap(), 0);
}

#[tokio::test]
async fn updates_without_a_matching_handler_stay_unhandled_and_silent() {
    let bot = TestBot::new(Router::new().message(command("start"), echo));
    assert_eq!(
        bot.feed(text(1, "мимо")).await.unwrap(),
        RouteOutcome::Unhandled
    );
    assert_eq!(bot.journal().remaining_requests().unwrap(), 0);
}

#[tokio::test]
async fn shared_data_and_the_bot_user_reach_handlers() {
    let bot = TestBot::new(Router::new().message(command("start"), greet)).data(Greeting("Привет"));
    assert_eq!(
        bot.feed(text(1, "/start@other_bot")).await.unwrap(),
        RouteOutcome::Unhandled
    );
    assert_eq!(
        bot.feed(text(2, "/start@test_bot")).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(sent(&bot.journal())["text"], "Привет от Test Bot");
}

#[tokio::test]
async fn conversations_keep_their_state_in_the_default_memory_storage() {
    let bot = TestBot::new(signup());
    bot.feed(text(1, "/signup")).await.unwrap();
    bot.feed(text(2, "Иван")).await.unwrap();
    assert_eq!(
        bot.feed(text(3, "после анкеты")).await.unwrap(),
        RouteOutcome::Unhandled
    );
    let journal = bot.journal();
    assert_eq!(sent(&journal)["text"], "Как тебя зовут?");
    assert_eq!(sent(&journal)["text"], "Готово, Иван");
}

#[tokio::test]
async fn a_registered_extension_replaces_the_default_state_storage() {
    let storage = MemoryStorage::new();
    let bot = TestBot::new(signup()).extension(FsmExtension::new(storage.clone()));
    bot.feed(text(1, "/signup")).await.unwrap();
    let key = paperplane_fsm::StorageKey::new(bot.bot().id())
        .chat_id(ChatId(77))
        .user_id(fake::user().build().id);
    assert_eq!(
        storage.get_state(&key).await.unwrap().as_deref(),
        Some("Signup:Name")
    );
}

#[tokio::test]
async fn a_prepared_dispatcher_is_used_as_is() {
    let dispatcher = Dispatcher::new(Router::new().message(any(), greet)).data(Greeting("Салют"));
    let bot = TestBot::from_dispatcher(dispatcher);
    bot.feed(text(1, "кто здесь?")).await.unwrap();
    assert_eq!(sent(&bot.journal())["text"], "Салют от Test Bot");
}

#[tokio::test]
async fn scripted_failures_surface_as_handler_errors() {
    let bot = TestBot::new(Router::new().message(any(), echo));
    bot.telegram()
        .script(
            MockResponse::error::<SendMessage>(403, "Forbidden: bot was blocked by the user")
                .unwrap(),
        )
        .unwrap();
    let error = bot.feed(text(1, "привет")).await.unwrap_err();
    let DispatcherError::Handler { source, .. } = &error else {
        panic!("expected a handler error, received {error:?}");
    };
    let api = source
        .downcast_ref::<paperplane_client::Error>()
        .and_then(paperplane_client::Error::as_api)
        .unwrap();
    assert_eq!(api.kind(), ApiErrorKind::BotBlocked);
    assert_eq!(
        bot.feed(text(2, "снова")).await.unwrap(),
        RouteOutcome::Handled
    );
}
