mod conversation;

use std::fs::File;
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use redis::aio::MultiplexedConnection;
use serde::Serialize;
use tokio::net::TcpListener;

use crate::generator::{self, Plan};
use crate::memory::Sampler;
use crate::report::Report;
use crate::server;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug)]
struct Config {
    seconds: u64,
    warmup: u64,
    window: u64,
    rate: u32,
    connections: u32,
    report: PathBuf,
}

fn number<T: std::str::FromStr>(name: &str, default: T) -> Result<T> {
    match std::env::var(name) {
        Ok(value) => value.parse().map_err(|_| format!("invalid {name}").into()),
        Err(std::env::VarError::NotPresent) => Ok(default),
        Err(error) => Err(error.into()),
    }
}

impl Config {
    fn from_env() -> Result<Self> {
        let config = Self {
            seconds: number("SOAK_SECONDS", 86_400)?,
            warmup: number("SOAK_WARMUP_SECONDS", 600)?,
            window: number("SOAK_WINDOW_SECONDS", 60)?,
            rate: number("SOAK_RATE", 100)?,
            connections: number("SOAK_CONNECTIONS", 8)?,
            report: std::env::var_os("SOAK_REPORT")
                .map_or_else(|| PathBuf::from("target/soak/windows.jsonl"), PathBuf::from),
        };
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<()> {
        if self.seconds == 0 || self.window == 0 || self.window > 600 {
            return Err(
                "soak duration must be positive and window must be in 1..=600 seconds".into(),
            );
        }
        self.seconds
            .checked_add(self.warmup)
            .ok_or("soak duration overflow")?;
        self.plan(self.window).validated()?;
        Ok(())
    }

    fn plan(&self, seconds: u64) -> Plan {
        Plan {
            rate: self.rate,
            duration: Duration::from_secs(seconds),
            warmup: Duration::ZERO,
            connections: self.connections,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
struct Footprint {
    server_mib: u64,
    redis_bytes: u64,
    redis_keys: u64,
}

impl Footprint {
    fn within_budget(self, baseline: Self) -> bool {
        self.redis_keys <= 2_000
            && self.server_mib.saturating_sub(baseline.server_mib) <= 32
            && self.redis_bytes.saturating_sub(baseline.redis_bytes) <= 16 * 1024 * 1024
    }
}

#[derive(Debug, Serialize)]
struct Window {
    elapsed_seconds: f64,
    measured_seconds: u64,
    warmup: bool,
    footprint: Footprint,
    report: Report,
    passed: bool,
}

async fn redis_footprint(
    connection: &mut MultiplexedConnection,
    server_mib: u64,
) -> Result<Footprint> {
    let info: String = redis::cmd("INFO")
        .arg("MEMORY")
        .query_async(connection)
        .await?;
    let redis_bytes = info
        .lines()
        .find_map(|line| line.strip_prefix("used_memory:"))
        .ok_or("Redis INFO has no used_memory")?
        .trim()
        .parse()?;
    let redis_keys = redis::cmd("DBSIZE").query_async(connection).await?;
    Ok(Footprint {
        server_mib,
        redis_bytes,
        redis_keys,
    })
}

pub async fn serve() -> Result<()> {
    let storage = paperplane_fsm::RedisStorage::connect(
        &std::env::var("REDIS_URL")?,
        paperplane_fsm::RedisStorageConfig::default()
            .prefix("paperplane:soak")
            .pool_size(8),
    )
    .await?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    {
        let mut stdout = io::stdout().lock();
        writeln!(stdout, "{}{address}", server::LISTENING)?;
        stdout.flush()?;
    }
    server::serve_dispatcher(listener, conversation::dispatcher(storage)).await?;
    Ok(())
}

async fn measure(config: &Config, pid: u32, address: std::net::SocketAddr) -> Result<()> {
    let client = redis::Client::open(std::env::var("REDIS_URL")?)?;
    let mut connection = client.get_multiplexed_async_connection().await?;
    if let Some(parent) = config.report.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut output = File::create(&config.report)?;
    let started = Instant::now();
    let mut baseline = None;
    let mut seconds = 0;
    let mut update_offset = 0;
    let total = config.warmup + config.seconds;
    while seconds < total {
        let until = if seconds < config.warmup {
            config.warmup
        } else {
            total
        };
        let duration = config.window.min(until - seconds);
        let plan = config.plan(duration);
        let sampler = Sampler::start(pid);
        let measured = tokio::time::timeout(
            plan.duration + Duration::from_secs(5),
            generator::run_from(address, plan, update_offset),
        )
        .await;
        let memory = sampler
            .finish()
            .ok_or("the soak server memory could not be sampled")?;
        let report = Report::new(plan, measured??, Some(memory));
        update_offset += report.completed + report.failed;
        seconds += duration;
        let footprint = redis_footprint(&mut connection, memory.peak_mib).await?;
        let warmup = seconds <= config.warmup;
        let passed = report.passed()
            && report
                .latency
                .is_some_and(|latency| latency.p99 < Duration::from_secs(1))
            && footprint.redis_keys <= 2_000
            && (warmup || footprint.within_budget(*baseline.get_or_insert(footprint)));
        if warmup {
            baseline = Some(footprint);
        }
        let window = Window {
            elapsed_seconds: started.elapsed().as_secs_f64(),
            measured_seconds: seconds.saturating_sub(config.warmup),
            warmup,
            footprint,
            report,
            passed,
        };
        serde_json::to_writer(&mut output, &window)?;
        writeln!(output)?;
        output.flush()?;
        writeln!(io::stdout().lock(), "{}", serde_json::to_string(&window)?)?;
        if !passed {
            return Err("the soak exceeded its throughput, latency or memory budget".into());
        }
    }
    Ok(())
}

pub async fn run() -> Result<()> {
    let config = Config::from_env()?;
    let (mut server, address) = server::spawn().await?;
    let pid = server
        .id()
        .ok_or("the soak server exited before measurement")?;
    let measured = measure(&config, pid, address).await;
    let stopped = server.kill().await;
    measured?;
    stopped?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_growth_and_an_expanding_keyspace_fail_the_soak() {
        let baseline = Footprint {
            server_mib: 20,
            redis_bytes: 1_000_000,
            redis_keys: 2_000,
        };
        assert!(baseline.within_budget(baseline));
        assert!(
            !Footprint {
                server_mib: 53,
                ..baseline
            }
            .within_budget(baseline)
        );
        assert!(
            !Footprint {
                redis_bytes: 18_000_000,
                ..baseline
            }
            .within_budget(baseline)
        );
        assert!(
            !Footprint {
                redis_keys: 2_001,
                ..baseline
            }
            .within_budget(baseline)
        );
        assert!(
            Footprint {
                server_mib: 19,
                redis_bytes: 900_000,
                ..baseline
            }
            .within_budget(baseline)
        );
    }

    #[test]
    fn the_default_soak_measures_a_day_after_a_bounded_warmup() {
        let mut config = Config {
            seconds: 86_400,
            warmup: 600,
            window: 60,
            rate: 100,
            connections: 8,
            report: PathBuf::new(),
        };
        assert!(config.validate().is_ok());
        config.seconds = 0;
        assert!(config.validate().is_err());
        config.seconds = 86_400;
        config.window = 0;
        assert!(config.validate().is_err());
        config.window = 601;
        assert!(config.validate().is_err());
        config.window = 60;
        config.warmup = u64::MAX;
        assert!(config.validate().is_err());
    }
}
