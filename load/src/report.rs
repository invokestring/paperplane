use std::fmt;
use std::time::Duration;

use serde::Serialize;

use crate::generator::{Measurements, Plan};
use crate::memory::MemoryProfile;
use crate::stats::Latency;

const REQUIRED_SHARE_PERCENT: u64 = 95;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    pub target_rate: u32,
    pub seconds: u64,
    pub connections: u32,
    pub completed: u64,
    pub failed: u64,
    pub throughput_per_second: u64,
    pub latency: Option<Latency>,
    pub service_time: Option<Latency>,
    pub processing_time: Option<Latency>,
    pub memory: Option<MemoryProfile>,
}

fn per_second(count: u64, duration: Duration) -> u64 {
    let millis = duration.as_millis().max(1);
    u64::try_from(u128::from(count) * 1_000 / millis).unwrap_or(u64::MAX)
}

impl Report {
    pub fn new(plan: Plan, measurements: Measurements, memory: Option<MemoryProfile>) -> Self {
        let processing_time = if usize::try_from(measurements.completed).ok()
            == Some(measurements.processing_times.len())
        {
            Latency::of(measurements.processing_times)
        } else {
            None
        };
        Self {
            target_rate: plan.rate,
            seconds: plan.duration.as_secs(),
            connections: plan.connections,
            completed: measurements.completed,
            failed: measurements.failed,
            throughput_per_second: per_second(measurements.completed, plan.duration),
            latency: Latency::of(measurements.latencies),
            service_time: Latency::of(measurements.service_times),
            processing_time,
            memory,
        }
    }

    pub fn passed(&self) -> bool {
        self.failed == 0
            && self.throughput_per_second * 100
                >= u64::from(self.target_rate) * REQUIRED_SHARE_PERCENT
    }
}

fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1_000.0
}

fn write_latency(
    formatter: &mut fmt::Formatter<'_>,
    name: &str,
    latency: Option<&Latency>,
) -> fmt::Result {
    match latency {
        Some(latency) => writeln!(
            formatter,
            "{name} p50 {:.2} ms, p99 {:.2} ms, p99.9 {:.2} ms, max {:.2} ms",
            milliseconds(latency.p50),
            milliseconds(latency.p99),
            milliseconds(latency.p999),
            milliseconds(latency.max)
        ),
        None => writeln!(formatter, "{name}: no completed requests"),
    }
}

impl fmt::Display for Report {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            formatter,
            "target {} updates/s for {} s over {} connections",
            self.target_rate, self.seconds, self.connections
        )?;
        writeln!(
            formatter,
            "completed {}, failed {}, throughput {} updates/s",
            self.completed, self.failed, self.throughput_per_second
        )?;
        write_latency(formatter, "latency from schedule", self.latency.as_ref())?;
        write_latency(formatter, "service time", self.service_time.as_ref())?;
        match self.processing_time.as_ref() {
            Some(latency) => write_latency(formatter, "server processing", Some(latency))?,
            None => writeln!(formatter, "server processing: unavailable")?,
        }
        match &self.memory {
            Some(memory) => writeln!(
                formatter,
                "server memory idle {} MiB, peak {} MiB, final {} MiB ({} samples)",
                memory.idle_mib, memory.peak_mib, memory.final_mib, memory.samples
            )?,
            None => writeln!(formatter, "server memory: unavailable")?,
        }
        write!(formatter, "{}", if self.passed() { "PASS" } else { "FAIL" })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> Plan {
        Plan {
            rate: 1_000,
            duration: Duration::from_secs(10),
            warmup: Duration::from_secs(1),
            connections: 10,
        }
    }

    fn measured(completed: u64, failed: u64) -> Measurements {
        Measurements {
            completed,
            failed,
            latencies: vec![Duration::from_millis(2); 3],
            service_times: vec![Duration::from_millis(1); 3],
            processing_times: Vec::new(),
        }
    }

    #[test]
    fn a_run_passes_with_no_failures_and_at_least_ninety_five_percent_of_the_rate() {
        let report = Report::new(plan(), measured(9_500, 0), None);
        assert_eq!(report.throughput_per_second, 950);
        assert!(report.passed());
        assert!(!Report::new(plan(), measured(9_499, 0), None).passed());
        assert!(!Report::new(plan(), measured(10_000, 1), None).passed());
    }

    #[test]
    fn the_summary_names_every_measurement_and_the_verdict() {
        let memory = MemoryProfile {
            idle_mib: 10,
            peak_mib: 30,
            final_mib: 20,
            samples: 5,
        };
        let printed = Report::new(plan(), measured(10_000, 0), Some(memory)).to_string();
        for expected in [
            "target 1000 updates/s for 10 s over 10 connections",
            "completed 10000, failed 0, throughput 1000 updates/s",
            "latency from schedule p50 2.00 ms",
            "service time p50 1.00 ms",
            "server processing: unavailable",
            "server memory idle 10 MiB, peak 30 MiB, final 20 MiB (5 samples)",
            "PASS",
        ] {
            assert!(printed.contains(expected), "{printed}");
        }
    }

    #[test]
    fn processing_percentiles_require_a_sample_for_every_completed_request() {
        let mut complete = measured(3, 0);
        complete.processing_times = vec![Duration::from_micros(250); 3];
        let report = Report::new(plan(), complete, None);
        assert_eq!(
            report.processing_time.as_ref().unwrap().p99,
            Duration::from_micros(250)
        );
        assert!(report.to_string().contains("server processing p50 0.25 ms"));

        let mut partial = measured(3, 0);
        partial.processing_times = vec![Duration::from_micros(250); 2];
        assert!(Report::new(plan(), partial, None).processing_time.is_none());
        assert!(
            Report::new(plan(), measured(0, 0), None)
                .processing_time
                .is_none()
        );
    }
}
