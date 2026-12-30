use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use heck::ToUpperCamelCase as _;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::mapping::{TypeMapping, field_ident};
use super::methods::{MethodError, invalid};
use super::render::format_file;
use super::unions::{field_union, native_variant_name, variant_name};
use crate::overrides::ResolvedOverrides;
use crate::spec::ir::{Field, Spec, TypeDef, TypeExpr, TypeKind};

pub(super) struct Uploads {
    pub methods: BTreeSet<String>,
    pub source: String,
}

pub(super) type Definitions = BTreeMap<String, (TypeDef, bool)>;

pub(super) fn definitions(
    mapping: &TypeMapping<'_>,
    spec: &Spec,
) -> Result<Definitions, MethodError> {
    let mut definitions: BTreeMap<_, _> = spec
        .types
        .iter()
        .map(|definition| (definition.name.clone(), (definition.clone(), false)))
        .collect();
    for definition in &spec.types {
        if let TypeKind::Object { fields } = &definition.kind {
            for field in fields {
                if let Some(union) = field_union(spec, mapping, definition, field)? {
                    if let Some((existing, _)) = definitions.get(&union.name)
                        && existing.kind != union.kind
                    {
                        return Err(invalid(&union.name, "conflicting file union alternatives"));
                    }
                    definitions.insert(union.name.clone(), (union, false));
                }
            }
        }
    }
    for definition in super::methods::unions::definitions(spec, mapping)? {
        definitions.insert(definition.name.clone(), (definition, true));
    }
    Ok(definitions)
}

pub(super) fn generate(
    spec: &Spec,
    overrides: &ResolvedOverrides,
    definitions: &Definitions,
) -> Result<Uploads, MethodError> {
    let files = FileTypes::new(definitions, overrides);
    let mut implementations = Vec::new();
    for (definition, client) in definitions.values() {
        if !files.names.contains(&definition.name) || definition.name == "InputFile" {
            continue;
        }
        let name = format_ident!("{}", definition.name);
        let target = if *client {
            quote! { crate::#name }
        } else {
            quote! { paperplane_types::#name }
        };
        let body = match &definition.kind {
            TypeKind::Object { fields } => field_calls(&files, &definition.name, fields)?,
            TypeKind::Union { .. } => union_calls(
                definition,
                |name| files.names.contains(name),
                |expression| files.expression(expression),
                &quote! { value.collect_files(files) },
            )?,
            TypeKind::Marker => {
                return Err(invalid(
                    &definition.name,
                    "file-bearing marker needs a manual visitor",
                ));
            }
        };
        implementations.push(visitor(&target, &body));
    }
    let mut methods = BTreeSet::new();
    for method in &spec.methods {
        if method
            .params
            .iter()
            .any(|field| files.field(&method.name, field))
        {
            let name = format_ident!("{}", method.name.to_upper_camel_case());
            let body = field_calls(&files, &method.name, &method.params)?;
            implementations.push(visitor(&quote! { crate::#name }, &body));
            methods.insert(method.name.clone());
        }
    }
    Ok(Uploads {
        methods,
        source: format_file(Path::new("uploads.rs"), quote! { #(#implementations)* })?,
    })
}

fn visitor(target: &TokenStream, body: &TokenStream) -> TokenStream {
    quote! {
        impl crate::multipart::PrepareFiles for #target {
            fn collect_files(&mut self, files: &mut Vec<crate::MultipartFile>) {
                #body
            }
        }
    }
}

fn field_calls(
    files: &FileTypes<'_>,
    parent: &str,
    fields: &[Field],
) -> Result<TokenStream, MethodError> {
    let mut calls = Vec::new();
    for field in fields.iter().filter(|field| files.field(parent, field)) {
        let name = field_ident(&field.name)?;
        calls.push(quote! { self.#name.collect_files(files); });
    }
    Ok(quote! { #(#calls)* })
}

pub(super) fn union_calls(
    definition: &TypeDef,
    visit_named: impl Fn(&str) -> bool,
    visit_native: impl Fn(&TypeExpr) -> bool,
    call: &TokenStream,
) -> Result<TokenStream, MethodError> {
    let TypeKind::Union {
        variants,
        native_forms,
        ..
    } = &definition.kind
    else {
        return Err(invalid(&definition.name, "expected a visitor union"));
    };
    let mut names = Vec::new();
    for source in variants.iter().filter(|source| visit_named(source)) {
        let name = format_ident!("{}", variant_name(&definition.name, source));
        names.push(name);
    }
    for expression in native_forms
        .iter()
        .filter(|expression| visit_native(expression))
    {
        let name = native_variant_name(expression)
            .ok_or_else(|| invalid(&definition.name, "unsupported native file union variant"))?;
        let name = format_ident!("{name}");
        names.push(name);
    }
    if let [name] = names.as_slice() {
        Ok(quote! { if let Self::#name(value) = self { #call; } })
    } else {
        let arms = names
            .iter()
            .map(|name| quote! { Self::#name(value) => #call, });
        Ok(quote! { match self { #(#arms)* _ => {} } })
    }
}

struct FileTypes<'a> {
    names: BTreeSet<String>,
    overrides: &'a ResolvedOverrides,
}

impl<'a> FileTypes<'a> {
    fn new(
        definitions: &BTreeMap<String, (TypeDef, bool)>,
        overrides: &'a ResolvedOverrides,
    ) -> Self {
        let mut files = Self {
            names: BTreeSet::from([String::from("InputFile")]),
            overrides,
        };
        loop {
            let before = files.names.len();
            for (definition, _) in definitions.values() {
                let contains = match &definition.kind {
                    TypeKind::Object { fields } => fields
                        .iter()
                        .any(|field| files.field(&definition.name, field)),
                    TypeKind::Union {
                        variants,
                        native_forms,
                        ..
                    } => {
                        variants.iter().any(|name| files.names.contains(name))
                            || native_forms
                                .iter()
                                .any(|expression| files.expression(expression))
                    }
                    TypeKind::Marker => false,
                };
                if contains {
                    files.names.insert(definition.name.clone());
                }
            }
            if files.names.len() == before {
                break;
            }
        }
        files
    }

    fn field(&self, parent: &str, field: &Field) -> bool {
        self.overrides
            .fields
            .get(&format!("{parent}.{}", field.name))
            .is_some_and(|name| name == "InputFile")
            || self.expression(&field.ty)
    }

    fn expression(&self, expression: &TypeExpr) -> bool {
        match expression {
            TypeExpr::InputFile => true,
            TypeExpr::Named(name) => self.names.contains(name),
            TypeExpr::Array(item) => self.expression(item),
            TypeExpr::OneOf(variants) => variants.iter().any(|variant| self.expression(variant)),
            _ => false,
        }
    }
}
