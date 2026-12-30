use std::collections::BTreeSet;

use heck::ToUpperCamelCase;
use proc_macro2::TokenStream;
use quote::quote;

use super::deserialize::uses_heap_deserializer;
use super::enums::{self, EnumError};
use super::graph::{GraphError, TypeGraph};
use crate::overrides::ResolvedOverrides;
use crate::spec::ir::{Field, Spec, TypeExpr, TypeKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldLocation {
    Object,
    MethodParameter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldShape {
    Value,
    Optional,
    Sequence,
    Flag,
}

#[derive(Debug, Clone)]
pub struct MappedField {
    pub ty: TokenStream,
    pub value_ty: TokenStream,
    pub shape: FieldShape,
    required: bool,
}

impl MappedField {
    pub fn serde_attributes(&self, name: &str) -> TokenStream {
        let rename = if name == "type" {
            quote! { #[serde(rename = "type")] }
        } else {
            TokenStream::new()
        };
        let presence = match self.shape {
            FieldShape::Value => TokenStream::new(),
            FieldShape::Optional => {
                quote! { #[serde(default, skip_serializing_if = "Option::is_none")] }
            }
            FieldShape::Sequence if self.required => quote! { #[serde(default)] },
            FieldShape::Sequence => {
                quote! { #[serde(default, skip_serializing_if = "Vec::is_empty")] }
            }
            FieldShape::Flag => {
                quote! { #[serde(default, skip_serializing_if = "std::ops::Not::not")] }
            }
        };
        quote! { #rename #presence }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MappingError {
    #[error("cannot analyze types: {0}")]
    Graph(#[from] GraphError),
    #[error("cannot map string enums: {0}")]
    Enum(#[from] EnumError),
    #[error("invalid Rust identifier {name}: {source}")]
    Identifier {
        name: String,
        #[source]
        source: syn::Error,
    },
    #[error("{location}: union requires at least two distinct alternatives")]
    Union { location: String },
    #[error("{location}: generated union name {name} conflicts with an existing type")]
    Collision { location: String, name: String },
}

#[derive(Debug)]
pub struct TypeMapping<'a> {
    spec: &'a Spec,
    overrides: &'a ResolvedOverrides,
    graph: TypeGraph,
    enum_names: std::collections::BTreeMap<String, String>,
}

impl<'a> TypeMapping<'a> {
    pub fn new(spec: &'a Spec, overrides: &'a ResolvedOverrides) -> Result<Self, MappingError> {
        Ok(Self {
            spec,
            overrides,
            graph: TypeGraph::new(spec)?,
            enum_names: enums::names(spec, overrides)?,
        })
    }

    pub fn graph(&self) -> &TypeGraph {
        &self.graph
    }

    pub(super) fn deserializes_boxed(&self, name: &str) -> bool {
        !self.overrides.manual_types.contains(name)
            && self.spec.types.iter().any(|definition| {
                definition.name == name && uses_heap_deserializer(self, definition)
            })
    }

    pub fn positional(&self, parent: &str, field: &Field) -> bool {
        field.required
            || self
                .overrides
                .positional_parameters
                .contains(&format!("{parent}.{}", field.name))
    }

    pub fn field(
        &self,
        parent: &str,
        field: &Field,
        location: FieldLocation,
    ) -> Result<MappedField, MappingError> {
        let shape = if location == FieldLocation::Object
            && (self.graph.incoming(parent) || !self.graph.outgoing(parent))
        {
            match field.ty {
                TypeExpr::Array(_) => FieldShape::Sequence,
                TypeExpr::True => FieldShape::Flag,
                _ if !field.required => FieldShape::Optional,
                _ => FieldShape::Value,
            }
        } else if field.required {
            FieldShape::Value
        } else {
            FieldShape::Optional
        };
        let value_ty = self.value_type(parent, field, &field.ty, false)?;
        let ty = if shape == FieldShape::Optional {
            quote! { Option<#value_ty> }
        } else {
            value_ty.clone()
        };
        Ok(MappedField {
            ty,
            value_ty,
            shape,
            required: field.required,
        })
    }

    pub fn value_type(
        &self,
        parent: &str,
        field: &Field,
        ty: &TypeExpr,
        indirect: bool,
    ) -> Result<TokenStream, MappingError> {
        let target = format!("{parent}.{}", field.name);
        match ty {
            TypeExpr::Integer => {
                if let Some(name) = self.overrides.fields.get(&target) {
                    type_path(name)
                } else {
                    Ok(quote! { i64 })
                }
            }
            TypeExpr::Float => Ok(quote! { f64 }),
            TypeExpr::Boolean | TypeExpr::True => Ok(quote! { bool }),
            TypeExpr::String => {
                if let Some(name) = self
                    .overrides
                    .fields
                    .get(&target)
                    .or_else(|| self.enum_names.get(&target))
                {
                    type_path(name)
                } else {
                    Ok(quote! { String })
                }
            }
            TypeExpr::InputFile => type_path("InputFile"),
            TypeExpr::Named(name) => {
                let ty = type_path(name)?;
                Ok(if !indirect && self.graph.recursive_edge(parent, name) {
                    quote! { Box<#ty> }
                } else {
                    ty
                })
            }
            TypeExpr::Array(item) => {
                let item = self.value_type(parent, field, item, true)?;
                Ok(quote! { Vec<#item> })
            }
            TypeExpr::OneOf(variants)
                if primitive_union(variants, &TypeExpr::Integer, &TypeExpr::String) =>
            {
                type_path("Recipient")
            }
            TypeExpr::OneOf(variants)
                if primitive_union(variants, &TypeExpr::InputFile, &TypeExpr::String) =>
            {
                type_path("InputFile")
            }
            TypeExpr::OneOf(variants) => {
                let name = self.union_name(parent, field, variants)?;
                let ty = type_path(&name)?;
                let recursive = variants.iter().any(|variant| {
                    if let TypeExpr::Named(name) = variant {
                        self.graph.recursive_edge(parent, name)
                    } else {
                        false
                    }
                });
                Ok(if !indirect && recursive {
                    quote! { Box<#ty> }
                } else {
                    ty
                })
            }
        }
    }

    pub fn union_name(
        &self,
        parent: &str,
        field: &Field,
        variants: &[TypeExpr],
    ) -> Result<String, MappingError> {
        if variants.len() < 2
            || variants
                .iter()
                .enumerate()
                .any(|(index, variant)| variants[..index].contains(variant))
        {
            return Err(MappingError::Union {
                location: format!("{parent}.{}", field.name),
            });
        }
        let names = variants
            .iter()
            .map(|variant| {
                if let TypeExpr::Named(name) = variant {
                    Some(name.as_str())
                } else {
                    None
                }
            })
            .collect::<Option<BTreeSet<_>>>();
        if let Some(names) = names {
            let mut types: Vec<_> = self.spec.types.iter().collect();
            types.sort_by_key(|definition| &definition.name);
            for definition in types {
                if let TypeKind::Union {
                    variants,
                    native_forms,
                    ..
                } = &definition.kind
                    && native_forms.is_empty()
                    && variants.iter().map(String::as_str).collect::<BTreeSet<_>>() == names
                {
                    return Ok(definition.name.clone());
                }
            }
        }
        let name = format!(
            "{}{}",
            parent.to_upper_camel_case(),
            field.name.to_upper_camel_case()
        );
        if self
            .spec
            .types
            .iter()
            .any(|definition| definition.name == name)
        {
            return Err(MappingError::Collision {
                location: format!("{parent}.{}", field.name),
                name,
            });
        }
        Ok(name)
    }
}

pub(super) fn primitive_union(variants: &[TypeExpr], first: &TypeExpr, second: &TypeExpr) -> bool {
    variants.len() == 2 && variants.contains(first) && variants.contains(second)
}

fn type_path(name: &str) -> Result<TokenStream, MappingError> {
    let ident = syn::parse_str::<syn::Ident>(name).map_err(|source| MappingError::Identifier {
        name: name.into(),
        source,
    })?;
    Ok(quote! { crate::#ident })
}

pub fn field_ident(name: &str) -> Result<syn::Ident, MappingError> {
    let rust_name = if name == "type" { "kind" } else { name };
    syn::parse_str::<syn::Ident>(rust_name)
        .or_else(|_| syn::parse_str::<syn::Ident>(&format!("r#{rust_name}")))
        .map_err(|source| MappingError::Identifier {
            name: name.into(),
            source,
        })
}
