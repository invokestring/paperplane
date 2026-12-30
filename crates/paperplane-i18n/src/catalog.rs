use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentError, FluentResource};
use unic_langid::LanguageIdentifier;

use crate::{Argument, I18nError};

type Bundle = FluentBundle<FluentResource>;

pub(crate) struct Source {
    pub(crate) locale: String,
    pub(crate) origin: String,
    pub(crate) text: String,
}

struct Locale {
    tag: String,
    language: String,
    bundle: Bundle,
}

pub(crate) struct Catalog {
    locales: Vec<Locale>,
}

pub(crate) fn canonical(tag: &str) -> Option<LanguageIdentifier> {
    tag.replace('_', "-").parse().ok()
}

fn line_of(text: &str, offset: usize) -> usize {
    text.as_bytes()
        .iter()
        .take(offset)
        .filter(|byte| **byte == b'\n')
        .count()
        + 1
}

fn resource(source: &Source) -> Result<FluentResource, I18nError> {
    FluentResource::try_new(source.text.clone()).map_err(|(_, errors)| {
        let first = errors
            .first()
            .expect("fluent reports at least one error when a resource fails to parse");
        I18nError::Syntax {
            locale: source.locale.clone(),
            origin: source.origin.clone(),
            line: line_of(&source.text, first.pos.start),
            message: first.kind.to_string(),
        }
    })
}

fn duplicate(locale: &str, origin: &str, errors: &[FluentError]) -> I18nError {
    let key = errors
        .iter()
        .find_map(|error| match error {
            FluentError::Overriding { id, .. } => Some(id.clone()),
            _ => None,
        })
        .unwrap_or_default();
    I18nError::Duplicate {
        locale: locale.to_owned(),
        key,
        origin: origin.to_owned(),
    }
}

fn bundle(identifier: LanguageIdentifier, sources: &[Source]) -> Result<Bundle, I18nError> {
    let mut bundle = Bundle::new_concurrent(vec![identifier]);
    bundle.set_use_isolating(false);
    for source in sources {
        bundle
            .add_resource(resource(source)?)
            .map_err(|errors| duplicate(&source.locale, &source.origin, &errors))?;
    }
    Ok(bundle)
}

impl Catalog {
    pub(crate) fn new(sources: Vec<Source>) -> Result<Self, I18nError> {
        let mut grouped: BTreeMap<String, (LanguageIdentifier, Vec<Source>)> = BTreeMap::new();
        for source in sources {
            let identifier = canonical(&source.locale).ok_or_else(|| I18nError::InvalidLocale {
                tag: source.locale.clone(),
            })?;
            grouped
                .entry(identifier.to_string())
                .or_insert_with(|| (identifier, Vec::new()))
                .1
                .push(source);
        }
        if grouped.is_empty() {
            return Err(I18nError::Empty);
        }
        let locales = grouped
            .into_iter()
            .map(|(tag, (identifier, sources))| {
                Ok(Locale {
                    language: identifier.language.as_str().to_owned(),
                    bundle: bundle(identifier, &sources)?,
                    tag,
                })
            })
            .collect::<Result<_, I18nError>>()?;
        Ok(Self { locales })
    }

    pub(crate) fn find(&self, requested: &str) -> Option<usize> {
        let identifier = canonical(requested)?;
        let tag = identifier.to_string();
        self.locales
            .iter()
            .position(|locale| locale.tag == tag)
            .or_else(|| {
                self.locales
                    .iter()
                    .position(|locale| locale.language == identifier.language.as_str())
            })
    }

    pub(crate) fn tag(&self, index: usize) -> &str {
        &self.locales[index].tag
    }

    pub(crate) fn language(&self, index: usize) -> &str {
        &self.locales[index].language
    }

    pub(crate) fn len(&self) -> usize {
        self.locales.len()
    }

    pub(crate) fn format(
        &self,
        index: usize,
        key: &str,
        arguments: &[(&str, Argument)],
    ) -> Option<String> {
        let locale = &self.locales[index];
        let pattern = locale.bundle.get_message(key)?.value()?;
        let mut values = FluentArgs::new();
        for (name, argument) in arguments {
            values.set(*name, argument.value());
        }
        let mut errors = Vec::new();
        let text = locale
            .bundle
            .format_pattern(pattern, Some(&values), &mut errors)
            .into_owned();
        if !errors.is_empty() {
            tracing::warn!(key, locale = %locale.tag, ?errors, "fluent message formatted with errors");
        }
        Some(text)
    }
}

fn read(path: &Path) -> Result<String, I18nError> {
    fs::read_to_string(path).map_err(|source| I18nError::Read {
        path: path.to_owned(),
        source,
    })
}

fn entries(directory: &Path) -> Result<Vec<PathBuf>, I18nError> {
    let failed = |source| I18nError::Read {
        path: directory.to_owned(),
        source,
    };
    let mut paths = fs::read_dir(directory)
        .map_err(failed)?
        .map(|entry| entry.map(|entry| entry.path()).map_err(failed))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    Ok(paths)
}

fn is_fluent(path: &Path) -> bool {
    path.is_file() && path.extension().is_some_and(|extension| extension == "ftl")
}

fn source(locale: &str, path: &Path) -> Result<Source, I18nError> {
    Ok(Source {
        locale: locale.to_owned(),
        origin: path.display().to_string(),
        text: read(path)?,
    })
}

pub(crate) fn directory_sources(root: &Path) -> Result<Vec<Source>, I18nError> {
    let mut sources = Vec::new();
    for path in entries(root)? {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if path.is_dir() {
            for file in entries(&path)?.into_iter().filter(|file| is_fluent(file)) {
                sources.push(source(name, &file)?);
            }
        } else if is_fluent(&path)
            && let Some(locale) = path.file_stem().and_then(|stem| stem.to_str())
        {
            sources.push(source(locale, &path)?);
        }
    }
    Ok(sources)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_tags_are_canonicalized_with_dashes_and_case() {
        let tag = |raw: &str| canonical(raw).map(|identifier| identifier.to_string());
        assert_eq!(tag("EN_gb"), Some("en-GB".to_owned()));
        assert_eq!(tag("pt-br"), Some("pt-BR".to_owned()));
        assert_eq!(tag("ru"), Some("ru".to_owned()));
        assert_eq!(tag("not a locale!"), None);
    }

    #[test]
    fn syntax_errors_point_at_their_line() {
        assert_eq!(line_of("a\nb\nc", 0), 1);
        assert_eq!(line_of("a\nb\nc", 2), 2);
        assert_eq!(line_of("a\nb\nc", 4), 3);
    }
}
