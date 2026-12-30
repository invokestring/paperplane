#![cfg(feature = "utils")]

use paperplane::prelude::*;

#[test]
fn facade_exposes_the_formatting_dsl_from_the_prelude() {
    let order_id = 42;
    let details = String::from("😀 подробности");
    let order_url = String::from("https://example.com/order");
    let card = text![
        bold("Заказ №"),
        bold(order_id.to_string()),
        "\n",
        "Сумма: ",
        code(format!("{} ⭐", 5)),
        "\n",
        link("Открыть заказ", &order_url),
        " · ",
        mention("поддержка", UserId(7)),
        "\n",
        expandable_quote(&details),
    ];
    card.validate().unwrap();
    let formatted = FormattedText::from(card);
    assert_eq!(formatted.parse_mode(), None);
    assert_eq!(formatted.entities().unwrap().len(), 6);
    assert_eq!(
        formatted.entities().unwrap()[3].url.as_deref(),
        Some(order_url.as_str())
    );
    assert_eq!(
        paperplane::utils::StyledText::plain("x"),
        paperplane::StyledText::plain("x")
    );
}

#[test]
fn styled_text_fills_captions_and_inline_content_like_the_contract_examples() {
    let title = String::from("Котики");
    let summary = String::from("и <собачки>");
    let content = InputTextMessageContent::new(text![
        bold(&title),
        "
",
        &summary
    ]);
    assert_eq!(
        content.message_text,
        "Котики
и <собачки>"
    );
    assert_eq!(content.parse_mode, None);
    assert_eq!(
        content.entities,
        Some(vec![MessageEntity::new("bold", 0, 6)])
    );
    let photo = InputMediaPhoto::new(InputFile::url("https://example.com/dog.jpg"))
        .caption(text![bold("Котики и собачки")]);
    assert_eq!(photo.caption.as_deref(), Some("Котики и собачки"));
    assert_eq!(photo.parse_mode, None);
    assert_eq!(
        photo.caption_entities,
        Some(vec![MessageEntity::new("bold", 0, 16)])
    );
}

#[tokio::test]
async fn formatted_output_reaches_the_real_payload_without_the_default_parse_mode() {
    use paperplane::client::SendMessage;
    use paperplane_test::{MockResponse, MockTransport, fake};
    let transport = MockTransport::new([
        MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap(),
        MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap(),
    ]);
    let journal = transport.journal();
    let bot = Bot::with_transport("42:format-secret".parse().unwrap(), transport.clone())
        .defaults(Defaults::new().parse_mode(ParseMode::Html))
        .build();
    bot.send_message(ChatId(7), text!["<&> ", bold("😀")])
        .await
        .unwrap();
    bot.send_message(ChatId(7), text!["<b>literal</b>"])
        .await
        .unwrap();
    let styled = serde_json::to_value(journal.expect::<SendMessage>()).unwrap();
    assert_eq!(styled["text"], "<&> 😀");
    assert_eq!(
        styled["entities"],
        serde_json::json!([{"type":"bold","offset":4,"length":2}])
    );
    assert!(styled.get("parse_mode").is_none());
    let literal = serde_json::to_value(journal.expect::<SendMessage>()).unwrap();
    assert_eq!(literal["text"], "<b>literal</b>");
    assert_eq!(literal["entities"], serde_json::json!([]));
    assert!(literal.get("parse_mode").is_none());
    transport.assert_finished();
}

#[cfg(feature = "dispatch")]
#[tokio::test]
async fn handlers_read_incoming_formatting_as_html_and_parse_it_back() {
    use std::sync::{Arc, Mutex};

    use paperplane_test::MockTransport;

    let seen = Arc::new(Mutex::new(None));
    let captured = Arc::clone(&seen);
    let router = Router::new().message(any(), move |msg: Ctx<Message>| {
        let captured = Arc::clone(&captured);
        async move {
            let as_html = msg.html_text();
            *captured.lock().unwrap() = Some((as_html, msg.markdown_text()));
            Ok(()) as HandlerResult
        }
    });
    let update: Update = serde_json::from_value(serde_json::json!({
        "update_id": 1,
        "message": {
            "message_id": 1,
            "date": 1,
            "chat": {"id": 7, "type": "private"},
            "text": "1 < 2 😀 жирный",
            "entities": [{"type": "bold", "offset": 9, "length": 6}]
        }
    }))
    .unwrap();
    let bot =
        Bot::with_transport("42:html-secret".parse().unwrap(), MockTransport::new([])).build();
    assert_eq!(
        Dispatcher::new(router).feed(bot, update).await.unwrap(),
        RouteOutcome::Handled
    );
    let (as_html, as_markdown) = seen.lock().unwrap().take().unwrap();
    assert_eq!(as_markdown, "1 < 2 😀 *жирный*");
    assert_eq!(
        markdown::parse(&as_markdown).unwrap(),
        html::parse(&as_html).unwrap()
    );
    assert_eq!(markdown::escape("1.5"), r"1\.5");
    assert_eq!(as_html, "1 &lt; 2 😀 <b>жирный</b>");
    assert_eq!(
        html::parse(&as_html).unwrap(),
        text!["1 < 2 😀 ", bold("жирный")]
    );
    assert_eq!(html::escape("<b>"), "&lt;b&gt;");
    assert_eq!(
        paperplane::utils::html::render(&bold("x")),
        html::render(&bold("x"))
    );
}

#[tokio::test]
async fn a_long_report_is_sent_in_parts_that_fit_the_message_limit() {
    use paperplane::client::SendMessage;
    use paperplane_test::{MockResponse, MockTransport, fake};

    let paragraph = text![bold("Раздел"), ": ", "слово ".repeat(500), "конец.\n\n"];
    let long_report: StyledText = std::iter::repeat_n(paragraph, 3).collect();
    let expected_text = long_report.text().to_owned();
    let transport = MockTransport::new(
        (0..3).map(|_| MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap()),
    );
    let journal = transport.journal();
    let bot = Bot::with_transport("42:split-secret".parse().unwrap(), transport.clone()).build();
    for part in split_text(long_report, MESSAGE_TEXT_LIMIT) {
        bot.send_message(ChatId(7), part).await.unwrap();
    }
    let mut sent = String::new();
    for _ in 0..3 {
        let payload = serde_json::to_value(journal.expect::<SendMessage>()).unwrap();
        let text = payload["text"].as_str().unwrap();
        assert!(text.encode_utf16().count() <= MESSAGE_TEXT_LIMIT);
        assert!(text.ends_with("конец.\n\n"));
        assert_eq!(
            payload["entities"],
            serde_json::json!([{"type": "bold", "offset": 0, "length": 6}])
        );
        sent.push_str(text);
    }
    assert_eq!(sent, expected_text);
    transport.assert_finished();
}
