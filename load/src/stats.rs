use std::time::Duration;

use serde::{Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Latency {
    #[serde(rename = "p50_ms", serialize_with = "milliseconds")]
    pub p50: Duration,
    #[serde(rename = "p99_ms", serialize_with = "milliseconds")]
    pub p99: Duration,
    #[serde(rename = "p999_ms", serialize_with = "milliseconds")]
    pub p999: Duration,
    #[serde(rename = "max_ms", serialize_with = "milliseconds")]
    pub max: Duration,
}

fn milliseconds<S: Serializer>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_f64(duration.as_secs_f64() * 1_000.0)
}

fn nearest_rank(sorted: &[Duration], per_mille: usize) -> Duration {
    let rank = (per_mille * sorted.len()).div_ceil(1_000).max(1);
    sorted[rank - 1]
}

impl Latency {
    pub fn of(mut samples: Vec<Duration>) -> Option<Self> {
        let slowest = *samples.iter().max()?;
        samples.sort_unstable();
        Some(Self {
            p50: nearest_rank(&samples, 500),
            p99: nearest_rank(&samples, 990),
            p999: nearest_rank(&samples, 999),
            max: slowest,
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn percentiles_use_the_nearest_rank_of_the_sorted_samples() {
        let samples: Vec<Duration> = (1..=1_000).rev().map(Duration::from_millis).collect();
        let latency = Latency::of(samples).unwrap();
        assert_eq!(latency.p50, Duration::from_millis(500));
        assert_eq!(latency.p99, Duration::from_millis(990));
        assert_eq!(latency.p999, Duration::from_millis(999));
        assert_eq!(latency.max, Duration::from_millis(1_000));
    }

    #[test]
    fn a_single_sample_is_every_percentile_and_no_samples_give_nothing() {
        let sample = Duration::from_micros(1_500);
        let latency = Latency::of(vec![sample]).unwrap();
        assert_eq!(latency.p50, sample);
        assert_eq!(latency.p999, sample);
        assert_eq!(Latency::of(Vec::new()), None);
    }

    #[test]
    fn the_report_shows_latency_in_milliseconds() {
        let latency = Latency::of(vec![Duration::from_micros(1_500)]).unwrap();
        assert_eq!(
            serde_json::to_value(latency).unwrap(),
            json!({"p50_ms": 1.5, "p99_ms": 1.5, "p999_ms": 1.5, "max_ms": 1.5})
        );
    }
}
