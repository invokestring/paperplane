use paperplane::prelude::*;

const SNIPPETS: [(&str, &str); 3] = [
    ("Доставка", "Курьер привозит заказ за два часа."),
    ("Оплата", "Карта, перевод и Telegram Stars."),
    ("Возврат", "Возврат товара в течение 14 дней."),
];

pub(crate) fn router() -> Router {
    Router::new().inline_query(any(), suggest)
}

async fn suggest(query: Ctx<InlineQuery>) -> HandlerResult {
    let needle = query.query.trim().to_lowercase();
    let results = SNIPPETS
        .iter()
        .filter(|(title, _)| needle.is_empty() || title.to_lowercase().contains(&needle))
        .map(|(title, body)| {
            InlineQueryResultArticle::new(
                *title,
                *title,
                InputTextMessageContent::new(text![bold(*title), "\n", *body]),
            )
            .description(*body)
        });
    query.answer(results).cache_time(60).await?;
    Ok(())
}
