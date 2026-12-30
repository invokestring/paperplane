use std::collections::BTreeSet;
use std::path::Path;

use heck::ToUpperCamelCase as _;
use xtask::codegen::methods::generate;

#[test]
fn only_callback_answer_exposes_confirmation_metadata() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let syntax = syn::parse_file(&files[Path::new("methods.rs")]).unwrap();
    for hook in ["callback_answer_id", "confirms_callback_answer"] {
        let methods: Vec<_> = syntax.items.iter().filter_map(|item| match item {
            syn::Item::Impl(item) if item.trait_.is_some() && item.items.iter().any(|item| matches!(item, syn::ImplItem::Fn(item) if item.sig.ident == hook)) => {
                let syn::Type::Path(path) = item.self_ty.as_ref() else { panic!("payload must be named") };
                Some(path.path.segments.last().unwrap().ident.to_string())
            }
            _ => None,
        }).collect();
        assert_eq!(methods, ["AnswerCallbackQuery"], "{hook}");
    }
}

#[test]
fn only_get_updates_exposes_a_generated_server_timeout_hint() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let syntax = syn::parse_file(&files[Path::new("methods.rs")]).unwrap();
    let hinted: Vec<_> = syntax.items.iter().filter_map(|item| match item {
        syn::Item::Impl(item) if item.trait_.is_some() && item.items.iter().any(|item| matches!(item, syn::ImplItem::Fn(item) if item.sig.ident == "timeout_hint")) => {
            let syn::Type::Path(path) = item.self_ty.as_ref() else { panic!("payload must be a named type") };
            Some(path.path.segments.last().unwrap().ident.to_string())
        }
        _ => None,
    }).collect();
    assert_eq!(hinted, ["GetUpdates"]);
}

#[test]
fn only_generated_get_methods_opt_into_network_retries() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let syntax = syn::parse_file(&files[Path::new("methods.rs")]).unwrap();
    for method in &parsed.spec.methods {
        let name = method.name.to_upper_camel_case();
        let implementation = syntax.items.iter().find_map(|item| match item {
            syn::Item::Impl(item) if item.trait_.as_ref().is_some_and(|(path, _)| path.segments.last().unwrap().ident == "Method") && matches!(item.self_ty.as_ref(), syn::Type::Path(path) if path.path.is_ident(&name)) => Some(item),
            _ => None,
        }).unwrap();
        let idempotent = implementation.items.iter().find_map(|item| match item {
            syn::ImplItem::Const(item) if item.ident == "IDEMPOTENT" => Some(&item.expr),
            _ => None,
        });
        if method.name.starts_with("get") {
            assert!(
                matches!(idempotent, Some(syn::Expr::Lit(value)) if matches!(value.lit, syn::Lit::Bool(syn::LitBool { value: true, .. }))),
                "{}",
                method.name
            );
        } else {
            assert!(idempotent.is_none(), "{}", method.name);
        }
    }
}

#[test]
fn generates_a_public_payload_and_method_implementation_for_every_specification_method() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let syntax = syn::parse_file(&files[Path::new("methods.rs")]).unwrap();
    let payloads: BTreeSet<_> = syntax
        .items
        .iter()
        .filter_map(|item| {
            if let syn::Item::Struct(item) = item {
                assert!(matches!(item.vis, syn::Visibility::Public(_)));
                assert!(
                    item.attrs
                        .iter()
                        .any(|attribute| attribute.path().is_ident("non_exhaustive"))
                );
                Some(item.ident.to_string())
            } else {
                None
            }
        })
        .collect();
    let expected: BTreeSet<_> = parsed
        .spec
        .methods
        .iter()
        .map(|method| method.name.to_upper_camel_case())
        .chain(["GetMeFull".to_owned()])
        .collect();
    assert_eq!(payloads, expected);
    let implementations = syntax.items.iter().filter(|item| matches!(item,
        syn::Item::Impl(item) if item.trait_.as_ref().is_some_and(|(path, _)| path.is_ident("Method") || path.segments.last().unwrap().ident == "Method")
    )).count();
    assert_eq!(implementations, expected.len());
}

#[test]
fn missing_method_results_are_errors_instead_of_fake_unit_responses() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut parsed = xtask::spec::snapshot::load(root).unwrap();
    let name = parsed.spec.methods[0].name.clone();
    parsed.spec.methods[0].returns = None;
    let error = generate(&parsed.spec, &parsed.overrides)
        .unwrap_err()
        .to_string();
    assert!(error.contains(&name), "{error}");
    assert!(error.contains("result"), "{error}");
}

#[test]
fn constructors_keep_all_required_arguments_in_order_and_every_setter_accepts_conversion() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let syntax = syn::parse_file(&files[Path::new("methods.rs")]).unwrap();
    for method in &parsed.spec.methods {
        let name = method.name.to_upper_camel_case();
        let functions: Vec<_> = syntax.items.iter().filter_map(|item| match item {
            syn::Item::Impl(item) if item.trait_.is_none() && matches!(item.self_ty.as_ref(), syn::Type::Path(path) if path.path.is_ident(&name)) => Some(item),
            _ => None,
        }).flat_map(|item| item.items.iter()).filter_map(|item| {
            if let syn::ImplItem::Fn(function) = item { Some(function) } else { None }
        }).collect();
        let constructor = functions
            .iter()
            .find(|function| function.sig.ident == "new")
            .unwrap();
        let arguments: Vec<_> = constructor
            .sig
            .inputs
            .iter()
            .map(|argument| {
                let syn::FnArg::Typed(argument) = argument else {
                    panic!("constructor must not have a receiver")
                };
                let syn::Pat::Ident(pattern) = argument.pat.as_ref() else {
                    panic!("constructor argument must be named")
                };
                pattern
                    .ident
                    .to_string()
                    .trim_start_matches("r#")
                    .to_owned()
            })
            .collect();
        let expected: Vec<_> = method
            .params
            .iter()
            .filter(|field| field.required)
            .map(|field| {
                if field.name == "type" {
                    "kind".to_owned()
                } else {
                    field.name.clone()
                }
            })
            .collect();
        assert_eq!(arguments, expected, "{}", method.name);
        for field in &method.params {
            let name = if field.name == "type" {
                "kind"
            } else {
                &field.name
            };
            let setter = functions
                .iter()
                .find(|function| function.sig.ident.to_string().trim_start_matches("r#") == name)
                .unwrap();
            assert!(matches!(setter.vis, syn::Visibility::Public(_)));
            assert!(
                setter
                    .attrs
                    .iter()
                    .any(|attribute| attribute.path().is_ident("must_use"))
            );
            let syn::FnArg::Typed(argument) = &setter.sig.inputs[1] else {
                panic!("setter must accept a value")
            };
            let syn::Type::ImplTrait(argument) = argument.ty.as_ref() else {
                panic!("setter must accept a conversion")
            };
            let expected = if matches!(field.ty, xtask::spec::ir::TypeExpr::Array(_)) {
                "IntoIterator"
            } else {
                "Into"
            };
            assert!(argument.bounds.iter().any(|bound| matches!(bound, syn::TypeParamBound::Trait(bound) if bound.path.segments.last().unwrap().ident == expected)), "{}.{}", method.name, field.name);
        }
    }
}

#[test]
fn bot_shortcuts_and_request_setters_cover_every_payload_with_matching_argument_types() {
    use heck::ToSnakeCase as _;
    use quote::ToTokens;

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let parsed = xtask::spec::snapshot::load(root).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let payloads = syn::parse_file(&files[Path::new("methods.rs")]).unwrap();
    let requests = syn::parse_file(&files[Path::new("requests.rs")]).unwrap();
    let bot = syn::parse_file(&files[Path::new("bot.rs")]).unwrap();
    let functions = |syntax: &syn::File, expected: &str| {
        syntax
            .items
            .iter()
            .filter_map(|item| {
                let syn::Item::Impl(item) = item else {
                    return None;
                };
                (item.trait_.is_none() && item.self_ty.to_token_stream().to_string() == expected)
                    .then_some(item)
            })
            .flat_map(|item| &item.items)
            .filter_map(|item| {
                if let syn::ImplItem::Fn(item) = item {
                    Some(item.clone())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    };
    let shortcuts = functions(&bot, "crate :: Bot");
    assert!(shortcuts.iter().any(|item| item.sig.ident == "get_me_full"));
    assert_eq!(shortcuts.len(), parsed.spec.methods.len() + 1);
    for method in &parsed.spec.methods {
        let name = method.name.to_upper_camel_case();
        let payload_functions = functions(&payloads, &name);
        let setters = functions(&requests, &format!("crate :: Request < crate :: {name} >"));
        assert_eq!(setters.len(), method.params.len(), "{}", method.name);
        for setter in setters {
            let mut expected = payload_functions
                .iter()
                .find(|item| {
                    item.sig.ident == setter.sig.ident
                        || (setter.sig.ident == "set_payload" && item.sig.ident == "payload")
                })
                .unwrap()
                .sig
                .clone();
            if expected.ident == "payload" {
                expected.ident = syn::parse_str("set_payload").unwrap();
            }
            assert_eq!(
                setter.sig.to_token_stream().to_string(),
                expected.to_token_stream().to_string()
            );
            assert!(matches!(setter.vis, syn::Visibility::Public(_)));
            assert!(
                setter
                    .attrs
                    .iter()
                    .any(|attribute| attribute.path().is_ident("must_use"))
            );
        }
        let shortcut = shortcuts
            .iter()
            .find(|item| item.sig.ident == method.name.to_snake_case())
            .unwrap();
        let expected_arguments =
            expected_bot_arguments(method, &parsed.overrides, &payload_functions);
        assert_eq!(
            shortcut
                .sig
                .inputs
                .iter()
                .skip(1)
                .map(ToTokens::to_token_stream)
                .map(|item| item.to_string())
                .collect::<Vec<_>>(),
            expected_arguments
        );
        assert_eq!(
            shortcut.sig.output.to_token_stream().to_string(),
            format!("-> crate :: Request < crate :: {name} >")
        );
        assert!(matches!(shortcut.vis, syn::Visibility::Public(_)));
        assert!(
            shortcut
                .attrs
                .iter()
                .any(|attribute| attribute.path().is_ident("must_use"))
        );
    }
}

fn expected_bot_arguments(
    method: &xtask::spec::ir::MethodDef,
    overrides: &xtask::overrides::ResolvedOverrides,
    payload_functions: &[syn::ImplItemFn],
) -> Vec<String> {
    use quote::ToTokens;

    let constructor = payload_functions
        .iter()
        .find(|item| item.sig.ident == "new")
        .unwrap();
    method
        .params
        .iter()
        .filter(|field| {
            field.required
                || overrides
                    .positional_parameters
                    .contains(&format!("{}.{}", method.name, field.name))
        })
        .map(|field| {
            let name = if field.name == "type" {
                "kind"
            } else {
                &field.name
            };
            if field.required {
                constructor
                    .sig
                    .inputs
                    .iter()
                    .find(|argument| {
                        matches!(argument, syn::FnArg::Typed(argument)
                        if argument.pat.to_token_stream().to_string() == name)
                    })
                    .unwrap()
                    .to_token_stream()
                    .to_string()
            } else {
                let setter = payload_functions
                    .iter()
                    .find(|item| item.sig.ident == name)
                    .unwrap();
                let syn::FnArg::Typed(mut argument) = setter.sig.inputs[1].clone() else {
                    panic!("setter must accept a value")
                };
                let syn::Pat::Ident(parameter) = argument.pat.as_mut() else {
                    panic!("setter must accept a named parameter")
                };
                parameter.ident = syn::parse_str(name).unwrap();
                argument.to_token_stream().to_string()
            }
        })
        .collect()
}
