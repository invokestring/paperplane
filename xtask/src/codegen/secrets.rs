use proc_macro2::TokenStream;
use quote::quote;

use super::mapping::{FieldLocation, FieldShape, MappingError, TypeMapping, field_ident};
use crate::overrides::ResolvedOverrides;
use crate::spec::ir::Field;

const PLACEHOLDER: &str = "<redacted>";

pub(super) fn secret(overrides: &ResolvedOverrides, parent: &str, field: &Field) -> bool {
    overrides
        .secret_fields
        .contains(&format!("{parent}.{}", field.name))
}

pub(super) fn redacting_debug(
    mapping: &TypeMapping<'_>,
    overrides: &ResolvedOverrides,
    name: &syn::Ident,
    parent: &str,
    fields: &[Field],
    location: FieldLocation,
) -> Result<TokenStream, MappingError> {
    if !fields.iter().any(|field| secret(overrides, parent, field)) {
        return Ok(TokenStream::new());
    }
    let mut entries = Vec::new();
    for field in fields {
        let ident = field_ident(&field.name)?;
        let label = ident.to_string();
        let value = if !secret(overrides, parent, field) {
            quote! { &self.#ident }
        } else if mapping.field(parent, field, location)?.shape == FieldShape::Optional {
            quote! { &self.#ident.as_ref().map(|_| #PLACEHOLDER) }
        } else {
            quote! { &#PLACEHOLDER }
        };
        entries.push(quote! { .field(#label, #value) });
    }
    let label = name.to_string();
    Ok(quote! {
        impl std::fmt::Debug for #name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.debug_struct(#label) #(#entries)* .finish()
            }
        }
    })
}
