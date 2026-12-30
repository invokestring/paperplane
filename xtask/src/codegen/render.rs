use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

use heck::ToSnakeCase;
use proc_macro2::{Delimiter, Group, Punct, Spacing, TokenStream, TokenTree};
use quote::{format_ident, quote};

#[derive(Debug, Clone)]
pub struct RustItem {
    pub name: String,
    pub anchor: String,
    pub section: String,
    pub description: String,
    pub body: TokenStream,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RenderError {
    #[error("invalid Rust identifier {name}: {source}")]
    Name {
        name: String,
        #[source]
        source: syn::Error,
    },
    #[error("duplicate generated item {name}")]
    Duplicate { name: String },
    #[error("sections {first:?} and {second:?} share generated module {module}")]
    SectionCollision {
        module: String,
        first: String,
        second: String,
    },
    #[error("invalid generated Rust in {file}: {source}")]
    Syntax {
        file: PathBuf,
        #[source]
        source: syn::Error,
    },
    #[error("cannot format generated file {path}: {source}")]
    Format {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("rustfmt failed for {path}: {status}: {stderr}")]
    FormatStatus {
        path: PathBuf,
        status: ExitStatus,
        stderr: String,
    },
    #[error("cannot read generated path {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot write generated path {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("generated files are outdated: {paths:?}; run {command}")]
    Outdated {
        paths: Vec<PathBuf>,
        command: &'static str,
    },
    #[error("generated file must be a relative .{extension} filename: {path}")]
    FileName {
        path: PathBuf,
        extension: &'static str,
    },
    #[error("expected a regular generated file: {path}")]
    FileKind { path: PathBuf },
}

pub fn documentation(description: &str, anchor: &str) -> TokenStream {
    let reference = format!(
        "[Telegram Bot API](https://core.telegram.org/bots/api#{})",
        super::compatibility::telegram_name(anchor).to_ascii_lowercase()
    );
    let text = if description.is_empty() {
        reference
    } else {
        format!("{}\n\n{reference}", rustdoc_markdown(description))
    };
    let mut attributes = TokenStream::new();
    for line in text.lines() {
        let line = if line.is_empty() {
            String::new()
        } else {
            format!(" {line}")
        };
        let contents = quote! { doc = #line };
        attributes.extend([
            TokenTree::Punct(Punct::new('#', Spacing::Alone)),
            TokenTree::Group(Group::new(Delimiter::Bracket, contents)),
        ]);
    }
    attributes
}

fn rustdoc_markdown(text: &str) -> String {
    let paragraphs = rustdoc_paragraphs(text);
    let mut text = paragraphs.as_str();
    let mut output = String::with_capacity(text.len());
    while !text.is_empty() {
        if let Some(length) = literal_html_tag(text) {
            output.push('`');
            output.push_str(&text[..length]);
            output.push('`');
            text = &text[length..];
            continue;
        }
        if let Some(length) = markdown_span(text) {
            output.push_str(&text[..length]);
            text = &text[length..];
            continue;
        }
        let length = text
            .find(|character: char| !character.is_ascii_alphanumeric() && character != '_')
            .unwrap_or(text.len());
        if length == 0 {
            let character = text.chars().next().expect("nonempty remaining Markdown");
            output.push(character);
            text = &text[character.len_utf8()..];
            continue;
        }
        let word = &text[..length];
        let identifier = word.trim_matches('_');
        let has_case_change = identifier.chars().skip(1).any(char::is_uppercase)
            && identifier.chars().any(char::is_lowercase);
        if identifier.contains('_') || has_case_change {
            let leading = word.len() - word.trim_start_matches('_').len();
            output.push_str(&word[..leading]);
            output.push('`');
            output.push_str(identifier);
            output.push('`');
            output.push_str(&word[leading + identifier.len()..]);
        } else {
            output.push_str(word);
        }
        text = &text[length..];
    }
    output
}

fn rustdoc_paragraphs(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut list = false;
    let mut fenced = false;
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
        let item = trimmed.starts_with("- ")
            || trimmed.starts_with("* ")
            || trimmed.starts_with("+ ")
            || (digits > 0
                && (trimmed[digits..].starts_with(". ") || trimmed[digits..].starts_with(") ")));
        let indented = line.starts_with(char::is_whitespace);
        if index > 0 {
            output.push('\n');
        }
        if list && !fenced && !item && !trimmed.is_empty() && !indented {
            output.push('\n');
        }
        output.push_str(line);
        if trimmed.starts_with("```") {
            fenced = !fenced;
            list = false;
        } else if !fenced {
            list = item || (list && indented && !trimmed.is_empty());
        }
    }
    output
}

fn literal_html_tag(text: &str) -> Option<usize> {
    let remainder = text.strip_prefix('<')?;
    let end = remainder.find('>')?;
    let name = remainder[..end].trim_matches('/');
    (name.starts_with(|character: char| character.is_ascii_alphabetic())
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric()))
    .then_some(end + 2)
}

fn markdown_span(text: &str) -> Option<usize> {
    if text.starts_with('`') {
        let length = text.bytes().take_while(|byte| *byte == b'`').count();
        let closing = text[length..].find(&text[..length])?;
        return Some(length + closing + length);
    }
    if text.starts_with('[') {
        let label_end = text.find("](")?;
        let mut depth = 1;
        for (index, character) in text[label_end + 2..].char_indices() {
            match character {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return Some(label_end + 2 + index + 1);
            }
        }
    }
    if text.starts_with("https://") || text.starts_with("http://") || text.starts_with("tg://") {
        return Some(text.find(char::is_whitespace).unwrap_or(text.len()));
    }
    None
}

pub fn render(items: &[RustItem]) -> Result<BTreeMap<PathBuf, String>, RenderError> {
    let mut sections: BTreeMap<String, (String, Vec<&RustItem>)> = BTreeMap::new();
    let mut names = BTreeSet::new();
    for item in items {
        syn::parse_str::<syn::Ident>(&item.name).map_err(|source| RenderError::Name {
            name: item.name.clone(),
            source,
        })?;
        if !names.insert(&item.name) {
            return Err(RenderError::Duplicate {
                name: item.name.clone(),
            });
        }
        let module = item
            .section
            .strip_prefix("Telegram ")
            .unwrap_or(&item.section)
            .to_snake_case();
        syn::parse_str::<syn::Ident>(&module).map_err(|source| RenderError::Name {
            name: module.clone(),
            source,
        })?;
        let (section, entries) = sections
            .entry(module.clone())
            .or_insert_with(|| (item.section.clone(), Vec::new()));
        if *section != item.section {
            return Err(RenderError::SectionCollision {
                module,
                first: section.clone(),
                second: item.section.clone(),
            });
        }
        entries.push(item);
    }
    let mut files = BTreeMap::new();
    let mut declarations = TokenStream::new();
    let mut exports = TokenStream::new();
    for (module, (_, mut entries)) in sections {
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        let mut tokens = TokenStream::new();
        for item in entries {
            let docs = documentation(&item.description, &item.anchor);
            let body = &item.body;
            tokens.extend(quote! { #docs #body });
        }
        let path = PathBuf::from(format!("{module}.rs"));
        files.insert(path.clone(), format_file(&path, tokens)?);
        let module = format_ident!("{module}");
        declarations.extend(quote! { mod #module; });
        exports.extend(quote! { pub use #module::*; });
    }
    let path = PathBuf::from("mod.rs");
    files.insert(
        path.clone(),
        format_file(&path, quote! { #declarations #exports })?,
    );
    Ok(files)
}

pub(crate) fn format_file(path: &Path, tokens: TokenStream) -> Result<String, RenderError> {
    let file = syn::parse2::<syn::File>(tokens).map_err(|source| RenderError::Syntax {
        file: path.into(),
        source,
    })?;
    let source = prettyplease::unparse(&file);
    let failure = |source| RenderError::Format {
        path: path.into(),
        source,
    };
    let mut formatter = Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout"])
        .current_dir(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .expect("xtask belongs to the workspace root"),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(failure)?;
    let input = formatter
        .stdin
        .take()
        .expect("rustfmt was launched with piped stdin")
        .write_all(source.as_bytes());
    let output = formatter.wait_with_output().map_err(failure)?;
    input.map_err(failure)?;
    if !output.status.success() {
        return Err(RenderError::FormatStatus {
            path: path.into(),
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    String::from_utf8(output.stdout)
        .map_err(|source| failure(io::Error::new(io::ErrorKind::InvalidData, source)))
}

pub fn write_generated(
    directory: &Path,
    files: &BTreeMap<PathBuf, String>,
    check: bool,
) -> Result<(), RenderError> {
    write_files(directory, files, check, "rs", "cargo xtask codegen")
}

pub(crate) fn write_files(
    directory: &Path,
    files: &BTreeMap<PathBuf, String>,
    check: bool,
    extension: &'static str,
    command: &'static str,
) -> Result<(), RenderError> {
    for path in files.keys() {
        if path.components().count() != 1
            || !matches!(path.components().next(), Some(Component::Normal(_)))
            || path.extension().is_none_or(|actual| actual != extension)
        {
            return Err(RenderError::FileName {
                path: path.clone(),
                extension,
            });
        }
    }
    let existing = generated_files(directory, extension)?;
    let stale: Vec<_> = existing
        .into_iter()
        .filter(|path| !files.contains_key(path))
        .collect();
    if check {
        let mut paths = Vec::new();
        for (relative, expected) in files {
            let path = directory.join(relative);
            match std::fs::read(&path) {
                Ok(actual) if actual == expected.as_bytes() => {}
                Ok(_) => paths.push(path),
                Err(error) if error.kind() == io::ErrorKind::NotFound => paths.push(path),
                Err(source) => return Err(RenderError::Read { path, source }),
            }
        }
        paths.extend(stale.iter().map(|path| directory.join(path)));
        paths.sort();
        if !paths.is_empty() {
            return Err(RenderError::Outdated { paths, command });
        }
    } else {
        std::fs::create_dir_all(directory).map_err(|source| RenderError::Write {
            path: directory.into(),
            source,
        })?;
        for (relative, source) in files {
            let path = directory.join(relative);
            std::fs::write(&path, source).map_err(|source| RenderError::Write { path, source })?;
        }
        for relative in stale {
            let path = directory.join(relative);
            std::fs::remove_file(&path).map_err(|source| RenderError::Write { path, source })?;
        }
    }
    Ok(())
}

fn generated_files(directory: &Path, extension: &str) -> Result<BTreeSet<PathBuf>, RenderError> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        Err(source) => {
            return Err(RenderError::Read {
                path: directory.into(),
                source,
            });
        }
    };
    let mut files = BTreeSet::new();
    for entry in entries {
        let entry = entry.map_err(|source| RenderError::Read {
            path: directory.into(),
            source,
        })?;
        let path = entry.path();
        if path.extension().is_some_and(|actual| actual == extension) {
            let kind = entry.file_type().map_err(|source| RenderError::Read {
                path: path.clone(),
                source,
            })?;
            if !kind.is_file() {
                return Err(RenderError::FileKind { path });
            }
            files.insert(PathBuf::from(entry.file_name()));
        }
    }
    Ok(files)
}

pub(super) fn external_paths(
    tokens: TokenStream,
    root: &impl Fn(&str) -> &'static str,
) -> TokenStream {
    let mut tokens: Vec<_> = tokens.into_iter().collect();
    for index in 0..tokens.len() {
        if let TokenTree::Group(group) = &tokens[index] {
            let mut rewritten = Group::new(group.delimiter(), external_paths(group.stream(), root));
            rewritten.set_span(group.span());
            tokens[index] = TokenTree::Group(rewritten);
        } else if let TokenTree::Ident(ident) = &tokens[index]
            && ident == "crate"
            && let Some(TokenTree::Ident(name)) = tokens.get(index + 3)
        {
            let name = name.to_string();
            let root = root(&name);
            tokens[index] = TokenTree::Ident(format_ident!("{root}"));
        }
    }
    tokens.into_iter().collect()
}
