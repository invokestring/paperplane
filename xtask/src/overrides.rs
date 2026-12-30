use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::spec::ir::{Constraint, Discriminator, Spec, TypeExpr, TypeKind};

mod shortcuts;
mod validation;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum OverrideError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid overrides TOML: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("invalid overrides: {locations}", locations = .issues.join("; "))]
    Invalid { issues: Vec<String> },
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Overrides {
    fields: BTreeMap<String, String>,
    descriptions: BTreeMap<String, String>,
    enums: BTreeMap<String, EnumOverride>,
    results: BTreeMap<String, TypeExpr>,
    unions: BTreeMap<String, Discriminator>,
    manual_types: Vec<String>,
    message_content: Vec<String>,
    secret_fields: Vec<String>,
    positional_parameters: Vec<String>,
    shortcuts: BTreeMap<String, Shortcut>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct EnumOverride {
    name: String,
    values: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shortcut {
    pub method: String,
    #[serde(default)]
    pub bindings: BTreeMap<String, Binding>,
    #[serde(default)]
    pub parameters: Vec<String>,
    #[serde(default)]
    pub reply: bool,
    #[serde(default)]
    pub fallible: bool,
    #[serde(default)]
    pub ephemeral: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
#[non_exhaustive]
pub enum Binding {
    Field { field: String },
    Constant { value: serde_json::Value },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResolvedOverrides {
    pub fields: BTreeMap<String, String>,
    pub descriptions: BTreeMap<String, String>,
    pub enums: BTreeMap<String, String>,
    pub manual_types: BTreeSet<String>,
    pub message_content: Vec<String>,
    pub secret_fields: BTreeSet<String>,
    pub positional_parameters: BTreeSet<String>,
    pub shortcuts: BTreeMap<String, Shortcut>,
}

impl ResolvedOverrides {
    pub fn describe_undocumented_types(&self, spec: &mut Spec) {
        for definition in &mut spec.types {
            if let Some(description) = self.descriptions.get(&definition.name) {
                definition.description = description.clone();
            }
        }
    }
}

impl Overrides {
    pub fn from_toml(source: &str) -> Result<Self, OverrideError> {
        let value: toml::Value = toml::from_str(source)?;
        if let Some(unions) = value.get("unions").and_then(toml::Value::as_table) {
            let issues: Vec<_> = unions
                .iter()
                .filter_map(|(name, value)| {
                    let table = value.as_table()?;
                    (table.get("kind").and_then(toml::Value::as_str) == Some("untagged")
                        && table.len() != 1)
                        .then(|| format!("unions.{name}: untagged accepts only the kind key"))
                })
                .collect();
            if !issues.is_empty() {
                return Err(OverrideError::Invalid { issues });
            }
        }
        Ok(value.try_into()?)
    }

    pub fn load(root: &Path) -> Result<Self, OverrideError> {
        let path = root.join("codegen/overrides.toml");
        let source = std::fs::read_to_string(&path)
            .map_err(|source| OverrideError::Read { path, source })?;
        Self::from_toml(&source)
    }

    pub fn resolve(&self, spec: &mut Spec) -> Result<ResolvedOverrides, OverrideError> {
        let mut issues = Vec::new();
        let fields = validation::field_overrides(spec, &self.fields, &mut issues);
        let enums = validation::enum_overrides(spec, &self.enums, &mut issues);
        for target in fields.keys().filter(|target| enums.contains_key(*target)) {
            issues.push(format!("{target}: conflicting field and enum overrides"));
        }
        validation::results(spec, &self.results, &mut issues);
        validation::unions(spec, &self.unions, &mut issues);
        validation::manual_types(spec, &self.manual_types, &mut issues);
        validation::message_content(spec, &self.message_content, &mut issues);
        let secret_fields = validation::secret_fields(spec, &self.secret_fields, &mut issues);
        let positional_parameters =
            validation::positional_parameters(spec, &self.positional_parameters, &mut issues);
        validation::descriptions(spec, &self.descriptions, &mut issues);
        shortcuts::validate(spec, &self.shortcuts, &mut issues);
        if !issues.is_empty() {
            return Err(OverrideError::Invalid { issues });
        }
        for method in &mut spec.methods {
            if let Some(returns) = self.results.get(&method.name) {
                method.returns = Some(returns.clone());
            }
        }
        for definition in &mut spec.types {
            if let TypeKind::Union { discriminator, .. } = &mut definition.kind
                && let Some(annotation) = self.unions.get(&definition.name)
            {
                *discriminator = Some(annotation.clone());
            }
        }
        for (target, field) in validation::fields_mut(spec) {
            if let Some(values) = enums
                .get(&target)
                .and_then(|annotation| annotation.values.as_ref())
            {
                field
                    .constraints
                    .retain(|constraint| !matches!(constraint, Constraint::Values(_)));
                field.constraints.push(Constraint::Values(values.clone()));
            }
        }
        Ok(ResolvedOverrides {
            fields,
            descriptions: self.descriptions.clone(),
            enums: enums
                .into_iter()
                .map(|(target, annotation)| (target, annotation.name))
                .collect(),
            manual_types: self.manual_types.iter().cloned().collect(),
            message_content: self.message_content.clone(),
            secret_fields,
            positional_parameters,
            shortcuts: self.shortcuts.clone(),
        })
    }
}
