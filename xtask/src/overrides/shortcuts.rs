use std::collections::BTreeMap;

use super::{Binding, Shortcut};
use crate::spec::ir::{Spec, TypeExpr, TypeKind};

pub(super) fn validate(
    spec: &Spec,
    shortcuts: &BTreeMap<String, Shortcut>,
    issues: &mut Vec<String>,
) {
    for (target, shortcut) in shortcuts {
        let Some((event, name)) = target.split_once('.') else {
            issues.push(format!("{target}: shortcut must be Event.name"));
            continue;
        };
        if name.is_empty()
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
        {
            issues.push(format!("{target}: invalid shortcut name"));
        }
        if !spec.types.iter().any(|definition| definition.name == event) {
            issues.push(format!("{target}: unknown event {event}"));
        }
        let Some(method) = spec
            .methods
            .iter()
            .find(|method| method.name == shortcut.method)
        else {
            issues.push(format!("{target}: unknown method {}", shortcut.method));
            continue;
        };
        let mut parameters = std::collections::BTreeSet::new();
        for parameter in &shortcut.parameters {
            if !method.params.iter().any(|field| field.name == *parameter) {
                issues.push(format!("{target}: unknown parameter {parameter}"));
            }
            if shortcut.bindings.contains_key(parameter) || !parameters.insert(parameter.as_str()) {
                issues.push(format!("{target}: duplicate parameter {parameter}"));
            }
        }
        if shortcut.ephemeral
            && (!matches!(event, "Message" | "CallbackQuery")
                || !method.params.iter().any(|field| {
                    field.name == "ephemeral_message_parameters"
                        && field.ty == TypeExpr::Named("EphemeralMessageParameters".into())
                })
                || shortcut
                    .bindings
                    .contains_key("ephemeral_message_parameters")
                || parameters.contains("ephemeral_message_parameters"))
        {
            issues.push(format!(
                "{target}: ephemeral requires Message or CallbackQuery and an unbound ephemeral_message_parameters parameter"
            ));
        }
        if shortcut.reply
            && (event != "Message"
                || !method.params.iter().any(|field| {
                    field.name == "reply_parameters"
                        && field.ty == TypeExpr::Named("ReplyParameters".into())
                })
                || shortcut.bindings.contains_key("reply_parameters")
                || parameters.contains("reply_parameters"))
        {
            issues.push(format!(
                "{target}: reply requires Message and an unbound reply_parameters parameter"
            ));
        }
        for (parameter, binding) in &shortcut.bindings {
            let Some(field) = method.params.iter().find(|field| field.name == *parameter) else {
                issues.push(format!(
                    "{target}: method {} has no parameter {parameter}",
                    method.name
                ));
                continue;
            };
            match binding {
                Binding::Field { field: path } => match path_type(
                    spec,
                    &TypeExpr::Named(event.into()),
                    &path.split('.').collect::<Vec<_>>(),
                ) {
                    Some(source) if binding_matches(&source, &field.ty) => {}
                    Some(source) => issues.push(format!(
                        "{target}.{parameter}: {event}.{path} has incompatible type {source:?}"
                    )),
                    None => issues.push(format!(
                        "{target}.{parameter}: unknown event field path {event}.{path}"
                    )),
                },
                Binding::Constant { value } if !constant_matches(&field.ty, value) => issues.push(
                    format!("{target}.{parameter}: incompatible constant {value}"),
                ),
                Binding::Constant { .. } => {}
            }
        }
    }
}

fn path_type(spec: &Spec, ty: &TypeExpr, path: &[&str]) -> Option<TypeExpr> {
    let Some((head, tail)) = path.split_first() else {
        return Some(ty.clone());
    };
    let TypeExpr::Named(name) = ty else {
        return None;
    };
    let definition = spec
        .types
        .iter()
        .find(|definition| definition.name == *name)?;
    match &definition.kind {
        TypeKind::Object { fields } => {
            let field = fields.iter().find(|field| field.name == *head)?;
            path_type(spec, &field.ty, tail)
        }
        TypeKind::Union { native_forms, .. } if !native_forms.is_empty() => None,
        TypeKind::Union { variants, .. } => {
            let types = variants
                .iter()
                .filter_map(|variant| path_type(spec, &TypeExpr::Named(variant.clone()), path))
                .collect::<Vec<_>>();
            let first = types.first()?;
            types.iter().all(|ty| ty == first).then(|| first.clone())
        }
        TypeKind::Marker => None,
    }
}

fn binding_matches(source: &TypeExpr, destination: &TypeExpr) -> bool {
    source == destination
        || matches!(destination, TypeExpr::OneOf(variants) if variants == &[TypeExpr::Integer, TypeExpr::String] && *source == TypeExpr::Integer)
}

pub(super) fn constant_matches(ty: &TypeExpr, value: &serde_json::Value) -> bool {
    match ty {
        TypeExpr::Integer => value.is_i64(),
        TypeExpr::Float => value.is_number(),
        TypeExpr::Boolean => value.is_boolean(),
        TypeExpr::True => value == &serde_json::Value::Bool(true),
        TypeExpr::String => value.is_string(),
        TypeExpr::Array(item) => value
            .as_array()
            .is_some_and(|values| values.iter().all(|value| constant_matches(item, value))),
        TypeExpr::OneOf(variants) => variants
            .iter()
            .any(|variant| constant_matches(variant, value)),
        TypeExpr::InputFile | TypeExpr::Named(_) => false,
    }
}
