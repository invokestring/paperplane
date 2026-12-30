use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::codegen::mapping::{FieldLocation, FieldShape, TypeMapping, field_ident};
use crate::codegen::methods::{MethodError, invalid};
use crate::codegen::unions::variant_name;
use crate::spec::ir::{Spec, TypeExpr, TypeKind};

pub(super) struct BoundValue {
    pub(super) expression: TokenStream,
    pub(super) optional: bool,
}

impl BoundValue {
    pub(super) fn into_option(self) -> TokenStream {
        let expression = self.expression;
        if self.optional {
            expression
        } else {
            quote! { Some(#expression) }
        }
    }
}

pub(super) fn field(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    event: &str,
    path: &str,
) -> Result<BoundValue, MethodError> {
    resolve(
        spec,
        mapping,
        &TypeExpr::Named(event.into()),
        &quote! { self },
        false,
        &path.split('.').collect::<Vec<_>>(),
    )?
    .ok_or_else(|| invalid(event, format!("unknown field path {path}")))
}

fn resolve(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    ty: &TypeExpr,
    base: &TokenStream,
    borrowed: bool,
    path: &[&str],
) -> Result<Option<BoundValue>, MethodError> {
    let Some((head, tail)) = path.split_first() else {
        return Ok(Some(BoundValue {
            expression: owned_value(ty, base, borrowed),
            optional: false,
        }));
    };
    let TypeExpr::Named(parent) = ty else {
        return Ok(None);
    };
    let definition = spec
        .types
        .iter()
        .find(|definition| definition.name == *parent)
        .ok_or_else(|| invalid(parent, "unknown event type"))?;
    match &definition.kind {
        TypeKind::Object { fields } => {
            let Some(field) = fields.iter().find(|field| field.name == *head) else {
                return Ok(None);
            };
            let ident = field_ident(&field.name)?;
            if mapping.field(parent, field, FieldLocation::Object)?.shape == FieldShape::Optional {
                if tail.is_empty() {
                    return Ok(Some(BoundValue {
                        expression: owned_value(&field.ty, &quote! { #base.#ident }, false),
                        optional: true,
                    }));
                }
                let Some(value) = resolve(spec, mapping, &field.ty, &quote! { value }, true, tail)?
                else {
                    return Ok(None);
                };
                let operation = if value.optional {
                    quote! { and_then }
                } else {
                    quote! { map }
                };
                let value = value.expression;
                let selection = if parent == "CallbackQuery" && field.name == "message" {
                    quote! { .filter(|_| #base.inline_message_id.is_none()) }
                } else {
                    TokenStream::new()
                };
                Ok(Some(BoundValue {
                    expression: quote! { #base.#ident.as_ref() #selection .#operation(|value| #value) },
                    optional: true,
                }))
            } else {
                resolve(
                    spec,
                    mapping,
                    &field.ty,
                    &quote! { #base.#ident },
                    false,
                    tail,
                )
            }
        }
        TypeKind::Union {
            variants,
            native_forms,
            ..
        } if native_forms.is_empty() => {
            let parent_ident = format_ident!("{parent}");
            let mut arms = Vec::new();
            for variant in variants {
                if let Some(value) = resolve(
                    spec,
                    mapping,
                    &TypeExpr::Named(variant.clone()),
                    &quote! { value },
                    true,
                    path,
                )? {
                    let variant = format_ident!("{}", variant_name(parent, variant));
                    let value = value.into_option();
                    arms.push(
                        quote! { paperplane_types::#parent_ident::#variant(value) => #value, },
                    );
                }
            }
            let base = if borrowed {
                base.clone()
            } else {
                quote! { &#base }
            };
            Ok((!arms.is_empty()).then(|| BoundValue {
                expression: quote! { match #base { #(#arms)* _ => None, } },
                optional: true,
            }))
        }
        _ => Ok(None),
    }
}

fn owned_value(ty: &TypeExpr, base: &TokenStream, borrowed: bool) -> TokenStream {
    match ty {
        TypeExpr::Integer | TypeExpr::Float | TypeExpr::Boolean | TypeExpr::True if borrowed => {
            quote! { *#base }
        }
        TypeExpr::Integer | TypeExpr::Float | TypeExpr::Boolean | TypeExpr::True => base.clone(),
        _ => quote! { #base.clone() },
    }
}
