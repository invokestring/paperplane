use std::collections::{BTreeMap, BTreeSet};

use heck::ToUpperCamelCase;
use quote::quote;

use super::render::RustItem;
use crate::overrides::ResolvedOverrides;
use crate::spec::ir::{Constraint, Field, Spec, TypeExpr, TypeKind};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum EnumError {
    #[error("{location}: {message}")]
    Definition { location: String, message: String },
    #[error("invalid enum identifier {name}: {source}")]
    Identifier {
        name: String,
        #[source]
        source: syn::Error,
    },
}

struct Source<'a> {
    location: String,
    parent: &'a str,
    section: &'a str,
    field: &'a Field,
}

struct Definition {
    name: String,
    anchor: String,
    section: String,
    description: String,
    values: Vec<String>,
}

struct Plan {
    names: BTreeMap<String, String>,
    definitions: Vec<Definition>,
}

pub fn string_enums(
    spec: &Spec,
    overrides: &ResolvedOverrides,
) -> Result<Vec<RustItem>, EnumError> {
    plan(spec, overrides)?
        .definitions
        .iter()
        .map(render)
        .collect()
}

pub(super) fn names(
    spec: &Spec,
    overrides: &ResolvedOverrides,
) -> Result<BTreeMap<String, String>, EnumError> {
    Ok(plan(spec, overrides)?.names)
}

fn plan(spec: &Spec, overrides: &ResolvedOverrides) -> Result<Plan, EnumError> {
    let mut groups: BTreeMap<Vec<String>, Vec<Source<'_>>> = BTreeMap::new();
    for source in sources(spec) {
        let Some(values) = values(&source)? else {
            continue;
        };
        groups.entry(values).or_default().push(source);
    }
    let mut names = overrides.enums.clone();
    let mut definitions = Vec::new();
    let mut known: BTreeSet<_> = spec
        .types
        .iter()
        .map(|definition| definition.name.clone())
        .collect();
    known.extend(
        [
            "UserId",
            "ChatId",
            "UnixTime",
            "Recipient",
            "String",
            "Vec",
            "Option",
            "Result",
            "Box",
        ]
        .map(str::to_owned),
    );
    for (values, mut sources) in groups {
        sources.sort_by(|left, right| left.location.cmp(&right.location));
        let explicit: BTreeSet<_> = sources
            .iter()
            .filter_map(|source| overrides.enums.get(&source.location))
            .collect();
        if explicit.len() > 1 {
            return Err(invalid(
                &sources[0].location,
                format!("equal sets have conflicting names {explicit:?}"),
            ));
        }
        let source = &sources[0];
        let name = explicit.first().map_or_else(
            || {
                format!(
                    "{}{}",
                    source.parent.to_upper_camel_case(),
                    source.field.name.to_upper_camel_case()
                )
            },
            |name| (*name).clone(),
        );
        identifier(&name)?;
        if !known.insert(name.clone()) {
            return Err(invalid(
                &source.location,
                format!("conflicting enum name {name}"),
            ));
        }
        for source in &sources {
            names.insert(source.location.clone(), name.clone());
        }
        definitions.push(Definition {
            name,
            anchor: source.parent.into(),
            section: source.section.into(),
            description: source.field.description.clone(),
            values,
        });
    }
    Ok(Plan { names, definitions })
}

fn sources(spec: &Spec) -> Vec<Source<'_>> {
    let mut sources = Vec::new();
    for definition in &spec.types {
        if let TypeKind::Object { fields } = &definition.kind {
            sources.extend(fields.iter().map(|field| Source {
                location: format!("{}.{}", definition.name, field.name),
                parent: &definition.name,
                section: &definition.section,
                field,
            }));
        }
    }
    for method in &spec.methods {
        sources.extend(method.params.iter().map(|field| Source {
            location: format!("{}.{}", method.name, field.name),
            parent: &method.name,
            section: &method.section,
            field,
        }));
    }
    sources
}

fn values(source: &Source<'_>) -> Result<Option<Vec<String>>, EnumError> {
    let mut sets = source.field.constraints.iter().filter_map(|constraint| {
        if let Constraint::Values(values) = constraint {
            Some(values)
        } else {
            None
        }
    });
    let Some(values) = sets.next() else {
        return Ok(None);
    };
    if source.field.ty != TypeExpr::String {
        return Err(invalid(
            &source.location,
            "enumerated field must be a string",
        ));
    }
    let unique: BTreeSet<_> = values.iter().cloned().collect();
    if values.is_empty()
        || unique.contains("")
        || unique.len() != values.len()
        || sets.next().is_some()
    {
        return Err(invalid(
            &source.location,
            "values must be nonempty, unique, and defined once",
        ));
    }
    Ok(Some(unique.into_iter().collect()))
}

fn render(definition: &Definition) -> Result<RustItem, EnumError> {
    let name = identifier(&definition.name)?;
    let variants = variant_names(definition)?;
    let values = &definition.values;
    let body = quote! {
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum #name {
            #(#variants,)*
            Unknown(String),
        }
        impl AsRef<str> for #name {
            fn as_ref(&self) -> &str {
                match self {
                    #(Self::#variants => #values,)*
                    Self::Unknown(value) => value,
                }
            }
        }
        impl std::fmt::Display for #name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str(self.as_ref())
            }
        }
        impl From<&str> for #name {
            fn from(value: &str) -> Self {
                match value {
                    #(#values => Self::#variants,)*
                    _ => Self::Unknown(value.to_owned()),
                }
            }
        }
        impl From<String> for #name {
            fn from(value: String) -> Self {
                match value.as_str() {
                    #(#values => Self::#variants,)*
                    _ => Self::Unknown(value),
                }
            }
        }
        impl std::str::FromStr for #name {
            type Err = std::convert::Infallible;
            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Ok(Self::from(value))
            }
        }
        impl serde::Serialize for #name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where S: serde::Serializer {
                serializer.serialize_str(self.as_ref())
            }
        }
        impl<'de> serde::Deserialize<'de> for #name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where D: serde::Deserializer<'de> {
                <String as serde::Deserialize>::deserialize(deserializer).map(Self::from)
            }
        }
    };
    Ok(RustItem {
        name: definition.name.clone(),
        anchor: definition.anchor.clone(),
        section: definition.section.clone(),
        description: definition.description.clone(),
        body,
    })
}

fn variant_names(definition: &Definition) -> Result<Vec<syn::Ident>, EnumError> {
    let candidates: Vec<_> = definition
        .values
        .iter()
        .map(|value| value.to_upper_camel_case())
        .collect();
    let mut seen = BTreeSet::from(["Unknown".to_owned()]);
    candidates
        .iter()
        .zip(&definition.values)
        .map(|(candidate, value)| {
            let valid = candidate != "Unknown"
                && identifier(candidate).is_ok()
                && candidates
                    .iter()
                    .filter(|other| *other == candidate)
                    .count()
                    == 1;
            let name = if valid {
                candidate.clone()
            } else {
                encoded_variant(value)
            };
            if !seen.insert(name.clone()) {
                return Err(invalid(
                    &definition.name,
                    format!("conflicting Rust variant {name}"),
                ));
            }
            identifier(&name)
        })
        .collect()
}

fn encoded_variant(value: &str) -> String {
    use std::fmt::Write;

    value
        .chars()
        .fold(String::from("Value"), |mut name, character| {
            write!(&mut name, "U{:X}", u32::from(character))
                .expect("writing to String cannot fail");
            name
        })
}

fn identifier(name: &str) -> Result<syn::Ident, EnumError> {
    syn::parse_str(name).map_err(|source| EnumError::Identifier {
        name: name.into(),
        source,
    })
}

fn invalid(location: &str, message: impl Into<String>) -> EnumError {
    EnumError::Definition {
        location: location.into(),
        message: message.into(),
    }
}
