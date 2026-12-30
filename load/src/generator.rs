use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use tokio::io::{AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep_until};

use crate::http::{read_timed_webhook_reply, update_request};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan {
    pub rate: u32,
    pub duration: Duration,
    pub warmup: Duration,
    pub connections: u32,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PlanError {
    #[error("the rate, duration and number of connections must be positive")]
    Empty,
    #[error("each connection must send at least one request per second")]
    TooManyConnections,
}

impl Plan {
    pub fn validated(self) -> Result<Self, PlanError> {
        if self.rate == 0 || self.duration.is_zero() || self.connections == 0 {
            return Err(PlanError::Empty);
        }
        if self.connections > self.rate {
            return Err(PlanError::TooManyConnections);
        }
        Ok(self)
    }

    fn interval(&self) -> Duration {
        Duration::from_secs(1) * self.connections / self.rate
    }

    fn total(&self) -> Duration {
        self.warmup + self.duration
    }
}

#[derive(Debug, Default)]
pub struct Measurements {
    pub completed: u64,
    pub failed: u64,
    pub latencies: Vec<Duration>,
    pub service_times: Vec<Duration>,
    pub processing_times: Vec<Duration>,
}

impl Measurements {
    fn merge(&mut self, other: Self) {
        self.completed += other.completed;
        self.failed += other.failed;
        self.latencies.extend(other.latencies);
        self.service_times.extend(other.service_times);
        self.processing_times.extend(other.processing_times);
    }
}

struct Connection {
    index: u32,
    update_offset: u64,
    started: Instant,
    plan: Plan,
}

impl Connection {
    fn due(&self, request: u32) -> Instant {
        let interval = self.plan.interval();
        let offset = interval * self.index / self.plan.connections;
        self.started + offset + interval * request
    }

    fn update_id(&self, request: u32) -> u64 {
        self.update_offset
            + u64::from(request) * u64::from(self.plan.connections)
            + u64::from(self.index)
            + 1
    }

    async fn run(self, address: SocketAddr) -> io::Result<Measurements> {
        let (reader, mut writer) = TcpStream::connect(address).await?.into_split();
        let mut reader = BufReader::new(reader);
        let measured_from = self.started + self.plan.warmup;
        let until = self.started + self.plan.total();
        let mut measurements = Measurements::default();
        for request in 0.. {
            let due = self.due(request);
            if due >= until {
                break;
            }
            sleep_until(due).await;
            let sent = Instant::now();
            writer
                .write_all(&update_request(self.update_id(request)))
                .await?;
            let (status, processing_time) =
                read_timed_webhook_reply(&mut reader, self.update_id(request)).await?;
            if due < measured_from {
                continue;
            }
            if status == 200 {
                measurements.completed += 1;
                measurements.latencies.push(due.elapsed());
                measurements.service_times.push(sent.elapsed());
                if let Some(duration) = processing_time {
                    measurements.processing_times.push(duration);
                }
            } else {
                measurements.failed += 1;
            }
        }
        Ok(measurements)
    }
}

pub async fn run(address: SocketAddr, plan: Plan) -> io::Result<Measurements> {
    run_from(address, plan, 0).await
}

pub async fn run_from(
    address: SocketAddr,
    plan: Plan,
    update_offset: u64,
) -> io::Result<Measurements> {
    let started = Instant::now() + Duration::from_millis(100);
    let mut connections = JoinSet::new();
    for index in 0..plan.connections {
        let connection = Connection {
            index,
            update_offset,
            started,
            plan,
        };
        connections.spawn(connection.run(address));
    }
    let mut measurements = Measurements::default();
    while let Some(finished) = connections.join_next().await {
        measurements.merge(finished.map_err(io::Error::other)??);
    }
    Ok(measurements)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(rate: u32, connections: u32) -> Plan {
        Plan {
            rate,
            duration: Duration::from_secs(1),
            warmup: Duration::ZERO,
            connections,
        }
    }

    #[test]
    fn connections_are_staggered_so_the_whole_plan_sends_at_an_even_rate() {
        let started = Instant::now();
        let plan = plan(1_000, 4);
        let due: Vec<Duration> = (0..4)
            .flat_map(|index| {
                let connection = Connection {
                    index,
                    update_offset: 0,
                    started,
                    plan,
                };
                (0..2).map(move |request| connection.due(request).duration_since(started))
            })
            .collect();
        let mut sorted = due.clone();
        sorted.sort_unstable();
        let gaps: Vec<Option<Duration>> = sorted
            .windows(2)
            .map(|pair| pair[1].checked_sub(pair[0]))
            .collect();
        assert!(
            gaps.iter()
                .all(|gap| *gap == Some(Duration::from_millis(1))),
            "{gaps:?}"
        );
    }

    #[test]
    fn update_ids_are_unique_across_connections() {
        let started = Instant::now();
        let plan = plan(100, 3);
        let mut ids: Vec<u64> = (0..3)
            .flat_map(|index| {
                let connection = Connection {
                    index,
                    update_offset: 0,
                    started,
                    plan,
                };
                (0..5).map(move |request| connection.update_id(request))
            })
            .collect();
        ids.sort_unstable();
        assert_eq!(ids, (1..=15).collect::<Vec<u64>>());
    }

    #[test]
    fn a_plan_must_send_something_and_keep_every_connection_busy() {
        assert!(plan(100, 4).validated().is_ok());
        assert!(matches!(plan(0, 1).validated(), Err(PlanError::Empty)));
        assert!(matches!(plan(10, 0).validated(), Err(PlanError::Empty)));
        assert!(matches!(
            plan(3, 4).validated(),
            Err(PlanError::TooManyConnections)
        ));
    }

    #[test]
    fn the_next_window_continues_with_fresh_update_ids() {
        let connection = Connection {
            index: 3,
            update_offset: 6_000,
            started: Instant::now(),
            plan: plan(100, 8),
        };
        assert_eq!(connection.update_id(0), 6_004);
        assert_eq!(connection.update_id(1), 6_012);
    }
}
