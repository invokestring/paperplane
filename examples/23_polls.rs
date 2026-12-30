use std::collections::HashMap;

use paperplane::prelude::*;
use tokio::sync::Mutex;

const LUNCH: [&str; 3] = ["Пицца", "Суши", "Бургеры"];
const BITS: [&str; 3] = ["4", "8", "16"];
const BITS_IN_BYTE: i64 = 1;

#[derive(Debug, Default)]
struct Quiz {
    correct_options: Mutex<HashMap<String, i64>>,
}

fn router() -> Router {
    Router::new()
        .message(command("poll"), ask_lunch)
        .message(command("quiz"), ask_bits)
        .poll_answer(any(), check)
}

async fn ask_lunch(msg: Ctx<Message>) -> HandlerResult {
    msg.bot()
        .send_poll(
            msg.chat.id,
            "Что заказать на обед?",
            LUNCH.map(InputPollOption::new),
        )
        .allows_multiple_answers(true)
        .await?;
    Ok(())
}

async fn ask_bits(msg: Ctx<Message>, quiz: Data<Quiz>) -> HandlerResult {
    let sent = msg
        .bot()
        .send_poll(
            msg.chat.id,
            "Сколько бит в байте?",
            BITS.map(InputPollOption::new),
        )
        .kind("quiz")
        .correct_option_ids([BITS_IN_BYTE])
        .is_anonymous(false)
        .await?;
    if let Some(poll) = sent.poll {
        quiz.correct_options
            .lock()
            .await
            .insert(poll.id, BITS_IN_BYTE);
    }
    Ok(())
}

async fn check(answer: Ctx<PollAnswer>, quiz: Data<Quiz>, bot: Bot) -> HandlerResult {
    let correct = quiz
        .correct_options
        .lock()
        .await
        .get(&answer.poll_id)
        .copied();
    let (Some(correct), Some(user)) = (correct, answer.user.as_ref()) else {
        return Ok(());
    };
    let verdict = if answer.option_ids == [correct] {
        "Верно!"
    } else {
        "Неверно: в байте 8 бит."
    };
    bot.send_message(ChatId(user.id.0), verdict).await?;
    Ok(())
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    Dispatcher::new(router())
        .data(Quiz::default())
        .run_polling(Bot::from_env()?)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use paperplane::client::SendPoll;
    use paperplane_test::prelude::*;

    use super::*;

    fn vote(poll_id: &str, option: i64) -> Update {
        fake::poll_answer()
            .poll_id(poll_id)
            .user(fake::user())
            .option_ids([option])
            .update(100)
    }

    #[tokio::test]
    async fn a_quiz_answer_gets_a_verdict_in_the_private_chat() {
        let bot = TestBot::new(router()).data(Quiz::default());
        let mut chat = bot.private_chat(fake::user());

        chat.send("/quiz").await;
        let quiz = serde_json::to_value(chat.expect::<SendPoll>()).unwrap();
        assert_eq!(quiz["type"], "quiz");
        assert_eq!(quiz["correct_option_ids"][0], BITS_IN_BYTE);
        assert_eq!(quiz["is_anonymous"], false);

        bot.feed(vote("fake-poll-1", 2)).await.unwrap();
        chat.expect_message().text("Неверно: в байте 8 бит.");
        bot.feed(vote("fake-poll-1", BITS_IN_BYTE)).await.unwrap();
        chat.expect_message().text("Верно!");

        bot.feed(vote("someone-elses-poll", 0)).await.unwrap();
        chat.expect_no_more_requests();
    }

    #[tokio::test]
    async fn a_regular_poll_offers_several_answers() {
        let bot = TestBot::new(router()).data(Quiz::default());
        let mut chat = bot.private_chat(fake::user());

        chat.send("/poll").await;
        let poll = serde_json::to_value(chat.expect::<SendPoll>()).unwrap();
        assert_eq!(poll["question"], "Что заказать на обед?");
        assert_eq!(poll["options"].as_array().unwrap().len(), LUNCH.len());
        assert_eq!(poll["allows_multiple_answers"], true);
        chat.expect_no_more_requests();
    }
}
