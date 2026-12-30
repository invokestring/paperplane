use std::path::Path;

use quote::quote;

use super::generate::{FixtureError, fields};
use crate::codegen::mapping::field_ident;
use crate::codegen::render::format_file;
use crate::spec::ir::{Spec, TypeExpr};

pub(super) fn registry(spec: &Spec) -> Result<String, FixtureError> {
    let mut tests = Vec::new();
    for field in fields(spec, "Update")?
        .iter()
        .filter(|field| field.name != "update_id")
    {
        let TypeExpr::Named(name) = &field.ty else {
            return Err(FixtureError::Definition {
                location: field.name.clone(),
                message: "factory event must be named".into(),
            });
        };
        let method = field_ident(&field.name)?;
        let ty = field_ident(name)?;
        let test = field_ident(&format!("dispatches_{}", field.name))?;
        let key = &field.name;
        tests.push(quote! {
            #[tokio::test]
            async fn #test() {
                let router = Router::new().#method(any(), |event: Ctx<paperplane_types::#ty>, update: Update, calls: Data<Arc<AtomicUsize>>| async move {
                    assert_eq!(update.update_id, 37);
                    assert_eq!(serde_json::to_value(&*event).unwrap(), serde_json::to_value(update).unwrap()[#key]);
                    calls.fetch_add(1, Ordering::SeqCst);
                    Ok(()) as HandlerResult
                });
                assert_factory(router, fake::#method().update(37), #key).await;
            }
        });
    }
    Ok(format_file(
        Path::new("check_fakes.rs"),
        quote! { #(#tests)* },
    )?)
}
