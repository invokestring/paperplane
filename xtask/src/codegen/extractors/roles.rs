use std::collections::BTreeMap;

use proc_macro2::TokenStream;
use quote::quote;

use super::{ExtractorError, borrow_field, fields, invalid};
use crate::codegen::mapping::{TypeMapping, field_ident};
use crate::codegen::unions::variant_name;
use crate::spec::ir::{Field, Spec, TypeExpr, TypeKind};

pub(super) fn generate(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    events: &BTreeMap<String, Vec<syn::Ident>>,
) -> Result<TokenStream, ExtractorError> {
    let mut users = Vec::new();
    let mut chats = Vec::new();
    let mut boost_helper = false;
    let mut message_helper = false;
    for (parent, variants) in events {
        if let Some((value, boost)) = user(spec, mapping, parent)? {
            users.push(quote! { #(paperplane_types::UpdateKind::#variants(event))|* => #value, });
            boost_helper |= boost;
        }
        if let Some((value, message)) = chat(spec, mapping, parent)? {
            chats.push(quote! { #(paperplane_types::UpdateKind::#variants(event))|* => #value, });
            message_helper |= message;
        }
    }
    let users = role("User", "sender", &users)?;
    let chats = role("Chat", "chat", &chats)?;
    let boost = if boost_helper {
        union_role(
            spec,
            mapping,
            "ChatBoostSource",
            "User",
            "user",
            "boost_source_user",
        )?
    } else {
        TokenStream::new()
    };
    let message = if message_helper {
        union_role(
            spec,
            mapping,
            "MaybeInaccessibleMessage",
            "Chat",
            "chat",
            "message_chat",
        )?
    } else {
        TokenStream::new()
    };
    Ok(quote! { #boost #message #users #chats })
}

fn role(name: &str, field: &str, arms: &[TokenStream]) -> Result<TokenStream, ExtractorError> {
    let function = field_ident(&format!("{}_event", name.to_lowercase()))?;
    let name = field_ident(name)?;
    Ok(quote! {
        pub(crate) fn #function(context: &crate::Context) -> Option<&paperplane_types::#name> {
            match &context.update().kind {
                #(#arms)*
                _ => None,
            }
        }

        impl crate::FromContext for paperplane_types::#name {
            fn from_context(context: &crate::Context) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
                std::future::poll_fn(move |_| {
                    std::task::Poll::Ready(#function(context).cloned().ok_or(crate::Rejection::MissingField { field: #field }))
                })
            }
        }
    })
}

fn user(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    parent: &str,
) -> Result<Option<(TokenStream, bool)>, ExtractorError> {
    if parent == "User" {
        return Ok(Some((quote! { Some(event.as_ref()) }, false)));
    }
    let Some(fields) = fields(spec, parent) else {
        return Ok(None);
    };
    if let Some(field) =
        named_field(fields, "from", "User").or_else(|| named_field(fields, "user", "User"))
    {
        return Ok(Some((
            borrow_field(mapping, parent, field, &quote! { event })?,
            false,
        )));
    }
    if let Some(field) = named_field(fields, "source", "ChatBoostSource") {
        let value = borrow_field(mapping, parent, field, &quote! { event })?;
        let value = if field.required {
            quote! { boost_source_user(&event.source) }
        } else {
            quote! { #value.and_then(boost_source_user) }
        };
        return Ok(Some((value, true)));
    }
    if let Some(boost) = named_field(fields, "boost", "ChatBoost") {
        let source = super::fields(spec, "ChatBoost")
            .and_then(|fields| named_field(fields, "source", "ChatBoostSource"))
            .ok_or_else(|| invalid("ChatBoost.source", "missing boost source"))?;
        let value = if source.required && boost.required {
            quote! { boost_source_user(&event.boost.source) }
        } else {
            let boost = borrow_field(mapping, parent, boost, &quote! { event })?;
            if source.required {
                quote! { #boost.and_then(|boost| boost_source_user(&boost.source)) }
            } else {
                let source = borrow_field(mapping, "ChatBoost", source, &quote! { boost })?;
                quote! { #boost.and_then(|boost| #source).and_then(boost_source_user) }
            }
        };
        return Ok(Some((value, true)));
    }
    Ok(None)
}

fn chat(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    parent: &str,
) -> Result<Option<(TokenStream, bool)>, ExtractorError> {
    if parent == "Chat" {
        return Ok(Some((quote! { Some(event.as_ref()) }, false)));
    }
    let Some(fields) = fields(spec, parent) else {
        return Ok(None);
    };
    if let Some(field) = named_field(fields, "chat", "Chat") {
        return Ok(Some((
            borrow_field(mapping, parent, field, &quote! { event })?,
            false,
        )));
    }
    if let Some(field) = named_field(fields, "message", "MaybeInaccessibleMessage") {
        let value = borrow_field(mapping, parent, field, &quote! { event })?;
        return Ok(Some((quote! { #value.and_then(message_chat) }, true)));
    }
    Ok(None)
}

fn union_role(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    parent: &str,
    target: &str,
    field: &str,
    function: &str,
) -> Result<TokenStream, ExtractorError> {
    let variants = spec
        .types
        .iter()
        .find_map(|definition| {
            if definition.name == parent
                && let TypeKind::Union { variants, .. } = &definition.kind
            {
                Some(variants)
            } else {
                None
            }
        })
        .ok_or_else(|| invalid(parent, "missing role source union"))?;
    let mut arms = Vec::new();
    let parent_ident = field_ident(parent)?;
    for source in variants {
        let Some(field) =
            fields(spec, source).and_then(|fields| named_field(fields, field, target))
        else {
            continue;
        };
        let variant = field_ident(variant_name(parent, source))?;
        let value = borrow_field(mapping, source, field, &quote! { value })?;
        arms.push(quote! { paperplane_types::#parent_ident::#variant(value) => #value, });
    }
    let target = field_ident(target)?;
    let function = field_ident(function)?;
    Ok(quote! {
        fn #function(value: &paperplane_types::#parent_ident) -> Option<&paperplane_types::#target> {
            match value {
                #(#arms)*
                _ => None,
            }
        }
    })
}

fn named_field<'a>(fields: &'a [Field], name: &str, target: &str) -> Option<&'a Field> {
    fields
        .iter()
        .find(|field| field.name == name && field.ty == TypeExpr::Named(target.into()))
}
