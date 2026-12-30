use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::formatted;
use super::mapping::{FieldLocation, FieldShape, TypeMapping, field_ident};
use super::methods::{MethodError, invalid};
use super::render::format_file;
use super::uploads::{Definitions, union_calls};
use crate::spec::ir::{Field, MethodDef, Spec, TypeExpr, TypeKind};

pub(super) struct DefaultTypes {
    keys: BTreeMap<String, BTreeSet<String>>,
}

impl DefaultTypes {
    pub(super) fn new(mapping: &TypeMapping<'_>, spec: &Spec, definitions: &Definitions) -> Self {
        let known: BTreeSet<_> = spec
            .types
            .iter()
            .map(|definition| &definition.name)
            .collect();
        let allowed: BTreeSet<_> = definitions
            .keys()
            .filter(|name| mapping.graph().outgoing(name) || !known.contains(name))
            .collect();
        let mut defaults = Self {
            keys: BTreeMap::new(),
        };
        loop {
            let mut changed = false;
            for (name, (definition, _)) in definitions
                .iter()
                .filter(|(name, _)| allowed.contains(name))
            {
                let keys = match &definition.kind {
                    TypeKind::Object { fields } => defaults.field_keys(fields),
                    TypeKind::Union {
                        variants,
                        native_forms,
                        ..
                    } => variants
                        .iter()
                        .flat_map(|name| defaults.keys.get(name).into_iter().flatten().cloned())
                        .chain(
                            native_forms
                                .iter()
                                .flat_map(|expression| defaults.expression_keys(expression)),
                        )
                        .collect(),
                    TypeKind::Marker => BTreeSet::new(),
                };
                if defaults.keys.get(name) != Some(&keys) {
                    defaults.keys.insert(name.clone(), keys);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        defaults
    }

    fn expression_keys(&self, expression: &TypeExpr) -> BTreeSet<String> {
        match expression {
            TypeExpr::Named(name) => self.keys.get(name).cloned().unwrap_or_default(),
            TypeExpr::Array(item) => self.expression_keys(item),
            TypeExpr::OneOf(variants) => variants
                .iter()
                .flat_map(|variant| self.expression_keys(variant))
                .collect(),
            _ => BTreeSet::new(),
        }
    }

    fn field_keys(&self, fields: &[Field]) -> BTreeSet<String> {
        fields
            .iter()
            .filter_map(setting)
            .map(str::to_owned)
            .chain(
                fields
                    .iter()
                    .flat_map(|field| self.expression_keys(&field.ty)),
            )
            .collect()
    }

    pub(super) fn implementation(
        &self,
        mapping: &TypeMapping<'_>,
        method: &MethodDef,
        uploads: bool,
    ) -> Result<TokenStream, MethodError> {
        let active = self.field_keys(&method.params);
        if active.is_empty() {
            return Ok(TokenStream::new());
        }
        let assignments = self.field_work(
            mapping,
            &method.name,
            &method.params,
            FieldLocation::MethodParameter,
            &quote! { payload },
        )?;
        let empty = active.iter().map(|name| {
            let name = format_ident!("{name}");
            quote! { defaults.#name.is_none() }
        });
        let body = if uploads {
            quote! { crate::multipart::prepare(payload) }
        } else {
            quote! { serde_json::to_vec(&payload).map(crate::HttpBody::Json) }
        };
        Ok(quote! {
            fn prepare_with_defaults(&self, defaults: &crate::Defaults) -> Result<crate::HttpBody, serde_json::Error> {
                if #(#empty)&&* { return self.prepare_body(); }
                let mut payload = self.clone();
                #assignments
                #body
            }
        })
    }

    pub(super) fn source(
        &self,
        mapping: &TypeMapping<'_>,
        definitions: &Definitions,
    ) -> Result<String, MethodError> {
        let mut implementations = Vec::new();
        for (name, (definition, client)) in definitions {
            if self.keys.get(name).is_none_or(BTreeSet::is_empty) {
                continue;
            }
            let name = format_ident!("{name}");
            let target = if *client {
                quote! { crate::#name }
            } else {
                quote! { paperplane_types::#name }
            };
            let body = match &definition.kind {
                TypeKind::Object { fields } => self.field_work(
                    mapping,
                    &definition.name,
                    fields,
                    FieldLocation::Object,
                    &quote! { self },
                )?,
                TypeKind::Union { .. } => union_calls(
                    definition,
                    |name| self.keys.get(name).is_some_and(|keys| !keys.is_empty()),
                    |expression| !self.expression_keys(expression).is_empty(),
                    &quote! { value.apply_defaults(defaults) },
                )?,
                TypeKind::Marker => {
                    return Err(invalid(
                        &definition.name,
                        "default-bearing marker needs a manual visitor",
                    ));
                }
            };
            implementations.push(quote! {
                impl crate::defaults::ApplyDefaults for #target {
                    fn apply_defaults(&mut self, defaults: &crate::Defaults) { #body }
                }
            });
        }
        Ok(format_file(
            Path::new("defaults.rs"),
            quote! { #(#implementations)* },
        )?)
    }

    fn field_work(
        &self,
        mapping: &TypeMapping<'_>,
        parent: &str,
        fields: &[Field],
        location: FieldLocation,
        receiver: &TokenStream,
    ) -> Result<TokenStream, MethodError> {
        let mut statements = Vec::new();
        for field in fields {
            let name = field_ident(&field.name)?;
            if let Some(key) = setting(field) {
                if mapping.field(parent, field, location)?.shape != FieldShape::Optional {
                    return Err(invalid(
                        &format!("{parent}.{}", field.name),
                        "default value requires optional presence",
                    ));
                }
                let mode = key == "parse_mode";
                let default = format_ident!("{key}");
                let mut condition = quote! { #receiver.#name.is_none() };
                if mode
                    && let Some(group) = fields
                        .iter()
                        .filter_map(|field| formatted::group(fields, field))
                        .find(|group| group.mode.name == field.name)
                {
                    let entities = field_ident(&group.entities.name)?;
                    condition = if mapping.field(parent, group.entities, location)?.shape
                        == FieldShape::Sequence
                    {
                        quote! { #condition && #receiver.#entities.is_empty() }
                    } else {
                        quote! { #condition && #receiver.#entities.is_none() }
                    };
                    if !group.text.required {
                        let text = field_ident(&group.text.name)?;
                        condition = quote! { #condition && #receiver.#text.is_some() };
                    }
                }
                let assignment = if mode || key == "link_preview_options" {
                    quote! { #receiver.#name.clone_from(&defaults.#default); }
                } else {
                    quote! { #receiver.#name = defaults.#default; }
                };
                statements.push(quote! { if #condition { #assignment } });
            }
            if !self.expression_keys(&field.ty).is_empty() {
                statements.push(quote! { crate::defaults::ApplyDefaults::apply_defaults(&mut #receiver.#name, defaults); });
            }
        }
        Ok(quote! { #(#statements)* })
    }
}

fn setting(field: &Field) -> Option<&str> {
    if field.required {
        return None;
    }
    let name = if field.name == "parse_mode" || field.name.ends_with("_parse_mode") {
        "parse_mode"
    } else {
        &field.name
    };
    [
        "parse_mode",
        "link_preview_options",
        "protect_content",
        "allow_paid_broadcast",
        "disable_notification",
    ]
    .contains(&name)
    .then_some(name)
}
