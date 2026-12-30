use paperplane::prelude::*;

const DASHBOARD: &str = "https://example.com/dashboard";

fn router() -> Router {
    Router::new().message(command("report"), report)
}

async fn report(msg: Ctx<Message>) -> HandlerResult {
    let report = RichMessage::new()
        .heading("Отчёт за неделю")
        .paragraph(text!["Выручка выросла на ", bold("12%"), "."])
        .table(
            ["Показатель", "Значение"],
            [["Новые клиенты", "48"], ["Повторные заказы", "131"]],
        )
        .numbered_list(["Проверить остатки", "Запустить рассылку"])
        .quote_by("Отличная неделя!", "директор")
        .buttons([rich::url_button("Открыть дашборд", DASHBOARD)])
        .footer("Данные на утро понедельника");
    msg.answer_rich_message(report).await?;
    Ok(())
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    Dispatcher::new(router())
        .run_polling(Bot::from_env()?)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use paperplane::client::SendRichMessage;
    use paperplane_test::prelude::*;

    use super::*;

    #[tokio::test]
    async fn the_report_is_sent_as_one_rich_message_made_of_blocks() {
        let bot = TestBot::new(router());
        let mut chat = bot.private_chat(fake::user());

        chat.send("/report").await;
        assert_eq!(chat.expect_message().method(), "sendRichMessage");
        chat.expect_no_more_requests();

        let sent = serde_json::to_value(bot.journal().expect::<SendRichMessage>()).unwrap();
        let blocks = sent["rich_message"]["blocks"].as_array().unwrap();
        let kinds: Vec<&str> = blocks
            .iter()
            .filter_map(|block| block["type"].as_str())
            .collect();
        assert_eq!(kinds.first(), Some(&"heading"));
        assert!(kinds.contains(&"table"));
        assert!(sent.to_string().contains(DASHBOARD));
    }
}
