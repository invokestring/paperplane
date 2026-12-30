use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use heck::ToUpperCamelCase as _;
use quote::ToTokens as _;
use xtask::codegen::methods;
use xtask::overrides::ResolvedOverrides;
use xtask::spec::ir::{Field, Spec, TypeExpr, TypeKind};

#[test]
fn every_file_bearing_method_and_object_has_its_complete_generated_visitor() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let generated = methods::generate(&parsed.spec, &parsed.overrides).unwrap();
    let visitors = syn::parse_file(&generated[Path::new("uploads.rs")]).unwrap();
    let visitors: BTreeMap<_, _> = visitors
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
    let methods = syn::parse_file(&generated[Path::new("methods.rs")]).unwrap();
    let prepared: BTreeSet<_> = methods.items.iter().filter_map(|item| {
        let syn::Item::Impl(item) = item else { return None };
        (item.trait_.as_ref().is_some_and(|(path, _)| path.segments.last().unwrap().ident == "Method")
            && item.items.iter().any(|item| matches!(item, syn::ImplItem::Fn(item) if item.sig.ident == "prepare_body")))
            .then(|| item.self_ty.to_token_stream().to_string())
    }).collect();
    for method in &parsed.spec.methods {
        let expected = method.params.iter().any(|field| {
            contains_field(
                &method.name,
                field,
                &parsed.spec,
                &parsed.overrides,
                &mut BTreeSet::new(),
            )
        });
        let name = method.name.to_upper_camel_case();
        assert_eq!(prepared.contains(&name), expected, "{}", method.name);
        assert_eq!(
            visitors.contains_key(&format!("crate :: {name}")),
            expected,
            "{name}"
        );
        if expected {
            check_fields(
                &visitors[&format!("crate :: {name}")],
                &method.name,
                &method.params,
                &parsed.spec,
                &parsed.overrides,
            );
        }
    }
    for definition in parsed
        .spec
        .types
        .iter()
        .filter(|definition| definition.name != "InputFile")
    {
        let expected = contains_type(
            &definition.name,
            &parsed.spec,
            &parsed.overrides,
            &mut BTreeSet::new(),
        );
        let name = xtask::codegen::binding(&definition.name);
        let key = format!("paperplane_types :: {name}");
        assert_eq!(visitors.contains_key(&key), expected, "{}", definition.name);
        if expected && let TypeKind::Object { fields } = &definition.kind {
            check_fields(
                &visitors[&key],
                &definition.name,
                fields,
                &parsed.spec,
                &parsed.overrides,
            );
        }
    }
    assert!(visitors.contains_key("paperplane_types :: InputRichMessageMediaMedia"));
    assert!(visitors.contains_key("crate :: SendMediaGroupMedia"));
}

fn check_fields(
    source: &str,
    parent: &str,
    fields: &[Field],
    spec: &Spec,
    overrides: &ResolvedOverrides,
) {
    for field in fields
        .iter()
        .filter(|field| contains_field(parent, field, spec, overrides, &mut BTreeSet::new()))
    {
        let ident = xtask::codegen::mapping::field_ident(&field.name).unwrap();
        assert!(
            source.contains(&format!("self . {ident} . collect_files (files)")),
            "{parent}.{}",
            field.name
        );
    }
}

fn contains_field(
    parent: &str,
    field: &Field,
    spec: &Spec,
    overrides: &ResolvedOverrides,
    visited: &mut BTreeSet<String>,
) -> bool {
    overrides
        .fields
        .get(&format!("{parent}.{}", field.name))
        .is_some_and(|name| name == "InputFile")
        || contains_expression(&field.ty, spec, overrides, visited)
}

fn contains_type(
    name: &str,
    spec: &Spec,
    overrides: &ResolvedOverrides,
    visited: &mut BTreeSet<String>,
) -> bool {
    if name == "InputFile" {
        return true;
    }
    if !visited.insert(name.to_owned()) {
        return false;
    }
    let definition = spec
        .types
        .iter()
        .find(|definition| definition.name == name)
        .unwrap();
    match &definition.kind {
        TypeKind::Object { fields } => fields
            .iter()
            .any(|field| contains_field(name, field, spec, overrides, visited)),
        TypeKind::Union {
            variants,
            native_forms,
            ..
        } => {
            variants
                .iter()
                .any(|name| contains_type(name, spec, overrides, visited))
                || native_forms
                    .iter()
                    .any(|expression| contains_expression(expression, spec, overrides, visited))
        }
        TypeKind::Marker => false,
    }
}

fn contains_expression(
    expression: &TypeExpr,
    spec: &Spec,
    overrides: &ResolvedOverrides,
    visited: &mut BTreeSet<String>,
) -> bool {
    match expression {
        TypeExpr::InputFile => true,
        TypeExpr::Named(name) => contains_type(name, spec, overrides, visited),
        TypeExpr::Array(item) => contains_expression(item, spec, overrides, visited),
        TypeExpr::OneOf(variants) => variants
            .iter()
            .any(|expression| contains_expression(expression, spec, overrides, visited)),
        _ => false,
    }
}
