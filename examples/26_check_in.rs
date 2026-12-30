use std::io::{self, Write};

use paperplane::prelude::*;
use paperplane_test::{TestBot, fake};

#[derive(Clone, Copy, CallbackData)]
#[callback(prefix = "seat")]
enum Seat {
    Window,
    Aisle,
}

impl Seat {
    fn number(self) -> &'static str {
        match self {
            Self::Window => "12A",
            Self::Aisle => "12C",
        }
    }
}

fn router() -> Router {
    Router::new()
        .message(command("checkin"), offer_seats)
        .callback_query(callback::<Seat>(), select_seat)
}

async fn offer_seats(msg: Ctx<Message>) -> HandlerResult {
    let buttons = [Seat::Window, Seat::Aisle].map(|seat| Button::callback(seat.number(), seat));
    let keyboard = InlineKeyboard::new().row(buttons).build()?;
    msg.answer("Window or aisle?")
        .reply_markup(keyboard)
        .await?;
    Ok(())
}

async fn select_seat(query: Ctx<CallbackQuery>, seat: Seat) -> HandlerResult {
    query.answer().text("Seat selected").await?;
    query
        .edit_text(format!("Boarding pass: {}", seat.number()))
        .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    let choice = std::env::args().nth(1);
    let number = match choice.as_deref() {
        Some("--live") => {
            Dispatcher::new(router())
                .run_polling(Bot::from_env()?)
                .await?;
            return Ok(());
        }
        None | Some("12A") => Seat::Window.number(),
        Some("12C") => Seat::Aisle.number(),
        Some(_) => return Err("expected 12A, 12C or --live".into()),
    };
    let bot = TestBot::new(router());
    let mut chat = bot.private_chat(fake::user().first_name("Alex"));
    chat.send("/checkin").await;
    chat.click(number).await;
    writeln!(io::stdout().lock(), "{}", bot.transcript())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn each_button_acknowledges_the_click_and_edits_the_original_pass() {
        for number in ["12A", "12C"] {
            let bot = TestBot::new(router());
            let mut chat = bot.private_chat(fake::user());
            chat.send("/checkin").await;
            chat.expect_message()
                .text("Window or aisle?")
                .button("12A")
                .button("12C");
            chat.expect_no_more_requests();
            chat.click(number).await;
            chat.expect_callback_answer().text("Seat selected");
            chat.expect_edit().text(format!("Boarding pass: {number}"));
            chat.expect_no_more_requests();
        }
    }
}
