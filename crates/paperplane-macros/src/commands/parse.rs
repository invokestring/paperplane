use std::collections::BTreeSet;

use darling::{FromDeriveInput, FromField, FromMeta, FromVariant, ast, util::Ignored};
use heck::ToSnakeCase;
use syn::ext::IdentExt;

use crate::shared::reject_attributes;

use super::publication::{Description, RawDescription, descriptions};

const COMMAND_NAME_BYTES: usize = 32;

pub(super) struct Commands {
    pub ident: syn::Ident,
    pub root: syn::Path,
    pub variants: Vec<Command>,
}

pub(super) struct Command {
    pub ident: syn::Ident,
    pub name: String,
    pub aliases: Vec<String>,
    pub descriptions: Vec<Description>,
    pub hidden: bool,
    pub fields: ast::Fields<Field>,
}

#[derive(FromField)]
#[darling(attributes(command))]
pub(super) struct Field {
    pub ident: Option<syn::Ident>,
    pub ty: syn::Type,
    #[darling(default)]
    pub rest: bool,
}

#[derive(FromDeriveInput)]
#[darling(supports(enum_any))]
struct Definition {
    ident: syn::Ident,
    generics: syn::Generics,
    data: ast::Data<Variant, Ignored>,
}

#[derive(Default, FromDeriveInput)]
#[darling(attributes(commands))]
struct Options {
    #[darling(default)]
    rename_all: RenameRule,
}

#[derive(Default, FromMeta)]
#[darling(rename_all = "snake_case")]
enum RenameRule {
    Lowercase,
    #[default]
    SnakeCase,
}

#[derive(FromVariant)]
#[darling(attributes(command))]
struct Variant {
    ident: syn::Ident,
    fields: ast::Fields<Field>,
    description: Option<String>,
    #[darling(multiple)]
    description_for: Vec<RawDescription>,
    rename: Option<String>,
    #[darling(default)]
    aliases: Vec<syn::LitStr>,
    #[darling(default)]
    hidden: bool,
}

pub(super) fn commands(input: &syn::DeriveInput) -> darling::Result<Commands> {
    validate_locations(input)?;
    let definition = Definition::from_derive_input(input)?;
    let options = Options::from_derive_input(input)?;
    if !definition.generics.params.is_empty() {
        return Err(
            darling::Error::custom("BotCommands requires a concrete command enum")
                .with_span(&definition.generics),
        );
    }
    let root = crate::shared::crate_path(input)?;
    let variants = definition
        .data
        .take_enum()
        .expect("darling validates the enum shape before command expansion");
    if variants.is_empty() {
        return Err(
            darling::Error::custom("BotCommands requires at least one command variant")
                .with_span(&definition.ident),
        );
    }
    let mut names = BTreeSet::new();
    let variants = variants
        .into_iter()
        .map(|variant| command(variant, &options, &mut names))
        .collect::<darling::Result<_>>()?;
    Ok(Commands {
        ident: definition.ident,
        root,
        variants,
    })
}

fn command(
    variant: Variant,
    options: &Options,
    names: &mut BTreeSet<String>,
) -> darling::Result<Command> {
    let aliases = variant
        .aliases
        .iter()
        .map(syn::LitStr::value)
        .collect::<Vec<_>>();
    let name = variant.rename.unwrap_or_else(|| match options.rename_all {
        RenameRule::Lowercase => variant.ident.unraw().to_string().to_lowercase(),
        RenameRule::SnakeCase => variant.ident.unraw().to_string().to_snake_case(),
    });
    for name in std::iter::once(&name).chain(aliases.iter()) {
        if name.is_empty()
            || name.len() > COMMAND_NAME_BYTES
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        {
            return Err(darling::Error::custom(
                "command names must contain 1..=32 lowercase ASCII letters, digits or underscores",
            )
            .with_span(&variant.ident));
        }
        if !names.insert(name.clone()) {
            return Err(
                darling::Error::custom(format!("duplicate command name `{name}`"))
                    .with_span(&variant.ident),
            );
        }
    }
    let descriptions = descriptions(
        variant.description,
        variant.description_for,
        variant.hidden,
        &variant.ident,
    )?;
    for (index, field) in variant.fields.iter().enumerate() {
        if field.rest && index + 1 != variant.fields.len() {
            return Err(
                darling::Error::custom("rest is only supported on the last command field")
                    .with_span(&field.ty),
            );
        }
    }
    Ok(Command {
        ident: variant.ident,
        name,
        aliases,
        descriptions,
        hidden: variant.hidden,
        fields: variant.fields,
    })
}

fn validate_locations(input: &syn::DeriveInput) -> darling::Result<()> {
    let syn::Data::Enum(data) = &input.data else {
        return Err(
            darling::Error::custom("BotCommands can only be derived for an enum")
                .with_span(&input.ident),
        );
    };
    reject_attributes(&input.attrs, &["command"])?;
    for variant in &data.variants {
        reject_attributes(&variant.attrs, &["commands", "paperplane"])?;
        for field in &variant.fields {
            reject_attributes(&field.attrs, &["commands", "paperplane"])?;
        }
    }
    Ok(())
}
