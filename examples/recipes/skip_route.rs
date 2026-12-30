use paperplane::prelude::*;

const FAQ: [(&str, &str); 2] = [
    ("часы", "Работаем с 9 до 18 по будням."),
    ("адрес", "Склад: Ленина 1, второй этаж."),
];

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("search"), from_faq)
        .message(command("search"), to_operator)
}

async fn from_faq(msg: Ctx<Message>, command: CommandMatch) -> HandlerResult {
    let question = command.args.to_lowercase();
    let Some((_, answer)) = FAQ.iter().find(|(topic, _)| question.contains(topic)) else {
        return Err(Skip.into());
    };
    msg.reply(*answer).await?;
    Ok(())
}

async fn to_operator(msg: Ctx<Message>) -> HandlerResult {
    msg.reply("Передал вопрос оператору, ответим в течение часа")
        .await?;
    Ok(())
}
