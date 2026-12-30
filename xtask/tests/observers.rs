use std::collections::BTreeSet;
use std::path::Path;

use xtask::codegen::observers::generate;
use xtask::spec::ir::{TypeExpr, TypeKind};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn methods(source: &str) -> BTreeSet<String> {
    let mut methods = BTreeSet::new();
    for item in syn::parse_file(source).unwrap().items {
        let syn::Item::Impl(item) = item else {
            continue;
        };
        for item in item.items {
            let syn::ImplItem::Fn(method) = item else {
                continue;
            };
            assert!(matches!(method.vis, syn::Visibility::Public(_)));
            assert!(methods.insert(method.sig.ident.to_string()));
        }
    }
    methods
}

#[test]
fn every_update_field_gets_one_public_router_observer_deterministically() {
    let parsed = xtask::spec::snapshot::load(root()).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let TypeKind::Object { fields } = &parsed
        .spec
        .types
        .iter()
        .find(|definition| definition.name == "Update")
        .unwrap()
        .kind
    else {
        panic!("expected update object")
    };
    let expected = fields
        .iter()
        .filter(|field| field.name != "update_id")
        .map(|field| field.name.clone())
        .collect();
    assert_eq!(methods(&files[Path::new("observers.rs")]), expected);
    assert_eq!(files, generate(&parsed.spec, &parsed.overrides).unwrap());
}

#[test]
fn a_new_update_kind_gets_an_observer_and_selector_without_a_manual_list() {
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
        panic!("expected update object")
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
    let source = &files[Path::new("observers.rs")];
    assert!(methods(source).contains("paperplane_future_signal"));
    assert!(source.contains("paperplane_types::PaperplaneFutureSignal"));
    assert!(source.contains("UpdateKind::PaperplaneFutureSignal"));
}

#[test]
fn invalid_update_layouts_are_rejected_before_observers_are_rendered() {
    let mut parsed = xtask::spec::snapshot::load(root()).unwrap();
    let update = parsed
        .spec
        .types
        .iter_mut()
        .find(|definition| definition.name == "Update")
        .unwrap();
    let TypeKind::Object { fields } = &mut update.kind else {
        panic!("expected update object")
    };
    fields
        .iter_mut()
        .find(|field| field.name == "message")
        .unwrap()
        .required = true;
    let error = generate(&parsed.spec, &parsed.overrides).unwrap_err();
    assert!(error.to_string().contains("message"));
}
