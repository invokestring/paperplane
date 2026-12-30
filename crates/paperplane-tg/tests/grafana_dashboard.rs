#![cfg(all(feature = "metrics", feature = "dispatch"))]

use std::collections::BTreeSet;

use paperplane::client::SendMessage;
use paperplane::prelude::*;
use paperplane_test::metrics::record_metrics;
use paperplane_test::{MockResponse, MockTransport};
use serde_json::{Value, json};

const DASHBOARD: &str = include_str!("../../../examples/grafana/paperplane.json");
const PROMETHEUS_SUFFIXES: [&str; 3] = ["_bucket", "_sum", "_count"];

fn dashboard() -> Value {
    serde_json::from_str(DASHBOARD).unwrap()
}

fn queries(dashboard: &Value) -> Vec<String> {
    dashboard["panels"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|panel| panel["targets"].as_array().unwrap())
        .map(|target| target["expr"].as_str().unwrap().to_owned())
        .collect()
}

fn metric_names(query: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = query;
    while let Some(start) = rest.find("paperplane_") {
        let candidate = &rest[start..];
        let end = candidate
            .find(|character: char| !(character.is_ascii_lowercase() || character == '_'))
            .unwrap_or(candidate.len());
        let name = &candidate[..end];
        let base = PROMETHEUS_SUFFIXES
            .iter()
            .find_map(|suffix| name.strip_suffix(suffix))
            .unwrap_or(name);
        names.push(base.to_owned());
        rest = &candidate[end..];
    }
    names
}

fn sent() -> MockResponse {
    let message: Message = serde_json::from_value(
        json!({"message_id": 1, "date": 1, "chat": {"id": 7, "type": "private"}}),
    )
    .unwrap();
    MockResponse::ok::<SendMessage>(&message).unwrap()
}

fn rejected(body: &Value) -> MockResponse {
    let status = u16::try_from(body["error_code"].as_i64().unwrap()).unwrap();
    MockResponse::json::<SendMessage>(status, body).unwrap()
}

async fn echo(message: Ctx<Message>) -> HandlerResult {
    message.answer("pong").await?;
    Ok(())
}

fn every_emitted_metric() -> BTreeSet<String> {
    let flood = json!({
        "ok": false,
        "error_code": 429,
        "description": "Too Many Requests: retry after 1",
        "parameters": {"retry_after": 1}
    });
    let missing =
        json!({"ok": false, "error_code": 400, "description": "Bad Request: chat not found"});
    let transport = MockTransport::new([rejected(&flood), sent(), rejected(&missing)]);
    let bot = Bot::with_transport("42:dashboard-secret".parse().unwrap(), transport).build();
    let update: Update = serde_json::from_value(json!({
        "update_id": 1,
        "message": {"message_id": 1, "date": 1, "chat": {"id": 7, "type": "private"}, "text": "ping"}
    }))
    .unwrap();
    let recorded = record_metrics(async {
        let dispatcher = Dispatcher::new(Router::new().message(any(), echo));
        dispatcher.feed(bot.clone(), update).await.unwrap();
        bot.send_message(ChatId(8), "hi").await.unwrap_err();
    });
    recorded.names().clone()
}

#[test]
fn the_dashboard_charts_exactly_the_metrics_paperplane_emits() {
    let charted: BTreeSet<String> = queries(&dashboard())
        .iter()
        .flat_map(|query| metric_names(query))
        .collect();
    assert_eq!(charted, every_emitted_metric());
}

#[test]
fn every_panel_has_a_title_a_unit_and_queries_on_the_chosen_datasource() {
    let dashboard = dashboard();
    assert_eq!(dashboard["templating"]["list"][0]["type"], "datasource");
    assert_eq!(dashboard["templating"]["list"][0]["query"], "prometheus");
    let panels = dashboard["panels"].as_array().unwrap();
    assert_ne!(panels, &Vec::<Value>::new());
    let mut ids = BTreeSet::new();
    for panel in panels {
        assert!(ids.insert(panel["id"].as_i64().unwrap()));
        assert_ne!(panel["title"].as_str().unwrap(), "");
        assert!(panel["fieldConfig"]["defaults"]["unit"].is_string());
        let targets = panel["targets"].as_array().unwrap();
        assert!(!targets.is_empty(), "{}", panel["title"]);
        for target in targets {
            assert_eq!(target["datasource"]["uid"], "${datasource}");
            assert_ne!(
                metric_names(target["expr"].as_str().unwrap()),
                Vec::<String>::new()
            );
        }
    }
}

#[test]
fn metric_names_are_read_without_prometheus_histogram_suffixes() {
    assert_eq!(
        metric_names(
            "histogram_quantile(0.95, sum by (le) (rate(paperplane_a_seconds_bucket[5m]))) / paperplane_b_total"
        ),
        ["paperplane_a_seconds", "paperplane_b_total"]
    );
}
