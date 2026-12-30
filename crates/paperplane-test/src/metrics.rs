use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;

use metrics_util::CompositeKey;
use metrics_util::debugging::{DebugValue, DebuggingRecorder};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RecordedMetrics {
    counters: BTreeMap<String, u64>,
    gauges: BTreeMap<String, f64>,
    histograms: BTreeMap<String, Vec<f64>>,
    names: BTreeSet<String>,
}

pub fn record_metrics(scenario: impl Future<Output = ()>) -> RecordedMetrics {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .expect("a current-thread runtime without an I/O driver needs no OS resources to build");
    let recorder = DebuggingRecorder::new();
    let snapshotter = recorder.snapshotter();
    metrics::with_local_recorder(&recorder, || runtime.block_on(scenario));
    let mut collected = RecordedMetrics::default();
    for (key, _, _, value) in snapshotter.snapshot().into_vec() {
        collected.names.insert(key.key().name().to_owned());
        let series = rendered(&key);
        match value {
            DebugValue::Counter(value) => {
                collected.counters.insert(series, value);
            }
            DebugValue::Gauge(value) => {
                collected.gauges.insert(series, value.0);
            }
            DebugValue::Histogram(values) => {
                collected
                    .histograms
                    .insert(series, values.into_iter().map(|value| value.0).collect());
            }
        }
    }
    collected
}

fn rendered(key: &CompositeKey) -> String {
    let mut labels: Vec<String> = key
        .key()
        .labels()
        .map(|label| format!("{}={}", label.key(), label.value()))
        .collect();
    labels.sort_unstable();
    format!("{}{{{}}}", key.key().name(), labels.join(","))
}

impl RecordedMetrics {
    pub fn counter(&self, series: &str) -> Option<u64> {
        self.counters.get(series).copied()
    }

    pub fn gauge(&self, series: &str) -> Option<f64> {
        self.gauges.get(series).copied()
    }

    pub fn histogram(&self, series: &str) -> Option<Vec<f64>> {
        self.histograms.get(series).cloned()
    }

    pub fn series(&self) -> impl Iterator<Item = &str> {
        let mut series: Vec<&str> = self
            .counters
            .keys()
            .chain(self.gauges.keys())
            .chain(self.histograms.keys())
            .map(String::as_str)
            .collect();
        series.sort_unstable();
        series.into_iter()
    }

    pub fn names(&self) -> &BTreeSet<String> {
        &self.names
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn series_are_named_with_sorted_labels_and_typed_by_kind() {
        let recorded = record_metrics(async {
            metrics::counter!("sent_total", "method" => "sendMessage", "chat" => "7").increment(2);
            metrics::histogram!("duration_seconds").record(0.5);
            metrics::gauge!("queue_length").set(3.0);
        });
        assert_eq!(recorded.gauge("queue_length{}"), Some(3.0));
        assert_eq!(
            recorded.counter("sent_total{chat=7,method=sendMessage}"),
            Some(2)
        );
        assert_eq!(recorded.histogram("duration_seconds{}"), Some(vec![0.5]));
        assert_eq!(recorded.counter("duration_seconds{}"), None);
        assert_eq!(recorded.histogram("missing{}"), None);
        assert_eq!(
            recorded.series().collect::<Vec<_>>(),
            [
                "duration_seconds{}",
                "queue_length{}",
                "sent_total{chat=7,method=sendMessage}"
            ]
        );
        assert_eq!(
            recorded
                .names()
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["duration_seconds", "queue_length", "sent_total"]
        );
    }

    #[test]
    fn the_scenario_runs_on_a_paused_clock() {
        let recorded = record_metrics(async {
            let started = tokio::time::Instant::now();
            tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
            metrics::histogram!("slept_seconds").record(started.elapsed().as_secs_f64());
        });
        assert_eq!(recorded.histogram("slept_seconds{}"), Some(vec![3600.0]));
    }

    #[test]
    fn nothing_is_recorded_outside_the_scenario() {
        metrics::counter!("before_total").increment(1);
        let recorded = record_metrics(async {});
        assert_eq!(recorded.series().count(), 0);
    }
}
