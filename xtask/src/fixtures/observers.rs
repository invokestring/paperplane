use std::path::Path;

use heck::ToUpperCamelCase as _;
use quote::quote;

use super::generate::{CaseKind, FixtureCase, FixtureError, fields};
use crate::codegen::mapping::field_ident;
use crate::codegen::render::format_file;
use crate::spec::ir::{Spec, TypeExpr};

pub(super) fn registry(spec: &Spec, cases: &[FixtureCase]) -> Result<String, FixtureError> {
    let mut tests = Vec::new();
    for field in fields(spec, "Update")?
        .iter()
        .filter(|field| field.name != "update_id")
    {
        let TypeExpr::Named(name) = &field.ty else {
            return Err(FixtureError::Definition {
                location: field.name.clone(),
                message: "observer event must be named".into(),
            });
        };
        let variant = field.name.to_upper_camel_case();
        let case = cases
            .iter()
            .find(
                |case| matches!(&case.kind, CaseKind::Update { variant: name } if *name == variant),
            )
            .ok_or_else(|| FixtureError::Definition {
                location: field.name.clone(),
                message: "missing observer fixture".into(),
            })?;
        let key = &field.name;
        let method = field_ident(key)?;
        let ty = field_ident(name)?;
        let test = field_ident(&format!("observe_{key}"))?;
        let path = format!("../{}", case.path.to_string_lossy().replace('\\', "/"));
        tests.push(quote! {
            #[tokio::test]
            async fn #test() {
                let source = include_str!(#path);
                let router = Router::new().#method(|_: &paperplane_types::#ty| true, mark);
                assert_observer(router, source, #key).await;
            }
        });
    }
    Ok(format_file(
        Path::new("check_observers.rs"),
        quote! { #(#tests)* },
    )?)
}
