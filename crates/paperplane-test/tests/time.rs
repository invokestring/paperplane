use std::time::Duration;

use paperplane_client::{Bot, Throttle};
use paperplane_dispatch::filters::{any, command};
use paperplane_dispatch::{
    Ctx, Dispatcher, DispatcherError, ExecutionError, HandlerResult, MediaGroup, RouteOutcome,
    Router,
};
use paperplane_test::prelude::*;
use paperplane_types::{ChatId, Message, Update};
use tokio::time::Instant;

const MINUTE: Duration = Duration::from_secs(60);

fn text(update_id: i64, text: &str) -> Update {
    fake::message()
        .message_id(update_id)
        .chat(fake::chat().id(ChatId(77)))
        .text(text)
        .update(update_id)
}

fn handler_error(error: &DispatcherError) -> &(dyn std::error::Error + 'static) {
    let DispatcherError::Handler { source, .. } = error else {
        panic!("expected a handler error, received {error:?}");
    };
    source.as_ref()
}

async fn count_album(group: Ctx<MediaGroup>) -> HandlerResult {
    let captions: Vec<&str> = group
        .messages
        .iter()
        .filter_map(|message| message.caption.as_deref())
        .collect();
    group
        .answer(format!(
            "{} в альбоме: {}",
            group.messages.len(),
            captions.join(", ")
        ))
        .await?;
    Ok(())
}

async fn count_photos(msg: Ctx<Message>) -> HandlerResult {
    msg.answer(format!("{} фото отдельно", msg.photo.len()))
        .await?;
    Ok(())
}

async fn three_answers(msg: Ctx<Message>) -> HandlerResult {
    for number in 1..=3 {
        msg.answer(number.to_string()).await?;
    }
    Ok(())
}

async fn echo(msg: Ctx<Message>) -> HandlerResult {
    msg.answer(msg.text.clone().unwrap_or_default()).await?;
    Ok(())
}

async fn stall(_: Ctx<Message>) -> HandlerResult {
    tokio::time::sleep(MINUTE).await;
    Ok(())
}

async fn remind(msg: Ctx<Message>, bot: Bot) -> HandlerResult {
    let chat_id = msg.chat.id;
    tokio::spawn(async move {
        tokio::time::sleep(MINUTE).await;
        bot.send_message(chat_id, "Напоминание").await.unwrap();
    });
    msg.answer("Напомню через минуту").await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn photo_albums_reach_the_media_group_handler_as_one_event() {
    let bot = TestBot::new(Router::new().media_group(any(), count_album));
    let mut chat = bot.private_chat(fake::user());
    let started = Instant::now();
    let outcomes = chat.send_photos(3).await;
    assert_eq!(outcomes, [RouteOutcome::Handled; 3]);
    assert!(started.elapsed() > Duration::ZERO);
    assert!(started.elapsed() < Duration::from_secs(5));
    chat.expect_message().text("3 в альбоме: ");
    chat.expect_no_more_requests();
}

#[tokio::test(start_paused = true)]
async fn custom_album_parts_share_one_media_group() {
    let bot = TestBot::new(Router::new().media_group(any(), count_album));
    let mut chat = bot.private_chat(fake::user());
    let parts = ["первая", "вторая"].map(|caption| fake::message().caption(caption));
    chat.send_album(parts).await;
    chat.expect_message().text("2 в альбоме: первая, вторая");
    chat.send_album([fake::message().caption("третья")]).await;
    chat.expect_message().text("1 в альбоме: третья");
}

#[tokio::test(start_paused = true)]
async fn album_parts_arrive_one_by_one_without_a_media_group_handler() {
    let bot = TestBot::new(Router::new().message(any(), count_photos));
    let mut chat = bot.private_chat(fake::user());
    let started = Instant::now();
    assert_eq!(chat.send_photos(2).await, [RouteOutcome::Handled; 2]);
    assert_eq!(started.elapsed(), Duration::ZERO);
    chat.expect_message().text("1 фото отдельно");
    chat.expect_message().text("1 фото отдельно");
    chat.expect_no_more_requests();
}

#[tokio::test(start_paused = true)]
async fn a_throttled_client_spreads_answers_over_virtual_time() {
    let bot = TestBot::new(Router::new().message(any(), three_answers))
        .configure_bot(|bot| bot.throttle(Throttle::default()));
    let mut chat = bot.private_chat(fake::user());
    let started = Instant::now();
    chat.send("поехали").await;
    assert!(started.elapsed() >= Duration::from_secs(2));
    assert!(started.elapsed() < Duration::from_secs(4));
    for number in ["1", "2", "3"] {
        chat.expect_message().text(number);
    }
    chat.expect_no_more_requests();
}

#[tokio::test(start_paused = true)]
async fn an_unthrottled_client_answers_without_delays() {
    let bot = TestBot::new(Router::new().message(any(), three_answers));
    let mut chat = bot.private_chat(fake::user());
    let started = Instant::now();
    chat.send("поехали").await;
    assert_eq!(started.elapsed(), Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn slow_telegram_answers_take_their_latency() {
    let bot = TestBot::new(Router::new().message(any(), echo));
    bot.telegram().set_latency(Duration::from_secs(3));
    let mut chat = bot.private_chat(fake::user());
    let started = Instant::now();
    chat.send("привет").await;
    assert_eq!(started.elapsed(), Duration::from_secs(3));
    chat.expect_message().text("привет");
    bot.telegram().set_latency(Duration::ZERO);
    let started = Instant::now();
    chat.send("ещё").await;
    assert_eq!(started.elapsed(), Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn requests_slower_than_the_client_timeout_fail_with_a_timeout() {
    let bot = TestBot::new(Router::new().message(any(), echo))
        .configure_bot(|bot| bot.timeout(Duration::from_secs(5)));
    bot.telegram().set_latency(Duration::from_secs(10));
    let started = Instant::now();
    let error = bot.feed(text(1, "привет")).await.unwrap_err();
    assert_eq!(started.elapsed(), Duration::from_secs(5));
    let client = handler_error(&error)
        .downcast_ref::<paperplane_client::Error>()
        .unwrap();
    assert!(matches!(
        client,
        paperplane_client::Error::Timeout {
            method: "sendMessage",
            ..
        }
    ));
}

#[tokio::test(start_paused = true)]
async fn handlers_slower_than_the_handler_timeout_are_cancelled() {
    let dispatcher = Dispatcher::new(Router::new().message(any(), stall))
        .handler_timeout(Duration::from_secs(1));
    let bot = TestBot::from_dispatcher(dispatcher);
    let started = Instant::now();
    let error = bot.feed(text(1, "привет")).await.unwrap_err();
    assert_eq!(started.elapsed(), Duration::from_secs(1));
    assert!(matches!(
        handler_error(&error).downcast_ref::<ExecutionError>(),
        Some(ExecutionError::TimedOut { .. })
    ));
}

#[tokio::test(start_paused = true)]
async fn advancing_time_runs_work_the_handler_left_behind() {
    let bot = TestBot::new(Router::new().message(command("remind"), remind));
    let mut chat = bot.private_chat(fake::user());
    chat.send("/remind").await;
    chat.expect_message().text("Напомню через минуту");
    chat.expect_no_more_requests();

    let started = Instant::now();
    bot.advance(Duration::from_secs(59)).await;
    assert_eq!(started.elapsed(), Duration::from_millis(59_001));
    chat.expect_no_more_requests();
    bot.advance(Duration::from_secs(1)).await;
    assert_eq!(started.elapsed(), Duration::from_millis(60_002));
    chat.expect_message().text("Напоминание");
    chat.expect_no_more_requests();
}
