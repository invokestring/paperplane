use std::path::Path;

use heck::ToUpperCamelCase as _;
use proc_macro2::TokenStream;
use quote::quote;

use super::generate::{CaseKind, FixtureCase, FixtureError};
use crate::codegen::mapping::field_ident;
use crate::codegen::render::format_file;
use crate::spec::ir::{Field, Spec, TypeExpr, TypeKind};

pub(super) fn registry(spec: &Spec, cases: &[FixtureCase]) -> Result<String, FixtureError> {
    let update = fields(spec, "Update")?;
    let message = fields(spec, "Message")?;
    let mut tests = Vec::new();
    for case in cases {
        let (test, assertion) = match &case.kind {
            CaseKind::Update { variant } => {
                let field = update
                    .iter()
                    .find(|field| field.name.to_upper_camel_case() == *variant)
                    .ok_or_else(|| invalid(variant, "missing update field"))?;
                let TypeExpr::Named(name) = &field.ty else {
                    return Err(invalid(&field.name, "update event must be a named type"));
                };
                let ty = field_ident(name)?;
                let key = &field.name;
                (
                    format!("extract_update_{key}"),
                    quote! { assert_event::<paperplane_types::#ty>(source, #key).await; },
                )
            }
            CaseKind::MessageContent { field, .. } => {
                let definition = message
                    .iter()
                    .find(|candidate| candidate.name == *field)
                    .ok_or_else(|| invalid(field, "missing message field"))?;
                let assertion = if field == "text" {
                    quote! { assert_text(source).await; }
                } else if definition.ty == TypeExpr::Named("User".into()) {
                    continue;
                } else if let Some(ty) = content_type(&definition.ty)? {
                    quote! { assert_content::<#ty>(source, #field).await; }
                } else {
                    continue;
                };
                (format!("extract_content_{field}"), assertion)
            }
            _ => continue,
        };
        let test = field_ident(&test)?;
        let path = format!("../{}", case.path.to_string_lossy().replace('\\', "/"));
        tests.push(quote! {
            #[tokio::test]
            async fn #test() {
                let source = include_str!(#path);
                #assertion
            }
        });
    }
    Ok(format_file(
        Path::new("check_extractors.rs"),
        quote! { #(#tests)* },
    )?)
}

fn content_type(ty: &TypeExpr) -> Result<Option<TokenStream>, FixtureError> {
    Ok(match ty {
        TypeExpr::Named(name) => {
            let name = field_ident(name)?;
            Some(quote! { paperplane_types::#name })
        }
        TypeExpr::Array(item) => content_type(item)?.map(|ty| quote! { Vec<#ty> }),
        _ => None,
    })
}

fn fields<'a>(spec: &'a Spec, name: &str) -> Result<&'a [Field], FixtureError> {
    spec.types
        .iter()
        .find(|definition| definition.name == name)
        .and_then(|definition| match &definition.kind {
            TypeKind::Object { fields } => Some(fields.as_slice()),
            _ => None,
        })
        .ok_or_else(|| invalid(name, "missing object definition"))
}

fn invalid(location: &str, message: &str) -> FixtureError {
    FixtureError::Definition {
        location: location.into(),
        message: message.into(),
    }
}
