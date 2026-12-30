use paperplane_test::prelude::*;

use {{crate_name}}::router;

#[tokio::test]
async fn start_greets_the_user_and_offers_the_about_button() {
    let bot = TestBot::new(router());
    let mut chat = bot.private_chat(fake::user().first_name("Иван"));

    chat.send("/start").await;
    chat.expect_message().text("Привет, Иван!").button("О боте");
    chat.expect_no_more_requests();
}

#[tokio::test]
async fn the_about_button_answers_the_callback_and_edits_the_message() {
    let bot = TestBot::new(router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/start").await;
    chat.click("О боте").await;
    chat.expect_callback_answer().without_text();
    chat.expect_edit().text_contains("paperplane");
}

#[tokio::test]
async fn any_other_text_comes_back_unchanged() {
    let bot = TestBot::new(router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("привет").await;
    chat.expect_message().text("привет");
    chat.expect_no_more_requests();
}
