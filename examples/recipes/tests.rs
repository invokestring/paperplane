use std::time::SystemTime;

use paperplane::client::{
    AnswerInlineQuery, ApproveChatJoinRequest, CopyMessage, DeclineChatJoinRequest, DeleteMessage,
    ForwardMessage, GetFile, PinChatMessage, SendChatAction, SendDice, SendDocument,
    SendMediaGroup, SendMessage, SendPhoto, SendPoll, SetMessageReaction, UnpinAllChatMessages,
};
use paperplane_test::prelude::*;
use serde_json::{Value, json};

use super::*;

fn payload<T: serde::Serialize>(request: &T) -> Value {
    serde_json::to_value(request).expect("Bot API requests always serialize into JSON")
}

fn from_json<T: serde::de::DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).expect("the literal fixture matches its Bot API type")
}

fn membership(status: &str, user: i64) -> ChatMember {
    from_json(json!({
        "status": status,
        "user": {"id": user, "is_bot": true, "first_name": "test_bot"}
    }))
}

fn reaction_count(emoji: &str, total: i64) -> ReactionCount {
    from_json(json!({"type": {"type": "emoji", "emoji": emoji}, "total_count": total}))
}

#[tokio::test]
async fn the_merged_dispatcher_serves_routers_of_every_recipe() {
    let bot = TestBot::from_dispatcher(dispatcher());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/menu").await;
    chat.expect_message().text("Чем помочь?");

    chat.send("/visits").await;
    chat.expect_message().text("Вы 1-й посетитель");

    assert_eq!(chat.send("свободный текст").await, RouteOutcome::Unhandled);

    chat.send("/order").await;
    chat.expect_message()
        .text("Куда доставить? /cancel — отменить");
    chat.send("/cancel").await;
    chat.expect_message().text("Заказ отменён");
}

#[tokio::test]
async fn the_reply_keyboard_is_laid_out_in_two_rows_and_removed_on_demand() {
    let bot = TestBot::new(reply_keyboard::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/menu").await;
    let shown = payload(&chat.expect::<SendMessage>());
    assert_eq!(shown["text"], "Чем помочь?");
    assert_eq!(
        shown["reply_markup"]["keyboard"],
        json!([
            [{"text": "Каталог"}, {"text": "Корзина"}],
            [{"text": "Скрыть клавиатуру"}]
        ])
    );
    assert_eq!(shown["reply_markup"]["resize_keyboard"], true);
    assert_eq!(
        shown["reply_markup"]["input_field_placeholder"],
        "Выберите раздел"
    );

    chat.send("Скрыть клавиатуру").await;
    let removed = payload(&chat.expect::<SendMessage>());
    assert_eq!(removed["text"], "Клавиатура убрана");
    assert_eq!(removed["reply_markup"], json!({"remove_keyboard": true}));
}

#[tokio::test]
async fn pagination_keeps_three_items_per_page_and_edits_the_same_message() {
    let bot = TestBot::new(inline_pagination::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/items").await;
    chat.expect_message()
        .text_contains("Страница 1 из 3")
        .text_contains("Молоко\nХлеб\nЯйца")
        .button("2 ›");

    chat.click("2 ›").await;
    chat.expect_edit()
        .text_contains("Страница 2 из 3")
        .text_contains("Сыр\nКофе\nЧай")
        .button("‹ 1")
        .button("3 ›");

    chat.click("3 ›").await;
    chat.expect_edit()
        .text_contains("Страница 3 из 3")
        .text_contains("Сахар")
        .button("‹ 2");
}

#[tokio::test]
async fn a_typed_callback_carries_the_ticket_and_the_chosen_rating() {
    let bot = TestBot::new(typed_callback::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/rate").await;
    chat.expect_message()
        .text("Как вам ответ поддержки?")
        .button("⭐")
        .button("⭐⭐")
        .button("⭐⭐⭐");

    chat.click("⭐⭐").await;
    chat.expect_callback_answer().text("Спасибо за оценку");
    chat.expect_edit().text("Заявка 1042: оценка 2 из 3");
    chat.expect_no_more_requests();
}

#[tokio::test]
async fn a_hidden_promo_code_arrives_as_an_alert_without_a_new_message() {
    let bot = TestBot::new(callback_alert::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/secret").await;
    chat.expect_message().button("Показать код");

    chat.click("Показать код").await;
    chat.expect_callback_answer()
        .text("Промокод: PAPERPLANE-2026")
        .alert();
    chat.expect_no_more_requests();
}

#[tokio::test]
async fn command_arguments_are_parsed_and_reported_back_on_failure() {
    let bot = TestBot::new(command_arguments::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/remind 15 позвонить в банк").await;
    chat.expect_message()
        .text("Напомню через 15 мин.: позвонить в банк")
        .replies_to_last();

    chat.send("/remind").await;
    chat.expect_message()
        .text_contains("requires argument `minutes`");

    chat.send("/remind скоро").await;
    chat.expect_message()
        .text_contains("invalid argument `minutes`");

    chat.send("/remind 15").await;
    chat.expect_message()
        .text_contains("requires argument `text`");
}

#[tokio::test]
async fn a_start_payload_is_recognised_and_a_new_invite_link_is_built() {
    let bot = TestBot::new(deep_links::router());
    let mut chat = bot.private_chat(fake::user().id(UserId(77)));

    chat.send("/start ref-42").await;
    chat.expect_message().text("Вы пришли по приглашению 42");

    chat.send("/invite").await;
    chat.expect_message()
        .text("Ваша ссылка: https://t.me/paperplane_demo_bot?start=ref-77");

    assert_eq!(chat.send("/start").await, RouteOutcome::Unhandled);
}

#[tokio::test]
async fn an_issue_number_in_free_text_becomes_a_tracker_link() {
    let bot = TestBot::new(regex_captures::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("Посмотри #1042, там падает тест").await;
    let reply = payload(&chat.expect::<SendMessage>());
    assert_eq!(reply["text"], "Задача #1042");
    assert_eq!(
        reply["entities"][0]["url"],
        "https://example.com/issues/1042"
    );

    assert_eq!(chat.send("без номера").await, RouteOutcome::Unhandled);
}

#[tokio::test]
async fn the_same_command_answers_differently_in_a_private_chat_and_in_a_group() {
    let bot = TestBot::new(chat_types::router());
    let mut private = bot.private_chat(fake::user());
    let mut group = bot.group(fake::user());

    private.send("/where").await;
    private
        .expect_message()
        .text("Это личный чат: пишу только вам");

    group.send("/where").await;
    group.expect_message().text("Это группа Test Group");
}

#[tokio::test]
async fn an_included_router_with_a_filter_serves_administrators_only() {
    let bot = TestBot::new(admin_only::router());
    let mut admin = bot.private_chat(fake::user().id(admin_only::ADMINS[0]));
    let mut stranger = bot.private_chat(fake::user().id(UserId(7)));

    admin.send("/stats").await;
    admin.expect_message().text("Пользователей за сутки: 128");

    admin.send("/logs").await;
    let logs = payload(&admin.expect::<SendMessage>());
    assert_eq!(logs["entities"][0]["type"], "pre");
    assert_eq!(logs["entities"][0]["language"], "log");

    assert_eq!(stranger.send("/stats").await, RouteOutcome::Unhandled);
    assert_eq!(stranger.send("/logs").await, RouteOutcome::Unhandled);
    stranger.expect_no_more_requests();
}

#[tokio::test]
async fn a_formatted_card_is_sent_as_entities_without_a_parse_mode() {
    let bot = TestBot::new(rich_text::router());
    let mut chat = bot.private_chat(fake::user().id(UserId(7)).first_name("Анна"));

    chat.send("/card").await;
    let card = payload(&chat.expect::<SendMessage>());
    assert_eq!(
        card["text"],
        "Заказ №1042\nСумма: 250 ⭐\nСтатус: в сборке\nОткрыть заказ · Анна\nДоставка курьером. Оплата при получении. Возврат — 14 дней."
    );
    assert!(card.get("parse_mode").is_none());
    let kinds: Vec<&str> = card["entities"]
        .as_array()
        .expect("the card always carries entities")
        .iter()
        .filter_map(|entity| entity["type"].as_str())
        .collect();
    assert_eq!(
        kinds,
        [
            "bold",
            "code",
            "italic",
            "text_link",
            "text_link",
            "expandable_blockquote"
        ]
    );
    assert_eq!(card["entities"][4]["url"], "tg://user?id=7");
}

#[tokio::test]
async fn a_long_report_is_split_into_parts_that_fit_the_message_limit() {
    let bot = TestBot::new(long_text::router());
    let mut chat = bot.private_chat(fake::user());

    let expected = split_text(long_text::report_text(), MESSAGE_TEXT_LIMIT);
    assert!(expected.len() > 1, "the report must not fit one message");

    chat.send("/report").await;
    let mut restored = String::new();
    for _ in 0..expected.len() {
        let part = chat.expect_message();
        let text = part.written().expect("every part carries text");
        assert!(text.encode_utf16().count() <= MESSAGE_TEXT_LIMIT);
        restored.push_str(text);
    }
    chat.expect_no_more_requests();
    assert!(restored.starts_with("Отчёт за месяц"));
    assert!(restored.ends_with("Строка отчёта номер 600"));
}

#[tokio::test]
async fn the_markup_of_a_replied_message_is_shown_as_html_and_markdown() {
    let bot = TestBot::new(html_input::router());
    let mut chat = bot.private_chat(fake::user());

    let original = fake::message()
        .message_id(1)
        .text("жирный & <курсив>")
        .entities([MessageEntity::new("bold", 0, 6)]);
    chat.send_message(fake::message().text("/html").reply_to_message(original))
        .await;
    let shown = payload(&chat.expect::<SendMessage>());
    assert_eq!(
        shown["text"],
        "HTML: <b>жирный</b> &amp; &lt;курсив&gt;\nMarkdownV2: *жирный* & <курсив\\>"
    );

    chat.send("/html").await;
    chat.expect_message()
        .text_contains("Ответьте командой /html")
        .replies_to_last();
}

#[tokio::test]
async fn a_permalink_is_built_for_a_supergroup_and_refused_in_a_private_chat() {
    let bot = TestBot::new(message_link::router());
    let mut group = bot.group(fake::user());
    let mut private = bot.private_chat(fake::user());

    let target = fake::message()
        .message_id(1)
        .chat(group.chat().clone())
        .text("Важное объявление");
    group
        .send_message(fake::message().text("/link").reply_to_message(target))
        .await;
    let answer = payload(&group.expect::<SendMessage>());
    let internal = -1_000_000_000_000_i64 - group.chat().id.0;
    assert_eq!(answer["text"], "Постоянная ссылка: открыть");
    assert_eq!(
        answer["entities"][0]["url"],
        format!("https://t.me/c/{internal}/1")
    );

    private.send("/link").await;
    private
        .expect_message()
        .text("Ссылки на сообщения есть только в супергруппах и каналах");
}

#[tokio::test]
async fn a_file_is_sent_by_url_by_file_id_and_as_an_upload() {
    let bot = TestBot::new(send_files::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/photo").await;
    let from_url = payload(&chat.expect::<SendPhoto>());
    assert_eq!(from_url["photo"], "https://example.com/chart.png");
    assert_eq!(from_url["caption"], "Из URL: Telegram скачает файл сам");
    assert_eq!(from_url["caption_entities"][0]["type"], "bold");

    let by_file_id = payload(&chat.expect::<SendPhoto>());
    assert_eq!(by_file_id["photo"], "AgACAgIAAxkBAAIBY3BhcGVycGxhbmU");
    assert!(by_file_id.get("caption_entities").is_none());

    let uploaded = payload(&chat.expect::<SendDocument>());
    assert_eq!(uploaded["caption"], "Из байтов: multipart-загрузка");
    assert!(
        uploaded["document"]
            .as_str()
            .is_some_and(|value| value.starts_with("attach://")),
        "an upload is referenced through attach://, got {}",
        uploaded["document"]
    );
    chat.expect_no_more_requests();
}

#[tokio::test]
async fn an_album_is_sent_with_a_caption_on_its_first_item_only() {
    let bot = TestBot::new(media_group::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/album").await;
    let album = payload(&chat.expect::<SendMediaGroup>());
    let media = album["media"]
        .as_array()
        .expect("an album always carries media");
    assert_eq!(media.len(), 3);
    assert_eq!(media[0]["type"], "photo");
    assert_eq!(media[0]["caption"], "Фотоотчёт за неделю");
    assert_eq!(media[0]["caption_entities"][0]["type"], "bold");
    assert!(media[1].get("caption").is_none());
    assert_eq!(media[2]["type"], "video");
}

#[tokio::test(start_paused = true)]
async fn an_incoming_album_is_answered_once_as_a_reply_to_its_first_part() {
    let bot = TestBot::new(receive_album::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send_photos(3).await;
    let answer = payload(&chat.expect::<SendMessage>());
    assert_eq!(answer["text"], "В альбоме 3 файлов: фото — 3, видео — 0");
    assert_eq!(answer["reply_parameters"]["message_id"], 1);
    chat.expect_no_more_requests();
}

#[tokio::test]
async fn a_document_is_downloaded_into_memory_and_measured() {
    let bot = TestBot::new(download_document::router());
    let file: File = from_json(json!({
        "file_id": "doc-1",
        "file_unique_id": "u1",
        "file_path": "documents/report.csv"
    }));
    bot.telegram()
        .script(MockResponse::ok::<GetFile>(&file).unwrap())
        .unwrap();
    bot.telegram()
        .script(MockResponse::download(b"order,total\n1,250\n".to_vec()))
        .unwrap();

    let document: Document = from_json(json!({
        "file_id": "doc-1",
        "file_unique_id": "u1",
        "file_name": "report.csv"
    }));
    let mut chat = bot.private_chat(fake::user());
    chat.send_message(fake::message().document(document)).await;

    chat.expect_message()
        .text("report.csv: 18 байт, строк — 2")
        .replies_to_last();
}

#[tokio::test]
async fn every_press_edits_the_counter_message_in_place() {
    let bot = TestBot::new(edit_message::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/counter").await;
    chat.expect_message().text("Счётчик: 0").button("+1");

    chat.click("+1").await;
    chat.expect_edit().text("Счётчик: 1").button("+1");

    chat.click("+1").await;
    chat.expect_edit().text("Счётчик: 2").button("+1");
}

#[tokio::test]
async fn clean_deletes_the_replied_message_and_the_command_itself() {
    let bot = TestBot::new(delete_messages::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("мусор").await;
    let target = fake::message().message_id(1).chat(chat.chat().clone());
    chat.send_message(fake::message().text("/clean").reply_to_message(target))
        .await;
    let deleted: Vec<i64> = (0..2)
        .map(|_| chat.expect::<DeleteMessage>().message_id)
        .collect();
    assert_eq!(deleted, [1, 2]);
    chat.expect_no_more_requests();

    chat.send("/clean").await;
    assert_eq!(chat.expect::<DeleteMessage>().message_id, 3);
}

#[tokio::test]
async fn pinning_is_silent_and_needs_a_replied_message() {
    let bot = TestBot::new(pin_message::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("Правила чата").await;
    let target = fake::message().message_id(1).chat(chat.chat().clone());
    chat.send_message(fake::message().text("/pin").reply_to_message(target))
        .await;
    let pinned = chat.expect::<PinChatMessage>();
    assert_eq!(pinned.message_id, 1);
    assert_eq!(pinned.disable_notification, Some(true));
    chat.expect_message().text("Закрепил без уведомления");

    chat.send("/pin").await;
    chat.expect_message()
        .text_contains("Ответьте командой /pin")
        .replies_to_last();

    chat.send("/unpin").await;
    assert_eq!(
        payload(&chat.expect::<UnpinAllChatMessages>())["chat_id"],
        chat.chat().id.0
    );
    chat.expect_message().text("Открепил все сообщения");
}

#[tokio::test]
async fn save_forwards_the_message_and_puts_a_silent_copy_into_the_archive() {
    let bot = TestBot::new(forward_and_copy::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("Отчёт за неделю").await;
    let target = fake::message().message_id(1).chat(chat.chat().clone());
    chat.send_message(fake::message().text("/save").reply_to_message(target))
        .await;

    let forwarded = payload(&chat.expect::<ForwardMessage>());
    assert_eq!(forwarded["message_id"], 1);
    assert_eq!(forwarded["chat_id"], -1_001_000_000_001_i64);
    let copied = payload(&chat.expect::<CopyMessage>());
    assert_eq!(copied["message_id"], 1);
    assert_eq!(copied["chat_id"], -1_001_000_000_001_i64);
    assert_eq!(copied["disable_notification"], true);
    chat.expect_message()
        .text_contains("Переслал")
        .replies_to_last();

    chat.send("/save").await;
    chat.expect_message()
        .text_contains("Ответьте командой /save");
}

#[tokio::test]
async fn a_greeting_mentions_users_without_a_username() {
    let bot = TestBot::new(reply_with_mention::router());
    let author = fake::user()
        .id(UserId(7))
        .first_name("Анна")
        .last_name("Петрова");
    let other = fake::user().id(UserId(8)).first_name("Борис").build();
    let mut chat = bot.group(author);

    chat.send("/hello").await;
    let greeting = payload(&chat.expect::<SendMessage>());
    assert_eq!(greeting["text"], "Привет, Анна Петрова!");
    assert_eq!(greeting["entities"][0]["url"], "tg://user?id=7");

    let from_other = fake::message()
        .message_id(1)
        .chat(chat.chat().clone())
        .from(other);
    chat.send_message(fake::message().text("/hello").reply_to_message(from_other))
        .await;
    let relay = payload(&chat.expect::<SendMessage>());
    assert_eq!(relay["text"], "Привет, Анна Петрова! Передам привет Борис.");
    assert_eq!(relay["entities"][1]["url"], "tg://user?id=8");
}

#[tokio::test]
async fn new_members_are_greeted_by_name_and_joining_bots_are_ignored() {
    let bot = TestBot::new(welcome_member::router());
    let mut chat = bot.group(fake::user());

    chat.send_message(fake::message().new_chat_members([
        fake::user().id(UserId(7)).first_name("Анна").last_name("П"),
        fake::user().id(UserId(8)).first_name("Борис"),
    ]))
    .await;
    chat.expect_message()
        .text("Добро пожаловать, Анна П, Борис! Правила — в закреплённом сообщении.");

    chat.send_message(fake::message().new_chat_members([fake::user().id(UserId(9)).is_bot(true)]))
        .await;
    chat.expect_no_more_requests();
}

#[tokio::test]
async fn the_bot_greets_the_chat_that_just_added_it_and_stays_quiet_when_removed() {
    let bot = TestBot::new(my_chat_member::router());
    let chat = fake::chat()
        .id(ChatId(-1_001_000_000_777))
        .kind(ChatType::Supergroup)
        .title("Команда");

    let added = fake::my_chat_member()
        .chat(chat.clone())
        .old_chat_member(membership("left", 42))
        .new_chat_member(membership("member", 42))
        .update(1);
    assert_eq!(bot.feed(added).await.unwrap(), RouteOutcome::Handled);
    let journal = bot.journal();
    let greeting = journal.expect::<SendMessage>();
    assert_eq!(
        greeting.text,
        "Спасибо, что добавили меня! /menu — что я умею"
    );

    let removed = fake::my_chat_member()
        .chat(chat)
        .old_chat_member(membership("member", 42))
        .new_chat_member(membership("left", 42))
        .update(2);
    assert_eq!(bot.feed(removed).await.unwrap(), RouteOutcome::Handled);
    assert_eq!(journal.remaining_requests().unwrap(), 0);
}

#[tokio::test]
async fn a_join_request_is_approved_with_a_private_welcome_and_spam_is_declined() {
    let bot = TestBot::new(join_request::router());

    let honest = fake::chat_join_request()
        .from(fake::user().id(UserId(7)).first_name("Анна"))
        .user_chat_id(ChatId(7))
        .bio("Люблю котиков");
    bot.feed(honest.update(1)).await.unwrap();
    let journal = bot.journal();
    assert_eq!(
        journal.expect::<ApproveChatJoinRequest>().user_id,
        UserId(7)
    );
    let welcome = payload(&journal.expect::<SendMessage>());
    assert_eq!(welcome["chat_id"], 7);
    assert_eq!(
        welcome["text"],
        "Заявка одобрена, добро пожаловать в сообщество!"
    );

    let spam = fake::chat_join_request()
        .from(fake::user().id(UserId(9)))
        .bio("Заработок https://spam.example");
    bot.feed(spam.update(2)).await.unwrap();
    assert_eq!(
        journal.expect::<DeclineChatJoinRequest>().user_id,
        UserId(9)
    );
    assert_eq!(journal.remaining_requests().unwrap(), 0);
}

#[tokio::test]
async fn a_reaction_is_set_on_the_replied_message_and_popularity_is_announced() {
    let bot = TestBot::new(reactions::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("Как вам новая версия?").await;
    let target = fake::message().message_id(1).chat(chat.chat().clone());
    chat.send_message(fake::message().text("/like").reply_to_message(target))
        .await;
    let reaction = payload(&chat.expect::<SetMessageReaction>());
    assert_eq!(reaction["message_id"], 1);
    assert_eq!(
        reaction["reaction"],
        json!([{"type": "emoji", "emoji": "👍"}])
    );
    assert_eq!(reaction["is_big"], true);

    let few = fake::message_reaction_count()
        .chat(chat.chat().clone())
        .message_id(1)
        .reactions([reaction_count("👍", 3)])
        .update(50);
    bot.feed(few).await.unwrap();
    chat.expect_no_more_requests();

    let many = fake::message_reaction_count()
        .chat(chat.chat().clone())
        .message_id(1)
        .reactions([reaction_count("👍", 8), reaction_count("🔥", 4)])
        .update(51);
    bot.feed(many).await.unwrap();
    chat.expect_message().text("Пост #1 собрал 12 реакций!");
}

#[tokio::test]
async fn a_poll_vote_is_confirmed_in_the_private_chat_of_the_voter() {
    let bot = TestBot::new(poll_vote::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/poll").await;
    let poll = payload(&chat.expect::<SendPoll>());
    assert_eq!(poll["question"], "Когда созвон?");
    assert_eq!(poll["allows_multiple_answers"], true);
    assert_eq!(poll["is_anonymous"], false);
    assert_eq!(
        poll["options"],
        json!([
            {"text": "Понедельник"},
            {"text": "Среда"},
            {"text": "Пятница"}
        ])
    );

    let voted = fake::poll_answer()
        .poll_id("fake-poll-1")
        .user(fake::user())
        .option_ids([0, 2])
        .update(60);
    bot.feed(voted).await.unwrap();
    chat.expect_message()
        .text("Голос принят: Понедельник, Пятница");

    let withdrawn = fake::poll_answer()
        .poll_id("fake-poll-1")
        .user(fake::user())
        .option_ids(Vec::<i64>::new())
        .update(61);
    bot.feed(withdrawn).await.unwrap();
    chat.expect_message().text("Голос отозван");
}

#[tokio::test]
async fn an_inline_query_is_answered_with_matching_snippets_only() {
    let bot = TestBot::new(inline_query::router());

    bot.feed(fake::inline_query().id("q-1").query("опл").update(1))
        .await
        .unwrap();
    let journal = bot.journal();
    let answer = payload(&journal.expect::<AnswerInlineQuery>());
    assert_eq!(answer["inline_query_id"], "q-1");
    assert_eq!(answer["cache_time"], 60);
    assert_eq!(
        answer["results"],
        json!([{
            "type": "article",
            "id": "Оплата",
            "title": "Оплата",
            "description": "Карта, перевод и Telegram Stars.",
            "input_message_content": {
                "message_text": "Оплата\nКарта, перевод и Telegram Stars.",
                "entities": [{"type": "bold", "offset": 0, "length": 6}]
            }
        }])
    );

    bot.feed(fake::inline_query().id("q-2").query("  ").update(2))
        .await
        .unwrap();
    let everything = payload(&journal.expect::<AnswerInlineQuery>());
    assert_eq!(
        everything["results"]
            .as_array()
            .expect("an empty query lists every snippet")
            .len(),
        3
    );
}

#[tokio::test]
async fn a_dice_is_thrown_with_a_chosen_emoji_and_the_result_is_commented() {
    let bot = TestBot::new(dice::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/dice").await;
    assert_eq!(payload(&chat.expect::<SendDice>())["emoji"], "🎯");

    let bullseye: Dice = from_json(json!({"emoji": "🎯", "value": 6}));
    chat.send_message(fake::message().dice(bullseye)).await;
    chat.expect_message()
        .text("🎯 выбросил 6: почти центр")
        .replies_to_last();

    let miss: Dice = from_json(json!({"emoji": "🎯", "value": 2}));
    chat.send_message(fake::message().dice(miss)).await;
    chat.expect_message().text("🎯 выбросил 2: мимо");
}

#[tokio::test]
async fn a_location_is_requested_with_a_one_time_button_and_confirmed() {
    let bot = TestBot::new(request_location::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/location").await;
    let ask = payload(&chat.expect::<SendMessage>());
    assert_eq!(
        ask["reply_markup"]["keyboard"],
        json!([[{"text": "Отправить геопозицию", "request_location": true}]])
    );
    assert_eq!(ask["reply_markup"]["one_time_keyboard"], true);

    chat.send_message(fake::message().location(Location::new(55.7558, 37.6176)))
        .await;
    let confirm = payload(&chat.expect::<SendMessage>());
    assert_eq!(confirm["text"], "Принято: 55.7558, 37.6176");
    assert_eq!(confirm["reply_markup"], json!({"remove_keyboard": true}));
}

#[tokio::test]
async fn only_the_own_contact_is_accepted() {
    let bot = TestBot::new(request_contact::router());
    let mut chat = bot.private_chat(fake::user().id(UserId(7)));

    chat.send("/phone").await;
    let ask = payload(&chat.expect::<SendMessage>());
    assert_eq!(
        ask["reply_markup"]["keyboard"],
        json!([[{"text": "Поделиться телефоном", "request_contact": true}]])
    );

    let own: Contact = from_json(json!({
        "phone_number": "+70000000000",
        "first_name": "Анна",
        "user_id": 7
    }));
    chat.send_message(fake::message().contact(own)).await;
    let saved = payload(&chat.expect::<SendMessage>());
    assert_eq!(saved["text"], "Записал номер +70000000000");
    assert_eq!(saved["entities"][0]["type"], "code");
    assert_eq!(saved["reply_markup"], json!({"remove_keyboard": true}));

    let foreign: Contact = from_json(json!({
        "phone_number": "+70000000001",
        "first_name": "Борис",
        "user_id": 9
    }));
    chat.send_message(fake::message().contact(foreign)).await;
    chat.expect_message()
        .text("Это чужой контакт, пришлите свой номер")
        .replies_to_last();
}

#[tokio::test]
async fn an_invalid_address_keeps_the_form_open_until_a_valid_one_arrives() {
    let bot = TestBot::new(form_validation::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/email").await;
    chat.expect_message()
        .text("Пришлите адрес почты для подписки");

    for wrong in ["не почта", "anna@example", "@example.com"] {
        chat.send(wrong).await;
        chat.expect_message()
            .text("Нужен адрес вида name@example.com")
            .replies_to_last();
    }

    chat.send("anna@example.com").await;
    chat.expect_message()
        .text("Подписка оформлена: anna@example.com");
    assert_eq!(chat.send("ещё текст").await, RouteOutcome::Unhandled);
}

#[tokio::test]
async fn cancel_works_in_every_step_and_does_nothing_outside_the_form() {
    let bot = TestBot::new(cancel_in_any_state::router());
    let mut chat = bot.private_chat(fake::user());

    assert_eq!(chat.send("/cancel").await, RouteOutcome::Unhandled);

    chat.send("/order").await;
    chat.expect_message()
        .text("Куда доставить? /cancel — отменить");
    chat.send("/cancel").await;
    let cancelled = payload(&chat.expect::<SendMessage>());
    assert_eq!(cancelled["text"], "Заказ отменён");
    assert_eq!(cancelled["reply_markup"], json!({"remove_keyboard": true}));

    chat.send("/order").await;
    chat.expect_message()
        .text("Куда доставить? /cancel — отменить");
    chat.send("Ленина 1").await;
    chat.expect_message()
        .text("Комментарий для курьера? /cancel — отменить");
    chat.send("/cancel").await;
    chat.expect_message().text("Заказ отменён");
    assert_eq!(chat.send("/cancel").await, RouteOutcome::Unhandled);
}

#[tokio::test]
async fn shared_data_counts_visits_across_chats() {
    let bot = TestBot::new(shared_data::router()).data(shared_data::Visits::default());
    let mut first = bot.private_chat(fake::user().id(UserId(7)));
    let mut second = bot.private_chat(fake::user().id(UserId(8)));

    first.send("/visits").await;
    first.expect_message().text("Вы 1-й посетитель");

    second.send("/visits").await;
    second.expect_message().text("Вы 2-й посетитель");

    first.send("/visits").await;
    first.expect_message().text("Вы 3-й посетитель");
}

#[tokio::test]
async fn updates_older_than_the_restart_are_dropped_before_the_handler() {
    let bot = TestBot::new(ignore_old_updates::router());

    let stale = fake::message().text("/ping").date(1).update(1);
    assert_eq!(bot.feed(stale).await.unwrap(), RouteOutcome::Unhandled);
    let journal = bot.journal();
    assert_eq!(journal.remaining_requests().unwrap(), 0);

    let now = UnixTime::try_from(SystemTime::now()).expect("the system clock is after 1970");
    let fresh = fake::message().text("/ping").date(now).update(2);
    assert_eq!(bot.feed(fresh).await.unwrap(), RouteOutcome::Handled);
    assert_eq!(journal.expect::<SendMessage>().text, "pong");
}

#[tokio::test(start_paused = true)]
async fn the_typing_action_is_refreshed_until_the_answer_is_ready() {
    let bot = TestBot::new(typing_action::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/slow").await;
    for _ in 0..2 {
        assert_eq!(chat.expect::<SendChatAction>().action, ChatAction::Typing);
    }
    chat.expect_message()
        .text("Отчёт собран: 128 заказов за неделю");
    chat.expect_no_more_requests();
}

#[tokio::test]
async fn a_skipped_route_lets_the_next_handler_answer() {
    let bot = TestBot::new(skip_route::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/search какие у вас часы работы").await;
    chat.expect_message()
        .text("Работаем с 9 до 18 по будням.")
        .replies_to_last();

    chat.send("/search сколько стоит доставка в Тверь").await;
    chat.expect_message()
        .text("Передал вопрос оператору, ответим в течение часа")
        .replies_to_last();
    chat.expect_no_more_requests();
}

#[tokio::test]
async fn a_user_who_blocked_the_bot_is_remembered_by_the_error_route() {
    let audience = blocked_user::Audience::default();
    let bot = TestBot::new(blocked_user::router()).data(audience);
    let mut chat = bot.private_chat(fake::user().id(UserId(7)));
    let mut operator = bot.private_chat(fake::user().id(UserId(8)));

    operator.send("/audience").await;
    operator.expect_message().text("Заблокировали бота: 0");

    let blocked = MockResponse::error::<SendMessage>(403, "Forbidden: bot was blocked by the user");
    bot.telegram().script(blocked.unwrap()).unwrap();
    assert_eq!(chat.send("/notify").await, RouteOutcome::Handled);

    operator.send("/audience").await;
    operator.expect_message().text("Заблокировали бота: 1");
}

#[tokio::test]
async fn a_webhook_reply_falls_back_to_an_ordinary_request_without_a_webhook() {
    let bot = TestBot::new(webhook_reply::router());
    let mut chat = bot.private_chat(fake::user());

    chat.send("/pong").await;
    chat.expect_message().text("pong");
    chat.expect_no_more_requests();
}
