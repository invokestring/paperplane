use std::collections::{BTreeMap, BTreeSet};

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::deserialize::uses_heap_deserializer;
use super::mapping::{MappingError, TypeMapping, primitive_union};
use super::render::{RustItem, documentation};
use crate::overrides::ResolvedOverrides;
use crate::spec::analyze::{AnalysisError, analyze_unions};
use crate::spec::ir::{Discriminator, Field, Spec, TypeDef, TypeExpr, TypeKind};

mod native;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum UnionError {
    #[error("cannot map union types: {0}")]
    Mapping(#[from] MappingError),
    #[error("cannot infer field union discriminators: {0}")]
    Analysis(#[from] AnalysisError),
    #[error("{name}: {message}")]
    Definition { name: String, message: String },
}

pub fn unions(spec: &Spec, overrides: &ResolvedOverrides) -> Result<Vec<RustItem>, UnionError> {
    let mapping = TypeMapping::new(spec, overrides)?;
    spec.types
        .iter()
        .filter(|definition| {
            matches!(definition.kind, TypeKind::Union { .. })
                && !overrides.manual_types.contains(&definition.name)
        })
        .map(|definition| render_union(spec, &mapping, definition))
        .collect()
}

pub fn field_unions(
    spec: &Spec,
    overrides: &ResolvedOverrides,
) -> Result<Vec<RustItem>, UnionError> {
    let mapping = TypeMapping::new(spec, overrides)?;
    let mut definitions: BTreeMap<String, (TypeDef, String)> = BTreeMap::new();
    for definition in &spec.types {
        if let TypeKind::Object { fields } = &definition.kind {
            for field in fields {
                let Some(union) = field_union(spec, &mapping, definition, field)? else {
                    continue;
                };
                if let Some((existing, _)) = definitions.get(&union.name)
                    && existing.kind != union.kind
                {
                    return Err(invalid(&union, "conflicting field union alternatives"));
                }
                definitions.insert(union.name.clone(), (union, definition.name.clone()));
            }
        }
    }
    let mut expanded = spec.clone();
    expanded.types.extend(
        definitions
            .values()
            .map(|(definition, _)| definition.clone()),
    );
    analyze_unions(&mut expanded)?;
    let mapping = TypeMapping::new(&expanded, overrides)?;
    expanded
        .types
        .iter()
        .filter_map(|definition| {
            definitions
                .get(&definition.name)
                .map(|(_, anchor)| (definition, anchor))
        })
        .map(|(definition, anchor)| {
            let mut item = render_union(&expanded, &mapping, definition)?;
            item.anchor.clone_from(anchor);
            Ok(item)
        })
        .collect()
}

pub(super) fn field_union(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    definition: &TypeDef,
    field: &Field,
) -> Result<Option<TypeDef>, UnionError> {
    let mut ty = &field.ty;
    while let TypeExpr::Array(item) = ty {
        ty = item;
    }
    let TypeExpr::OneOf(variants) = ty else {
        return Ok(None);
    };
    if primitive_union(variants, &TypeExpr::Integer, &TypeExpr::String)
        || primitive_union(variants, &TypeExpr::InputFile, &TypeExpr::String)
    {
        return Ok(None);
    }
    let name = mapping.union_name(&definition.name, field, variants)?;
    if spec.types.iter().any(|definition| definition.name == name) {
        return Ok(None);
    }
    let sources = variants
        .iter()
        .map(|variant| {
            if let TypeExpr::Named(name) = variant {
                Ok(name.clone())
            } else {
                Err(invalid(
                    definition,
                    format!(
                        "{}.{}: field union requires named alternatives",
                        definition.name, field.name
                    ),
                ))
            }
        })
        .collect::<Result<_, _>>()?;
    Ok(Some(TypeDef {
        name,
        section: definition.section.clone(),
        description: field.description.clone(),
        kind: TypeKind::Union {
            variants: sources,
            native_forms: vec![],
            discriminator: None,
        },
    }))
}

struct Variant {
    source: String,
    name: syn::Ident,
    ty: syn::Ident,
    heap: bool,
}

pub(super) fn render_union(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    definition: &TypeDef,
) -> Result<RustItem, UnionError> {
    let TypeKind::Union {
        variants,
        native_forms,
        discriminator,
    } = &definition.kind
    else {
        return Err(invalid(definition, "expected a union"));
    };
    let name = identifier(&definition.name)?;
    let discriminator = discriminator
        .as_ref()
        .ok_or_else(|| invalid(definition, "missing discriminator"))?;
    let native = native::variants(definition, native_forms)?;
    let mut variants = variants_for(definition, variants, &native.names)?;
    validate_discriminator(definition, &variants, discriminator)?;
    let equality = if mapping.graph().contains_float(&definition.name) {
        TokenStream::new()
    } else {
        quote! { Eq, Hash, }
    };
    let mut declarations = native.declarations;
    let mut conversions = native.conversions;
    let native_dispatch = native.dispatch;
    for variant in &mut variants {
        let variant_name = &variant.name;
        let ty = &variant.ty;
        let source = spec.types.iter().find(|item| item.name == variant.source);
        variant.heap = source.is_some_and(|source| uses_heap_deserializer(mapping, source));
        let docs = documentation(
            source.map_or("", |source| source.description.as_str()),
            &variant.source,
        );
        declarations.push(quote! { #docs #variant_name(Box<crate::#ty>), });
        conversions.push(quote! {
            impl From<crate::#ty> for #name {
                fn from(value: crate::#ty) -> Self {
                    Self::#variant_name(Box::new(value))
                }
            }
        });
    }
    let cloning = union_clone(&name, &variants, &native.names)?;
    let derive_clone = if cloning.is_empty() {
        quote! { Clone, }
    } else {
        TokenStream::new()
    };
    let (dispatch, helpers) = dispatch(spec, definition, &variants, discriminator)?;
    let (deserialize, value_impl) = if *discriminator == Discriminator::Untagged
        && native_forms.is_empty()
    {
        (quote! { Ok(Self::Unknown(value)) }, TokenStream::new())
    } else {
        (
            quote! { Self::from_value(value).map_err(serde::de::Error::custom) },
            quote! {
                impl #name {
                    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
                        #native_dispatch
                        #dispatch
                    }
                    #helpers
                }
            },
        )
    };
    let body = quote! {
        #[derive(Debug, #derive_clone PartialEq, #equality serde::Serialize)]
        #[serde(untagged)]
        #[non_exhaustive]
        pub enum #name {
            #(#declarations)*
            Unknown(serde_json::Value),
        }
        #cloning
        impl<'de> serde::Deserialize<'de> for #name {
            fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
            where D: serde::Deserializer<'de> {
                let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
                #deserialize
            }
        }
        #value_impl
        #(#conversions)*
    };
    Ok(RustItem {
        name: definition.name.clone(),
        anchor: definition.name.clone(),
        section: definition.section.clone(),
        description: definition.description.clone(),
        body,
    })
}

fn union_clone(
    name: &syn::Ident,
    variants: &[Variant],
    native: &BTreeSet<String>,
) -> Result<TokenStream, UnionError> {
    if !variants.iter().any(|variant| variant.heap) {
        return Ok(TokenStream::new());
    }
    let mut arms = Vec::new();
    for variant in variants {
        let variant_name = &variant.name;
        let value = if variant.heap {
            quote! { value.clone_boxed() }
        } else {
            quote! { std::clone::Clone::clone(value) }
        };
        arms.push(quote! { Self::#variant_name(value) => Self::#variant_name(#value), });
    }
    for name in native {
        let variant = identifier(name)?;
        arms.push(quote! {
            Self::#variant(value) => Self::#variant(std::clone::Clone::clone(value)),
        });
    }
    Ok(quote! {
        impl Clone for #name {
            fn clone(&self) -> Self {
                match self {
                    #(#arms)*
                    Self::Unknown(value) => Self::Unknown(value.clone()),
                }
            }
        }
    })
}

fn variants_for(
    definition: &TypeDef,
    sources: &[String],
    native_names: &BTreeSet<String>,
) -> Result<Vec<Variant>, UnionError> {
    if sources.is_empty() {
        return Err(invalid(definition, "union has no variants"));
    }
    let mut seen_sources = BTreeSet::new();
    let mut seen_names = BTreeSet::from(["Unknown".to_owned()]);
    seen_names.extend(native_names.iter().cloned());
    sources
        .iter()
        .map(|source| {
            let name = variant_name(&definition.name, source);
            if !seen_sources.insert(source) || !seen_names.insert(name.to_owned()) {
                return Err(invalid(
                    definition,
                    format!("duplicate variant name {name}"),
                ));
            }
            Ok(Variant {
                source: source.clone(),
                name: identifier(name)?,
                ty: identifier(source)?,
                heap: false,
            })
        })
        .collect()
}

pub(crate) fn variant_name<'a>(parent: &str, source: &'a str) -> &'a str {
    source
        .strip_prefix(parent)
        .filter(|name| !name.is_empty())
        .unwrap_or(source)
}

pub(crate) fn native_variant_name(form: &TypeExpr) -> Option<&'static str> {
    match form {
        TypeExpr::String => Some("String"),
        TypeExpr::Array(_) => Some("Array"),
        _ => None,
    }
}

fn validate_discriminator(
    definition: &TypeDef,
    variants: &[Variant],
    discriminator: &Discriminator,
) -> Result<(), UnionError> {
    let mapped: Vec<&String> = match discriminator {
        Discriminator::Tagged { mapping, .. } => mapping.values().collect(),
        Discriminator::TaggedAlternatives { mapping, .. } => {
            if mapping.values().any(Vec::is_empty) {
                return Err(invalid(definition, "empty discriminator alternatives"));
            }
            mapping.values().flatten().collect()
        }
        Discriminator::Value {
            matching,
            otherwise,
            ..
        } => vec![matching, otherwise],
        Discriminator::Untagged => return Ok(()),
    };
    let expected: BTreeSet<_> = variants.iter().map(|variant| &variant.source).collect();
    let actual: BTreeSet<_> = mapped.iter().copied().collect();
    if actual != expected || actual.len() != mapped.len() {
        return Err(invalid(
            definition,
            format!("discriminator variants {mapped:?} do not match {expected:?}"),
        ));
    }
    Ok(())
}

fn dispatch(
    spec: &Spec,
    definition: &TypeDef,
    variants: &[Variant],
    discriminator: &Discriminator,
) -> Result<(TokenStream, TokenStream), UnionError> {
    match discriminator {
        Discriminator::Tagged { field, mapping } => {
            let mapping = mapping
                .iter()
                .map(|(tag, name)| (tag.clone(), vec![name.clone()]))
                .collect();
            tagged_dispatch(spec, definition, variants, field, &mapping)
        }
        Discriminator::TaggedAlternatives { field, mapping } => {
            tagged_dispatch(spec, definition, variants, field, mapping)
        }
        Discriminator::Value {
            field,
            value,
            matching,
            otherwise,
        } => {
            let matching = decode(variant(definition, variants, matching)?);
            let otherwise = decode(variant(definition, variants, otherwise)?);
            let literal = value_literal(definition, value)?;
            let valid = match value {
                serde_json::Value::Number(number) if number.is_i64() => quote! { is_i64 },
                serde_json::Value::Number(_) => quote! { is_number },
                serde_json::Value::String(_) => quote! { is_string },
                serde_json::Value::Bool(_) => quote! { is_boolean },
                _ => return Err(invalid(definition, "value discriminator must be a scalar")),
            };
            Ok((
                quote! {
                    let Some(discriminator) = value.get(#field).filter(|field| field.#valid()) else {
                        return Ok(Self::Unknown(value));
                    };
                    if discriminator == &#literal { #matching } else { #otherwise }
                },
                TokenStream::new(),
            ))
        }
        Discriminator::Untagged => Ok((quote! { Ok(Self::Unknown(value)) }, TokenStream::new())),
    }
}

fn tagged_dispatch(
    spec: &Spec,
    definition: &TypeDef,
    variants: &[Variant],
    field: &str,
    mapping: &BTreeMap<String, Vec<String>>,
) -> Result<(TokenStream, TokenStream), UnionError> {
    let mut arms = Vec::new();
    let mut helpers = Vec::new();
    for (index, (tag, sources)) in mapping.iter().enumerate() {
        let selected = if sources.len() == 1 {
            decode(variant(definition, variants, &sources[0])?)
        } else {
            let helper = format_ident!("from_tag_{index}");
            let body = alternatives(spec, definition, variants, sources)?;
            helpers.push(quote! {
                fn #helper(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
                    #body
                }
            });
            quote! { Self::#helper(value) }
        };
        arms.push(quote! { Some(#tag) => #selected, });
    }
    Ok((
        quote! {
            match value.get(#field).and_then(serde_json::Value::as_str) {
                #(#arms)*
                _ => Ok(Self::Unknown(value)),
            }
        },
        quote! { #(#helpers)* },
    ))
}

fn alternatives(
    spec: &Spec,
    definition: &TypeDef,
    variants: &[Variant],
    sources: &[String],
) -> Result<TokenStream, UnionError> {
    let mut signatures = Vec::new();
    let mut arms = Vec::new();
    for (index, source) in sources.iter().enumerate() {
        let Some(TypeDef {
            kind: TypeKind::Object { fields },
            ..
        }) = spec.types.iter().find(|item| item.name == *source)
        else {
            return Err(invalid(
                definition,
                format!("{source}: expected object alternatives"),
            ));
        };
        let fields: Vec<_> = fields
            .iter()
            .filter(|field| field.required)
            .map(|field| &field.name)
            .collect();
        signatures.push(if fields.is_empty() {
            quote! { true }
        } else {
            quote! { #(value.get(#fields).is_some())&&* }
        });
        let decode = decode(variant(definition, variants, source)?);
        arms.push(quote! { #index => #decode, });
    }
    Ok(quote! {
        let signatures = [#(#signatures),*];
        let mut matching = signatures.iter().enumerate().filter(|(_, matches)| **matches);
        let Some((index, _)) = matching.next() else {
            return Ok(Self::Unknown(value));
        };
        if matching.next().is_some() {
            return Ok(Self::Unknown(value));
        }
        match index {
            #(#arms)*
            _ => Ok(Self::Unknown(value)),
        }
    })
}

fn decode(variant: &Variant) -> TokenStream {
    let name = &variant.name;
    if variant.heap {
        let ty = &variant.ty;
        quote! { crate::#ty::deserialize_boxed(value).map(Self::#name) }
    } else {
        quote! { serde_json::from_value(value).map(Self::#name) }
    }
}

fn variant<'a>(
    definition: &TypeDef,
    variants: &'a [Variant],
    source: &str,
) -> Result<&'a Variant, UnionError> {
    variants
        .iter()
        .find(|variant| variant.source == source)
        .ok_or_else(|| {
            invalid(
                definition,
                format!("unknown discriminator variant {source}"),
            )
        })
}

fn value_literal(
    definition: &TypeDef,
    value: &serde_json::Value,
) -> Result<TokenStream, UnionError> {
    match value {
        serde_json::Value::String(value) => Ok(quote! { serde_json::Value::String(#value.into()) }),
        serde_json::Value::Bool(value) => Ok(quote! { serde_json::Value::Bool(#value) }),
        serde_json::Value::Number(value) => {
            let literal = value
                .to_string()
                .parse::<TokenStream>()
                .map_err(|error| invalid(definition, format!("invalid number {value}: {error}")))?;
            Ok(quote! { serde_json::json!(#literal) })
        }
        _ => Err(invalid(definition, "value discriminator must be a scalar")),
    }
}

fn identifier(name: &str) -> Result<syn::Ident, MappingError> {
    syn::parse_str(name).map_err(|source| MappingError::Identifier {
        name: name.into(),
        source,
    })
}

fn invalid(definition: &TypeDef, message: impl Into<String>) -> UnionError {
    UnionError::Definition {
        name: definition.name.clone(),
        message: message.into(),
    }
}
