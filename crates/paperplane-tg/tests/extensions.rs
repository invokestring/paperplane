#![cfg(feature = "utils")]

use paperplane::prelude::*;
use paperplane_test::fake;

#[test]
fn the_prelude_adds_names_mentions_and_message_links_to_bot_api_types() {
    let author = User::new(UserId(42), false, "Анна").last_name("К");
    assert_eq!(author.full_name(), "Анна К");
    assert_eq!(author.mention(), mention("Анна К", UserId(42)));
    let greeting = text!["Привет, ", author.mention(), "!"];
    assert_eq!(greeting.text(), "Привет, Анна К!");
    let message = Box::new(
        fake::message()
            .message_id(42)
            .chat(fake::chat().id(ChatId(-1_001_234_567_890)))
            .build(),
    );
    assert_eq!(message.chat.title_or_name(), message.chat.id.to_string());
    assert_eq!(message.link(), None);
    assert_eq!(
        paperplane::utils::extensions::ChatExt::title_or_name(&message.chat),
        message.chat.title_or_name()
    );
}
