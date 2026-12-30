use paperplane::prelude::*;

const SUPPORT: UserId = UserId(777_000);

#[derive(Debug, Clone)]
struct Order {
    id: u32,
    stars: u32,
    url: String,
    details: String,
}

#[derive(Debug, Clone)]
struct Reports {
    latest: String,
}

fn router() -> Router {
    Router::new()
        .message(command("order"), order_card)
        .message(command("report"), report)
        .message(text(), as_markup)
}

async fn order_card(msg: Ctx<Message>, order: Data<Order>) -> HandlerResult {
    let support_id = SUPPORT;
    let card = text![
        bold("Заказ №"),
        bold(order.id.to_string()),
        "\n",
        "Сумма: ",
        code(format!("{} ⭐", order.stars)),
        "\n",
        link("Открыть заказ", &order.url),
        " · ",
        mention("поддержка", support_id),
        "\n",
        expandable_quote(&order.details),
    ];
    msg.answer(card).await?;
    Ok(())
}

async fn report(msg: Ctx<Message>, reports: Data<Reports>) -> HandlerResult {
    let long_report = reports.latest.clone();
    for part in split_text(long_report, MESSAGE_TEXT_LIMIT) {
        msg.answer(part).await?;
    }
    Ok(())
}

async fn as_markup(msg: Ctx<Message>) -> HandlerResult {
    let as_html = msg.html_text();
    msg.reply(text![
        "HTML: ",
        code(as_html),
        "\nMarkdownV2: ",
        code(msg.markdown_text())
    ])
    .await?;
    Ok(())
}

fn dispatcher(order: Order, reports: Reports) -> Dispatcher {
    Dispatcher::new(router()).data(order).data(reports)
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    let order = Order {
        id: 42,
        stars: 250,
        url: "https://example.com/orders/42".to_owned(),
        details: "Доставка завтра.\nКурьер позвонит за час.".to_owned(),
    };
    let reports = Reports {
        latest: "Отчёт за неделю.\n\n".repeat(400),
    };
    dispatcher(order, reports)
        .run_polling(Bot::from_env()?)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use paperplane::client::SendMessage;
    use paperplane_test::{MockResponse, MockTransport, fake};
    use serde_json::{Value, json};

    fn order() -> Order {
        Order {
            id: 7,
            stars: 15,
            url: "https://example.com/o/7?a=1&b=2".to_owned(),
            details: "<b>не тег</b>\nвторая строка".to_owned(),
        }
    }

    async fn run(text: &str, report: &str, replies: usize) -> Vec<Value> {
        let transport = MockTransport::new(
            (0..replies)
                .map(|_| MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap()),
        );
        let bot = Bot::with_transport("42:format-secret".parse().unwrap(), transport.clone())
            .defaults(Defaults::new().parse_mode(ParseMode::Html))
            .build();
        let update: Update = serde_json::from_value(json!({
            "update_id": 1,
            "message": {
                "message_id": 5,
                "date": 1,
                "chat": {"id": 7, "type": "private"},
                "text": text,
                "entities": if text.starts_with('/') {
                    json!([])
                } else {
                    json!([{"type": "bold", "offset": 0, "length": 3}])
                }
            }
        }))
        .unwrap();
        let reports = Reports {
            latest: report.to_owned(),
        };
        assert_eq!(
            dispatcher(order(), reports)
                .feed(bot, update)
                .await
                .unwrap(),
            RouteOutcome::Handled
        );
        let journal = transport.journal();
        let sent = (0..replies)
            .map(|_| serde_json::to_value(journal.expect::<SendMessage>()).unwrap())
            .collect();
        transport.assert_finished();
        sent
    }

    #[tokio::test]
    async fn the_order_card_is_sent_with_entities_and_no_escaping() {
        let sent = run("/order", "", 1).await;
        assert_eq!(
            sent[0],
            json!({
                "chat_id": 7,
                "text": "Заказ №7\nСумма: 15 ⭐\nОткрыть заказ · поддержка\n<b>не тег</b>\nвторая строка",
                "entities": [
                    {"type": "bold", "offset": 0, "length": 7},
                    {"type": "bold", "offset": 7, "length": 1},
                    {"type": "code", "offset": 16, "length": 4},
                    {"type": "text_link", "offset": 21, "length": 13, "url": "https://example.com/o/7?a=1&b=2"},
                    {"type": "text_link", "offset": 37, "length": 9, "url": "tg://user?id=777000"},
                    {"type": "expandable_blockquote", "offset": 47, "length": 27}
                ]
            })
        );
    }

    #[tokio::test]
    async fn a_long_report_arrives_in_parts_that_rebuild_the_original() {
        let report = "Абзац отчёта. ".repeat(350) + "\n\n" + &"Вторая часть. ".repeat(350);
        let sent = run("/report", &report, 3).await;
        let mut rebuilt = String::new();
        for part in &sent {
            let text = part["text"].as_str().unwrap();
            assert!(text.encode_utf16().count() <= MESSAGE_TEXT_LIMIT);
            assert_eq!(part["entities"], json!([]));
            assert!(part.get("parse_mode").is_none());
            rebuilt.push_str(text);
        }
        assert_eq!(rebuilt, report);
    }

    #[tokio::test]
    async fn incoming_formatting_is_shown_as_html_and_markdown() {
        let sent = run("1<2 & 3.5", "", 1).await;
        assert_eq!(
            sent[0]["text"],
            "HTML: <b>1&lt;2</b> &amp; 3.5\nMarkdownV2: *1<2* & 3\\.5"
        );
        assert_eq!(sent[0]["reply_parameters"], json!({"message_id": 5}));
        assert_eq!(sent[0]["entities"][0]["type"], "code");
    }
}

#[cfg(test)]
mod dialogs {
    use super::*;
    use paperplane_test::prelude::*;

    #[tokio::test]
    async fn the_card_the_report_and_the_markup_echo_arrive_as_messages() {
        let order = Order {
            id: 42,
            stars: 250,
            url: "https://example.com/orders/42".to_owned(),
            details: "Доставка завтра.".to_owned(),
        };
        let reports = Reports {
            latest: "Отчёт за неделю.\n\n".repeat(400),
        };
        let bot = TestBot::from_dispatcher(dispatcher(order, reports));
        let mut chat = bot.private_chat(fake::user());

        chat.send("/order").await;
        chat.expect_message()
            .text_contains("Заказ №42")
            .text_contains("250 ⭐");

        chat.send("/report").await;
        chat.expect_message().text_contains("Отчёт за неделю.");
        chat.expect_message().text_contains("Отчёт за неделю.");
        chat.expect_no_more_requests();

        chat.send("просто текст").await;
        chat.expect_message()
            .text_contains("HTML: просто текст")
            .replies_to_last();
    }
}
