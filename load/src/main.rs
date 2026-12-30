use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use paperplane_load::generator::{self, Plan};
use paperplane_load::memory::Sampler;
use paperplane_load::report::Report;
use paperplane_load::server;
use tokio::net::TcpListener;

const USAGE: &str = "usage: paperplane-load serve | paperplane-load run [--rate <updates per second>] [--seconds <seconds>] [--warmup <seconds>] [--connections <count>] [--report <path>]";

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug)]
struct Options {
    plan: Plan,
    report: PathBuf,
}

fn number<T: std::str::FromStr>(name: &str, value: Option<&String>) -> Result<T> {
    value
        .ok_or_else(|| format!("{name} needs a value"))?
        .parse()
        .map_err(|_| format!("{name} needs a positive integer").into())
}

fn options(arguments: &[String]) -> Result<Options> {
    let mut plan = Plan {
        rate: 10_000,
        duration: Duration::from_secs(30),
        warmup: Duration::from_secs(3),
        connections: 64,
    };
    let mut report = PathBuf::from("target/load/webhook.json");
    let mut arguments = arguments.iter();
    while let Some(name) = arguments.next() {
        match name.as_str() {
            "--rate" => plan.rate = number(name, arguments.next())?,
            "--seconds" => plan.duration = Duration::from_secs(number(name, arguments.next())?),
            "--warmup" => plan.warmup = Duration::from_secs(number(name, arguments.next())?),
            "--connections" => plan.connections = number(name, arguments.next())?,
            "--report" => {
                report = arguments.next().ok_or("--report needs a path")?.into();
            }
            _ => return Err(USAGE.into()),
        }
    }
    Ok(Options {
        plan: plan.validated()?,
        report,
    })
}

async fn serve() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{}{address}", server::LISTENING)?;
    stdout.flush()?;
    drop(stdout);
    server::serve(listener).await?;
    Ok(())
}

async fn run(options: Options) -> Result<bool> {
    let (mut child, address) = server::spawn().await?;
    let sampler = Sampler::start(
        child
            .id()
            .ok_or("the server exited before the load started")?,
    );
    let measured = generator::run(address, options.plan).await;
    let memory = sampler.finish();
    child.kill().await?;
    let report = Report::new(options.plan, measured?, memory);
    if let Some(directory) = options.report.parent() {
        std::fs::create_dir_all(directory)?;
    }
    std::fs::write(&options.report, serde_json::to_vec_pretty(&report)?)?;
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{report}")?;
    writeln!(stdout, "report: {}", options.report.display())?;
    Ok(report.passed())
}

#[tokio::main]
async fn main() -> Result<ExitCode> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let passed = match arguments.split_first() {
        Some((command, [])) if command == "serve" => serve().await.map(|()| true)?,
        Some((command, rest)) if command == "run" => run(options(rest)?).await?,
        _ => return Err(USAGE.into()),
    };
    Ok(if passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
