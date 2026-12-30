use std::collections::BTreeSet;
use std::path::Path;

use xtask::codegen::extractors::generate;
use xtask::spec::ir::{TypeExpr, TypeKind};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn type_name(ty: &syn::Type) -> String {
    let syn::Type::Path(ty) = ty else {
        panic!("extractors must use concrete types");
    };
    let segment = ty.path.segments.last().unwrap();
    if let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments {
        let syn::GenericArgument::Type(item) = arguments.args.first().unwrap() else {
            panic!("collection extractors must have a type argument");
        };
        format!("{}<{}>", segment.ident, type_name(item))
    } else {
        segment.ident.to_string()
    }
}

fn implementations(source: &str) -> BTreeSet<String> {
    syn::parse_file(source)
        .unwrap()
        .items
        .iter()
        .filter_map(|item| {
            let syn::Item::Impl(item) = item else {
                return None;
            };
            item.trait_
                .as_ref()
                .is_some_and(|(path, _)| path.segments.last().unwrap().ident == "FromContext")
                .then(|| type_name(&item.self_ty))
        })
        .collect()
}

fn content_name(ty: &TypeExpr) -> Option<String> {
    match ty {
        TypeExpr::Named(name) => Some(name.clone()),
        TypeExpr::Array(item) => content_name(item).map(|name| format!("Vec<{name}>")),
        _ => None,
    }
}

#[test]
fn every_event_and_named_message_content_gets_one_typed_extractor() {
    let parsed = xtask::spec::snapshot::load(root()).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let mut expected = BTreeSet::from(["User".to_owned(), "Chat".into(), "Text".into()]);
    for definition in &parsed.spec.types {
        let TypeKind::Object { fields } = &definition.kind else {
            continue;
        };
        if definition.name == "Update" {
            expected.extend(fields.iter().filter_map(|field| content_name(&field.ty)));
        } else if definition.name == "Message" {
            expected.extend(
                fields
                    .iter()
                    .filter(|field| parsed.overrides.message_content.contains(&field.name))
                    .filter_map(|field| content_name(&field.ty)),
            );
        }
    }
    assert_eq!(
        implementations(&files[Path::new("extractors.rs")]),
        expected
    );
    assert_eq!(files, generate(&parsed.spec, &parsed.overrides).unwrap());
}

#[test]
fn adding_an_update_kind_generates_its_extractor_without_a_handwritten_list() {
    let mut parsed = xtask::spec::snapshot::load(root()).unwrap();
    let mut event = parsed
        .spec
        .types
        .iter()
        .find(|definition| definition.name == "MessageGenerationStopped")
        .unwrap()
        .clone();
    event.name = "PaperplaneFutureSignal".into();
    let update = parsed
        .spec
        .types
        .iter_mut()
        .find(|definition| definition.name == "Update")
        .unwrap();
    let TypeKind::Object { fields } = &mut update.kind else {
        panic!("Update must be an object");
    };
    let mut field = fields
        .iter()
        .find(|field| field.name == "message")
        .unwrap()
        .clone();
    field.name = "paperplane_future_signal".into();
    field.ty = TypeExpr::Named(event.name.clone());
    fields.push(field);
    parsed.spec.types.push(event);
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    assert!(implementations(&files[Path::new("extractors.rs")]).contains("PaperplaneFutureSignal"));
}

#[test]
fn invalid_required_update_events_are_rejected_before_rendering() {
    let mut parsed = xtask::spec::snapshot::load(root()).unwrap();
    let update = parsed
        .spec
        .types
        .iter_mut()
        .find(|definition| definition.name == "Update")
        .unwrap();
    let TypeKind::Object { fields } = &mut update.kind else {
        panic!("Update must be an object");
    };
    fields
        .iter_mut()
        .find(|field| field.name == "message")
        .unwrap()
        .required = true;
    let error = generate(&parsed.spec, &parsed.overrides).unwrap_err();
    assert!(error.to_string().contains("message"));
}

#[test]
fn widget_query_roles_extract_senders_and_the_optional_chat() {
    let parsed = xtask::spec::snapshot::load(root()).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let source = &files[Path::new("extractors.rs")];
    let types = implementations(source);
    assert!(types.contains("WidgetQuery"));
    assert!(types.contains("SharedWidgetQuery"));
    let syntax = syn::parse_file(source).unwrap();
    for (function, expected) in [
        ("user_event", vec!["WidgetQuery", "SharedWidgetQuery"]),
        ("chat_event", vec!["WidgetQuery"]),
    ] {
        let function = syntax
            .items
            .iter()
            .find_map(|item| match item {
                syn::Item::Fn(item) if item.sig.ident == function => Some(item),
                _ => None,
            })
            .unwrap();
        let syn::Stmt::Expr(syn::Expr::Match(expression), _) = &function.block.stmts[0] else {
            panic!("role function must select from UpdateKind");
        };
        for variant in expected {
            let arm = expression
                .arms
                .iter()
                .find(|arm| {
                    quote::ToTokens::to_token_stream(&arm.pat)
                        .to_string()
                        .contains(&format!(":: {variant} ("))
                })
                .unwrap();
            let actual = quote::ToTokens::to_token_stream(&arm.body).to_string();
            if function.sig.ident == "chat_event" {
                assert_eq!(actual, "event . chat . as_ref ()");
            } else {
                assert_eq!(actual, "Some (& event . from)");
            }
        }
    }
}
