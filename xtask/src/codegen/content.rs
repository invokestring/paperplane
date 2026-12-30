use std::collections::BTreeSet;

use heck::ToUpperCamelCase;
use proc_macro2::TokenStream;
use quote::quote;

use super::mapping::{FieldLocation, FieldShape, MappingError, TypeMapping, field_ident};
use super::render::{RustItem, documentation};
use crate::overrides::ResolvedOverrides;
use crate::spec::ir::{Field, Spec, TypeExpr, TypeKind};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ContentError {
    #[error("cannot map message content: {0}")]
    Mapping(#[from] MappingError),
    #[error("invalid message content: {0}")]
    Layout(String),
}

pub fn message_content(
    spec: &Spec,
    overrides: &ResolvedOverrides,
) -> Result<Vec<RustItem>, ContentError> {
    let mapping = TypeMapping::new(spec, overrides)?;
    let definition = spec
        .types
        .iter()
        .find(|definition| definition.name == "Message")
        .ok_or_else(|| ContentError::Layout("missing Message".into()))?;
    let TypeKind::Object { fields } = &definition.kind else {
        return Err(ContentError::Layout("Message must be an object".into()));
    };
    if overrides.message_content.is_empty() {
        return Err(ContentError::Layout(
            "message_content must not be empty".into(),
        ));
    }
    let mut declarations = Vec::new();
    let mut selectors = Vec::new();
    let mut kinds = Vec::new();
    let mut seen = BTreeSet::from(["Unknown".to_owned()]);
    for name in &overrides.message_content {
        let field = fields
            .iter()
            .find(|field| field.name == *name)
            .ok_or_else(|| ContentError::Layout(format!("Message.{name} does not exist")))?;
        if field.required {
            return Err(ContentError::Layout(format!(
                "Message.{name} must be optional content"
            )));
        }
        let variant = name.to_upper_camel_case();
        if !seen.insert(variant.clone()) {
            return Err(ContentError::Layout(format!("duplicate variant {variant}")));
        }
        let variant = identifier(&variant)?;
        let (payload, select) = selector(&mapping, field, &variant)?;
        let docs = documentation(&field.description, "Message");
        declarations.push(quote! { #docs #variant #payload, });
        selectors.push(quote! { (crate::ContentType::#variant, #select) });
        kinds.push(quote! { #variant, });
    }
    let equality = if mapping.graph().contains_float("Message") {
        TokenStream::new()
    } else {
        quote! { Eq, Hash, }
    };
    let body = content_view(&declarations, &selectors, &equality);
    Ok(vec![
        RustItem {
            name: "MessageContent".into(),
            anchor: definition.name.clone(),
            section: definition.section.clone(),
            description: definition.description.clone(),
            body,
        },
        RustItem {
            name: "ContentType".into(),
            anchor: definition.name.clone(),
            section: definition.section.clone(),
            description: definition.description.clone(),
            body: quote! {
                #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
                #[non_exhaustive]
                pub enum ContentType {
                    #(#kinds)*
                    Unknown,
                }
            },
        },
    ])
}

const CONTENT_DESCRIPTION: &str = "Borrowed view of the first content field the message carries, or _Unknown_ for content this \
     Bot API version does not describe.";
const CONTENT_TYPE_DESCRIPTION: &str = "Kind of the first content field the message carries, or _Unknown_ for content this Bot API \
     version does not describe.";

fn content_view(
    declarations: &[TokenStream],
    selectors: &[TokenStream],
    equality: &TokenStream,
) -> TokenStream {
    let content_docs = documentation(CONTENT_DESCRIPTION, "Message");
    let content_type_docs = documentation(CONTENT_TYPE_DESCRIPTION, "Message");
    quote! {
        #[derive(Debug, Clone, Copy, PartialEq, #equality)]
        #[non_exhaustive]
        pub enum MessageContent<'a> {
            #(#declarations)*
            Unknown(&'a crate::Message),
        }
        type MessageContentSelector = for<'a> fn(&'a crate::Message) -> Option<crate::MessageContent<'a>>;

        impl crate::Message {
            const CONTENT_SELECTORS: &'static [(crate::ContentType, MessageContentSelector)] = &[#(#selectors),*];

            #content_docs
            #[must_use]
            pub fn content(&self) -> crate::MessageContent<'_> {
                Self::CONTENT_SELECTORS.iter().find_map(|(_, select)| select(self))
                    .unwrap_or(crate::MessageContent::Unknown(self))
            }

            #content_type_docs
            #[must_use]
            pub fn content_type(&self) -> crate::ContentType {
                Self::CONTENT_SELECTORS.iter()
                    .find_map(|(kind, select)| select(self).map(|_| *kind))
                    .unwrap_or(crate::ContentType::Unknown)
            }
        }
    }
}

fn selector(
    mapping: &TypeMapping<'_>,
    field: &Field,
    variant: &syn::Ident,
) -> Result<(TokenStream, TokenStream), ContentError> {
    let ident = field_ident(&field.name)?;
    let mapped = mapping.field("Message", field, FieldLocation::Object)?;
    match (&field.ty, mapped.shape) {
        (TypeExpr::True, FieldShape::Flag) => Ok((
            TokenStream::new(),
            quote! { |message| message.#ident.then_some(crate::MessageContent::#variant) },
        )),
        (TypeExpr::Array(item), FieldShape::Sequence) => {
            let ty = mapping.value_type("Message", field, item, true)?;
            Ok((
                quote! { (&'a [#ty]) },
                quote! {
                    |message| (!message.#ident.is_empty())
                        .then_some(crate::MessageContent::#variant(&message.#ident))
                },
            ))
        }
        (TypeExpr::String, FieldShape::Optional) => Ok((
            quote! { (&'a str) },
            quote! {
                |message| message.#ident.as_ref()
                    .map(|value| crate::MessageContent::#variant(value.as_ref()))
            },
        )),
        (TypeExpr::Named(name), FieldShape::Optional) => {
            let ty = identifier(name)?;
            let borrow = if mapping.graph().recursive_edge("Message", name) {
                quote! { as_deref }
            } else {
                quote! { as_ref }
            };
            Ok((
                quote! { (&'a crate::#ty) },
                quote! { |message| message.#ident.#borrow().map(crate::MessageContent::#variant) },
            ))
        }
        (_, FieldShape::Optional) => {
            let ty = mapped.value_ty;
            Ok((
                quote! { (&'a #ty) },
                quote! { |message| message.#ident.as_ref().map(crate::MessageContent::#variant) },
            ))
        }
        _ => Err(ContentError::Layout(format!(
            "Message.{} has unsupported presence {:?}",
            field.name, mapped.shape,
        ))),
    }
}

fn identifier(name: &str) -> Result<syn::Ident, MappingError> {
    syn::parse_str(name).map_err(|source| MappingError::Identifier {
        name: name.into(),
        source,
    })
}
