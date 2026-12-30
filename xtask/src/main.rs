#![allow(clippy::print_stdout, clippy::print_stderr)]

mod ci;
mod comments;

use xtask::{bench, book, codegen, docs, fixtures, fuzz, semver, spec, template};

use std::path::{Path, PathBuf};
use std::process::ExitCode;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const USAGE: &str = "usage: cargo xtask <spec fetch | spec version | spec coverage [--types] | spec parse [--check] | spec diff <old> <new> | codegen [--check] | fixtures generate [--check] | fixtures record [--offset <integer>] | check-comments | docs check | book check | book build | template check | bench [dispatch | --check | --record <version>] | semver | fuzz [--seconds <positive integer>] | load [--rate <n>] [--seconds <n>] [--warmup <n>] [--connections <n>] [--report <path>] | ci [--full]>";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match run(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(arguments: &[&str]) -> Result<()> {
    let root = workspace_root();
    run_in(&root, arguments)
}

fn run_in(root: &Path, arguments: &[&str]) -> Result<()> {
    match arguments {
        ["spec", "fetch"] => spec::fetch(root),
        ["spec", "version"] => spec::print_version(root),
        ["spec", "coverage", arguments @ ..]
            if arguments.is_empty() || arguments == ["--types"] =>
        {
            spec::coverage::run(root, !arguments.is_empty(), &mut std::io::stdout())?;
            Ok(())
        }
        ["spec", "parse"] => Ok(spec::snapshot::run(root, false)?),
        ["spec", "parse", "--check"] => Ok(spec::snapshot::run(root, true)?),
        ["spec", "diff", old, new] => Ok(spec::diff::run(Path::new(old), Path::new(new))?),
        ["codegen"] => Ok(codegen::run(root, false)?),
        ["codegen", "--check"] => Ok(codegen::run(root, true)?),
        ["fixtures", "generate"] => Ok(fixtures::generate::run(root, false)?),
        ["fixtures", "generate", "--check"] => Ok(fixtures::generate::run(root, true)?),
        #[cfg(feature = "record")]
        ["fixtures", "record", arguments @ ..] => {
            let report = fixtures::record::run(root, arguments)?;
            println!(
                "recorded {} updates in fixtures/updates/recorded",
                report.files.len()
            );
            if let Some(next) = report.next_offset {
                println!("next offset: {next}");
            }
            Ok(())
        }
        #[cfg(not(feature = "record"))]
        ["fixtures", "record", ..] => {
            Err("fixtures record requires the xtask record feature".into())
        }
        ["check-comments"] => comments::check(root),
        ["docs", "check"] => Ok(docs::run(root, &mut std::io::stdout())?),
        ["book", "check"] => Ok(book::check(root, &mut std::io::stdout())?),
        ["book", "build"] => Ok(book::build(root)?),
        ["template", "check"] => Ok(template::run(root, &mut std::io::stdout())?),
        ["bench"] => {
            bench::run(root, &mut std::io::stdout())?;
            Ok(())
        }
        ["bench", "--check"] => Ok(bench::check(root, &mut std::io::stdout())?),
        ["bench", "--record", version] => {
            bench::record(root, version, &mut std::io::stdout())?;
            Ok(())
        }
        ["bench", "dispatch"] => Ok(bench::dispatch(root, &mut std::io::stdout())?),
        ["semver"] => Ok(semver::run(root, &mut std::io::stdout())?),
        ["fuzz"] => Ok(fuzz::run(
            root,
            fuzz::duration("60")?,
            &mut std::io::stdout(),
        )?),
        ["fuzz", "--seconds", seconds] => Ok(fuzz::run(
            root,
            fuzz::duration(seconds)?,
            &mut std::io::stdout(),
        )?),
        ["load", arguments @ ..] => load(root, arguments),
        ["ci"] => ci::run(root, false),
        ["ci", "--full"] => ci::run(root, true),
        _ => Err(USAGE.into()),
    }
}

fn load(root: &Path, arguments: &[&str]) -> Result<()> {
    let status = std::process::Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--release",
            "--package",
            "paperplane-load",
            "--",
            "run",
        ])
        .args(arguments)
        .current_dir(root)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("webhook load test failed: {status}").into())
    }
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask is a member of the workspace root")
        .to_path_buf()
}
