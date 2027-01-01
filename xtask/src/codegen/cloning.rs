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
    let mut children = Vec::new();
    let mut arguments = Vec::new();
    for field in fields {
        let ident = field_ident(&field.name)?;
        let mapped = mapping.field(&definition.name, field, FieldLocation::Object)?;
        let recursive = heap && mapping.graph().recursive_field(&definition.name, &field.ty);
        let source = if heap && !recursive {
            quote! { source }
        } else {
            quote! { self }
        };
        let value = if let Some(target) = boxed_target(spec, mapping, definition, field) {
            let target = field_ident(&target.name)?;
            if mapped.shape == FieldShape::Optional {
                quote! { #source.#ident.as_deref().map(crate::#target::clone_boxed) }
            } else {
                quote! { #source.#ident.clone_boxed() }
            }
        } else if matches!(
            field.ty,
            TypeExpr::Integer | TypeExpr::Float | TypeExpr::Boolean | TypeExpr::True
        ) {
            quote! { #source.#ident }
        } else {
            quote! { std::clone::Clone::clone(&#source.#ident) }
        };
        if recursive {
            let ty = mapped.ty;
            children.push(quote! { #ident: #ty, });
            arguments.push(quote! { #ident: #value, });
            values.push(quote! { #ident: children.#ident, });
        } else {
            values.push(quote! { #ident: #value, });
        }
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
                struct Children { #(#children)* }
                #[inline(never)]
                #[expect(clippy::too_many_lines, reason = "Construct the wide DTO once, after all recursive clones have returned")]
                fn finish(source: &#name, children: Children) -> Box<#name> {
                    Box::new(#name { #(#values)* })
                }
                finish(self, Children { #(#arguments)* })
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
