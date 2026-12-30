use std::fmt;
use std::path::{Component, Path, PathBuf};

pub const CHAPTERS: [&str; 19] = [
    "introduction.md",
    "quick-start.md",
    "concepts/bot-and-requests.md",
    "concepts/router-and-handlers.md",
    "concepts/filters.md",
    "concepts/extractors.md",
    "concepts/middleware.md",
    "concepts/state.md",
    "concepts/errors.md",
    "deploy/polling.md",
    "deploy/webhook.md",
    "deploy/docker.md",
    "deploy/systemd.md",
    "testing.md",
    "performance.md",
    "migration/aiogram.md",
    "migration/teloxide.md",
    "faq.md",
    "recipes/README.md",
];
pub const LANGUAGES: [&str; 2] = ["ru", "en"];
const BOOK_DIRECTORY: &str = "docs/book/";
const CHAPTER_DIRECTORY: &str = "src/";
const DEFAULT_README: &str = "README.md";
const LINK_OPENING: &str = "](";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    Missing,
    NoChapter,
    UnknownChapter(String),
    AbsentChapter(String),
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing => formatter.write_str("the package has no README"),
            Self::NoChapter => {
                formatter.write_str("the README links to no chapter of the book in docs/book")
            }
            Self::UnknownChapter(target) => {
                write!(formatter, "link {target} is not a chapter of the book")
            }
            Self::AbsentChapter(chapter) => {
                write!(formatter, "linked chapter {chapter} does not exist")
            }
        }
    }
}

pub fn declared_path(manifest: &str) -> Result<PathBuf, toml::de::Error> {
    let manifest: toml::Table = toml::from_str(manifest)?;
    let declared = manifest
        .get("package")
        .and_then(|package| package.get("readme"))
        .and_then(toml::Value::as_str)
        .unwrap_or(DEFAULT_README);
    Ok(PathBuf::from(declared))
}

pub fn shared(declared: &Path) -> bool {
    resolve(&[], &segments(declared).join("/")).is_none()
}

pub fn locate(root: &Path, package: &Path, declared: &Path) -> Option<PathBuf> {
    let package = package.strip_prefix(root).unwrap_or(package);
    let base = segments(package);
    let target = segments(declared).join("/");
    let path = PathBuf::from(resolve(&base, &target)?);
    root.join(&path).is_file().then_some(path)
}

pub fn problems(readme: &Path, text: &str, exists: impl Fn(&Path) -> bool) -> Vec<Problem> {
    let base = readme.parent().map(segments).unwrap_or_default();
    let mut problems = Vec::new();
    let mut chapters = 0_usize;
    for target in links(text) {
        let Some(resolved) = resolve(&base, target) else {
            continue;
        };
        let Some(inside) = resolved.strip_prefix(BOOK_DIRECTORY) else {
            continue;
        };
        if !is_chapter(inside) {
            problems.push(Problem::UnknownChapter(target.to_owned()));
        } else if !exists(Path::new(&resolved)) {
            problems.push(Problem::AbsentChapter(resolved));
        } else {
            chapters += 1;
        }
    }
    if chapters == 0 && problems.is_empty() {
        problems.push(Problem::NoChapter);
    }
    problems
}

fn is_chapter(inside: &str) -> bool {
    inside.split_once('/').is_some_and(|(language, path)| {
        LANGUAGES.contains(&language)
            && path
                .strip_prefix(CHAPTER_DIRECTORY)
                .is_some_and(|chapter| CHAPTERS.contains(&chapter))
    })
}

fn links(text: &str) -> Vec<&str> {
    text.match_indices(LINK_OPENING)
        .filter_map(|(index, opening)| {
            let rest = &text[index + opening.len()..];
            let target = &rest[..rest.find(')')?];
            let target = target.split_whitespace().next()?;
            let target = target.split('#').next()?;
            (!target.is_empty() && !target.contains(':')).then_some(target)
        })
        .collect()
}

fn segments(path: &Path) -> Vec<String> {
    path.components()
        .map(|component| match component {
            Component::ParentDir => "..".to_owned(),
            other => other.as_os_str().to_string_lossy().into_owned(),
        })
        .collect()
}

fn resolve(base: &[String], target: &str) -> Option<String> {
    let mut resolved: Vec<&str> = base.iter().map(String::as_str).collect();
    for segment in target.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                resolved.pop()?;
            }
            segment => resolved.push(segment),
        }
    }
    Some(resolved.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(readme: &str, text: &str) -> Vec<Problem> {
        problems(Path::new(readme), text, |_| true)
    }

    #[test]
    fn a_crate_readme_linking_to_a_chapter_is_complete() {
        let text = "## Книга\n\n- [Тестирование](../../docs/book/ru/src/testing.md#диалоги)\n";
        assert_eq!(check("crates/paperplane-test/README.md", text), []);
    }

    #[test]
    fn the_workspace_readme_links_relative_to_the_repository_root() {
        let text = "[Быстрый старт](docs/book/ru/src/quick-start.md) и [EN](./docs/book/en/src/quick-start.md)";
        assert_eq!(check("README.md", text), []);
    }

    #[test]
    fn a_readme_without_book_links_is_reported() {
        let text = "[Bot API](https://core.telegram.org/bots/api) and [license](../../LICENSE-MIT)";
        assert_eq!(
            check("crates/paperplane-types/README.md", text),
            [Problem::NoChapter]
        );
    }

    #[test]
    fn links_outside_the_fixed_chapter_list_are_reported() {
        let text = "[глава](../../docs/book/ru/src/concepts/unknown.md) [книга](../../docs/book/ru/book.toml) [язык](../../docs/book/de/src/faq.md)";
        assert_eq!(
            check("crates/paperplane-fsm/README.md", text),
            [
                Problem::UnknownChapter("../../docs/book/ru/src/concepts/unknown.md".into()),
                Problem::UnknownChapter("../../docs/book/ru/book.toml".into()),
                Problem::UnknownChapter("../../docs/book/de/src/faq.md".into()),
            ]
        );
    }

    #[test]
    fn a_link_to_a_chapter_that_was_not_written_is_reported() {
        let text =
            "[FAQ](../../docs/book/ru/src/faq.md) [тесты](../../docs/book/ru/src/testing.md)";
        let found = problems(
            Path::new("crates/paperplane-test/README.md"),
            text,
            |path| path == Path::new("docs/book/ru/src/testing.md"),
        );
        assert_eq!(
            found,
            [Problem::AbsentChapter("docs/book/ru/src/faq.md".into())]
        );
    }

    #[test]
    fn links_escaping_the_repository_are_ignored() {
        let text = "[снаружи](../../../docs/book/ru/src/faq.md)";
        assert_eq!(
            check("crates/paperplane-test/README.md", text),
            [Problem::NoChapter]
        );
    }

    #[test]
    fn the_manifest_decides_which_readme_belongs_to_the_package() {
        assert_eq!(
            declared_path("[package]\nname = \"paperplane-tg\"\nreadme = \"../../README.md\"\n")
                .unwrap(),
            Path::new("../../README.md")
        );
        assert_eq!(
            declared_path("[package]\nname = \"paperplane-types\"\n").unwrap(),
            Path::new("README.md")
        );
        assert!(declared_path("[package").is_err());
    }

    #[test]
    fn a_readme_declared_outside_the_package_belongs_to_the_workspace() {
        assert!(shared(Path::new("../../README.md")));
        assert!(!shared(Path::new("README.md")));
        assert!(!shared(Path::new("docs/README.md")));
    }

    #[test]
    fn the_declared_readme_is_located_relative_to_the_package() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let package = root.join("crates/paperplane-tg");
        assert_eq!(
            locate(root, &package, Path::new("../../README.md")),
            Some(PathBuf::from("README.md"))
        );
        assert_eq!(locate(root, &package, Path::new("ABSENT.md")), None);
    }
}
