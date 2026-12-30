use std::collections::{BTreeMap, BTreeSet};

use super::EnumOverride;
use crate::spec::ir::{Discriminator, Field, Spec, TypeExpr, TypeKind};

pub(super) fn positional_parameters(
    spec: &Spec,
    selectors: &[String],
    issues: &mut Vec<String>,
) -> BTreeSet<String> {
    let parameters: BTreeSet<_> = spec
        .methods
        .iter()
        .flat_map(|method| {
            method
                .params
                .iter()
                .map(move |field| format!("{}.{}", method.name, field.name))
        })
        .collect();
    let mut resolved = BTreeSet::new();
    for selector in selectors {
        if !parameters.contains(selector) {
            issues.push(format!(
                "positional_parameters.{selector}: unknown method parameter"
            ));
        } else if !resolved.insert(selector.clone()) {
            issues.push(format!(
                "positional_parameters.{selector}: duplicate parameter"
            ));
        }
    }
    resolved
}

pub(super) fn fields(spec: &Spec) -> BTreeMap<String, &Field> {
    let types = spec.types.iter().flat_map(|definition| {
        let fields = if let TypeKind::Object { fields } = &definition.kind {
            fields.as_slice()
        } else {
            &[]
        };
        fields
            .iter()
            .map(move |field| (format!("{}.{}", definition.name, field.name), field))
    });
    let methods = spec.methods.iter().flat_map(|method| {
        method
            .params
            .iter()
            .map(move |field| (format!("{}.{}", method.name, field.name), field))
    });
    types.chain(methods).collect()
}

pub(super) fn fields_mut(spec: &mut Spec) -> BTreeMap<String, &mut Field> {
    let types = spec.types.iter_mut().flat_map(|definition| {
        let name = &definition.name;
        let fields = if let TypeKind::Object { fields } = &mut definition.kind {
            fields.as_mut_slice()
        } else {
            &mut []
        };
        fields
            .iter_mut()
            .map(move |field| (format!("{name}.{}", field.name), field))
    });
    let methods = spec.methods.iter_mut().flat_map(|method| {
        let name = &method.name;
        method
            .params
            .iter_mut()
            .map(move |field| (format!("{name}.{}", field.name), field))
    });
    types.chain(methods).collect()
}

fn matches(pattern: &str, value: &str) -> bool {
    if let Some((prefix, suffix)) = pattern.split_once('*') {
        !suffix.contains('*')
            && value
                .strip_prefix(prefix)
                .is_some_and(|rest| rest.ends_with(suffix))
    } else {
        pattern == value
    }
}

fn targets<'a>(selector: &str, fields: &'a BTreeMap<String, &Field>) -> Vec<&'a String> {
    let Some((parent, field)) = selector.split_once('.') else {
        return Vec::new();
    };
    fields
        .keys()
        .filter(|target| {
            let (target_parent, target_field) = target
                .split_once('.')
                .expect("catalog field names include a parent separator");
            matches(parent, target_parent) && matches(field, target_field)
        })
        .collect()
}

pub(super) fn field_overrides(
    spec: &Spec,
    overrides: &BTreeMap<String, String>,
    issues: &mut Vec<String>,
) -> BTreeMap<String, String> {
    let fields = fields(spec);
    let mut resolved = BTreeMap::new();
    for (selector, rust_type) in overrides {
        let targets = targets(selector, &fields);
        if targets.is_empty() {
            issues.push(format!(
                "unused field override {selector}: no matching field or parameter"
            ));
        }
        for target in targets {
            let ty = &fields[target].ty;
            if !mapped_type(ty, rust_type) {
                issues.push(format!("{target}: cannot map {ty:?} to {rust_type}"));
            }
            if resolved.insert(target.clone(), rust_type.clone()).is_some() {
                issues.push(format!("{target}: overlapping field override {selector}"));
            }
        }
    }
    resolved
}

fn mapped_type(ty: &TypeExpr, name: &str) -> bool {
    match ty {
        TypeExpr::Array(item) => mapped_type(item, name),
        TypeExpr::Integer => ["UserId", "ChatId", "UnixTime"].contains(&name),
        TypeExpr::String => name == "InputFile",
        TypeExpr::OneOf(variants) if name == "ChatId" => {
            variants == &[TypeExpr::Integer, TypeExpr::String]
        }
        _ => false,
    }
}

pub(super) fn enum_overrides(
    spec: &Spec,
    overrides: &BTreeMap<String, EnumOverride>,
    issues: &mut Vec<String>,
) -> BTreeMap<String, EnumOverride> {
    let fields = fields(spec);
    let mut resolved = BTreeMap::new();
    for (selector, annotation) in overrides {
        let targets = targets(selector, &fields);
        if targets.is_empty() {
            issues.push(format!(
                "unused enum override {selector}: no matching field or parameter"
            ));
        }
        if !rust_type_name(&annotation.name)
            || spec
                .types
                .iter()
                .any(|definition| definition.name == annotation.name)
        {
            issues.push(format!(
                "{selector}: invalid or conflicting enum name {}",
                annotation.name
            ));
        }
        if let Some(values) = &annotation.values
            && (values.is_empty()
                || values.iter().any(String::is_empty)
                || values.iter().collect::<BTreeSet<_>>().len() != values.len())
        {
            issues.push(format!(
                "{selector}: enum values must be nonempty and unique"
            ));
        }
        for target in targets {
            if fields[target].ty != TypeExpr::String {
                issues.push(format!("{target}: enum override requires String"));
            }
            if resolved
                .insert(target.clone(), annotation.clone())
                .is_some()
            {
                issues.push(format!("{target}: overlapping enum override {selector}"));
            }
        }
    }
    resolved
}

pub(super) fn rust_type_name(name: &str) -> bool {
    name != "Self"
        && name.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

pub(super) fn results(
    spec: &Spec,
    overrides: &BTreeMap<String, TypeExpr>,
    issues: &mut Vec<String>,
) {
    for (name, ty) in overrides {
        if !spec.methods.iter().any(|method| method.name == *name) {
            issues.push(format!("unused result override {name}: unknown method"));
        }
        validate_type(spec, name, ty, issues);
    }
}

fn validate_type(spec: &Spec, target: &str, ty: &TypeExpr, issues: &mut Vec<String>) {
    match ty {
        TypeExpr::Named(name) if !spec.types.iter().any(|definition| definition.name == *name) => {
            issues.push(format!("{target}: unknown result type {name}"));
        }
        TypeExpr::Array(item) => validate_type(spec, target, item, issues),
        TypeExpr::OneOf(variants) => {
            if variants.len() < 2 {
                issues.push(format!(
                    "{target}: result union requires at least two variants"
                ));
            }
            for variant in variants {
                validate_type(spec, target, variant, issues);
            }
        }
        _ => {}
    }
}

pub(super) fn manual_types(spec: &Spec, names: &[String], issues: &mut Vec<String>) {
    let mut unique = BTreeSet::new();
    for name in names {
        if !spec.types.iter().any(|definition| definition.name == *name) {
            issues.push(format!("unused manual type override {name}: unknown type"));
        }
        if !unique.insert(name) {
            issues.push(format!("duplicate manual type override {name}"));
        }
    }
}

pub(super) fn secret_fields(
    spec: &Spec,
    selectors: &[String],
    issues: &mut Vec<String>,
) -> BTreeSet<String> {
    let fields = fields(spec);
    let mut seen = BTreeSet::new();
    let mut resolved = BTreeSet::new();
    for selector in selectors {
        if !seen.insert(selector) {
            issues.push(format!("duplicate secret field override {selector}"));
        }
        let targets = targets(selector, &fields);
        if targets.is_empty() {
            issues.push(format!(
                "unused secret field override {selector}: no matching field or parameter"
            ));
        }
        for target in targets {
            if fields[target].ty != TypeExpr::String {
                issues.push(format!("{target}: secret field override requires String"));
            }
            if !resolved.insert(target.clone()) {
                issues.push(format!(
                    "{target}: overlapping secret field override {selector}"
                ));
            }
        }
    }
    resolved
}

pub(super) fn message_content(spec: &Spec, names: &[String], issues: &mut Vec<String>) {
    let fields = fields(spec);
    let mut unique = BTreeSet::new();
    for name in names {
        if !fields.contains_key(&format!("Message.{name}")) {
            issues.push(format!("unused message_content override Message.{name}"));
        }
        if !unique.insert(name) {
            issues.push(format!("duplicate message_content override Message.{name}"));
        }
    }
}

pub(super) fn descriptions(
    spec: &Spec,
    overrides: &BTreeMap<String, String>,
    issues: &mut Vec<String>,
) {
    for (name, description) in overrides {
        match spec
            .types
            .iter()
            .find(|definition| definition.name == *name)
        {
            None => issues.push(format!("unused description override {name}: unknown type")),
            Some(definition) if !definition.description.is_empty() => issues.push(format!(
                "stale description override {name}: the specification describes the type"
            )),
            Some(_) if description.trim().is_empty() => {
                issues.push(format!("{name}: description override must not be empty"));
            }
            Some(_) => {}
        }
    }
}

pub(super) fn unions(
    spec: &Spec,
    overrides: &BTreeMap<String, Discriminator>,
    issues: &mut Vec<String>,
) {
    let catalog = fields(spec);
    for (name, discriminator) in overrides {
        let Some(definition) = spec
            .types
            .iter()
            .find(|definition| definition.name == *name)
        else {
            issues.push(format!("unused union override {name}: unknown type"));
            continue;
        };
        let TypeKind::Union { variants, .. } = &definition.kind else {
            issues.push(format!("{name}: discriminator override requires a union"));
            continue;
        };
        match discriminator {
            Discriminator::Untagged => {}
            Discriminator::Value {
                field,
                value,
                matching,
                otherwise,
            } => {
                if variants.len() != 2
                    || matching == otherwise
                    || !variants.contains(matching)
                    || !variants.contains(otherwise)
                {
                    issues.push(format!(
                        "{name}: numeric discriminator variants do not match the union"
                    ));
                }
                for variant in variants {
                    let target = format!("{variant}.{field}");
                    if !catalog
                        .get(&target)
                        .is_some_and(|field| super::shortcuts::constant_matches(&field.ty, value))
                    {
                        issues.push(format!(
                            "{name}: missing or incompatible discriminator field {target}"
                        ));
                    }
                }
            }
            Discriminator::Tagged { field, mapping } => {
                validate_tags(
                    name,
                    variants,
                    field,
                    mapping.values().map(String::as_str),
                    &catalog,
                    issues,
                );
            }
            Discriminator::TaggedAlternatives { field, mapping } => {
                validate_tags(
                    name,
                    variants,
                    field,
                    mapping.values().flatten().map(String::as_str),
                    &catalog,
                    issues,
                );
            }
        }
    }
}

fn validate_tags<'a>(
    name: &str,
    variants: &[String],
    field: &str,
    mapped: impl Iterator<Item = &'a str>,
    catalog: &BTreeMap<String, &Field>,
    issues: &mut Vec<String>,
) {
    let mapped: Vec<_> = mapped.collect();
    if mapped.len() != variants.len()
        || variants
            .iter()
            .any(|variant| !mapped.contains(&variant.as_str()))
    {
        issues.push(format!(
            "{name}: discriminator mapping must cover each variant exactly once"
        ));
    }
    for variant in variants {
        let target = format!("{variant}.{field}");
        if !catalog
            .get(&target)
            .is_some_and(|field| field.required && field.ty == TypeExpr::String)
        {
            issues.push(format!(
                "{name}: missing required String discriminator field {target}"
            ));
        }
    }
}
