use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use heck::ToUpperCamelCase as _;
use quote::ToTokens as _;
use xtask::spec::ir::{Field, Spec, TypeExpr, TypeKind};

#[test]
fn every_supported_optional_parameter_receives_a_default_without_changing_other_methods() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let generated = xtask::codegen::methods::generate(&parsed.spec, &parsed.overrides).unwrap();
    let syntax = syn::parse_file(&generated[Path::new("methods.rs")]).unwrap();
    let implementations: BTreeMap<_, _> = syntax
        .items
        .iter()
        .filter_map(|item| {
            let syn::Item::Impl(item) = item else {
                return None;
            };
            if item
                .trait_
                .as_ref()
                .is_none_or(|(path, _)| path.segments.last().unwrap().ident != "Method")
            {
                return None;
            }
            item.items.iter().find_map(|member| {
                let syn::ImplItem::Fn(function) = member else {
                    return None;
                };
                (function.sig.ident == "prepare_with_defaults").then(|| {
                    (
                        item.self_ty.to_token_stream().to_string(),
                        function.to_token_stream().to_string(),
                    )
                })
            })
        })
        .collect();
    for method in &parsed.spec.methods {
        let fields: Vec<_> = method
            .params
            .iter()
            .filter_map(|field| {
                if field.required {
                    return None;
                }
                let default = if field.name.ends_with("parse_mode") {
                    "parse_mode"
                } else {
                    &field.name
                };
                [
                    "parse_mode",
                    "link_preview_options",
                    "protect_content",
                    "allow_paid_broadcast",
                    "disable_notification",
                ]
                .contains(&default)
                .then_some((field, default))
            })
            .collect();
        let source = implementations.get(&method.name.to_upper_camel_case());
        assert_eq!(
            source.is_some(),
            contains_fields(&method.params, &parsed.spec, &mut BTreeSet::new()),
            "{}",
            method.name
        );
        for (field, default) in fields {
            let source = source.unwrap();
            assert_binding(source, "payload", &method.name, field, default);
        }
    }
}

fn assert_binding(source: &str, receiver: &str, parent: &str, field: &Field, default: &str) {
    assert!(
        source.contains(&format!("{receiver} . {} . is_none ()", field.name)),
        "{parent}.{}",
        field.name
    );
    assert!(
        source.contains(&format!(
            "{receiver} . {} = defaults . {default}",
            field.name
        )) || source.contains(&format!(
            "{receiver} . {} . clone_from (& defaults . {default})",
            field.name
        )),
        "{parent}.{}",
        field.name
    );
}

fn default_key(field: &Field) -> Option<&str> {
    if field.required {
        return None;
    }
    let key = if field.name.ends_with("parse_mode") {
        "parse_mode"
    } else {
        &field.name
    };
    [
        "parse_mode",
        "link_preview_options",
        "protect_content",
        "allow_paid_broadcast",
        "disable_notification",
    ]
    .contains(&key)
    .then_some(key)
}

fn contains_fields(fields: &[Field], spec: &Spec, visited: &mut BTreeSet<String>) -> bool {
    fields
        .iter()
        .any(|field| default_key(field).is_some() || contains_expression(&field.ty, spec, visited))
}

fn contains_type(name: &str, spec: &Spec, visited: &mut BTreeSet<String>) -> bool {
    if !visited.insert(name.to_owned()) {
        return false;
    }
    match &spec
        .types
        .iter()
        .find(|definition| definition.name == name)
        .unwrap()
        .kind
    {
        TypeKind::Object { fields } => contains_fields(fields, spec, visited),
        TypeKind::Union {
            variants,
            native_forms,
            ..
        } => {
            variants
                .iter()
                .any(|name| contains_type(name, spec, visited))
                || native_forms
                    .iter()
                    .any(|expression| contains_expression(expression, spec, visited))
        }
        TypeKind::Marker => false,
    }
}

fn contains_expression(expression: &TypeExpr, spec: &Spec, visited: &mut BTreeSet<String>) -> bool {
    match expression {
        TypeExpr::Named(name) => contains_type(name, spec, visited),
        TypeExpr::Array(item) => contains_expression(item, spec, visited),
        TypeExpr::OneOf(variants) => variants
            .iter()
            .any(|variant| contains_expression(variant, spec, visited)),
        _ => false,
    }
}

#[test]
fn every_outgoing_default_bearing_type_is_visited_without_touching_incoming_only_types() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let graph = xtask::codegen::graph::TypeGraph::new(&parsed.spec).unwrap();
    let generated = xtask::codegen::methods::generate(&parsed.spec, &parsed.overrides).unwrap();
    let syntax = syn::parse_file(&generated[Path::new("defaults.rs")]).unwrap();
    let visitors: BTreeMap<_, _> = syntax
        .items
        .iter()
        .filter_map(|item| {
            let syn::Item::Impl(item) = item else {
                return None;
            };
            Some((
                item.self_ty.to_token_stream().to_string(),
                item.to_token_stream().to_string(),
            ))
        })
        .collect();
    for definition in &parsed.spec.types {
        let key = format!(
            "paperplane_types :: {}",
            xtask::codegen::binding(&definition.name)
        );
        let expected = graph.outgoing(&definition.name)
            && contains_type(&definition.name, &parsed.spec, &mut BTreeSet::new());
        assert_eq!(visitors.contains_key(&key), expected, "{}", definition.name);
        if expected && let TypeKind::Object { fields } = &definition.kind {
            for field in fields {
                if let Some(default) = default_key(field) {
                    assert_binding(&visitors[&key], "self", &definition.name, field, default);
                }
            }
        }
    }
    assert!(visitors.contains_key("paperplane_types :: InputRichMessageMediaMedia"));
    assert!(visitors.contains_key("crate :: SendMediaGroupMedia"));
}
