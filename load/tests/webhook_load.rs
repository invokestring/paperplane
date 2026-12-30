use std::time::Duration;

use paperplane_load::generator::{self, Plan};
use paperplane_load::report::Report;
use paperplane_load::server;
use tokio::net::TcpListener;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_scheduled_update_after_the_warmup_is_answered_and_measured() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(server::serve(listener));
    let plan = Plan {
        rate: 400,
        duration: Duration::from_secs(1),
        warmup: Duration::from_millis(500),
        connections: 4,
    }
    .validated()
    .unwrap();
    let measured = generator::run(address, plan).await.unwrap();
    assert_eq!(measured.completed, 400);
    assert_eq!(measured.failed, 0);
    assert_eq!(measured.latencies.len(), 400);
    assert_eq!(measured.service_times.len(), 400);
    assert_eq!(measured.processing_times.len(), 400);
    assert!(
        measured
            .processing_times
            .iter()
            .zip(&measured.service_times)
            .all(|(processing, service)| processing <= service)
    );
    let report = Report::new(plan, measured, None);
    assert_eq!(report.throughput_per_second, 400);
    assert!(report.passed(), "{report}");
    assert!(report.processing_time.is_some());
    assert!(
        report
            .latency
            .is_some_and(|latency| latency.p99 < Duration::from_secs(1))
    );
}

#[tokio::test]
async fn a_server_that_refuses_connections_is_an_error() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    let plan = Plan {
        rate: 10,
        duration: Duration::from_secs(1),
        warmup: Duration::ZERO,
        connections: 1,
    };
    assert!(generator::run(address, plan).await.is_err());
}

#[tokio::test]
async fn an_http_success_without_the_expected_telegram_reply_fails_the_measurement() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let app = axum::Router::new().route("/", axum::routing::post(|| async { "{}" }));
    let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let plan = Plan {
        rate: 10,
        duration: Duration::from_secs(1),
        warmup: Duration::ZERO,
        connections: 1,
    };
    let measured = generator::run(address, plan).await;
    task.abort();
    assert_eq!(
        measured.unwrap_err().kind(),
        std::io::ErrorKind::InvalidData
    );
}

#[tokio::test]
async fn replies_without_server_timing_remain_valid_and_malformed_timing_is_an_error() {
    for timing in [None, Some("invalid")] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = axum::Router::new().route(
            "/",
            axum::routing::post(move |body: axum::body::Bytes| async move {
                let update: serde_json::Value = serde_json::from_slice(&body).unwrap();
                let update_id = update["update_id"].as_u64().unwrap();
                let body = serde_json::to_vec(&serde_json::json!({
                    "method": "sendMessage",
                    "chat_id": 1_000 + update_id % 1_000,
                    "text": format!("ping {update_id}"),
                }))
                .unwrap();
                let mut headers = axum::http::HeaderMap::new();
                if let Some(value) = timing {
                    headers.insert(
                        "x-paperplane-processing-ns",
                        axum::http::HeaderValue::from_static(value),
                    );
                }
                (headers, body)
            }),
        );
        let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let plan = Plan {
            rate: 10,
            duration: Duration::from_secs(1),
            warmup: Duration::ZERO,
            connections: 1,
        };
        let measured = generator::run(address, plan).await;
        task.abort();
        if timing.is_some() {
            assert_eq!(
                measured.unwrap_err().kind(),
                std::io::ErrorKind::InvalidData
            );
        } else {
            let measured = measured.unwrap();
            assert_eq!(measured.completed, 10);
            assert_eq!(measured.processing_times, Vec::<Duration>::new());
            let report = Report::new(plan, measured, None);
            assert!(report.passed());
            assert!(report.processing_time.is_none());
        }
    }
}
