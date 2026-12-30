use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::Result;

const SCANNED_ROOTS: [&str; 4] = ["crates", "xtask", "fuzz", "templates"];
const BUILD_DIRECTORY: &str = "target";
const GENERATED_DIRECTORY: &str = "generated";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommentKind {
    Line,
    Block,
    DocLine,
    DocBlock,
    DocAttribute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Origin {
    HandWritten,
    Generated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Comment {
    pub(crate) line: usize,
    pub(crate) kind: CommentKind,
}

impl CommentKind {
    fn is_documentation(self) -> bool {
        matches!(self, Self::DocLine | Self::DocBlock | Self::DocAttribute)
    }
}

impl Origin {
    fn of(relative: &Path) -> Self {
        let generated = relative
            .components()
            .any(|component| component.as_os_str() == GENERATED_DIRECTORY);
        if generated {
            Self::Generated
        } else {
            Self::HandWritten
        }
    }

    fn permits(self, kind: CommentKind) -> bool {
        self == Self::Generated && kind.is_documentation()
    }
}

impl fmt::Display for CommentKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Line => "line comment",
            Self::Block => "block comment",
            Self::DocLine => "doc comment",
            Self::DocBlock => "doc block comment",
            Self::DocAttribute => "doc attribute",
        })
    }
}

pub(crate) fn check(root: &Path) -> Result<()> {
    let mut files = Vec::new();
    for directory in SCANNED_ROOTS {
        collect_rust_files(&root.join(directory), &mut files)?;
    }
    let mut violations = 0_usize;
    for file in &files {
        let source = fs::read_to_string(file)
            .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
        let relative = file.strip_prefix(root).unwrap_or(file);
        for comment in forbidden_comments(&source, Origin::of(relative)) {
            eprintln!("{}:{}: {}", relative.display(), comment.line, comment.kind);
            violations += 1;
        }
    }
    if violations > 0 {
        return Err(format!(
            "found {violations} forbidden comment(s); hand-written code must not contain comments, generated code may contain only documentation"
        )
        .into());
    }
    println!("checked {} files, no forbidden comments found", files.len());
    Ok(())
}

pub(crate) fn forbidden_comments(source: &str, origin: Origin) -> Vec<Comment> {
    find_comments(source)
        .into_iter()
        .filter(|comment| !origin.permits(comment.kind))
        .collect()
}

fn collect_rust_files(directory: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("cannot list {}: {error}", directory.display()))?;
    for entry in entries {
        let path = entry?.path();
        if path.is_dir() {
            if !is_build_directory(&path) {
                collect_rust_files(&path, files)?;
            }
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    Ok(())
}

fn is_build_directory(path: &Path) -> bool {
    path.file_name().is_some_and(|name| name == BUILD_DIRECTORY)
}

pub(crate) fn find_comments(source: &str) -> Vec<Comment> {
    let mut scanner = Scanner {
        chars: source.chars().collect(),
        position: 0,
        line: 1,
        comments: Vec::new(),
    };
    scanner.scan();
    scanner.comments
}

struct Scanner {
    chars: Vec<char>,
    position: usize,
    line: usize,
    comments: Vec<Comment>,
}

impl Scanner {
    fn scan(&mut self) {
        while let Some(current) = self.peek(0) {
            match (current, self.peek(1)) {
                ('/', Some('/')) => self.skip_line_comment(),
                ('/', Some('*')) => self.skip_block_comment(),
                ('"', _) => self.skip_string(),
                ('\'', _) => self.skip_char_or_lifetime(),
                ('#', _) if self.at_doc_attribute() => {
                    self.record(CommentKind::DocAttribute);
                    self.advance(1);
                }
                _ => match self.raw_string_prefix() {
                    Some((prefix_length, hashes)) => self.skip_raw_string(prefix_length, hashes),
                    None => self.advance(1),
                },
            }
        }
    }

    fn peek(&self, offset: usize) -> Option<char> {
        self.chars.get(self.position + offset).copied()
    }

    fn advance(&mut self, count: usize) {
        for _ in 0..count {
            let Some(current) = self.peek(0) else { return };
            if current == '\n' {
                self.line += 1;
            }
            self.position += 1;
        }
    }

    fn advance_past(&mut self, terminator: char) {
        while let Some(current) = self.peek(0) {
            self.advance(1);
            if current == terminator {
                return;
            }
        }
    }

    fn record(&mut self, kind: CommentKind) {
        self.comments.push(Comment {
            line: self.line,
            kind,
        });
    }

    fn skip_line_comment(&mut self) {
        let documentation = match self.peek(2) {
            Some('!') => true,
            Some('/') => self.peek(3) != Some('/'),
            _ => false,
        };
        self.record(if documentation {
            CommentKind::DocLine
        } else {
            CommentKind::Line
        });
        while self.peek(0).is_some_and(|current| current != '\n') {
            self.advance(1);
        }
    }

    fn skip_block_comment(&mut self) {
        let documentation = match self.peek(2) {
            Some('!') => true,
            Some('*') => !matches!(self.peek(3), Some('*' | '/')),
            _ => false,
        };
        self.record(if documentation {
            CommentKind::DocBlock
        } else {
            CommentKind::Block
        });
        self.advance(2);
        let mut depth = 1_usize;
        while depth > 0 && self.peek(0).is_some() {
            match (self.peek(0), self.peek(1)) {
                (Some('/'), Some('*')) => {
                    depth += 1;
                    self.advance(2);
                }
                (Some('*'), Some('/')) => {
                    depth -= 1;
                    self.advance(2);
                }
                _ => self.advance(1),
            }
        }
    }

    fn skip_string(&mut self) {
        self.advance(1);
        while let Some(current) = self.peek(0) {
            match current {
                '\\' => self.advance(2),
                '"' => {
                    self.advance(1);
                    return;
                }
                _ => self.advance(1),
            }
        }
    }

    fn skip_char_or_lifetime(&mut self) {
        if self.peek(1) == Some('\\') {
            self.advance(3);
            self.advance_past('\'');
        } else if self.peek(2) == Some('\'') {
            self.advance(3);
        } else {
            self.advance(1);
        }
    }

    fn at_doc_attribute(&self) -> bool {
        let mut offset = 1;
        if self.peek(offset) == Some('!') {
            offset += 1;
        }
        if self.peek(offset) != Some('[') {
            return false;
        }
        offset = self.skip_whitespace_from(offset + 1);
        let names_doc = "doc"
            .chars()
            .enumerate()
            .all(|(index, expected)| self.peek(offset + index) == Some(expected));
        if !names_doc {
            return false;
        }
        offset = self.skip_whitespace_from(offset + 3);
        self.peek(offset) == Some('=')
    }

    fn skip_whitespace_from(&self, mut offset: usize) -> usize {
        while self.peek(offset).is_some_and(char::is_whitespace) {
            offset += 1;
        }
        offset
    }

    fn raw_string_prefix(&self) -> Option<(usize, usize)> {
        let follows_identifier = self
            .position
            .checked_sub(1)
            .is_some_and(|previous| is_identifier_char(self.chars[previous]));
        if follows_identifier {
            return None;
        }
        let mut offset = usize::from(matches!(self.peek(0), Some('b' | 'c')));
        if self.peek(offset) != Some('r') {
            return None;
        }
        offset += 1;
        let hashes_start = offset;
        while self.peek(offset) == Some('#') {
            offset += 1;
        }
        (self.peek(offset) == Some('"')).then_some((offset + 1, offset - hashes_start))
    }

    fn skip_raw_string(&mut self, prefix_length: usize, hashes: usize) {
        self.advance(prefix_length);
        while let Some(current) = self.peek(0) {
            let closes = current == '"' && (1..=hashes).all(|index| self.peek(index) == Some('#'));
            if closes {
                self.advance(1 + hashes);
                return;
            }
            self.advance(1);
        }
    }
}

fn is_identifier_char(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_handwritten_fuzz_targets_for_forbidden_comments() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("target/comment-fuzz-test")
            .join(std::process::id().to_string());
        for directory in SCANNED_ROOTS {
            fs::create_dir_all(root.join(directory)).unwrap();
        }
        fs::write(root.join("fuzz/parse_update.rs"), "// forbidden\n").unwrap();
        assert!(
            check(&root)
                .unwrap_err()
                .to_string()
                .contains("forbidden comment")
        );
    }

    fn lines(source: &str) -> Vec<(usize, CommentKind)> {
        find_comments(source)
            .into_iter()
            .map(|comment| (comment.line, comment.kind))
            .collect()
    }

    #[test]
    fn accepts_code_without_comments() {
        assert_eq!(lines("fn main() {\n    let total = 2 / 1 * 3;\n}\n"), []);
    }

    #[test]
    fn classifies_line_comments_with_line_numbers() {
        let source =
            "//! crate docs\nfn a() {}\n/// item docs\nfn b() {} // trailing\n//// banner\n";
        assert_eq!(
            lines(source),
            vec![
                (1, CommentKind::DocLine),
                (3, CommentKind::DocLine),
                (4, CommentKind::Line),
                (5, CommentKind::Line)
            ]
        );
    }

    #[test]
    fn classifies_block_comments_and_reports_nested_once() {
        let source = "/* outer /* inner */ still outer */\n/** doc */\n/*! inner doc */\n/**/\n/*** stars */\n";
        assert_eq!(
            lines(source),
            vec![
                (1, CommentKind::Block),
                (2, CommentKind::DocBlock),
                (3, CommentKind::DocBlock),
                (4, CommentKind::Block),
                (5, CommentKind::Block)
            ]
        );
    }

    #[test]
    fn generated_code_may_contain_only_documentation() {
        let source =
            "/// from the spec\n#[doc = \"also docs\"]\npub struct A; // stray\n/* stray */\n";
        let kinds = |origin| {
            forbidden_comments(source, origin)
                .into_iter()
                .map(|comment| comment.kind)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            kinds(Origin::Generated),
            vec![CommentKind::Line, CommentKind::Block]
        );
        assert_eq!(kinds(Origin::HandWritten).len(), 4);
    }

    #[test]
    fn detects_generated_origin_by_directory() {
        assert_eq!(
            Origin::of(Path::new(
                "crates/paperplane-types/src/generated/stickers.rs"
            )),
            Origin::Generated
        );
        assert_eq!(
            Origin::of(Path::new("crates/paperplane-types/src/ids.rs")),
            Origin::HandWritten
        );
    }

    #[test]
    fn ignores_comment_markers_inside_strings() {
        let source = "let url = \"https://core.telegram.org\";\nlet escaped = \"quote \\\" // still string\";\n";
        assert_eq!(lines(source), []);
    }

    #[test]
    fn ignores_comment_markers_inside_raw_strings() {
        let source = r##"let a = r#"say "hi" // not a comment"#; let b = br"/* raw */";"##;
        assert_eq!(lines(source), []);
    }

    #[test]
    fn distinguishes_char_literals_from_lifetimes() {
        let source = "fn f<'a>(x: &'a str) -> char { let q = '\"'; let s = '\\''; x.len(); q }\nlet path = \"//\";\n";
        assert_eq!(lines(source), []);
    }

    #[test]
    fn keeps_line_numbers_across_multiline_strings() {
        let source = "let text = \"first\nsecond\";\n// here\n";
        assert_eq!(lines(source), vec![(3, CommentKind::Line)]);
    }

    #[test]
    fn reports_doc_attributes_but_not_doc_flags() {
        let source =
            "#[doc = \"text\"]\nstruct A;\n#[doc(hidden)]\nstruct B;\n#![doc = \"crate\"]\n";
        assert_eq!(
            lines(source),
            vec![
                (1, CommentKind::DocAttribute),
                (5, CommentKind::DocAttribute)
            ]
        );
    }

    #[test]
    fn treats_raw_identifiers_as_code() {
        assert_eq!(lines("let r#type = 1; let value = r#type / 2;"), []);
    }
}
