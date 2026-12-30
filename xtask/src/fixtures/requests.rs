use std::path::Path;

use heck::{ToSnakeCase as _, ToUpperCamelCase as _};
use quote::{format_ident, quote};

use super::generate::FixtureError;
use crate::codegen::binding;
use crate::codegen::mapping::{TypeMapping, field_ident};
use crate::codegen::render::format_file;
use crate::overrides::ResolvedOverrides;
use crate::spec::ir::{Spec, TypeExpr};

pub(super) fn registry(spec: &Spec, overrides: &ResolvedOverrides) -> Result<String, FixtureError> {
    let mapping = TypeMapping::new(spec, overrides)?;
    let mut tests = Vec::new();
    for method in &spec.methods {
        let name = method.name.to_upper_camel_case();
        let payload = format_ident!("{}", binding(&name));
        let shortcut = field_ident(&binding(&name).to_snake_case())?;
        let test = format_ident!("request_{}", method.name.to_snake_case());
        let path = format!("methods/{name}.json");
        let mut arguments = Vec::new();
        let mut setters = Vec::new();
        for field in &method.params {
            let ident = field_ident(&field.name)?;
            let field_value = if matches!(
                field.ty,
                TypeExpr::Integer | TypeExpr::Float | TypeExpr::Boolean | TypeExpr::True
            ) {
                quote! { original.#ident }
            } else {
                quote! { original.#ident.clone() }
            };
            let value = if field.required {
                field_value
            } else {
                quote! { #field_value.unwrap() }
            };
            if mapping.positional(&method.name, field) && field.ty != TypeExpr::True {
                arguments.push(value.clone());
            }
            let setter = if field.name == "payload" {
                format_ident!("set_payload")
            } else {
                ident
            };
            setters.push(quote! { .#setter(#value) });
        }
        tests.push(quote! {
            #[test]
            fn #test() {
                let source = include_str!(#path);
                let original = round_trip::<paperplane_client::#payload>(source);
                let (bot, journal) = bot();
                let request = bot.#shortcut(#(#arguments),*) #(#setters)*;
                assert_eq!(request.payload(), &original);
                preserves_keys(request.payload(), source);
                assert_eq!(
                    serde_json::to_value(request.into_payload()).unwrap(),
                    serde_json::from_str::<serde_json::Value>(source).unwrap()
                );
                assert!(journal.lock().unwrap().is_empty());
            }
        });
    }
    Ok(format_file(
        Path::new("check_requests.rs"),
        quote! { #(#tests)* },
    )?)
}
