use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::ir::{Field, Spec, TypeExpr, TypeKind};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DiffError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot parse {path}: {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("duplicate {context}: {name}")]
    Duplicate { context: String, name: String },
    #[error("cannot write diff: {0}")]
    Output(#[from] io::Error),
}

pub fn run(old: &Path, new: &Path) -> Result<(), DiffError> {
    let markdown = compare(&read(old)?, &read(new)?)?;
    io::stdout().write_all(markdown.as_bytes())?;
    Ok(())
}

fn read(path: &Path) -> Result<Spec, DiffError> {
    let bytes = std::fs::read(path).map_err(|source| DiffError::Read {
        path: path.into(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|source| DiffError::Json {
        path: path.into(),
        source,
    })
}

pub fn compare(old: &Spec, new: &Spec) -> Result<String, DiffError> {
    let types = compare_types(old, new)?;
    let methods = compare_methods(old, new)?;
    let mut sections = vec![format!("# Bot API {} → {}", old.version, new.version)];
    if types.is_empty() && methods.is_empty() {
        sections.push("- no structural changes.".into());
    }
    if !types.is_empty() {
        sections.push(format!("## Types\n\n{}", types.join("\n")));
    }
    if !methods.is_empty() {
        sections.push(format!("## Methods\n\n{}", methods.join("\n")));
    }
    Ok(format!("{}\n", sections.join("\n\n")))
}

fn index<'a, T>(
    items: &'a [T],
    name: impl Fn(&'a T) -> &'a str,
    context: &str,
) -> Result<BTreeMap<&'a str, &'a T>, DiffError> {
    let mut indexed = BTreeMap::new();
    for item in items {
        let name = name(item);
        if indexed.insert(name, item).is_some() {
            return Err(DiffError::Duplicate {
                context: context.into(),
                name: name.into(),
            });
        }
    }
    Ok(indexed)
}

fn compare_types(old: &Spec, new: &Spec) -> Result<Vec<String>, DiffError> {
    let old = index(
        &old.types,
        |definition| definition.name.as_str(),
        "old type",
    )?;
    let new = index(
        &new.types,
        |definition| definition.name.as_str(),
        "new type",
    )?;
    let names: BTreeSet<_> = old.keys().chain(new.keys()).copied().collect();
    let mut changes = Vec::new();
    for name in names {
        match (old.get(name), new.get(name)) {
            (None, Some(_)) => changes.push(format!("- added type `{name}`.")),
            (Some(_), None) => changes.push(format!("- removed type `{name}`.")),
            (Some(old), Some(new)) if kind(&old.kind) != kind(&new.kind) => changes.push(format!(
                "- `{name}`: kind {} → {}.",
                kind(&old.kind),
                kind(&new.kind)
            )),
            _ => {}
        }
        let old = old.get(name).map(|definition| &definition.kind);
        let new = new.get(name).map(|definition| &definition.kind);
        compare_fields(
            name,
            object_fields(old),
            object_fields(new),
            "field",
            &mut changes,
        )?;
        compare_variants(name, old, new, &mut changes);
        if let (
            Some(TypeKind::Union {
                discriminator: old, ..
            }),
            Some(TypeKind::Union {
                discriminator: new, ..
            }),
        ) = (old, new)
            && old != new
        {
            changes.push(format!(
                "- `{name}`: discriminator `{}` → `{}`.",
                serde_json::to_string(old)
                    .expect("IR discriminators contain only serializable JSON data"),
                serde_json::to_string(new)
                    .expect("IR discriminators contain only serializable JSON data")
            ));
        }
    }
    Ok(changes)
}

fn kind(kind: &TypeKind) -> &'static str {
    match kind {
        TypeKind::Object { .. } => "object",
        TypeKind::Union { .. } => "union",
        TypeKind::Marker => "marker",
    }
}

fn object_fields(kind: Option<&TypeKind>) -> &[Field] {
    if let Some(TypeKind::Object { fields }) = kind {
        fields
    } else {
        &[]
    }
}

fn variants(kind: Option<&TypeKind>) -> BTreeSet<&str> {
    if let Some(TypeKind::Union { variants, .. }) = kind {
        variants.iter().map(String::as_str).collect()
    } else {
        BTreeSet::new()
    }
}

fn compare_variants(
    name: &str,
    old: Option<&TypeKind>,
    new: Option<&TypeKind>,
    changes: &mut Vec<String>,
) {
    let old_native = native_forms(old);
    let new_native = native_forms(new);
    let old = variants(old);
    let new = variants(new);
    for variant in new.difference(&old) {
        changes.push(format!("- `{name}`: added variant `{variant}`."));
    }
    for variant in old.difference(&new) {
        changes.push(format!("- `{name}`: removed variant `{variant}`."));
    }
    for native in new_native.difference(&old_native) {
        changes.push(format!("- `{name}`: added native form `{native}`."));
    }
    for native in old_native.difference(&new_native) {
        changes.push(format!("- `{name}`: removed native form `{native}`."));
    }
}

fn native_forms(kind: Option<&TypeKind>) -> BTreeSet<String> {
    if let Some(TypeKind::Union { native_forms, .. }) = kind {
        native_forms.iter().map(type_name).collect()
    } else {
        BTreeSet::new()
    }
}

fn compare_methods(old: &Spec, new: &Spec) -> Result<Vec<String>, DiffError> {
    let old = index(&old.methods, |method| method.name.as_str(), "old method")?;
    let new = index(&new.methods, |method| method.name.as_str(), "new method")?;
    let names: BTreeSet<_> = old.keys().chain(new.keys()).copied().collect();
    let mut changes = Vec::new();
    for name in names {
        match (old.get(name), new.get(name)) {
            (None, Some(_)) => changes.push(format!("- added method `{name}`.")),
            (Some(_), None) => changes.push(format!("- removed method `{name}`.")),
            (Some(old), Some(new)) if old.returns != new.returns => changes.push(format!(
                "- `{name}`: result `{}` → `{}`.",
                result(old.returns.as_ref()),
                result(new.returns.as_ref())
            )),
            _ => {}
        }
        let old = old
            .get(name)
            .map_or(&[][..], |method| method.params.as_slice());
        let new = new
            .get(name)
            .map_or(&[][..], |method| method.params.as_slice());
        compare_fields(name, old, new, "parameter", &mut changes)?;
    }
    Ok(changes)
}

fn compare_fields(
    parent: &str,
    old: &[Field],
    new: &[Field],
    noun: &str,
    changes: &mut Vec<String>,
) -> Result<(), DiffError> {
    let old = index(
        old,
        |field| field.name.as_str(),
        &format!("old {parent} {noun}"),
    )?;
    let new = index(
        new,
        |field| field.name.as_str(),
        &format!("new {parent} {noun}"),
    )?;
    let names: BTreeSet<_> = old.keys().chain(new.keys()).copied().collect();
    for name in names {
        let location = format!("{parent}.{name}");
        match (old.get(name), new.get(name)) {
            (None, Some(field)) => changes.push(format!(
                "- `{location}`: added {noun} (`{}`, {}).",
                type_name(&field.ty),
                requirement(field.required)
            )),
            (Some(field), None) => changes.push(format!(
                "- `{location}`: removed {noun} (`{}`, {}).",
                type_name(&field.ty),
                requirement(field.required)
            )),
            (Some(old), Some(new)) => {
                if old.ty != new.ty {
                    changes.push(format!(
                        "- `{location}`: type `{}` → `{}`.",
                        type_name(&old.ty),
                        type_name(&new.ty)
                    ));
                }
                if old.required != new.required {
                    changes.push(format!(
                        "- `{location}`: {} → {}.",
                        requirement(old.required),
                        requirement(new.required)
                    ));
                }
                if old.constraints != new.constraints {
                    changes.push(format!(
                        "- `{location}`: constraints `{}` → `{}`.",
                        serde_json::to_string(&old.constraints).expect(
                            "IR constraints contain only serializable strings and integers"
                        ),
                        serde_json::to_string(&new.constraints).expect(
                            "IR constraints contain only serializable strings and integers"
                        )
                    ));
                }
            }
            (None, None) => unreachable!("names are collected from the union of both field maps"),
        }
    }
    Ok(())
}

fn requirement(required: bool) -> &'static str {
    if required { "required" } else { "optional" }
}

fn result(ty: Option<&TypeExpr>) -> String {
    ty.map_or_else(|| "unresolved".into(), type_name)
}

fn type_name(ty: &TypeExpr) -> String {
    match ty {
        TypeExpr::Integer => "Integer".into(),
        TypeExpr::Float => "Float".into(),
        TypeExpr::Boolean => "Boolean".into(),
        TypeExpr::True => "True".into(),
        TypeExpr::String => "String".into(),
        TypeExpr::InputFile => "InputFile".into(),
        TypeExpr::Named(name) => name.clone(),
        TypeExpr::Array(item) => format!("Array of {}", type_name(item)),
        TypeExpr::OneOf(variants) => variants
            .iter()
            .map(type_name)
            .collect::<Vec<_>>()
            .join(" or "),
    }
}
