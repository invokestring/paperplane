use paperplane::prelude::*;

const OPTIONS: [&str; 3] = ["Понедельник", "Среда", "Пятница"];

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("poll"), ask)
        .poll_answer(any(), thank)
}

async fn ask(msg: Ctx<Message>) -> HandlerResult {
    msg.answer_poll("Когда созвон?", OPTIONS.map(InputPollOption::new))
        .allows_multiple_answers(true)
        .is_anonymous(false)
        .await?;
    Ok(())
}

fn chosen(option_ids: &[i64]) -> Vec<&'static str> {
    option_ids
        .iter()
        .filter_map(|id| usize::try_from(*id).ok())
        .filter_map(|id| OPTIONS.get(id).copied())
        .collect()
}

async fn thank(answer: Ctx<PollAnswer>, bot: Bot) -> HandlerResult {
    let Some(user) = answer.user.as_ref() else {
        return Ok(());
    };
    let picked = chosen(&answer.option_ids);
    let reply = if picked.is_empty() {
        "Голос отозван".to_owned()
    } else {
        format!("Голос принят: {}", picked.join(", "))
    };
    bot.send_message(ChatId(user.id.0), reply).await?;
    Ok(())
}
