use proc_macro2::TokenStream;
use quote::quote;

use super::mapping::{FieldLocation, FieldShape, MappingError, TypeMapping, field_ident};
use super::render::documentation;
use super::types::argument;
use crate::spec::ir::{Constraint, Field, TypeExpr};

#[derive(Debug, Clone, Copy)]
pub(super) struct TextGroup<'a> {
    pub(super) text: &'a Field,
    pub(super) mode: &'a Field,
    pub(super) entities: &'a Field,
}

pub(super) fn group<'a>(fields: &'a [Field], text: &Field) -> Option<TextGroup<'a>> {
    if text.ty != TypeExpr::String
        || text
            .constraints
            .iter()
            .any(|constraint| matches!(constraint, Constraint::Constant(_)))
    {
        return None;
    }
    let text = fields.iter().find(|field| field.name == text.name)?;
    let stem = if text.name == "message_text" {
        "text"
    } else {
        &text.name
    };
    let entities = fields
        .iter()
        .find(|field| field.name == format!("{stem}_entities"))
        .or_else(|| {
            fields
                .iter()
                .find(|field| stem == "text" && field.name == "entities")
        })?;
    let mode = fields
        .iter()
        .find(|field| field.name == format!("{stem}_parse_mode"))
        .or_else(|| fields.iter().find(|field| field.name == "parse_mode"))?;
    if entities.required
        || mode.required
        || mode.ty != TypeExpr::String
        || entities.ty != TypeExpr::Array(Box::new(TypeExpr::Named("MessageEntity".into())))
    {
        return None;
    }
    Some(TextGroup {
        text,
        mode,
        entities,
    })
}

pub(super) fn builder_argument(
    mapping: &TypeMapping<'_>,
    parent: &str,
    fields: &[Field],
    field: &Field,
    input: &TokenStream,
) -> Result<(TokenStream, TokenStream), MappingError> {
    if group(fields, field).is_some() {
        Ok((
            quote! { impl Into<crate::FormattedText> },
            quote! { #input.into() },
        ))
    } else {
        argument(mapping, parent, field, &field.ty, false, input)
    }
}

pub(super) fn constructor_setup(fields: &[Field]) -> Result<TokenStream, MappingError> {
    let mut statements = Vec::new();
    for field in fields.iter().filter(|field| field.required) {
        if let Some(group) = group(fields, field) {
            let text = field_ident(&field.name)?;
            let mode = field_ident(&group.mode.name)?;
            let entities = field_ident(&group.entities.name)?;
            statements.push(quote! { let (#text, #mode, #entities) = #text.into().into_parts(); });
        }
    }
    Ok(quote! { #(#statements)* })
}

pub(super) fn constructor_value(
    mapping: &TypeMapping<'_>,
    parent: &str,
    fields: &[Field],
    field: &Field,
    location: FieldLocation,
) -> Result<Option<TokenStream>, MappingError> {
    for text in fields.iter().filter(|field| field.required) {
        if let Some(group) = group(fields, text)
            && (field.name == group.text.name
                || field.name == group.mode.name
                || field.name == group.entities.name)
        {
            let ident = field_ident(&field.name)?;
            let value = quote! { #ident };
            return Ok(Some(if field.name == group.entities.name {
                entity_value(mapping, parent, field, location, value)?
            } else {
                value
            }));
        }
    }
    Ok(None)
}

impl TextGroup<'_> {
    pub(super) fn setter(
        self,
        mapping: &TypeMapping<'_>,
        parent: &str,
        location: FieldLocation,
    ) -> Result<TokenStream, MappingError> {
        let text = field_ident(&self.text.name)?;
        let mode = field_ident(&self.mode.name)?;
        let entities = field_ident(&self.entities.name)?;
        let text_value = if self.text.required {
            quote! { text }
        } else {
            quote! { Some(text) }
        };
        let entity_value = entity_value(
            mapping,
            parent,
            self.entities,
            location,
            quote! { entities },
        )?;
        let docs = documentation(&self.text.description, parent);
        Ok(quote! {
            #docs
            #[must_use]
            pub fn #text(mut self, value: impl Into<crate::FormattedText>) -> Self {
                let (text, parse_mode, entities) = value.into().into_parts();
                self.#text = #text_value;
                self.#mode = parse_mode;
                self.#entities = #entity_value;
                self
            }
        })
    }
}

fn entity_value(
    mapping: &TypeMapping<'_>,
    parent: &str,
    field: &Field,
    location: FieldLocation,
    value: TokenStream,
) -> Result<TokenStream, MappingError> {
    Ok(
        if mapping.field(parent, field, location)?.shape == FieldShape::Sequence {
            quote! { #value.unwrap_or_default() }
        } else {
            value
        },
    )
}
