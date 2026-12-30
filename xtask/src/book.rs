use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitStatus};

const BOOKS_DIRECTORY: &str = "docs/book";
const SOURCE_DIRECTORY: &str = "src";
const SUMMARY: &str = "SUMMARY.md";
const INCLUDE_OPEN: &str = "{{#include ";
const INCLUDE_CLOSE: &str = "}}";
const FENCE: &str = "```";
const MDBOOK: &str = "mdbook";

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum BookError {
    #[error("cannot access {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot write the book report: {0}")]
    Output(#[source] std::io::Error),
    #[error("no book with a {SUMMARY} was found in {0}")]
    NoBooks(PathBuf),
    #[error("found {0} book problem(s)")]
    Violations(usize),
    #[error("cannot start mdbook for {book}: {source}")]
    Tool {
        book: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("mdbook failed for {book}: {status}")]
    Build { book: PathBuf, status: ExitStatus },
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Include {
    pub target: String,
    pub range: Option<(usize, usize)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chapter {
    pub includes: Vec<Include>,
    pub problems: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub books: usize,
    pub chapters: usize,
    pub includes: usize,
    pub violations: Vec<String>,
}

type Chapters = BTreeMap<String, Vec<Include>>;

pub fn check(root: &Path, output: &mut impl Write) -> Result<(), BookError> {
    let report = inspect(root)?;
    for violation in &report.violations {
        writeln!(output, "{violation}").map_err(BookError::Output)?;
    }
    if !report.violations.is_empty() {
        return Err(BookError::Violations(report.violations.len()));
    }
    writeln!(
        output,
        "checked {} chapters with {} includes in {} books, every listing comes from a tested file",
        report.chapters, report.includes, report.books
    )
    .map_err(BookError::Output)
}

pub fn build(root: &Path) -> Result<(), BookError> {
    for book in books(root)? {
        let status = Command::new(MDBOOK)
            .arg("build")
            .arg(&book)
            .current_dir(root)
            .status()
            .map_err(|source| BookError::Tool {
                book: book.clone(),
                source,
            })?;
        if !status.success() {
            return Err(BookError::Build { book, status });
        }
    }
    Ok(())
}

pub fn inspect(root: &Path) -> Result<Report, BookError> {
    let mut report = Report::default();
    let mut languages = BTreeMap::new();
    for book in books(root)? {
        let chapters = inspect_book(root, &book, &mut report)?;
        languages.insert(relative(root, &book), chapters);
    }
    report.books = languages.len();
    report.violations.extend(parity_problems(&languages));
    Ok(report)
}

pub fn parse_chapter(text: &str) -> Chapter {
    let mut chapter = Chapter::default();
    let mut block: Option<bool> = None;
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if let Some(info) = trimmed.strip_prefix(FENCE) {
            block = match block {
                Some(_) => None,
                None => Some(info.trim() == "rust"),
            };
            continue;
        }
        let included = include_in(trimmed);
        if block == Some(true) && !trimmed.is_empty() && !is_whole_include(trimmed) {
            chapter.problems.push(format!(
                "line {}: Rust code must be included from a tested file, not typed in the chapter",
                index + 1
            ));
        }
        match included {
            Some(Ok(include)) => chapter.includes.push(include),
            Some(Err(problem)) => chapter
                .problems
                .push(format!("line {}: {problem}", index + 1)),
            None => {}
        }
    }
    chapter
}

pub fn range_problem(include: &Include, source: &str) -> Option<String> {
    let (start, end) = include.range?;
    let lines: Vec<&str> = source.lines().collect();
    if start == 0 || start > end || end > lines.len() {
        return Some(format!(
            "lines {start}..{end} are outside the {} lines of the file",
            lines.len()
        ));
    }
    let listing = lines[start - 1..end].join("\n");
    let is_rust = Path::new(&include.target)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("rs"));
    if is_rust && syn::parse_file(&listing).is_err() {
        return Some(format!(
            "lines {start}..{end} do not cover whole Rust items"
        ));
    }
    None
}

pub fn parity_problems(languages: &BTreeMap<String, Chapters>) -> Vec<String> {
    let Some((reference_name, reference)) = languages.iter().next() else {
        return Vec::new();
    };
    let mut problems = Vec::new();
    for (name, chapters) in languages.iter().skip(1) {
        let paths: BTreeSet<&String> = reference.keys().chain(chapters.keys()).collect();
        for path in paths {
            match (reference.get(path), chapters.get(path)) {
                (Some(expected), Some(actual)) if expected != actual => problems.push(format!(
                    "{name}/{path}: includes differ from {reference_name}/{path}"
                )),
                (Some(_), None) => problems.push(format!(
                    "{name}: chapter {path} exists only in {reference_name}"
                )),
                (None, Some(_)) => problems.push(format!(
                    "{reference_name}: chapter {path} exists only in {name}"
                )),
                _ => {}
            }
        }
    }
    problems
}

fn is_whole_include(line: &str) -> bool {
    line.starts_with(INCLUDE_OPEN) && line.ends_with(INCLUDE_CLOSE)
}

fn include_in(line: &str) -> Option<Result<Include, String>> {
    let start = line.find(INCLUDE_OPEN)? + INCLUDE_OPEN.len();
    let length = line[start..].find(INCLUDE_CLOSE)?;
    Some(parse_include(line[start..start + length].trim()))
}

fn parse_include(directive: &str) -> Result<Include, String> {
    let parts: Vec<&str> = directive.split(':').collect();
    let range = match parts.as_slice() {
        [_] => None,
        [_, start, end] => match (start.parse(), end.parse()) {
            (Ok(start), Ok(end)) => Some((start, end)),
            _ => return Err(format!("include {directive} has a non-numeric line range")),
        },
        _ => {
            return Err(format!(
                "include {directive} must name a whole file or an exact start:end line range"
            ));
        }
    };
    Ok(Include {
        target: parts[0].to_owned(),
        range,
    })
}

fn inspect_book(root: &Path, book: &Path, report: &mut Report) -> Result<Chapters, BookError> {
    let source = book.join(SOURCE_DIRECTORY);
    let mut files = Vec::new();
    collect_markdown(&source, &mut files)?;
    files.sort();
    let summary = read(&source.join(SUMMARY))?;
    let mut chapters = Chapters::new();
    for file in files {
        let name = relative(&source, &file);
        let label = relative(root, &file);
        if name != SUMMARY && !summary.contains(&format!("({name})")) {
            report
                .violations
                .push(format!("{label}: the chapter is not listed in {SUMMARY}"));
        }
        let chapter = parse_chapter(&read(&file)?);
        report.chapters += 1;
        report.includes += chapter.includes.len();
        report.violations.extend(
            chapter
                .problems
                .iter()
                .map(|problem| format!("{label}: {problem}")),
        );
        let mut resolved = Vec::new();
        for include in chapter.includes {
            match resolve(root, &file, &include) {
                Ok(target) => {
                    if let Some(problem) = range_problem(&include, &read(&root.join(&target))?) {
                        report
                            .violations
                            .push(format!("{label}: {target}: {problem}"));
                    }
                    resolved.push(Include {
                        target,
                        range: include.range,
                    });
                }
                Err(problem) => report.violations.push(format!("{label}: {problem}")),
            }
        }
        chapters.insert(name, resolved);
    }
    Ok(chapters)
}

fn resolve(root: &Path, chapter: &Path, include: &Include) -> Result<String, String> {
    let directory = chapter.parent().unwrap_or(root);
    let mut path = PathBuf::new();
    for component in directory.join(&include.target).components() {
        match component {
            Component::ParentDir => {
                path.pop();
            }
            Component::CurDir => {}
            other => path.push(other),
        }
    }
    if !path.starts_with(root) {
        return Err(format!(
            "include {} points outside the repository",
            include.target
        ));
    }
    if !path.is_file() {
        return Err(format!("include {} does not exist", include.target));
    }
    Ok(relative(root, &path))
}

fn books(root: &Path) -> Result<Vec<PathBuf>, BookError> {
    let directory = root.join(BOOKS_DIRECTORY);
    let entries = std::fs::read_dir(&directory).map_err(|source| BookError::Io {
        path: directory.clone(),
        source,
    })?;
    let mut books = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|source| BookError::Io {
                path: directory.clone(),
                source,
            })?
            .path();
        if path.join(SOURCE_DIRECTORY).join(SUMMARY).is_file() {
            books.push(path);
        }
    }
    if books.is_empty() {
        return Err(BookError::NoBooks(directory));
    }
    books.sort();
    Ok(books)
}

fn collect_markdown(directory: &Path, files: &mut Vec<PathBuf>) -> Result<(), BookError> {
    let failed = |source| BookError::Io {
        path: directory.to_path_buf(),
        source,
    };
    for entry in std::fs::read_dir(directory).map_err(failed)? {
        let path = entry.map_err(failed)?.path();
        if path.is_dir() {
            collect_markdown(&path, files)?;
        } else if path.extension().is_some_and(|extension| extension == "md") {
            files.push(path);
        }
    }
    Ok(())
}

fn read(path: &Path) -> Result<String, BookError> {
    std::fs::read_to_string(path).map_err(|source| BookError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn relative(base: &Path, path: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn include(target: &str, range: Option<(usize, usize)>) -> Include {
        Include {
            target: target.to_owned(),
            range,
        }
    }

    #[test]
    fn chapters_collect_whole_file_and_ranged_includes() {
        let chapter = parse_chapter(
            "text\n```rust\n{{#include ../a.rs:3:9}}\n```\n```toml\nname = \"bot\"\n```\n```rust\n{{#include ../b.rs}}\n```\n",
        );
        assert_eq!(
            chapter.includes,
            [include("../a.rs", Some((3, 9))), include("../b.rs", None)]
        );
        assert_eq!(chapter.problems, Vec::<String>::new());
    }

    #[test]
    fn typed_rust_code_is_reported_but_foreign_snippets_are_allowed() {
        let typed = parse_chapter("```rust\nlet x = 1;\n```\n");
        assert_eq!(typed.problems.len(), 1);
        assert!(typed.problems[0].starts_with("line 2: Rust code must be included"));
        let foreign =
            parse_chapter("```rust,ignore\nlet theirs = 1;\n```\n```python\nprint(1)\n```\n");
        assert_eq!(foreign.problems, Vec::<String>::new());
    }

    #[test]
    fn anchors_and_open_ranges_are_rejected() {
        for directive in ["a.rs:anchor", "a.rs:2", "a.rs:2:", "a.rs:x:9"] {
            let chapter = parse_chapter(&format!("{{{{#include {directive}}}}}\n"));
            assert_eq!(chapter.problems.len(), 1, "{directive}");
            assert!(chapter.includes.is_empty(), "{directive}");
        }
    }

    #[test]
    fn ranges_must_stay_inside_the_file_and_cover_whole_items() {
        let source = "use std::fmt;\n\nfn first() {\n    second();\n}\n\nfn second() {}\n";
        let whole = include("a.rs", Some((3, 5)));
        assert_eq!(range_problem(&whole, source), None);
        assert_eq!(range_problem(&include("a.rs", None), source), None);
        let cut = range_problem(&include("a.rs", Some((3, 4))), source).unwrap();
        assert!(cut.contains("do not cover whole Rust items"));
        for range in [(0, 2), (5, 3), (6, 8)] {
            let outside = range_problem(&include("a.rs", Some(range)), source).unwrap();
            assert!(outside.contains("outside the 7 lines"), "{range:?}");
        }
        let toml = include("Cargo.toml", Some((1, 1)));
        assert_eq!(range_problem(&toml, "[package\n"), None);
    }

    #[test]
    fn translations_must_have_the_same_chapters_and_listings() {
        let chapters = |entries: &[(&str, Option<(usize, usize)>)]| -> Chapters {
            entries
                .iter()
                .map(|(path, range)| ((*path).to_owned(), vec![include("examples/a.rs", *range)]))
                .collect()
        };
        let mut languages = BTreeMap::new();
        languages.insert(
            "en".to_owned(),
            chapters(&[("a.md", Some((1, 4))), ("b.md", None)]),
        );
        languages.insert(
            "ru".to_owned(),
            chapters(&[("a.md", Some((1, 5))), ("c.md", None)]),
        );
        assert_eq!(
            parity_problems(&languages),
            [
                "ru/a.md: includes differ from en/a.md",
                "ru: chapter b.md exists only in en",
                "en: chapter c.md exists only in ru",
            ]
        );
        languages.insert(
            "ru".to_owned(),
            chapters(&[("a.md", Some((1, 4))), ("b.md", None)]),
        );
        assert_eq!(parity_problems(&languages), Vec::<String>::new());
    }

    #[test]
    fn the_committed_book_passes_the_check() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let report = inspect(root).unwrap();
        assert_eq!(report.violations, Vec::<String>::new());
        assert_eq!(report.books, 2);
        assert!(report.includes > 200);
    }
}
