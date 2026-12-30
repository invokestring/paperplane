use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new().message(command("remind"), remind)
}

fn parse(command: &CommandMatch) -> Result<(u32, String), CommandParseError> {
    let mut arguments = CommandArguments::new(command);
    let minutes = arguments.parse("minutes")?;
    let what = arguments.rest("text")?;
    Ok((minutes, what))
}

async fn remind(msg: Ctx<Message>, command: CommandMatch) -> HandlerResult {
    match parse(&command) {
        Ok((minutes, what)) => {
            msg.reply(text![
                "Напомню через ",
                bold(minutes.to_string()),
                " мин.: ",
                italic(what)
            ])
            .await?;
        }
        Err(error) => {
            msg.reply(format!(
                "Не получилось разобрать команду ({error}). Пример: /remind 15 позвонить в банк"
            ))
            .await?;
        }
    }
    Ok(())
}
