use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use crate::Result;

#[derive(Debug, PartialEq, Eq)]
struct Step {
    name: &'static str,
    program: &'static str,
    arguments: Vec<&'static str>,
    install: Option<&'static str>,
}

impl Step {
    fn cargo(
        name: &'static str,
        arguments: &[&'static str],
        install: Option<&'static str>,
    ) -> Self {
        Self {
            name,
            program: "cargo",
            arguments: arguments.to_vec(),
            install,
        }
    }
}

fn plan(full: bool) -> Vec<Step> {
    let mut steps = standard_steps();
    if full {
        steps.extend(full_steps());
    }
    steps
}

fn standard_steps() -> Vec<Step> {
    vec![
        Step::cargo(
            "format",
            &["fmt", "--all", "--", "--check"],
            Some("rustup component add rustfmt"),
        ),
        Step::cargo(
            "fuzz format",
            &["fmt", "--manifest-path", "fuzz/Cargo.toml", "--", "--check"],
            Some("rustup component add rustfmt"),
        ),
        Step::cargo(
            "clippy all features",
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--all-features",
                "--",
                "-D",
                "warnings",
            ],
            Some("rustup component add clippy"),
        ),
        Step::cargo(
            "clippy no default features",
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--no-default-features",
                "--",
                "-D",
                "warnings",
            ],
            Some("rustup component add clippy"),
        ),
        Step::cargo(
            "tests",
            &["test", "--workspace", "--all-targets", "--all-features"],
            None,
        ),
        Step::cargo(
            "fuzz clippy",
            &[
                "clippy",
                "--manifest-path",
                "fuzz/Cargo.toml",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
            Some("rustup component add clippy"),
        ),
        Step::cargo("comments", &["xtask", "check-comments"], None),
        Step::cargo(
            "spec snapshot",
            &["xtask", "spec", "parse", "--check"],
            None,
        ),
        Step::cargo("generated code", &["xtask", "codegen", "--check"], None),
        Step::cargo(
            "generated fixtures",
            &["xtask", "fixtures", "generate", "--check"],
            None,
        ),
        Step::cargo(
            "specification coverage",
            &["xtask", "spec", "coverage"],
            None,
        ),
        Step::cargo("documentation coverage", &["xtask", "docs", "check"], None),
        Step::cargo("book listings", &["xtask", "book", "check"], None),
        Step::cargo(
            "documentation",
            &["doc", "--workspace", "--all-features", "--no-deps"],
            None,
        ),
        Step::cargo(
            "dependencies",
            &["deny", "check"],
            Some("cargo install --locked cargo-deny"),
        ),
        Step::cargo(
            "fuzz dependencies",
            &[
                "deny",
                "--manifest-path",
                "fuzz/Cargo.toml",
                "--config",
                "deny.toml",
                "check",
            ],
            Some("cargo install --locked cargo-deny"),
        ),
    ]
}

fn full_steps() -> Vec<Step> {
    vec![
        Step::cargo("parse benchmarks", &["xtask", "bench", "--check"], None),
        Step::cargo("dispatch benchmarks", &["xtask", "bench", "dispatch"], None),
        Step::cargo(
            "parse fuzzing",
            &["xtask", "fuzz", "--seconds", "60"],
            Some("rustup toolchain install nightly; cargo install --locked cargo-fuzz"),
        ),
        Step::cargo(
            "code coverage",
            &[
                "llvm-cov",
                "--workspace",
                "--all-features",
                "--locked",
                "--ignore-filename-regex",
                r"[/\\]generated[/\\]",
                "--fail-under-lines",
                "85",
            ],
            Some("cargo install --locked cargo-llvm-cov; rustup component add llvm-tools-preview"),
        ),
        Step::cargo(
            "features in isolation",
            &["hack", "check", "--each-feature", "--workspace", "--locked"],
            Some("cargo install --locked cargo-hack"),
        ),
        Step::cargo(
            "public API compatibility",
            &["xtask", "semver"],
            Some("cargo install --locked cargo-semver-checks"),
        ),
        Step::cargo(
            "workspace packages",
            &["package", "--workspace", "--locked", "--allow-dirty"],
            None,
        ),
        Step::cargo(
            "book",
            &["xtask", "book", "build"],
            Some("cargo install --locked mdbook"),
        ),
        Step::cargo("project template", &["xtask", "template", "check"], None),
        Step::cargo(
            "MSRV 1.94",
            &[
                "+1.94",
                "check",
                "--workspace",
                "--all-targets",
                "--all-features",
                "--locked",
            ],
            Some("rustup toolchain install 1.94"),
        ),
    ]
}

pub(crate) fn run(root: &Path, full: bool) -> Result<()> {
    execute(root, &plan(full), &mut io::stdout())
}

fn execute(root: &Path, steps: &[Step], output: &mut impl Write) -> Result<()> {
    let mut failures = Vec::new();
    for step in steps {
        writeln!(output, "\n== {} ==", step.name)?;
        output.flush()?;
        let started = Instant::now();
        let status = execute_step(root, step);
        match status {
            Ok(()) => {
                writeln!(
                    output,
                    "PASS {} ({:.2}s)",
                    step.name,
                    started.elapsed().as_secs_f64()
                )?;
            }
            Err(error) => {
                writeln!(output, "FAIL {}: {error}", step.name)?;
                if let Some(install) = step.install {
                    writeln!(
                        output,
                        "If the required tool is missing, install it with: {install}"
                    )?;
                }
                failures.push(step.name);
            }
        }
    }
    writeln!(
        output,
        "\nCI: {} passed; {} failed",
        steps.len() - failures.len(),
        failures.len()
    )?;
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!("CI failed: {}", failures.join(", ")).into())
    }
}

fn execute_step(root: &Path, step: &Step) -> Result<()> {
    if let ("cargo", ["xtask", arguments @ ..]) = (step.program, step.arguments.as_slice()) {
        return crate::run_in(root, arguments);
    }
    let mut command = step_command(root, step);
    let package_directory = if step.program == "cargo" && step.arguments.first() == Some(&"package")
    {
        let target = target_directory(root, step);
        std::fs::create_dir_all(&target)?;
        let directory = tempfile::Builder::new()
            .prefix("verify-")
            .tempdir_in(&target)?;
        command
            .env("CARGO_TARGET_DIR", directory.path())
            .env("CARGO_BUILD_BUILD_DIR", directory.path());
        Some(directory)
    } else {
        None
    };
    let status = command.status()?;
    if let Some(directory) = package_directory {
        preserve_package_archives(directory.path(), &target_directory(root, step))?;
        directory.close()?;
    }
    if status.success() {
        Ok(())
    } else {
        Err(format!("{}: {status}", step.program).into())
    }
}

fn preserve_package_archives(directory: &Path, target: &Path) -> Result<()> {
    let archives = match std::fs::read_dir(directory.join("package")) {
        Ok(archives) => archives,
        Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(source) => return Err(source.into()),
    };
    std::fs::create_dir_all(target.join("package"))?;
    for archive in archives {
        let archive = archive?;
        if archive
            .path()
            .extension()
            .is_some_and(|extension| extension == "crate")
            && archive.file_type()?.is_file()
        {
            std::fs::copy(
                archive.path(),
                target.join("package").join(archive.file_name()),
            )?;
        }
    }
    Ok(())
}

fn target_directory(root: &Path, step: &Step) -> PathBuf {
    let isolated = match step.arguments.first() {
        Some(&"package") => "target/package-check",
        Some(&"llvm-cov") => "target/llvm-cov",
        Some(&"hack") => "target/hack",
        _ => "target/ci",
    };
    if step.program == "cargo" {
        root.join(isolated)
    } else {
        root.join("target/ci")
    }
}

fn step_command(root: &Path, step: &Step) -> Command {
    let target_directory = target_directory(root, step);
    let mut command = Command::new(step.program);
    command
        .args(&step.arguments)
        .current_dir(root)
        .env("CARGO_TARGET_DIR", target_directory);
    if step.program == "cargo" && step.arguments.first() == Some(&"doc") {
        command.env("RUSTDOCFLAGS", "-D warnings");
    }
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_verification_cannot_overwrite_development_or_test_artifacts() {
        let root = crate::workspace_root();
        for (arguments, directory) in [
            (vec!["package", "--workspace"], "target/package-check"),
            (vec!["test", "--workspace"], "target/ci"),
            (vec!["llvm-cov", "--workspace"], "target/llvm-cov"),
            (vec!["hack", "check", "--each-feature"], "target/hack"),
        ] {
            let command = step_command(&root, &Step::cargo("artifact isolation", &arguments, None));
            let actual = command
                .get_envs()
                .find(|(name, _)| *name == "CARGO_TARGET_DIR")
                .and_then(|(_, value)| value)
                .unwrap();
            assert_eq!(Path::new(actual), root.join(directory));
        }
    }

    #[test]
    fn package_verification_uses_current_dependencies_when_versions_are_unchanged() {
        let root = crate::workspace_root()
            .join("target/ci-package-fixture")
            .join(std::process::id().to_string());
        for package in ["dependency", "consumer"] {
            std::fs::create_dir_all(root.join(package).join("src")).unwrap();
        }
        std::fs::write(
            root.join("Cargo.toml"),
            "[workspace]\nmembers=[\"dependency\",\"consumer\"]\nresolver=\"3\"\n",
        )
        .unwrap();
        std::fs::write(
            root.join("dependency/Cargo.toml"),
            "[package]\nname=\"paperplane-package-dependency-fixture\"\nversion=\"0.0.0\"\nedition=\"2024\"\n",
        )
        .unwrap();
        std::fs::write(
            root.join("consumer/Cargo.toml"),
            "[package]\nname=\"paperplane-package-consumer-fixture\"\nversion=\"0.0.0\"\nedition=\"2024\"\n[dependencies]\ndependency={package=\"paperplane-package-dependency-fixture\",path=\"../dependency\",version=\"0.0.0\"}\n",
        )
        .unwrap();
        let steps = [Step::cargo(
            "packages",
            &["package", "--workspace", "--offline", "--allow-dirty"],
            None,
        )];
        for symbol in ["first", "second"] {
            std::fs::write(
                root.join("dependency/src/lib.rs"),
                format!("pub fn {symbol}() -> u8 {{ 41 }}\n"),
            )
            .unwrap();
            std::fs::write(
                root.join("consumer/src/lib.rs"),
                format!("pub fn answer() -> u8 {{ dependency::{symbol}() + 1 }}\n"),
            )
            .unwrap();
            let mut output = Vec::new();
            let result = execute(&root, &steps, &mut output);
            assert!(
                result.is_ok(),
                "{symbol}: {}",
                String::from_utf8_lossy(&output)
            );
        }
        let target = root.join("target/package-check");
        for package in ["dependency", "consumer"] {
            assert!(
                target
                    .join("package")
                    .join(format!("paperplane-package-{package}-fixture-0.0.0.crate"))
                    .is_file()
            );
        }
        assert!(
            std::fs::read_dir(target)
                .unwrap()
                .all(|entry| { entry.unwrap().file_name() == "package" })
        );
    }

    #[test]
    fn standard_gates_verify_typed_specification_coverage() {
        assert!(
            plan(false)
                .iter()
                .any(|step| step.arguments == ["xtask", "spec", "coverage"])
        );
    }

    #[test]
    fn standard_gates_verify_generated_documentation_and_package_readmes() {
        assert!(
            plan(false)
                .iter()
                .any(|step| step.arguments == ["xtask", "docs", "check"])
        );
    }

    #[test]
    fn full_gates_verify_all_workspace_packages_without_publishing() {
        assert!(
            plan(true)
                .iter()
                .any(|step| step.arguments
                    == ["package", "--workspace", "--locked", "--allow-dirty"])
        );
        assert!(
            !plan(false)
                .iter()
                .any(|step| step.arguments.first() == Some(&"package"))
        );
    }

    #[test]
    fn full_gates_measure_parse_performance_and_check_the_baseline() {
        assert!(
            plan(true)
                .iter()
                .any(|step| step.arguments == ["xtask", "bench", "--check"])
        );
        assert!(
            !plan(false)
                .iter()
                .any(|step| step.arguments == ["xtask", "bench", "--check"])
        );
    }

    #[test]
    fn full_gates_measure_dispatch_throughput_and_allocations() {
        assert!(
            plan(true)
                .iter()
                .any(|step| step.arguments == ["xtask", "bench", "dispatch"])
        );
        assert!(
            !plan(false)
                .iter()
                .any(|step| step.arguments == ["xtask", "bench", "dispatch"])
        );
    }

    #[test]
    fn standard_gates_check_book_listings_and_full_gates_build_the_book() {
        let check = ["xtask", "book", "check"];
        let build = ["xtask", "book", "build"];
        assert!(plan(false).iter().any(|step| step.arguments == check));
        assert!(!plan(false).iter().any(|step| step.arguments == build));
        let rendering = plan(true)
            .into_iter()
            .find(|step| step.arguments == build)
            .unwrap();
        assert_eq!(rendering.install, Some("cargo install --locked mdbook"));
    }

    #[test]
    fn full_gates_build_and_test_the_project_template() {
        assert!(
            plan(true)
                .iter()
                .any(|step| step.arguments == ["xtask", "template", "check"])
        );
        assert!(
            !plan(false)
                .iter()
                .any(|step| step.arguments.starts_with(&["xtask", "template"]))
        );
    }

    #[test]
    fn full_gates_fuzz_with_a_real_sixty_second_budget() {
        assert!(
            plan(true)
                .iter()
                .any(|step| step.arguments == ["xtask", "fuzz", "--seconds", "60"])
        );
        assert!(
            !plan(false)
                .iter()
                .any(|step| step.arguments.starts_with(&["xtask", "fuzz"]))
        );
    }

    #[test]
    fn standard_gates_check_the_independent_fuzz_workspace() {
        let steps = plan(false);
        for arguments in [
            vec!["fmt", "--manifest-path", "fuzz/Cargo.toml", "--", "--check"],
            vec![
                "clippy",
                "--manifest-path",
                "fuzz/Cargo.toml",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
            vec![
                "deny",
                "--manifest-path",
                "fuzz/Cargo.toml",
                "--config",
                "deny.toml",
                "check",
            ],
        ] {
            assert!(
                steps.iter().any(|step| step.arguments == arguments),
                "{arguments:?}"
            );
        }
    }

    #[test]
    fn standard_gates_cover_the_foundation_without_mutating_sources() {
        let steps = plan(false);
        let commands: Vec<_> = steps.iter().map(|step| step.arguments.as_slice()).collect();
        assert_eq!(
            commands,
            vec![
                vec!["fmt", "--all", "--", "--check"],
                vec!["fmt", "--manifest-path", "fuzz/Cargo.toml", "--", "--check"],
                vec![
                    "clippy",
                    "--workspace",
                    "--all-targets",
                    "--all-features",
                    "--",
                    "-D",
                    "warnings"
                ],
                vec![
                    "clippy",
                    "--workspace",
                    "--all-targets",
                    "--no-default-features",
                    "--",
                    "-D",
                    "warnings"
                ],
                vec!["test", "--workspace", "--all-targets", "--all-features"],
                vec![
                    "clippy",
                    "--manifest-path",
                    "fuzz/Cargo.toml",
                    "--all-targets",
                    "--",
                    "-D",
                    "warnings"
                ],
                vec!["xtask", "check-comments"],
                vec!["xtask", "spec", "parse", "--check"],
                vec!["xtask", "codegen", "--check"],
                vec!["xtask", "fixtures", "generate", "--check"],
                vec!["xtask", "spec", "coverage"],
                vec!["xtask", "docs", "check"],
                vec!["xtask", "book", "check"],
                vec!["doc", "--workspace", "--all-features", "--no-deps"],
                vec!["deny", "check"],
                vec![
                    "deny",
                    "--manifest-path",
                    "fuzz/Cargo.toml",
                    "--config",
                    "deny.toml",
                    "check"
                ],
            ]
        );
    }

    #[test]
    fn full_gates_measure_coverage_of_handwritten_code_outside_generated() {
        let coverage = plan(true)
            .into_iter()
            .find(|step| step.arguments.first() == Some(&"llvm-cov"))
            .unwrap();
        assert_eq!(
            coverage.arguments,
            [
                "llvm-cov",
                "--workspace",
                "--all-features",
                "--locked",
                "--ignore-filename-regex",
                r"[/\\]generated[/\\]",
                "--fail-under-lines",
                "85",
            ]
        );
        let install = coverage.install.unwrap();
        assert!(install.contains("cargo install --locked cargo-llvm-cov"));
        assert!(install.contains("rustup component add llvm-tools-preview"));
        assert!(
            !plan(false)
                .iter()
                .any(|step| step.arguments.first() == Some(&"llvm-cov"))
        );
    }

    #[test]
    fn full_gates_check_every_feature_on_its_own() {
        let features = plan(true)
            .into_iter()
            .find(|step| step.arguments.first() == Some(&"hack"))
            .unwrap();
        assert_eq!(
            features.arguments,
            ["hack", "check", "--each-feature", "--workspace", "--locked"]
        );
        assert_eq!(features.install, Some("cargo install --locked cargo-hack"));
        assert!(
            !plan(false)
                .iter()
                .any(|step| step.arguments.first() == Some(&"hack"))
        );
    }

    #[test]
    fn full_gates_compare_the_public_api_with_the_last_release() {
        let semver = plan(true)
            .into_iter()
            .find(|step| step.arguments == ["xtask", "semver"])
            .unwrap();
        assert_eq!(
            semver.install,
            Some("cargo install --locked cargo-semver-checks")
        );
        assert!(
            !plan(false)
                .iter()
                .any(|step| step.arguments == ["xtask", "semver"])
        );
    }

    #[test]
    fn every_gate_that_needs_an_external_tool_names_its_installation_command() {
        let external = ["deny", "llvm-cov", "hack", "fuzz", "semver"];
        for step in plan(true) {
            if step
                .arguments
                .iter()
                .any(|argument| external.contains(argument))
            {
                assert!(step.install.is_some(), "{:?}", step.arguments);
            }
        }
    }

    #[test]
    fn full_gates_add_every_release_check_after_the_standard_ones() {
        let standard = plan(false).len();
        let full = plan(true);
        let names: Vec<_> = full[standard..].iter().map(|step| step.name).collect();
        assert_eq!(
            names,
            vec![
                "parse benchmarks",
                "dispatch benchmarks",
                "parse fuzzing",
                "code coverage",
                "features in isolation",
                "public API compatibility",
                "workspace packages",
                "book",
                "project template",
                "MSRV 1.94",
            ]
        );
    }

    #[test]
    fn full_gates_add_msrv_to_all_standard_checks() {
        let standard = plan(false);
        let full = plan(true);
        assert_eq!(&full[..standard.len()], standard.as_slice());
        assert_eq!(
            full.last().unwrap().arguments,
            [
                "+1.94",
                "check",
                "--workspace",
                "--all-targets",
                "--all-features",
                "--locked"
            ]
        );
        assert_eq!(
            full.last().unwrap().install,
            Some("rustup toolchain install 1.94")
        );
    }

    #[test]
    fn failed_check_does_not_skip_remaining_checks_and_fails_the_run() {
        let steps = [
            Step::cargo(
                "invalid command",
                &["paperplane-nonexistent-subcommand"],
                None,
            ),
            Step::cargo("cargo version", &["--version"], None),
        ];
        let mut output = Vec::new();
        assert!(execute(&crate::workspace_root(), &steps, &mut output).is_err());
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("FAIL invalid command"));
        assert!(output.contains("PASS cargo version"));
        assert!(output.contains("1 passed; 1 failed"));
    }

    #[test]
    fn missing_tool_reports_installation_and_fails() {
        let step = Step {
            name: "missing tool",
            program: "paperplane-nonexistent-executable",
            arguments: vec![],
            install: Some("cargo install --locked missing-tool"),
        };
        let mut output = Vec::new();
        assert!(execute(&crate::workspace_root(), &[step], &mut output).is_err());
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("FAIL missing tool"));
        assert!(output.contains("cargo install --locked missing-tool"));
        assert!(output.contains("0 passed; 1 failed"));
    }

    #[test]
    fn internal_gates_use_the_dispatcher_without_rebuilding_a_running_executable() {
        let steps = [Step::cargo("comments", &["xtask", "check-comments"], None)];
        let mut output = Vec::new();
        execute(&crate::workspace_root(), &steps, &mut output).unwrap();
        assert!(String::from_utf8(output).unwrap().contains("PASS comments"));
    }

    #[test]
    fn internal_gates_check_the_requested_workspace() {
        let root = crate::workspace_root()
            .join("target")
            .join("ci-comments-fixture");
        std::fs::create_dir_all(root.join("crates")).unwrap();
        std::fs::create_dir_all(root.join("xtask")).unwrap();
        std::fs::create_dir_all(root.join("fuzz")).unwrap();
        std::fs::create_dir_all(root.join("templates")).unwrap();
        let file = root.join("crates/invalid.rs");
        std::fs::write(&file, "// forbidden comment\n").unwrap();
        let mut output = Vec::new();
        let result = execute(
            &root,
            &[Step::cargo("comments", &["xtask", "check-comments"], None)],
            &mut output,
        );
        std::fs::remove_file(file).unwrap();
        assert!(result.is_err());
        assert!(String::from_utf8(output).unwrap().contains("FAIL comments"));
    }

    #[test]
    fn documentation_warnings_fail_the_documentation_gate() {
        let root = crate::workspace_root()
            .join("target/ci-doc-fixture")
            .join(std::process::id().to_string());
        std::fs::create_dir_all(root.join("generated")).unwrap();
        std::fs::write(root.join("Cargo.toml"), "[package]\nname=\"paperplane-ci-doc-fixture\"\nversion=\"0.0.0\"\nedition=\"2024\"\n[workspace]\n[lib]\npath=\"generated/lib.rs\"\n").unwrap();
        std::fs::write(
            root.join("generated/lib.rs"),
            "#[doc = \"[MissingType]\"]\npub struct Item;\n",
        )
        .unwrap();
        let mut output = Vec::new();
        assert!(
            execute(
                &root,
                &[Step::cargo("docs", &["doc", "--no-deps"], None)],
                &mut output
            )
            .is_err()
        );
        assert!(String::from_utf8(output).unwrap().contains("FAIL docs"));
    }
}
