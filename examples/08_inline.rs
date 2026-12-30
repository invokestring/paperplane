use std::path::Path;

use paperplane::prelude::*;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Item {
    id: u64,
    title: String,
    summary: String,
}

#[derive(Debug)]
struct Catalog {
    items: Vec<Item>,
}

impl Catalog {
    async fn load(path: &Path) -> paperplane::Result<Self> {
        let source = tokio::fs::read(path).await?;
        Ok(Self {
            items: serde_json::from_slice(&source)?,
        })
    }

    fn search(&self, query: &str) -> impl Iterator<Item = &Item> {
        let query = query.trim().to_lowercase();
        self.items.iter().filter(move |item| {
            item.title.to_lowercase().contains(&query)
                || item.summary.to_lowercase().contains(&query)
        })
    }
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    let path = std::env::var("CATALOG_PATH")?;
    let catalog = Catalog::load(Path::new(&path)).await?;
    Dispatcher::new(router())
        .data(catalog)
        .run_polling(Bot::from_env()?)
        .await?;
    Ok(())
}

fn router() -> Router {
    Router::new().inline_query(any(), search)
}

async fn search(query: Ctx<InlineQuery>, catalog: Data<Catalog>) -> HandlerResult {
    let results = catalog.search(&query.query).take(20).map(|item| {
        InlineQueryResultArticle::new(
            item.id.to_string(),
            &item.title,
            InputTextMessageContent::new(text![bold(&item.title), "\n", &item.summary]),
        )
    });
    query
        .answer(results)
        .cache_time(30)
        .is_personal(true)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use paperplane::client::AnswerInlineQuery;
    use paperplane_test::{MockResponse, MockTransport, fake};
    use serde_json::json;

    async fn answer(catalog: Catalog, query: &str) -> serde_json::Value {
        let transport = MockTransport::new([MockResponse::ok::<AnswerInlineQuery>(&true).unwrap()]);
        let bot =
            Bot::with_transport("42:inline-secret".parse().unwrap(), transport.clone()).build();
        let dispatcher = Dispatcher::new(router()).data(catalog);
        let update = fake::inline_query().id("query-17").query(query).update(1);
        assert_eq!(
            dispatcher.feed(bot, update).await.unwrap(),
            RouteOutcome::Handled
        );
        let request = transport.journal().expect::<AnswerInlineQuery>();
        transport.assert_finished();
        serde_json::to_value(request).unwrap()
    }

    #[tokio::test]
    async fn search_answers_the_query_with_case_insensitive_matches_and_utf16_entities() {
        let catalog = Catalog {
            items: vec![
                Item {
                    id: 7,
                    title: "🚀 Чай".into(),
                    summary: "<sale> & candy".into(),
                },
                Item {
                    id: 8,
                    title: "Кофе".into(),
                    summary: "espresso".into(),
                },
            ],
        };
        let request = answer(catalog, "ЧАЙ").await;
        assert_eq!(request["inline_query_id"], "query-17");
        assert_eq!(request["cache_time"], 30);
        assert_eq!(request["is_personal"], true);
        assert_eq!(request["results"].as_array().unwrap().len(), 1);
        let result = &request["results"][0];
        assert_eq!(result["type"], "article");
        assert_eq!(result["id"], "7");
        assert_eq!(result["title"], "🚀 Чай");
        assert_eq!(
            result["input_message_content"]["message_text"],
            "🚀 Чай\n<sale> & candy"
        );
        assert_eq!(
            result["input_message_content"]["entities"],
            json!([{"type":"bold","offset":0,"length":6}])
        );
        assert!(result["input_message_content"].get("parse_mode").is_none());
    }

    #[tokio::test]
    async fn limits_results_to_twenty_and_returns_an_empty_result_for_no_match() {
        let catalog = Catalog {
            items: (0..25)
                .map(|id| Item {
                    id,
                    title: format!("tea {id}"),
                    summary: "green".into(),
                })
                .collect(),
        };
        let request = answer(catalog, "tea").await;
        assert_eq!(request["results"].as_array().unwrap().len(), 20);
        assert_eq!(request["results"][19]["id"], "19");
        let request = answer(
            Catalog {
                items: vec![Item {
                    id: 1,
                    title: "coffee".into(),
                    summary: "espresso".into(),
                }],
            },
            "tea",
        )
        .await;
        assert_eq!(request["results"], json!([]));
    }

    #[tokio::test]
    async fn loads_the_user_catalog_and_preserves_file_and_json_errors() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("catalog.json");
        tokio::fs::write(&path, br#"[{"id":1,"title":"tea","summary":"green"}]"#)
            .await
            .unwrap();
        let catalog = Catalog::load(&path).await.unwrap();
        assert_eq!(catalog.search("GREEN").count(), 1);
        tokio::fs::write(&path, b"invalid json").await.unwrap();
        assert!(
            Catalog::load(&path)
                .await
                .unwrap_err()
                .is::<serde_json::Error>()
        );
        assert!(
            Catalog::load(&directory.path().join("missing.json"))
                .await
                .unwrap_err()
                .is::<std::io::Error>()
        );
    }
}

#[cfg(test)]
mod dialogs {
    use super::*;
    use paperplane::client::AnswerInlineQuery;
    use paperplane_test::prelude::*;

    #[tokio::test]
    async fn an_inline_query_is_answered_by_the_fake_telegram() {
        let catalog = Catalog {
            items: vec![
                Item {
                    id: 7,
                    title: "Чай".into(),
                    summary: "зелёный".into(),
                },
                Item {
                    id: 8,
                    title: "Кофе".into(),
                    summary: "espresso".into(),
                },
            ],
        };
        let bot = TestBot::new(router()).data(catalog);

        let query = fake::inline_query().query("кофе").update(1);
        assert_eq!(bot.feed(query).await.unwrap(), RouteOutcome::Handled);

        let answer = bot.journal().expect::<AnswerInlineQuery>();
        assert_eq!(answer.results.len(), 1);
        assert_eq!(bot.journal().remaining_requests().unwrap(), 0);
    }
}
