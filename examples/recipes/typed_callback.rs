use paperplane::prelude::*;

const QUESTION: &str = "Как вам ответ поддержки?";

#[derive(CallbackData, Clone)]
#[callback(prefix = "rate")]
struct Rate {
    ticket: u32,
    stars: u8,
}

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("rate"), ask)
        .callback_query(callback::<Rate>(), save)
}

async fn ask(msg: Ctx<Message>) -> HandlerResult {
    let buttons = (1..=3).map(|stars| {
        Button::callback(
            "⭐".repeat(usize::from(stars)),
            Rate {
                ticket: 1042,
                stars,
            },
        )
    });
    msg.answer(QUESTION)
        .reply_markup(InlineKeyboard::new().row(buttons).build()?)
        .await?;
    Ok(())
}

async fn save(callback: Ctx<CallbackQuery>, rate: Rate) -> HandlerResult {
    callback.answer().text("Спасибо за оценку").await?;
    callback
        .edit_text(text![
            "Заявка ",
            bold(rate.ticket.to_string()),
            ": оценка ",
            bold(rate.stars.to_string()),
            " из 3"
        ])
        .await?;
    Ok(())
}
