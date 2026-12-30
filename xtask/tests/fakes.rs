use std::collections::BTreeSet;
use std::path::Path;

use xtask::codegen::fakes::generate;
use xtask::spec::ir::{Field, TypeExpr, TypeKind};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn functions(source: &str) -> BTreeSet<String> {
    syn::parse_file(source)
        .unwrap()
        .items
        .into_iter()
        .filter_map(|item| {
            if let syn::Item::Fn(function) = item {
                Some(function.sig.ident.to_string())
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn factories_cover_every_update_and_the_shared_user_chat_types_deterministically() {
    let parsed = xtask::spec::snapshot::load(root()).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let TypeKind::Object { fields } = &parsed
        .spec
        .types
        .iter()
        .find(|ty| ty.name == "Update")
        .unwrap()
        .kind
    else {
        panic!("expected Update")
    };
    let expected = fields
        .iter()
        .filter(|field| field.name != "update_id")
        .map(|field| field.name.clone())
        .chain(["user", "chat", "bot_full_info"].map(str::to_owned))
        .collect();
    assert_eq!(functions(&files[Path::new("fake.rs")]), expected);
    assert_eq!(files, generate(&parsed.spec, &parsed.overrides).unwrap());
    assert!(files[Path::new("checks.rs")].contains("constructs_edited_message"));
}

#[test]
fn selected_payloads_get_all_fields_with_their_original_names_and_mapped_types() {
    let parsed = xtask::spec::snapshot::load(root()).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let source = &files[Path::new("fake.rs")];
    let mut actual = std::collections::BTreeMap::<String, BTreeSet<String>>::new();
    for item in syn::parse_file(source).unwrap().items {
        let syn::Item::Impl(item) = item else {
            continue;
        };
        if item.trait_.is_some() {
            continue;
        }
        let syn::Type::Path(ty) = item.self_ty.as_ref() else {
            continue;
        };
        let syn::PathArguments::AngleBracketed(arguments) =
            &ty.path.segments.last().unwrap().arguments
        else {
            continue;
        };
        let Some(syn::GenericArgument::Type(syn::Type::Path(target))) = arguments.args.first()
        else {
            continue;
        };
        let target = target.path.segments.last().unwrap().ident.to_string();
        actual.insert(
            target,
            item.items
                .into_iter()
                .filter_map(|item| {
                    if let syn::ImplItem::Fn(method) = item {
                        Some(method.sig.ident.to_string())
                    } else {
                        None
                    }
                })
                .collect(),
        );
    }
    let TypeKind::Object { fields } = &parsed
        .spec
        .types
        .iter()
        .find(|ty| ty.name == "Update")
        .unwrap()
        .kind
    else {
        panic!("expected Update")
    };
    let expected_payloads: BTreeSet<_> = fields
        .iter()
        .filter_map(|field| {
            if let TypeExpr::Named(name) = &field.ty {
                Some(name.clone())
            } else {
                None
            }
        })
        .chain(["User", "Chat", "BotFullInfo"].map(str::to_owned))
        .collect();
    assert_eq!(
        actual.keys().cloned().collect::<BTreeSet<_>>(),
        expected_payloads
    );
    for (name, methods) in actual {
        let TypeKind::Object { fields } = &parsed
            .spec
            .types
            .iter()
            .find(|ty| ty.name == name)
            .unwrap()
            .kind
        else {
            panic!("expected object")
        };
        let mut expected: BTreeSet<_> = fields
            .iter()
            .map(|field| {
                xtask::codegen::mapping::field_ident(&field.name)
                    .unwrap()
                    .to_string()
            })
            .collect();
        if name == "User" {
            let info = parsed
                .spec
                .types
                .iter()
                .find(|ty| ty.name == "BotFullInfo")
                .unwrap();
            let TypeKind::Object { fields } = &info.kind else {
                panic!("expected bot information")
            };
            expected.extend(fields.iter().map(|field| field.name.clone()));
        }
        assert_eq!(methods, expected, "{name}");
    }
    assert!(source.contains("impl Into<paperplane_types::User>"));
    assert!(source.contains("impl IntoIterator<Item = impl Into<paperplane_types::User>>"));
    assert!(source.contains("impl Into<Box<paperplane_types::Message>>"));
}

#[test]
fn a_new_update_kind_and_new_fields_need_no_handwritten_registry() {
    let mut parsed = xtask::spec::snapshot::load(root()).unwrap();
    let mut event = parsed
        .spec
        .types
        .iter()
        .find(|ty| ty.name == "MessageGenerationStopped")
        .unwrap()
        .clone();
    event.name = "PaperplaneFutureSignal".into();
    let TypeKind::Object { fields } = &mut event.kind else {
        panic!("expected object")
    };
    fields.push(Field {
        name: "reason".into(),
        ty: TypeExpr::String,
        required: false,
        description: String::new(),
        constraints: Vec::new(),
    });
    parsed.spec.types.push(event);
    let TypeKind::Object { fields } = &mut parsed
        .spec
        .types
        .iter_mut()
        .find(|ty| ty.name == "Update")
        .unwrap()
        .kind
    else {
        panic!("expected Update")
    };
    fields.push(Field {
        name: "paperplane_future_signal".into(),
        ty: TypeExpr::Named("PaperplaneFutureSignal".into()),
        required: false,
        description: String::new(),
        constraints: Vec::new(),
    });
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    assert!(functions(&files[Path::new("fake.rs")]).contains("paperplane_future_signal"));
    assert!(files[Path::new("fake.rs")].contains("pub fn reason("));
    assert!(files[Path::new("checks.rs")].contains("constructs_paperplane_future_signal"));
}

#[test]
fn invalid_update_layout_and_builder_name_collisions_are_errors() {
    for reserved in [None, Some("build"), Some("boxed"), Some("update")] {
        let mut parsed = xtask::spec::snapshot::load(root()).unwrap();
        let (name, field) =
            reserved.map_or(("Update", "message"), |reserved| ("Message", reserved));
        let TypeKind::Object { fields } = &mut parsed
            .spec
            .types
            .iter_mut()
            .find(|ty| ty.name == name)
            .unwrap()
            .kind
        else {
            panic!("expected object")
        };
        if reserved.is_some() {
            fields.push(Field {
                name: field.into(),
                ty: TypeExpr::String,
                required: false,
                description: String::new(),
                constraints: Vec::new(),
            });
        } else {
            fields
                .iter_mut()
                .find(|field| field.name == "message")
                .unwrap()
                .required = true;
        }
        assert!(
            generate(&parsed.spec, &parsed.overrides)
                .unwrap_err()
                .to_string()
                .contains(field)
        );
    }
}
