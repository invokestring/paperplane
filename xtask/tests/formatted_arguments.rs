use std::path::Path;

use heck::ToUpperCamelCase as _;
use quote::ToTokens as _;
use xtask::codegen::{graph::TypeGraph, methods, types};
use xtask::spec::ir::{Field, TypeExpr, TypeKind};

#[test]
fn every_outgoing_parse_mode_has_a_formatted_text_setter_and_required_constructor_argument() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let graph = TypeGraph::new(&parsed.spec).unwrap();
    let mut groups = 0;
    let objects = types::objects(&parsed.spec, &parsed.overrides).unwrap();
    for definition in &parsed.spec.types {
        if graph.outgoing(&definition.name)
            && let TypeKind::Object { fields } = &definition.kind
        {
            let source = objects
                .iter()
                .find(|item| item.name == definition.name)
                .unwrap();
            let syntax = syn::parse_file(&source.body.to_string()).unwrap();
            groups += check_fields(&definition.name, fields, &syntax);
        }
    }
    let generated = methods::generate(&parsed.spec, &parsed.overrides).unwrap();
    let syntax = syn::parse_file(&generated[Path::new("methods.rs")]).unwrap();
    for method in &parsed.spec.methods {
        groups += check_fields(&method.name.to_upper_camel_case(), &method.params, &syntax);
    }
    assert!(groups > 0);
}

fn check_fields(name: &str, fields: &[Field], syntax: &syn::File) -> usize {
    let mut groups = 0;
    let functions: Vec<_> = syntax
        .items
        .iter()
        .filter_map(|item| {
            let syn::Item::Impl(item) = item else {
                return None;
            };
            (item.trait_.is_none() && item.self_ty.to_token_stream().to_string() == name)
                .then_some(item)
        })
        .flat_map(|item| &item.items)
        .filter_map(|item| {
            if let syn::ImplItem::Fn(item) = item {
                Some(item)
            } else {
                None
            }
        })
        .collect();
    for mode in fields
        .iter()
        .filter(|field| field.name.ends_with("parse_mode"))
    {
        let text = text_field(fields, &mode.name);
        let setter = functions
            .iter()
            .find(|item| item.sig.ident == text.name)
            .unwrap();
        let syn::FnArg::Typed(argument) = &setter.sig.inputs[1] else {
            panic!("setter value must be typed")
        };
        assert_eq!(
            argument.ty.to_token_stream().to_string(),
            "impl Into < crate :: FormattedText >",
            "{name}.{}",
            text.name
        );
        if text.required {
            let constructor = functions
                .iter()
                .find(|item| item.sig.ident == "new")
                .unwrap();
            let argument = constructor.sig.inputs.iter().find_map(|item| {
                    let syn::FnArg::Typed(argument) = item else { return None };
                    matches!(argument.pat.as_ref(), syn::Pat::Ident(pattern) if pattern.ident == text.name).then_some(argument)
                }).unwrap();
            assert_eq!(
                argument.ty.to_token_stream().to_string(),
                "impl Into < crate :: FormattedText >"
            );
        }
        groups += 1;
    }
    groups
}

fn text_field<'a>(fields: &'a [Field], mode: &str) -> &'a Field {
    let candidates: Vec<_> = fields
        .iter()
        .filter(|field| {
            if field.ty != TypeExpr::String {
                return false;
            }
            let stem = if field.name == "message_text" {
                "text"
            } else {
                &field.name
            };
            let expected_mode = format!("{stem}_parse_mode");
            let entities = [format!("{stem}_entities"), String::from("entities")];
            (mode == expected_mode || mode == "parse_mode")
                && fields.iter().any(|candidate| {
                    entities.contains(&candidate.name)
                        && candidate.ty
                            == TypeExpr::Array(Box::new(TypeExpr::Named("MessageEntity".into())))
                        && (candidate.name != "entities" || stem == "text")
                })
        })
        .collect();
    assert_eq!(candidates.len(), 1, "{mode}");
    candidates[0]
}
