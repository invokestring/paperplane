use paperplane::prelude::*;

const LINES: usize = 600;

pub(crate) fn router() -> Router {
    Router::new().message(command("report"), report)
}

pub(crate) fn report_text() -> StyledText {
    let lines: Vec<String> = (1..=LINES)
        .map(|line| format!("Строка отчёта номер {line}"))
        .collect();
    text![bold("Отчёт за месяц"), "\n", lines.join("\n")]
}

async fn report(msg: Ctx<Message>) -> HandlerResult {
    for part in split_text(report_text(), MESSAGE_TEXT_LIMIT) {
        msg.answer(part).await?;
    }
    Ok(())
}
