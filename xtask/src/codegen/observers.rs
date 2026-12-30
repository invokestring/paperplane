use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use heck::ToUpperCamelCase as _;
use quote::quote;

use super::mapping::{MappingError, TypeMapping, field_ident};
use super::render::{RenderError, documentation, format_file};
use super::updates::{UpdateError, update_fields};
use crate::overrides::ResolvedOverrides;
use crate::spec::ir::{Spec, TypeExpr};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ObserverError {
    #[error("cannot map observer types: {0}")]
    Mapping(#[from] MappingError),
    #[error("cannot resolve observer updates: {0}")]
    Update(#[from] UpdateError),
    #[error("missing Update definition")]
    MissingUpdate,
    #[error("cannot render observers: {0}")]
    Render(#[from] RenderError),
}

pub fn generate(
    spec: &Spec,
    overrides: &ResolvedOverrides,
) -> Result<BTreeMap<PathBuf, String>, ObserverError> {
    TypeMapping::new(spec, overrides)?;
    let definition = spec
        .types
        .iter()
        .find(|definition| definition.name == "Update")
        .ok_or(ObserverError::MissingUpdate)?;
    let fields = update_fields(definition)?;
    let mut methods = Vec::new();
    let mut kinds = Vec::new();
    for field in fields.iter().filter(|field| field.name != "update_id") {
        let TypeExpr::Named(name) = &field.ty else {
            return Err(
                UpdateError::Layout(format!("{} must be a named event", field.name)).into(),
            );
        };
        let key = &field.name;
        let method = field_ident(key)?;
        let variant = field_ident(&key.to_upper_camel_case())?;
        let ty = field_ident(name)?;
        let docs = documentation(&field.description, "Update");
        methods.push(quote! {
            #docs
            #[must_use]
            pub fn #method<F, H, Args>(self, filter: F, handler: H) -> Self
            where
                F: crate::Filter<paperplane_types::#ty> + 'static,
                H: crate::Handler<Args>,
                Args: 'static,
            {
                self.register(#key, |context| match &context.update().kind {
                    paperplane_types::UpdateKind::#variant(event) => Some(event.as_ref()),
                    _ => None,
                }, filter, handler)
            }
        });
        kinds.push(quote! { paperplane_types::UpdateKind::#variant(_) => Some(#key), });
    }
    let source = format_file(
        Path::new("observers.rs"),
        quote! {
            impl crate::Router { #(#methods)* }

            pub(crate) fn event_kind(context: &crate::Context) -> Option<&'static str> {
                match &context.update().kind {
                    #(#kinds)*
                    _ => None,
                }
            }
        },
    )?;
    Ok(BTreeMap::from([(PathBuf::from("observers.rs"), source)]))
}
