use std::collections::BTreeSet;

use proc_macro2::TokenStream;
use quote::quote;

use super::cloning;
use super::deserialize::{heap_deserializer, uses_heap_deserializer};
use super::formatted::{self, builder_argument};
use super::mapping::{FieldLocation, FieldShape, MappingError, TypeMapping, field_ident};
use super::render::{RustItem, documentation};
use super::secrets;
use crate::overrides::ResolvedOverrides;
use crate::spec::ir::{Constraint, Field, Spec, TypeDef, TypeExpr, TypeKind};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ObjectError {
    #[error("cannot map object fields: {0}")]
    Mapping(#[from] MappingError),
    #[error("{parent}: duplicate Rust field name {name}")]
    Duplicate { parent: String, name: String },
    #[error("{location}: unsupported constant {value:?} for {ty:?}")]
    Constant {
        location: String,
        value: String,
        ty: TypeExpr,
    },
}

pub fn objects(spec: &Spec, overrides: &ResolvedOverrides) -> Result<Vec<RustItem>, ObjectError> {
    let mapping = TypeMapping::new(spec, overrides)?;
    let mut items = Vec::new();
    for definition in &spec.types {
        if overrides.manual_types.contains(&definition.name) || definition.name == "Update" {
            continue;
        }
        let fields = match &definition.kind {
            TypeKind::Object { fields } => fields.as_slice(),
            TypeKind::Marker => &[],
            TypeKind::Union { .. } => continue,
        };
        let name = identifier(&definition.name)?;
        let heap = uses_heap_deserializer(&mapping, definition);
        let mut seen = BTreeSet::new();
        let mut declarations = Vec::new();
        let mut boolean_fields = 0;
        for field in fields {
            let ident = field_ident(&field.name)?;
            if !seen.insert(ident.to_string()) {
                return Err(ObjectError::Duplicate {
                    parent: definition.name.clone(),
                    name: ident.to_string(),
                });
            }
            let mapped = mapping.field(&definition.name, field, FieldLocation::Object)?;
            let attributes = mapped.serde_attributes(&field.name);
            let deserialize = if !heap
                && let TypeExpr::Named(target) = &field.ty
                && mapped.shape == FieldShape::Optional
                && mapping.graph().recursive_edge(&definition.name, target)
                && mapping.deserializes_boxed(target)
            {
                let function = format!("crate::{target}::deserialize_optional_boxed");
                quote! { #[serde(deserialize_with = #function)] }
            } else {
                TokenStream::new()
            };
            let ty = mapped.ty;
            boolean_fields += usize::from(ty.to_string() == "bool");
            let docs = documentation(&field.description, &definition.name);
            declarations.push(quote! { #docs #attributes #deserialize pub #ident: #ty, });
        }
        let equality = if mapping.graph().contains_float(&definition.name) {
            TokenStream::new()
        } else {
            quote! { Eq, Hash, }
        };
        let boolean_style = if boolean_fields > 3 {
            quote! { #[expect(clippy::struct_excessive_bools, reason = "Bot API fields retain their specified boolean types")] }
        } else {
            TokenStream::new()
        };
        let builders = outgoing_builders(&mapping, definition, fields)?;
        let (derive_deserialize, deserialize) = if heap {
            (
                TokenStream::new(),
                heap_deserializer(&mapping, definition, fields)?,
            )
        } else {
            (quote! { , serde::Deserialize }, TokenStream::new())
        };
        let cloning = cloning::object_clone(spec, &mapping, definition, fields)?;
        let derive_clone = cloning.is_empty().then(|| quote! { Clone, });
        let redacted = secrets::redacting_debug(
            &mapping,
            overrides,
            &name,
            &definition.name,
            fields,
            FieldLocation::Object,
        )?;
        let derive_debug = redacted.is_empty().then(|| quote! { Debug, });
        let text_quotation = super::compatibility::quotation_serde(&definition.name);
        let body = quote! {
            #boolean_style
            #[derive(#derive_debug #derive_clone PartialEq, #equality serde::Serialize #derive_deserialize)]
            #text_quotation
            #[non_exhaustive]
            pub struct #name { #(#declarations)* }
            #deserialize
            #cloning
            #redacted
            #builders
        };
        items.push(RustItem {
            name: definition.name.clone(),
            anchor: definition.name.clone(),
            section: definition.section.clone(),
            description: definition.description.clone(),
            body,
        });
    }
    Ok(items)
}

fn outgoing_builders(
    mapping: &TypeMapping<'_>,
    definition: &TypeDef,
    fields: &[Field],
) -> Result<TokenStream, ObjectError> {
    if !mapping.graph().outgoing(&definition.name) {
        return Ok(TokenStream::new());
    }
    builders(
        mapping,
        definition,
        fields,
        &definition.name,
        FieldLocation::Object,
    )
}

fn identifier(name: &str) -> Result<syn::Ident, MappingError> {
    syn::parse_str(name).map_err(|source| MappingError::Identifier {
        name: name.into(),
        source,
    })
}

pub(super) fn builders(
    mapping: &TypeMapping<'_>,
    definition: &TypeDef,
    fields: &[Field],
    parent: &str,
    location: FieldLocation,
) -> Result<TokenStream, ObjectError> {
    let name = identifier(&definition.name)?;
    let mut parameters = Vec::new();
    let mut initializers = Vec::new();
    let mut setters = Vec::new();
    let setup = formatted::constructor_setup(fields)?;
    for field in fields {
        let ident = field_ident(&field.name)?;
        let mapped = mapping.field(parent, field, location)?;
        let fixed = if field.required {
            constant(&definition.name, field)?
        } else {
            None
        };
        let value = if let Some(value) = &fixed {
            quote! { (#value).into() }
        } else if field.ty == TypeExpr::True && field.required {
            quote! { true }
        } else if let Some(value) =
            formatted::constructor_value(mapping, parent, fields, field, location)?
        {
            if field.required {
                let (parameter, _) =
                    builder_argument(mapping, parent, fields, field, &quote! { #ident })?;
                parameters.push(quote! { #ident: #parameter });
            }
            value
        } else if field.required {
            let (parameter, value) =
                argument(mapping, parent, field, &field.ty, false, &quote! { #ident })?;
            parameters.push(quote! { #ident: #parameter });
            value
        } else {
            match mapped.shape {
                FieldShape::Optional => quote! { None },
                FieldShape::Sequence => quote! { Vec::new() },
                FieldShape::Flag => quote! { false },
                FieldShape::Value => {
                    return Err(ObjectError::Constant {
                        location: format!("{}.{}", definition.name, field.name),
                        value: "missing default".into(),
                        ty: field.ty.clone(),
                    });
                }
            }
        };
        initializers.push(if ident == value.to_string() {
            quote! { #ident }
        } else {
            quote! { #ident: #value }
        });
        if fixed.is_none() {
            if let Some(group) = formatted::group(fields, field) {
                setters.push(group.setter(mapping, parent, location)?);
                continue;
            }
            let (parameter, value) =
                argument(mapping, parent, field, &field.ty, false, &quote! { value })?;
            let value = if mapped.shape == FieldShape::Optional {
                quote! { Some(#value) }
            } else {
                value
            };
            let docs = documentation(&field.description, parent);
            setters.push(quote! {
                #docs
                #[must_use]
                pub fn #ident(mut self, value: #parameter) -> Self {
                    self.#ident = #value;
                    self
                }
            });
        }
    }
    let default = if parameters.is_empty() {
        quote! { impl Default for #name { fn default() -> Self { Self::new() } } }
    } else {
        TokenStream::new()
    };
    let parameter_style = if parameters.len() > 7 {
        quote! { #[expect(clippy::too_many_arguments, reason = "Bot API mandatory fields retain specification order")] }
    } else {
        TokenStream::new()
    };
    let docs = documentation(&definition.description, parent);
    Ok(quote! {
        impl #name {
            #docs
            #[must_use]
            #parameter_style
            pub fn new(#(#parameters),*) -> Self { #setup Self { #(#initializers),* } }
            #(#setters)*
        }
        #default
    })
}

pub(super) fn argument(
    mapping: &TypeMapping<'_>,
    parent: &str,
    field: &Field,
    ty: &TypeExpr,
    indirect: bool,
    input: &TokenStream,
) -> Result<(TokenStream, TokenStream), MappingError> {
    if let TypeExpr::Array(item) = ty {
        let (parameter, convert) = argument(mapping, parent, field, item, true, &quote! { item })?;
        let convert = if matches!(item.as_ref(), TypeExpr::Array(_)) {
            quote! { |item| #convert }
        } else {
            quote! { Into::into }
        };
        Ok((
            quote! { impl IntoIterator<Item = #parameter> },
            quote! { #input.into_iter().map(#convert).collect() },
        ))
    } else {
        let ty = mapping.value_type(parent, field, ty, indirect)?;
        Ok((quote! { impl Into<#ty> }, quote! { #input.into() }))
    }
}

pub(super) fn constant(parent: &str, field: &Field) -> Result<Option<TokenStream>, ObjectError> {
    let Some(value) = field.constraints.iter().find_map(|constraint| {
        if let Constraint::Constant(value) = constraint {
            Some(value)
        } else {
            None
        }
    }) else {
        return Ok(None);
    };
    let tokens = match &field.ty {
        TypeExpr::String => Some(quote! { #value }),
        TypeExpr::Integer => value.parse::<i64>().ok().map(|value| quote! { #value }),
        TypeExpr::Float => value
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
            .map(|value| quote! { #value }),
        TypeExpr::Boolean | TypeExpr::True => match value.to_ascii_lowercase().as_str() {
            "true" => Some(quote! { true }),
            "false" if field.ty != TypeExpr::True => Some(quote! { false }),
            _ => None,
        },
        _ => None,
    };
    tokens.map(Some).ok_or_else(|| ObjectError::Constant {
        location: format!("{parent}.{}", field.name),
        value: value.clone(),
        ty: field.ty.clone(),
    })
}
