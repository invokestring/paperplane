use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use heck::{ToSnakeCase as _, ToUpperCamelCase as _};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::formatted::builder_argument;
use super::mapping::{TypeMapping, field_ident};
use super::methods::MethodError;
use super::render::{documentation, format_file};
use super::types::constant;
use crate::spec::ir::{Spec, TypeExpr};

pub(super) fn generate(
    mapping: &TypeMapping<'_>,
    spec: &Spec,
) -> Result<BTreeMap<PathBuf, String>, MethodError> {
    let mut requests = Vec::new();
    let mut shortcuts = Vec::new();
    for method in &spec.methods {
        let payload = format_ident!("{}", method.name.to_upper_camel_case());
        let shortcut = field_ident(&method.name.to_snake_case())?;
        let mut setters = Vec::new();
        let mut parameters = Vec::new();
        let mut arguments = Vec::new();
        let mut positional_setters = Vec::new();
        for field in &method.params {
            if constant(&method.name, field)?.is_some() {
                continue;
            }
            let ident = field_ident(&field.name)?;
            let setter = if field.name == "payload" {
                format_ident!("set_payload")
            } else {
                ident.clone()
            };
            let (parameter, _) = builder_argument(
                mapping,
                &method.name,
                &method.params,
                field,
                &quote! { value },
            )?;
            if mapping.positional(&method.name, field) && field.ty != TypeExpr::True {
                parameters.push(quote! { #ident: #parameter });
            }
            if field.required && field.ty != TypeExpr::True {
                arguments.push(ident.clone());
            } else if mapping.positional(&method.name, field) && field.ty != TypeExpr::True {
                positional_setters.push(quote! { .#ident(#ident) });
            }
            let docs = documentation(&field.description, &method.name);
            setters.push(quote! {
                #docs
                #[must_use = "this returns the modified request"]
                pub fn #setter(mut self, value: #parameter) -> Self {
                    self.payload = self.payload.#ident(value);
                    self
                }
            });
        }
        requests.push(quote! { impl crate::Request<crate::#payload> { #(#setters)* } });
        let docs = documentation(&method.description, &method.name);
        let parameter_style = if parameters.len() + 1 > 7 {
            quote! { #[expect(clippy::too_many_arguments, reason = "Bot API mandatory fields retain specification order")] }
        } else {
            TokenStream::new()
        };
        shortcuts.push(quote! {
            #docs
            #[must_use = "requests do nothing until awaited"]
            #parameter_style
            pub fn #shortcut(&self, #(#parameters),*) -> crate::Request<crate::#payload> {
                crate::Request::new(self.clone(), crate::#payload::new(#(#arguments),*) #(#positional_setters)*)
            }
        });
    }
    Ok(BTreeMap::from([
        (
            PathBuf::from("requests.rs"),
            format_file(Path::new("requests.rs"), quote! { #(#requests)* })?,
        ),
        (
            PathBuf::from("bot.rs"),
            format_file(
                Path::new("bot.rs"),
                quote! { impl crate::Bot { #(#shortcuts)* } },
            )?,
        ),
    ]))
}
