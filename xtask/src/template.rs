use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

const TEMPLATE_DIRECTORY: &str = "templates/bot";
const CHECK_DIRECTORY: &str = "target/template-check";
const GENERATOR_MANIFEST: &str = "cargo-generate.toml";
const MANIFEST: &str = "Cargo.toml";
const LOCK: &str = "Cargo.lock";
const PROJECT_NAME: &str = "paperplane-template-bot";
const CRATE_NAME: &str = "paperplane_template_bot";
const OPENING: &str = "{{";
const CLOSING: &str = "}}";

const LOCAL_PACKAGES: [(&str, &str); 2] = [
    ("paperplane", "crates/paperplane-tg"),
    ("paperplane-test", "crates/paperplane-test"),
];

const DEPENDENCY_SECTIONS: [&str; 2] = ["dependencies", "dev-dependencies"];

const STEPS: [Step; 3] = [
    Step {
        name: "format",
        arguments: &["fmt", "--all", "--check"],
        install: "rustup component add rustfmt",
    },
    Step {
        name: "clippy",
        arguments: &[
            "clippy",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
        ],
        install: "rustup component add clippy",
    },
    Step {
        name: "tests",
        arguments: &["test", "--all-targets", "--all-features"],
        install: "rustup toolchain install stable",
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Step {
    name: &'static str,
    arguments: &'static [&'static str],
    install: &'static str,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum TemplateError {
    #[error("cannot access {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("{path}: unknown template placeholder {name}")]
    Placeholder { path: PathBuf, name: String },
    #[error("cannot parse the template manifest {path}: {source}")]
    Manifest {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("cannot serialize the template manifest: {0}")]
    Serialize(#[from] toml::ser::Error),
    #[error("the template manifest declares no dependency on {package}")]
    Dependency { package: &'static str },
    #[error("cannot run cargo {step}: {source}; install the tool with: {install}")]
    Tool {
        step: &'static str,
        install: &'static str,
        #[source]
        source: std::io::Error,
    },
    #[error("the generated project fails cargo {step}: {status}")]
    Step {
        step: &'static str,
        status: ExitStatus,
    },
    #[error("cannot write the template report: {0}")]
    Output(#[source] std::io::Error),
}

pub fn run(root: &Path, output: &mut impl Write) -> Result<(), TemplateError> {
    let project = prepare(root)?;
    for step in STEPS {
        writeln!(output, "== template {} ==", step.name).map_err(TemplateError::Output)?;
        output.flush().map_err(TemplateError::Output)?;
        execute(root, &project, step)?;
    }
    writeln!(
        output,
        "the project template builds, lints and tests cleanly in {}",
        project.display()
    )
    .map_err(TemplateError::Output)
}

pub fn prepare(root: &Path) -> Result<PathBuf, TemplateError> {
    let project = root.join(CHECK_DIRECTORY).join(PROJECT_NAME);
    prepare_in(root, &project)?;
    Ok(project)
}

pub fn prepare_in(root: &Path, project: &Path) -> Result<(), TemplateError> {
    let saved_lock = project.with_extension("lock");
    keep(&project.join(LOCK), &saved_lock)?;
    remove(project)?;
    materialize(&root.join(TEMPLATE_DIRECTORY), project)?;
    keep(&saved_lock, &project.join(LOCK))?;
    patch_manifest(root, project)
}

fn execute(root: &Path, project: &Path, step: Step) -> Result<(), TemplateError> {
    let status = Command::new("cargo")
        .args(step.arguments)
        .current_dir(project)
        .env("CARGO_TARGET_DIR", root.join(CHECK_DIRECTORY).join("build"))
        .status()
        .map_err(|source| TemplateError::Tool {
            step: step.name,
            install: step.install,
            source,
        })?;
    if status.success() {
        Ok(())
    } else {
        Err(TemplateError::Step {
            step: step.name,
            status,
        })
    }
}

fn materialize(template: &Path, project: &Path) -> Result<(), TemplateError> {
    create(project)?;
    for entry in entries(template)? {
        let name = entry
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if entry.is_dir() {
            materialize(&entry, &project.join(substitute(&name, &entry)?))?;
        } else if name != GENERATOR_MANIFEST {
            let source = read(&entry)?;
            write(
                &project.join(substitute(&name, &entry)?),
                &substitute(&source, &entry)?,
            )?;
        }
    }
    Ok(())
}

fn placeholder(name: &str) -> Option<&'static str> {
    match name {
        "project-name" => Some(PROJECT_NAME),
        "crate_name" => Some(CRATE_NAME),
        _ => None,
    }
}

fn substitute(text: &str, path: &Path) -> Result<String, TemplateError> {
    let mut substituted = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(OPENING) {
        let tail = &rest[start + OPENING.len()..];
        let Some(end) = tail.find(CLOSING) else {
            break;
        };
        let name = tail[..end].trim();
        let value = placeholder(name).ok_or_else(|| TemplateError::Placeholder {
            path: path.to_path_buf(),
            name: name.to_owned(),
        })?;
        substituted.push_str(&rest[..start]);
        substituted.push_str(value);
        rest = &tail[end + CLOSING.len()..];
    }
    substituted.push_str(rest);
    Ok(substituted)
}

fn patch_manifest(root: &Path, project: &Path) -> Result<(), TemplateError> {
    let path = project.join(MANIFEST);
    let source = read(&path)?;
    let mut manifest: toml::Table =
        toml::from_str(&source).map_err(|source| TemplateError::Manifest {
            path: path.clone(),
            source,
        })?;
    manifest.insert("workspace".into(), toml::Value::Table(toml::Table::new()));
    repoint(&mut manifest, root)?;
    write(&path, &toml::to_string(&manifest)?)
}

fn repoint(manifest: &mut toml::Table, root: &Path) -> Result<(), TemplateError> {
    for (package, directory) in LOCAL_PACKAGES {
        let path = root.join(directory).to_string_lossy().replace('\\', "/");
        let mut declared = false;
        for section in DEPENDENCY_SECTIONS {
            let Some(dependencies) = manifest
                .get_mut(section)
                .and_then(toml::Value::as_table_mut)
            else {
                continue;
            };
            let Some(entry) = dependencies.get_mut(package) else {
                continue;
            };
            let mut dependency = entry.as_table().cloned().unwrap_or_default();
            dependency.remove("version");
            dependency.insert("path".into(), toml::Value::String(path.clone()));
            *entry = toml::Value::Table(dependency);
            declared = true;
        }
        if !declared {
            return Err(TemplateError::Dependency { package });
        }
    }
    Ok(())
}

fn keep(source: &Path, destination: &Path) -> Result<(), TemplateError> {
    if !source.is_file() {
        return Ok(());
    }
    if let Some(parent) = destination.parent() {
        create(parent)?;
    }
    std::fs::copy(source, destination)
        .map(|_| ())
        .map_err(|source| TemplateError::Io {
            path: destination.to_path_buf(),
            source,
        })
}

fn remove(directory: &Path) -> Result<(), TemplateError> {
    match std::fs::remove_dir_all(directory) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(TemplateError::Io {
            path: directory.to_path_buf(),
            source,
        }),
    }
}

fn create(directory: &Path) -> Result<(), TemplateError> {
    std::fs::create_dir_all(directory).map_err(|source| TemplateError::Io {
        path: directory.to_path_buf(),
        source,
    })
}

fn entries(directory: &Path) -> Result<Vec<PathBuf>, TemplateError> {
    let failure = |source| TemplateError::Io {
        path: directory.to_path_buf(),
        source,
    };
    let mut entries: Vec<_> = std::fs::read_dir(directory)
        .map_err(failure)?
        .map(|entry| entry.map(|entry| entry.path()).map_err(failure))
        .collect::<Result<_, _>>()?;
    entries.sort();
    Ok(entries)
}

fn read(path: &Path) -> Result<String, TemplateError> {
    std::fs::read_to_string(path).map_err(|source| TemplateError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn write(path: &Path, contents: &str) -> Result<(), TemplateError> {
    std::fs::write(path, contents).map_err(|source| TemplateError::Io {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask is a member of the workspace root")
            .to_path_buf()
    }

    #[test]
    fn placeholders_become_the_project_and_crate_names() {
        let path = Path::new("src/main.rs");
        assert_eq!(
            substitute("use {{crate_name}}::router;", path).unwrap(),
            "use paperplane_template_bot::router;"
        );
        assert_eq!(
            substitute("name = \"{{ project-name }}\"\n", path).unwrap(),
            format!("name = \"{PROJECT_NAME}\"\n")
        );
        assert_eq!(
            substitute("{{project-name}}/{{crate_name}}", path).unwrap(),
            format!("{PROJECT_NAME}/{CRATE_NAME}")
        );
        assert_eq!(
            substitute("no placeholders", path).unwrap(),
            "no placeholders"
        );
    }

    #[test]
    fn an_unsupported_placeholder_names_itself_and_its_file() {
        let error = substitute("{{bot-username}}", Path::new("README.md")).unwrap_err();
        assert_eq!(
            error.to_string(),
            "README.md: unknown template placeholder bot-username"
        );
    }

    #[test]
    fn unterminated_braces_stay_in_the_output() {
        let path = Path::new("src/lib.rs");
        assert_eq!(
            substitute("{{project-name", path).unwrap(),
            "{{project-name"
        );
    }

    #[test]
    fn dependencies_are_repointed_at_the_workspace_crates() {
        let root = fixture();
        let mut manifest: toml::Table = toml::from_str(
            "[dependencies]\npaperplane = { package = \"paperplane-tg\", version = \"0.2\", features = [\"webhook\"] }\n[dev-dependencies]\npaperplane-test = \"0.2\"\n",
        )
        .unwrap();
        repoint(&mut manifest, &root).unwrap();
        let dependency = manifest["dependencies"]["paperplane"].as_table().unwrap();
        assert_eq!(dependency.get("version"), None);
        assert_eq!(dependency["package"].as_str().unwrap(), "paperplane-tg");
        assert_eq!(
            dependency["features"].as_array().unwrap(),
            &vec![toml::Value::String("webhook".into())]
        );
        assert!(
            Path::new(dependency["path"].as_str().unwrap())
                .join(MANIFEST)
                .is_file()
        );
        let development = manifest["dev-dependencies"]["paperplane-test"]
            .as_table()
            .unwrap();
        assert!(
            Path::new(development["path"].as_str().unwrap())
                .join(MANIFEST)
                .is_file()
        );
    }

    #[test]
    fn a_template_without_the_framework_dependency_is_rejected() {
        let mut manifest: toml::Table = toml::from_str("[dependencies]\ntokio = \"1\"\n").unwrap();
        let error = repoint(&mut manifest, &fixture()).unwrap_err();
        assert_eq!(
            error.to_string(),
            "the template manifest declares no dependency on paperplane"
        );
    }

    #[test]
    fn the_prepared_project_is_a_standalone_workspace_without_placeholders() {
        let root = fixture();
        let project = root
            .join(CHECK_DIRECTORY)
            .join(format!("prepared-{}", std::process::id()));
        prepare_in(&root, &project).unwrap();
        let manifest: toml::Table =
            toml::from_str(&read(&project.join(MANIFEST)).unwrap()).unwrap();
        assert!(manifest.contains_key("workspace"));
        assert_eq!(manifest["package"]["name"].as_str().unwrap(), PROJECT_NAME);
        let package_profiles = &manifest["profile"]["dev"]["package"];
        assert_eq!(package_profiles["*"]["debug"].as_integer(), Some(0));
        let bot_profile = package_profiles[PROJECT_NAME].as_table().unwrap();
        assert_eq!(
            bot_profile.get("debug").and_then(toml::Value::as_integer),
            Some(1)
        );
        assert_eq!(bot_profile["codegen-units"].as_integer(), Some(16));
        assert!(!project.join(GENERATOR_MANIFEST).exists());
        for file in [
            "src/main.rs",
            "src/lib.rs",
            "src/handlers.rs",
            "src/runtime.rs",
            "tests/dialogs.rs",
            "Dockerfile",
            ".dockerignore",
            ".gitignore",
            "README.md",
            ".github/workflows/ci.yml",
        ] {
            let source = read(&project.join(file)).unwrap();
            assert!(!source.contains(OPENING), "{file} keeps a placeholder");
        }
        assert!(
            read(&project.join("src/main.rs"))
                .unwrap()
                .contains(&format!("use {CRATE_NAME}::"))
        );
    }
}
