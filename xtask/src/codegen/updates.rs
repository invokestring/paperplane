use std::collections::BTreeSet;

use heck::ToUpperCamelCase;
use proc_macro2::TokenStream;
use quote::quote;

use super::mapping::{MappingError, TypeMapping};
use super::render::{RustItem, documentation};
use crate::overrides::ResolvedOverrides;
use crate::spec::ir::{Field, Spec, TypeDef, TypeExpr, TypeKind};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum UpdateError {
    #[error("cannot map update types: {0}")]
    Mapping(#[from] MappingError),
    #[error("invalid Update layout: {0}")]
    Layout(String),
}

pub fn updates(spec: &Spec, overrides: &ResolvedOverrides) -> Result<Vec<RustItem>, UpdateError> {
    let mapping = TypeMapping::new(spec, overrides)?;
    let definition = spec
        .types
        .iter()
        .find(|definition| definition.name == "Update")
        .ok_or_else(|| UpdateError::Layout("missing Update".into()))?;
    let fields = update_fields(definition)?;
    let equality = if mapping.graph().contains_float("Update") {
        TokenStream::new()
    } else {
        quote! { Eq, Hash, }
    };
    Ok(vec![
        update(definition, fields, &equality),
        update_kind(&mapping, definition, fields, &equality)?,
    ])
}

pub(super) fn update_fields(definition: &TypeDef) -> Result<&[Field], UpdateError> {
    let TypeKind::Object { fields } = &definition.kind else {
        return Err(UpdateError::Layout("expected object".into()));
    };
    let identifiers: Vec<_> = fields
        .iter()
        .filter(|field| field.name == "update_id")
        .collect();
    if identifiers.len() != 1 || identifiers[0].ty != TypeExpr::Integer || !identifiers[0].required
    {
        return Err(UpdateError::Layout(
            "expected one required integer update_id".into(),
        ));
    }
    if fields.len() < 2 {
        return Err(UpdateError::Layout(
            "expected at least one update kind".into(),
        ));
    }
    for field in fields.iter().filter(|field| field.name != "update_id") {
        if field.required || !matches!(field.ty, TypeExpr::Named(_)) {
            return Err(UpdateError::Layout(format!(
                "{} must be an optional object",
                field.name
            )));
        }
    }
    Ok(fields)
}

fn update(definition: &TypeDef, fields: &[Field], equality: &TokenStream) -> RustItem {
    let description = fields
        .iter()
        .find(|field| field.name == "update_id")
        .map_or("", |field| field.description.as_str());
    let docs = documentation(description, "Update");
    let constructor_docs = documentation(&definition.description, "Update");
    let deserialize = update_deserializer();
    let body = quote! {
        #[derive(Debug, Clone, PartialEq, #equality)]
        #[non_exhaustive]
        pub struct Update {
            #docs
            pub update_id: i64,
            pub kind: crate::UpdateKind,
        }
        impl Update {
            #constructor_docs
            #[must_use]
            pub fn new(update_id: impl Into<i64>, kind: impl Into<crate::UpdateKind>) -> Self {
                Self { update_id: update_id.into(), kind: kind.into() }
            }
        }
        impl serde::Serialize for Update {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where S: serde::Serializer {
                let mut value = serde_json::to_value(&self.kind).map_err(serde::ser::Error::custom)?;
                let object = value.as_object_mut().ok_or_else(|| {
                    serde::ser::Error::custom("UpdateKind must serialize to a JSON object")
                })?;
                object.insert("update_id".into(), serde_json::Value::from(self.update_id));
                serde::Serialize::serialize(&value, serializer)
            }
        }
        #deserialize
    };
    item("Update", definition, body)
}

fn update_deserializer() -> TokenStream {
    quote! {
        impl<'de> serde::Deserialize<'de> for Update {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where D: serde::Deserializer<'de> {
                #[derive(serde::Deserialize)]
                #[serde(transparent)]
                struct Key<'a>(#[serde(borrow)] std::borrow::Cow<'a, str>);

                struct Visitor;
                impl<'de> serde::de::Visitor<'de> for Visitor {
                    type Value = Update;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        formatter.write_str("a Telegram update")
                    }

                    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Update, A::Error> {
                        let mut id = None;
                        let mut first = None;
                        let mut extra = serde_json::Map::new();
                        while let Some(Key(key)) = map.next_key::<Key<'de>>()? {
                            let value = map.next_value::<serde_json::Value>()?;
                            if key == "update_id" {
                                id = value.as_i64();
                            } else if first.as_ref().is_none_or(|(name, _)| name == &key) {
                                first = Some((key, value));
                            } else {
                                extra.insert(key.into_owned(), value);
                            }
                        }
                        let update_id = id.ok_or_else(|| serde::de::Error::custom("Update.update_id must be an i64 integer"))?;
                        if let Some((key, value)) = first {
                            if extra.is_empty() && crate::UpdateKind::is_known_key(&key) {
                                let kind = crate::UpdateKind::decode(&key, value).map_err(serde::de::Error::custom)?;
                                return Ok(Update { update_id, kind });
                            }
                            extra.insert(key.into_owned(), value);
                        }
                        extra.insert("update_id".into(), update_id.into());
                        let kind = crate::UpdateKind::from_value(serde_json::Value::Object(extra)).map_err(serde::de::Error::custom)?;
                        Ok(Update { update_id, kind })
                    }
                }
                deserializer.deserialize_map(Visitor)
            }
        }
    }
}

fn update_kind(
    mapping: &TypeMapping<'_>,
    definition: &TypeDef,
    fields: &[Field],
    equality: &TokenStream,
) -> Result<RustItem, UpdateError> {
    let mut names = BTreeSet::from(["Unknown".to_owned()]);
    let mut declarations = Vec::new();
    let mut keys = Vec::new();
    let mut arms = Vec::new();
    for field in fields.iter().filter(|field| field.name != "update_id") {
        let name = field.name.to_upper_camel_case();
        if !names.insert(name.clone()) {
            return Err(UpdateError::Layout(format!(
                "duplicate variant name {name}"
            )));
        }
        let variant = identifier(&name)?;
        let TypeExpr::Named(source) = &field.ty else {
            return Err(UpdateError::Layout(format!(
                "{} must be an object",
                field.name
            )));
        };
        let ty = identifier(source)?;
        let key = &field.name;
        let docs = documentation(&field.description, "Update");
        declarations.push(quote! {
            #docs
            #[serde(rename = #key)]
            #variant(Box<crate::#ty>),
        });
        keys.push(key);
        let decode = if mapping.deserializes_boxed(source) {
            quote! { crate::#ty::deserialize_boxed }
        } else {
            quote! { serde_json::from_value }
        };
        arms.push(quote! { #key => #decode(payload).map(Self::#variant), });
    }
    let body = quote! {
        #[derive(Debug, Clone, PartialEq, #equality serde::Serialize)]
        #[non_exhaustive]
        pub enum UpdateKind {
            #(#declarations)*
            #[serde(untagged)]
            Unknown(serde_json::Value),
        }
        impl UpdateKind {
            fn is_known_key(key: &str) -> bool {
                matches!(key, #(#keys)|*)
            }
            fn from_value(mut value: serde_json::Value) -> Result<Self, serde_json::Error> {
                let Some(object) = value.as_object_mut() else {
                    return Ok(Self::Unknown(value));
                };
                let mut matching = object.iter_mut().filter(|(key, _)| Self::is_known_key(key));
                let Some((key, payload)) = matching.next() else {
                    return Ok(Self::Unknown(value));
                };
                if matching.next().is_some() {
                    return Ok(Self::Unknown(value));
                }
                Self::decode(key, payload.take())
            }
            fn decode(key: &str, payload: serde_json::Value) -> Result<Self, serde_json::Error> {
                match key {
                    #(#arms)*
                    _ => unreachable!("only known update keys are decoded"),
                }
            }
        }
        impl<'de> serde::Deserialize<'de> for UpdateKind {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where D: serde::Deserializer<'de> {
                let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
                Self::from_value(value).map_err(serde::de::Error::custom)
            }
        }
    };
    Ok(item("UpdateKind", definition, body))
}

fn item(name: &str, definition: &TypeDef, body: TokenStream) -> RustItem {
    RustItem {
        name: name.into(),
        anchor: definition.name.clone(),
        section: definition.section.clone(),
        description: definition.description.clone(),
        body,
    }
}

fn identifier(name: &str) -> Result<syn::Ident, MappingError> {
    syn::parse_str(name).map_err(|source| MappingError::Identifier {
        name: name.into(),
        source,
    })
}
