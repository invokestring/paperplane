use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fluent_syntax::ast::{
    CallArguments, Entry, Expression, InlineExpression, Pattern, PatternElement,
};

const CONFIG: &str = "i18n.toml";
const DEFAULT_DIRECTORY: &str = "locales";

struct Message {
    variables: BTreeSet<String>,
    references: BTreeSet<String>,
    has_value: bool,
}

pub(super) struct DefaultLocale {
    pub(super) locale: String,
    pub(super) directory: PathBuf,
    pub(super) files: Vec<PathBuf>,
    messages: BTreeMap<String, Message>,
}

struct Config {
    directory: PathBuf,
    default_locale: Option<String>,
    file: Option<PathBuf>,
}

fn normalized(locale: &str) -> String {
    locale.replace('_', "-").to_ascii_lowercase()
}

fn text(value: Option<&toml::Value>, key: &str) -> Result<Option<String>, String> {
    match value {
        None => Ok(None),
        Some(toml::Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("`{key}` in {CONFIG} must be a string")),
    }
}

fn config(manifest: &Path) -> Result<Config, String> {
    let path = manifest.join(CONFIG);
    if !path.is_file() {
        return Ok(Config {
            directory: manifest.join(DEFAULT_DIRECTORY),
            default_locale: None,
            file: None,
        });
    }
    let source = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let table: toml::Table = source
        .parse()
        .map_err(|error| format!("{} is not valid TOML: {error}", path.display()))?;
    if let Some(unknown) = table
        .keys()
        .find(|key| !matches!(key.as_str(), "dir" | "default_locale"))
    {
        return Err(format!(
            "unknown key `{unknown}` in {}; expected `dir` and `default_locale`",
            path.display()
        ));
    }
    let directory = text(table.get("dir"), "dir")?.unwrap_or_else(|| DEFAULT_DIRECTORY.into());
    Ok(Config {
        directory: manifest.join(directory),
        default_locale: text(table.get("default_locale"), "default_locale")?,
        file: Some(path),
    })
}

fn sorted_entries(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
    let mut paths = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
    paths.sort();
    Ok(paths)
}

fn is_fluent(path: &Path) -> bool {
    path.is_file() && path.extension().is_some_and(|extension| extension == "ftl")
}

fn locales(directory: &Path) -> Result<BTreeMap<String, Vec<PathBuf>>, String> {
    let mut locales: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for path in sorted_entries(directory)? {
        if path.is_dir() {
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            let files = sorted_entries(&path)?
                .into_iter()
                .filter(|file| is_fluent(file));
            locales.entry(normalized(name)).or_default().extend(files);
        } else if is_fluent(&path)
            && let Some(stem) = path.file_stem().and_then(|stem| stem.to_str())
        {
            locales
                .entry(normalized(stem))
                .or_default()
                .push(path.clone());
        }
    }
    Ok(locales)
}

fn chosen_locale(
    config: &Config,
    locales: &BTreeMap<String, Vec<PathBuf>>,
) -> Result<String, String> {
    let directory = config.directory.display();
    match &config.default_locale {
        Some(locale) => {
            let locale = normalized(locale);
            if locales.contains_key(&locale) {
                Ok(locale)
            } else {
                Err(format!(
                    "default locale `{locale}` from {CONFIG} has no translations in {directory}"
                ))
            }
        }
        None => match locales.keys().collect::<Vec<_>>().as_slice() {
            [only] => Ok((*only).clone()),
            [] => Err(format!("{directory} contains no .ftl translations")),
            _ => Err(format!(
                "{directory} contains several locales; set `default_locale` in {CONFIG} so t! can check keys"
            )),
        },
    }
}

fn arguments(arguments: &CallArguments<&str>, message: &mut Message) {
    for value in &arguments.positional {
        inline(value, message);
    }
    for named in &arguments.named {
        inline(&named.value, message);
    }
}

fn inline(expression: &InlineExpression<&str>, message: &mut Message) {
    match expression {
        InlineExpression::VariableReference { id } => {
            message.variables.insert(id.name.to_owned());
        }
        InlineExpression::MessageReference { id, .. } => {
            message.references.insert(id.name.to_owned());
        }
        InlineExpression::FunctionReference {
            arguments: call, ..
        }
        | InlineExpression::TermReference {
            arguments: Some(call),
            ..
        } => arguments(call, message),
        InlineExpression::Placeable { expression } => placeable(expression, message),
        InlineExpression::StringLiteral { .. }
        | InlineExpression::NumberLiteral { .. }
        | InlineExpression::TermReference {
            arguments: None, ..
        } => {}
    }
}

fn placeable(expression: &Expression<&str>, message: &mut Message) {
    match expression {
        Expression::Inline(expression) => inline(expression, message),
        Expression::Select { selector, variants } => {
            inline(selector, message);
            for variant in variants {
                pattern(&variant.value, message);
            }
        }
    }
}

fn pattern(pattern: &Pattern<&str>, message: &mut Message) {
    for element in &pattern.elements {
        if let PatternElement::Placeable { expression } = element {
            placeable(expression, message);
        }
    }
}

fn parse_file(path: &Path, messages: &mut BTreeMap<String, Message>) -> Result<(), String> {
    let source = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let resource = fluent_syntax::parser::parse(source.as_str()).map_err(|(_, errors)| {
        let reasons: Vec<String> = errors.iter().map(|error| error.kind.to_string()).collect();
        format!(
            "{} has Fluent syntax errors: {}",
            path.display(),
            reasons.join("; ")
        )
    })?;
    for entry in &resource.body {
        let Entry::Message(parsed) = entry else {
            continue;
        };
        let mut message = Message {
            variables: BTreeSet::new(),
            references: BTreeSet::new(),
            has_value: parsed.value.is_some(),
        };
        if let Some(value) = &parsed.value {
            pattern(value, &mut message);
        }
        let key = parsed.id.name.to_owned();
        if messages.insert(key.clone(), message).is_some() {
            return Err(format!(
                "message `{key}` is defined twice ({})",
                path.display()
            ));
        }
    }
    Ok(())
}

impl DefaultLocale {
    pub(super) fn load(manifest: &Path) -> Result<Self, String> {
        let config = config(manifest)?;
        if !config.directory.is_dir() {
            return Err(format!(
                "t! checks keys at compile time against {}; create it or set `dir` in {CONFIG}",
                config.directory.display()
            ));
        }
        let mut locales = locales(&config.directory)?;
        let locale = chosen_locale(&config, &locales)?;
        let mut files = locales.remove(&locale).unwrap_or_default();
        let mut messages = BTreeMap::new();
        for file in &files {
            parse_file(file, &mut messages)?;
        }
        files.extend(config.file);
        Ok(Self {
            locale,
            directory: config.directory,
            files,
            messages,
        })
    }

    pub(super) fn variables(&self, key: &str) -> Result<BTreeSet<String>, String> {
        let found = self.messages.get(key).ok_or_else(|| {
            format!(
                "message `{key}` is not defined in the default locale `{}` ({})",
                self.locale,
                self.directory.display()
            )
        })?;
        if !found.has_value {
            return Err(format!(
                "message `{key}` has only attributes and no value to format"
            ));
        }
        let mut variables = BTreeSet::new();
        let mut visited = BTreeSet::from([key.to_owned()]);
        let mut pending: Vec<&Message> = vec![found];
        while let Some(message) = pending.pop() {
            variables.extend(message.variables.iter().cloned());
            for reference in &message.references {
                if visited.insert(reference.clone())
                    && let Some(referenced) = self.messages.get(reference)
                {
                    pending.push(referenced);
                }
            }
        }
        Ok(variables)
    }
}
