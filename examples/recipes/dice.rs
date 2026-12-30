use paperplane::prelude::*;

const DARTS: &str = "🎯";

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("dice"), roll)
        .message(content(ContentType::Dice), comment)
}

async fn roll(msg: Ctx<Message>) -> HandlerResult {
    msg.answer_dice().emoji(DARTS).await?;
    Ok(())
}

async fn comment(msg: Ctx<Message>, dice: Dice) -> HandlerResult {
    let verdict = if dice.value >= 5 {
        "почти центр"
    } else {
        "мимо"
    };
    msg.reply(format!("{} выбросил {}: {verdict}", dice.emoji, dice.value))
        .await?;
    Ok(())
}
