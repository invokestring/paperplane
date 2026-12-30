use paperplane::prelude::*;

const TRACKER: &str = "https://example.com/issues/";

pub(crate) fn router() -> Router {
    let issues = regex(r"#(?<number>\d{1,6})\b")
        .expect("the literal issue pattern is a valid regular expression");
    Router::new().message(issues, answer_issue)
}

async fn answer_issue(msg: Ctx<Message>, captures: Captures) -> HandlerResult {
    let number = captures
        .name("number")
        .ok_or("the issue pattern always captures `number`")?;
    msg.reply(text![
        "Задача ",
        link(format!("#{number}"), format!("{TRACKER}{number}"))
    ])
    .await?;
    Ok(())
}
