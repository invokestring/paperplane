use std::path::Path;

use quote::ToTokens;
use xtask::codegen::methods::generate;
use xtask::overrides::Overrides;
use xtask::spec::ir::{Field, MethodDef, Spec, TypeExpr};

fn spec() -> Spec {
    Spec {
        version: "test".into(),
        release_date: String::new(),
        sections: Vec::new(),
        types: Vec::new(),
        methods: vec![MethodDef {
            name: "sendMessage".into(),
            section: "Available methods".into(),
            description: "Returns True on success.".into(),
            params: vec![
                Field {
                    name: "chat_id".into(),
                    ty: TypeExpr::Integer,
                    required: false,
                    description: String::new(),
                    constraints: Vec::new(),
                },
                Field {
                    name: "text".into(),
                    ty: TypeExpr::String,
                    required: true,
                    description: String::new(),
                    constraints: Vec::new(),
                },
            ],
            returns: Some(TypeExpr::True),
        }],
    }
}

fn function(source: &str, owner: &str, name: &str) -> syn::ImplItemFn {
    for item in syn::parse_file(source).unwrap().items {
        let syn::Item::Impl(item) = item else {
            continue;
        };
        let syn::Type::Path(path) = item.self_ty.as_ref() else {
            continue;
        };
        if path.path.segments.last().unwrap().ident != owner || item.trait_.is_some() {
            continue;
        }
        for item in item.items {
            if let syn::ImplItem::Fn(item) = item
                && item.sig.ident == name
            {
                return item;
            }
        }
    }
    panic!("missing {owner}::{name}");
}

fn names(function: &syn::ImplItemFn) -> Vec<String> {
    function
        .sig
        .inputs
        .iter()
        .filter_map(|argument| {
            let syn::FnArg::Typed(argument) = argument else {
                return None;
            };
            let syn::Pat::Ident(name) = argument.pat.as_ref() else {
                panic!("expected a named parameter")
            };
            Some(name.ident.to_string())
        })
        .collect()
}

#[test]
fn a_positional_bot_parameter_keeps_the_wire_field_optional() {
    let mut spec = spec();
    let overrides = Overrides::from_toml("positional_parameters = [\"sendMessage.chat_id\"]")
        .unwrap()
        .resolve(&mut spec)
        .unwrap();
    assert!(!spec.methods[0].params[0].required);
    let files = generate(&spec, &overrides).unwrap();
    let constructor = function(&files[Path::new("methods.rs")], "SendMessage", "new");
    let shortcut = function(&files[Path::new("bot.rs")], "Bot", "send_message");
    assert_eq!(names(&constructor), ["text"]);
    assert_eq!(names(&shortcut), ["chat_id", "text"]);
    assert!(
        shortcut
            .block
            .to_token_stream()
            .to_string()
            .contains("SendMessage :: new (text) . chat_id (chat_id)")
    );
    let syntax = syn::parse_file(&files[Path::new("methods.rs")]).unwrap();
    let field = syntax
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Struct(item) if item.ident == "SendMessage" => item
                .fields
                .iter()
                .find(|field| field.ident.as_ref().is_some_and(|name| name == "chat_id")),
            _ => None,
        })
        .unwrap();
    assert_eq!(field.ty.to_token_stream().to_string(), "Option < i64 >");
}

#[test]
fn positional_overrides_reject_unknown_parameters_and_object_fields() {
    for name in ["sendMessage.missing", "Message.chat_id"] {
        let source = format!("positional_parameters = [\"{name}\"]");
        let error = Overrides::from_toml(&source)
            .unwrap()
            .resolve(&mut spec())
            .unwrap_err();
        assert!(error.to_string().contains(name));
    }
}
