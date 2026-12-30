use std::collections::BTreeSet;

use darling::{FromDeriveInput, FromField, FromVariant, ast};
use heck::ToSnakeCase;
use syn::ext::IdentExt;

use crate::shared::reject_attributes;

pub(super) struct Callback {
    pub ident: syn::Ident,
    pub root: syn::Path,
    pub prefix: String,
    pub separator: String,
    pub shape: Shape,
}

pub(super) enum Shape {
    Struct(ast::Fields<Field>),
    Enum(Vec<Variant>),
}

pub(super) struct Variant {
    pub ident: syn::Ident,
    pub wire_name: String,
    pub fields: ast::Fields<Field>,
}

#[derive(FromField)]
pub(super) struct Field {
    pub ident: Option<syn::Ident>,
    pub ty: syn::Type,
}

#[derive(FromDeriveInput)]
#[darling(attributes(callback), supports(struct_any, enum_any))]
struct Definition {
    ident: syn::Ident,
    generics: syn::Generics,
    data: ast::Data<RawVariant, Field>,
    prefix: String,
    #[darling(default = "default_separator")]
    separator: String,
}

#[derive(FromVariant)]
#[darling(attributes(callback))]
struct RawVariant {
    ident: syn::Ident,
    fields: ast::Fields<Field>,
    rename: Option<String>,
}

fn default_separator() -> String {
    ":".into()
}

pub(super) fn callback(input: &syn::DeriveInput) -> darling::Result<Callback> {
    validate_locations(input)?;
    let definition = Definition::from_derive_input(input)?;
    let root = crate::shared::crate_path(input)?;
    if !definition.generics.params.is_empty() {
        return Err(
            darling::Error::custom("CallbackData requires a concrete payload type")
                .with_span(&definition.generics),
        );
    }
    if definition.separator.is_empty() {
        return Err(
            darling::Error::custom("callback separator must be nonempty").with_span(&input.ident),
        );
    }
    validate_component(&definition.prefix, &definition.separator)
        .map_err(|error| error.with_span(&input.ident))?;
    let shape = match definition.data {
        ast::Data::Struct(fields) => Shape::Struct(fields),
        ast::Data::Enum(variants) => Shape::Enum(variants_for(
            variants,
            &definition.prefix,
            &definition.separator,
            &input.ident,
        )?),
    };
    Ok(Callback {
        ident: definition.ident,
        root,
        prefix: definition.prefix,
        separator: definition.separator,
        shape,
    })
}

fn variants_for(
    variants: Vec<RawVariant>,
    prefix: &str,
    separator: &str,
    ident: &syn::Ident,
) -> darling::Result<Vec<Variant>> {
    if variants.is_empty() {
        return Err(
            darling::Error::custom("CallbackData requires at least one enum variant")
                .with_span(ident),
        );
    }
    let mut names = BTreeSet::new();
    variants
        .into_iter()
        .map(|variant| {
            let wire_name = variant
                .rename
                .unwrap_or_else(|| variant.ident.unraw().to_string().to_snake_case());
            validate_component(&wire_name, separator)
                .map_err(|error| error.with_span(&variant.ident))?;
            if prefix.len() + separator.len() + wire_name.len() > 64 {
                return Err(darling::Error::custom(
                    "callback prefix, separator and variant name exceed 64 bytes",
                )
                .with_span(&variant.ident));
            }
            if !names.insert(wire_name.clone()) {
                return Err(darling::Error::custom(format!(
                    "duplicate callback variant name `{wire_name}`"
                ))
                .with_span(&variant.ident));
            }
            Ok(Variant {
                ident: variant.ident,
                wire_name,
                fields: variant.fields,
            })
        })
        .collect()
}

fn validate_component(value: &str, separator: &str) -> darling::Result<()> {
    if value.is_empty() || format!("{value}{separator}").find(separator) != Some(value.len()) {
        return Err(darling::Error::custom(
            "callback prefix and variant names must be nonempty and must not contain or overlap the separator",
        ));
    }
    if value.len() > 64 {
        return Err(darling::Error::custom(
            "callback prefix and variant names must not exceed 64 bytes",
        ));
    }
    Ok(())
}

fn validate_locations(input: &syn::DeriveInput) -> darling::Result<()> {
    let fields = match &input.data {
        syn::Data::Struct(data) => data.fields.iter().collect::<Vec<_>>(),
        syn::Data::Enum(data) => {
            for variant in &data.variants {
                reject_attributes(&variant.attrs, &["paperplane"])?;
            }
            data.variants
                .iter()
                .flat_map(|variant| &variant.fields)
                .collect()
        }
        syn::Data::Union(_) => {
            return Err(darling::Error::custom(
                "CallbackData can only be derived for a struct or enum",
            )
            .with_span(&input.ident));
        }
    };
    for field in fields {
        reject_attributes(&field.attrs, &["callback", "paperplane"])?;
    }
    Ok(())
}
