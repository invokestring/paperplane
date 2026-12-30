use paperplane::prelude::*;

const CHART_URL: &str = "https://example.com/chart.png";
const LOGO_FILE_ID: &str = "AgACAgIAAxkBAAIBY3BhcGVycGxhbmU";

pub(crate) fn router() -> Router {
    Router::new().message(command("photo"), send_three_sources)
}

fn invoice_csv() -> Vec<u8> {
    let rows: Vec<String> = (1..=3)
        .map(|order| format!("{order},{}", order * 250))
        .collect();
    format!("order,total\n{}\n", rows.join("\n")).into_bytes()
}

async fn send_three_sources(msg: Ctx<Message>) -> HandlerResult {
    msg.answer_photo(InputFile::url(CHART_URL))
        .caption(text![bold("Из URL"), ": Telegram скачает файл сам"])
        .await?;
    msg.answer_photo(InputFile::file_id(LOGO_FILE_ID))
        .caption("По file_id: ничего не загружается заново")
        .await?;
    msg.answer_document(InputFile::bytes("invoices.csv", invoice_csv()))
        .caption("Из байтов: multipart-загрузка")
        .await?;
    Ok(())
}
