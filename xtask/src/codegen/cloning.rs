use proc_macro2::TokenStream;
use quote::quote;

use super::deserialize::uses_heap_deserializer;
use super::mapping::{FieldLocation, FieldShape, MappingError, TypeMapping, field_ident};
use crate::spec::ir::{Field, Spec, TypeDef, TypeExpr};

pub(super) fn object_clone(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    definition: &TypeDef,
    fields: &[Field],
) -> Result<TokenStream, MappingError> {
    let heap = uses_heap_deserializer(mapping, definition);
    if !heap
        && !fields
            .iter()
            .any(|field| boxed_target(spec, mapping, definition, field).is_some())
    {
        return Ok(TokenStream::new());
    }
    let name: syn::Ident =
        syn::parse_str(&definition.name).map_err(|source| MappingError::Identifier {
            name: definition.name.clone(),
            source,
        })?;
    let mut values = Vec::new();
    let mut declarations = Vec::new();
    let mut initializers = Vec::new();
    let mut assignments = Vec::new();
    let mut outputs = Vec::new();
    for field in fields {
        let ident = field_ident(&field.name)?;
        let mapped = mapping.field(&definition.name, field, FieldLocation::Object)?;
        let value = if let Some(target) = boxed_target(spec, mapping, definition, field) {
            let target = field_ident(&target.name)?;
            if mapped.shape == FieldShape::Optional {
                quote! { self.#ident.as_deref().map(crate::#target::clone_boxed) }
            } else {
                quote! { self.#ident.clone_boxed() }
            }
        } else if matches!(
            field.ty,
            TypeExpr::Integer | TypeExpr::Float | TypeExpr::Boolean | TypeExpr::True
        ) {
            quote! { self.#ident }
        } else {
            quote! { std::clone::Clone::clone(&self.#ident) }
        };
        let ty = mapped.ty;
        values.push(quote! { #ident: #value, });
        declarations.push(quote! { #ident: std::cell::OnceCell<#ty>, });
        initializers.push(quote! { #ident: std::cell::OnceCell::new(), });
        assignments.push(quote! { Fields::clone_field(&mut fields.#ident, || #value); });
        outputs.push(quote! {
            #ident: self.#ident.take().expect("every cloned field is initialized"),
        });
    }
    if !heap {
        return Ok(quote! {
            impl Clone for #name {
                fn clone(&self) -> Self {
                    Self { #(#values)* }
                }
            }
        });
    }
    Ok(quote! {
        impl Clone for #name {
            fn clone(&self) -> Self { *self.clone_boxed() }
        }
        impl #name {
            #[expect(clippy::too_many_lines, reason = "Heap cloning retains every Bot API field without recursive stack temporaries")]
            pub(crate) fn clone_boxed(&self) -> Box<Self> {
                struct Fields { #(#declarations)* }
                impl Fields {
                    #[inline(never)]
                    #[expect(clippy::too_many_lines, reason = "Wide recursive DTO clone storage is initialized outside the recursive stack frame")]
                    fn new() -> Box<Self> { Box::new(Self { #(#initializers)* }) }
                    #[inline(never)]
                    fn clone_field<T, F: FnOnce() -> T>(slot: &mut std::cell::OnceCell<T>, clone: F) {
                        *slot = std::cell::OnceCell::from(clone());
                    }
                    #[inline(never)]
                    #[expect(clippy::too_many_lines, reason = "Wide DTO clone fields are moved to the result after recursive cloning has returned")]
                    fn finish(mut self: Box<Self>) -> Box<#name> {
                        Box::new(#name { #(#outputs)* })
                    }
                }
                let mut fields = Fields::new();
                #(#assignments)*
                fields.finish()
            }
        }
    })
}

fn boxed_target<'a>(
    spec: &'a Spec,
    mapping: &TypeMapping<'_>,
    definition: &TypeDef,
    field: &Field,
) -> Option<&'a TypeDef> {
    let TypeExpr::Named(target) = &field.ty else {
        return None;
    };
    if !mapping.graph().recursive_edge(&definition.name, target) {
        return None;
    }
    spec.types
        .iter()
        .find(|candidate| candidate.name == *target && uses_heap_deserializer(mapping, candidate))
}
