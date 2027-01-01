use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use heck::{ToSnakeCase as _, ToUpperCamelCase as _};
use proc_macro2::TokenStream;
use quote::quote;

use super::mapping::{FieldLocation, FieldShape, MappingError, TypeMapping, field_ident};
use super::render::{RenderError, format_file};
use super::updates::{UpdateError, update_fields};
use crate::overrides::ResolvedOverrides;
use crate::spec::ir::{Field, Spec, TypeExpr, TypeKind};

mod roles;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ExtractorError {
    #[error("cannot map extractor fields: {0}")]
    Mapping(#[from] MappingError),
    #[error("cannot resolve update events: {0}")]
    Update(#[from] UpdateError),
    #[error("{location}: {message}")]
    Definition { location: String, message: String },
    #[error("cannot render extractor code: {0}")]
    Render(#[from] RenderError),
}

struct Extractor {
    ty: TokenStream,
    name: String,
    events: Vec<syn::Ident>,
    contents: Vec<Field>,
}

pub fn generate(
    spec: &Spec,
    overrides: &ResolvedOverrides,
) -> Result<BTreeMap<PathBuf, String>, ExtractorError> {
    let mapping = TypeMapping::new(spec, overrides)?;
    let update = spec
        .types
        .iter()
        .find(|definition| definition.name == "Update")
        .ok_or_else(|| invalid("Update", "missing update definition"))?;
    let update = update_fields(update)?;
    let mut extractors = BTreeMap::new();
    let mut events = BTreeMap::<String, Vec<syn::Ident>>::new();
    for field in update.iter().filter(|field| field.name != "update_id") {
        let TypeExpr::Named(name) = &field.ty else {
            return Err(invalid(&field.name, "event must have a named type"));
        };
        let name_ident = field_ident(name)?;
        let variant = field_ident(&field.name.to_upper_camel_case())?;
        let ty = quote! { paperplane_types::#name_ident };
        extractors
            .entry(ty.to_string())
            .or_insert_with(|| Extractor {
                ty,
                name: name.clone(),
                events: Vec::new(),
                contents: Vec::new(),
            })
            .events
            .push(variant.clone());
        events.entry(name.clone()).or_default().push(variant);
    }
    collect_contents(spec, overrides, &mut extractors)?;
    if !events.contains_key("Message") {
        return Err(invalid("Update", "missing message event"));
    }
    let message = quote! {
        pub(crate) fn message_event(context: &crate::Context) -> Option<&paperplane_types::Message> {
            message_from_update(context.update())
        }
    };
    let implementations = extractors
        .values()
        .filter(|extractor| !["User", "Chat"].contains(&extractor.name.as_str()))
        .map(|extractor| implementation(&mapping, extractor))
        .collect::<Result<Vec<_>, _>>()?;
    let roles = roles::generate(spec, &mapping, &events)?;
    let text = text(spec, &mapping)?;
    Ok(BTreeMap::from([(
        PathBuf::from("extractors.rs"),
        format_file(
            Path::new("extractors.rs"),
            quote! {
                #message
                #(#implementations)*
                #roles
                #text
            },
        )?,
    )]))
}

fn collect_contents(
    spec: &Spec,
    overrides: &ResolvedOverrides,
    extractors: &mut BTreeMap<String, Extractor>,
) -> Result<(), ExtractorError> {
    let message =
        fields(spec, "Message").ok_or_else(|| invalid("Message", "missing message object"))?;
    for name in &overrides.message_content {
        let field = message
            .iter()
            .find(|field| field.name == *name)
            .ok_or_else(|| invalid(name, "missing content field"))?;
        if matches!(&field.ty, TypeExpr::Named(name) if ["User", "Chat", "Message"].contains(&name.as_str()))
        {
            continue;
        }
        let Some(ty) = content_type(&field.ty)? else {
            continue;
        };
        extractors
            .entry(ty.to_string())
            .or_insert_with(|| Extractor {
                name: ty.to_string(),
                ty,
                events: Vec::new(),
                contents: Vec::new(),
            })
            .contents
            .push(field.clone());
    }
    Ok(())
}

fn content_type(ty: &TypeExpr) -> Result<Option<TokenStream>, ExtractorError> {
    Ok(match ty {
        TypeExpr::Named(name) => {
            let name = field_ident(name)?;
            Some(quote! { paperplane_types::#name })
        }
        TypeExpr::Array(item) => content_type(item)?.map(|ty| quote! { Vec<#ty> }),
        _ => None,
    })
}

fn implementation(
    mapping: &TypeMapping<'_>,
    extractor: &Extractor,
) -> Result<TokenStream, ExtractorError> {
    let ty = &extractor.ty;
    let variants = &extractor.events;
    let mut contents = None;
    for field in &extractor.contents {
        let value = if matches!(field.ty, TypeExpr::Array(_)) {
            let ident = field_ident(&field.name)?;
            quote! { (!message.#ident.is_empty()).then_some(&message.#ident) }
        } else {
            borrow_field(mapping, "Message", field, &quote! { message })?
        };
        contents = Some(if let Some(previous) = contents {
            quote! { #previous.or(#value) }
        } else {
            value
        });
    }
    let contents =
        contents.map(|value| quote! { message_event(context).and_then(|message| #value) });
    let select = (!variants.is_empty())
        .then(|| quote::format_ident!("{}_from_update", extractor.name.to_snake_case()));
    let projection = select.as_ref().map(|select| {
        quote! {
            fn #select(update: &paperplane_types::Update) -> Option<&#ty> {
                match &update.kind {
                    #(paperplane_types::UpdateKind::#variants(event))|* => Some(event.as_ref()),
                    _ => None,
                }
            }
        }
    });
    let event = select
        .as_ref()
        .map(|select| quote! { #select(context.update()) });
    let shared = select.map(|select| {
        quote! {
            fn shared_ctx(context: &crate::Context) -> Option<crate::Ctx<Self>> {
                crate::Ctx::project(context, #select)
            }
        }
    });
    let selected = match (event, contents) {
        (Some(event), Some(contents)) => quote! { (#event).or_else(|| #contents) },
        (Some(value), None) | (None, Some(value)) => value,
        (None, None) => return Err(invalid(&extractor.name, "extractor has no source")),
    };
    let missing = if variants.is_empty() {
        let field = extractor
            .contents
            .iter()
            .map(|field| format!("Message.{}", field.name))
            .collect::<Vec<_>>()
            .join(" or ");
        quote! { crate::Rejection::MissingField { field: #field } }
    } else {
        let event = &extractor.name;
        quote! { crate::Rejection::MissingEvent { event: #event } }
    };
    Ok(quote! {
        #projection
        impl crate::FromContext for #ty {
            fn from_context(context: &crate::Context) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
                std::future::poll_fn(move |_| {
                    std::task::Poll::Ready((#selected).cloned().ok_or(#missing))
                })
            }
            #shared
        }
    })
}

fn text(spec: &Spec, mapping: &TypeMapping<'_>) -> Result<TokenStream, ExtractorError> {
    let field = fields(spec, "Message")
        .and_then(|fields| fields.iter().find(|field| field.name == "text"))
        .ok_or_else(|| invalid("Message.text", "missing text field"))?;
    if field.ty != TypeExpr::String {
        return Err(invalid("Message.text", "text must be a string"));
    }
    let value = borrow_field(mapping, "Message", field, &quote! { message })?;
    Ok(quote! {
        impl crate::FromContext for crate::Text {
            fn from_context(context: &crate::Context) -> impl std::future::Future<Output = Result<Self, crate::Rejection>> + Send {
                std::future::poll_fn(move |_| {
                    std::task::Poll::Ready(message_event(context).and_then(|message| #value)
                        .cloned().map(Self).ok_or(crate::Rejection::MissingField { field: "Message.text" }))
                })
            }
        }
    })
}

fn borrow_field(
    mapping: &TypeMapping<'_>,
    parent: &str,
    field: &Field,
    value: &TokenStream,
) -> Result<TokenStream, ExtractorError> {
    let ident = field_ident(&field.name)?;
    let boxed =
        matches!(&field.ty, TypeExpr::Named(name) if mapping.graph().recursive_edge(parent, name));
    let optional =
        mapping.field(parent, field, FieldLocation::Object)?.shape == FieldShape::Optional;
    Ok(match (optional, boxed) {
        (true, true) => quote! { #value.#ident.as_deref() },
        (true, false) => quote! { #value.#ident.as_ref() },
        (false, true) => quote! { Some(#value.#ident.as_ref()) },
        (false, false) => quote! { Some(&#value.#ident) },
    })
}

fn fields<'a>(spec: &'a Spec, name: &str) -> Option<&'a [Field]> {
    spec.types
        .iter()
        .find(|definition| definition.name == name)
        .and_then(|definition| match &definition.kind {
            TypeKind::Object { fields } => Some(fields.as_slice()),
            _ => None,
        })
}

fn invalid(location: &str, message: &str) -> ExtractorError {
    ExtractorError::Definition {
        location: location.into(),
        message: message.into(),
    }
}
