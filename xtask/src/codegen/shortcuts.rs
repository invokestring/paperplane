mod paths;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use heck::{ToSnakeCase as _, ToUpperCamelCase as _};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::formatted::builder_argument;
use super::mapping::{TypeMapping, field_ident};
use super::methods::{MethodError, invalid};
use super::render::{documentation, format_file};
use super::types::constant;
use crate::overrides::{Binding, ResolvedOverrides, Shortcut};
use crate::spec::ir::{MethodDef, Spec, TypeExpr};

pub fn generate(
    spec: &Spec,
    overrides: &ResolvedOverrides,
) -> Result<BTreeMap<PathBuf, String>, MethodError> {
    let mapping = TypeMapping::new(spec, overrides)?;
    let mut type_names: BTreeSet<_> = spec
        .types
        .iter()
        .map(|definition| definition.name.clone())
        .collect();
    type_names.extend(
        super::enums::names(spec, overrides)
            .map_err(super::mapping::MappingError::from)?
            .into_values(),
    );
    type_names.extend(overrides.fields.values().cloned());
    type_names
        .extend(["FormattedText", "Recipient", "ChatId", "UserId", "UnixTime"].map(str::to_owned));
    let mut implementations = BTreeMap::<_, Vec<_>>::new();
    for (target, shortcut) in &overrides.shortcuts {
        let (event, name) = target
            .split_once('.')
            .ok_or_else(|| invalid(target, "expected Event.name"))?;
        let method = spec
            .methods
            .iter()
            .find(|method| method.name == shortcut.method)
            .ok_or_else(|| invalid(target, "unknown method"))?;
        implementations
            .entry(event)
            .or_default()
            .push(shortcut_method(
                spec,
                &mapping,
                &type_names,
                event,
                name,
                method,
                shortcut,
            )?);
    }
    let implementations = implementations.into_iter().map(|(event, methods)| {
        let event = format_ident!("{event}");
        quote! { impl crate::Ctx<paperplane_types::#event> { #(#methods)* } }
    });
    let path = PathBuf::from("shortcuts.rs");
    Ok(BTreeMap::from([(
        path.clone(),
        format_file(&path, quote! { #(#implementations)* })?,
    )]))
}

fn shortcut_method(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    type_names: &BTreeSet<String>,
    event: &str,
    name: &str,
    method: &MethodDef,
    shortcut: &Shortcut,
) -> Result<TokenStream, MethodError> {
    let mut parameters = Vec::new();
    let mut arguments = Vec::new();
    let mut setters = Vec::new();
    let mut callback_chat = None;
    for field in &method.params {
        if constant(&method.name, field)?.is_some() {
            continue;
        }
        let required = mapping.positional(&method.name, field) && field.ty != TypeExpr::True;
        let ident = field_ident(&field.name)?;
        if let Some(binding) = shortcut.bindings.get(&field.name) {
            let value = bound_value(spec, mapping, event, binding)?;
            if required {
                let path = match binding {
                    Binding::Field { field } => format!("{event}.{field}"),
                    Binding::Constant { .. } => field.name.clone(),
                };
                let argument = required_value(value, shortcut.fallible, &path, &field.name)?;
                if shortcut.ephemeral
                    && event == "CallbackQuery"
                    && field.name == "chat_id"
                    && !field.required
                {
                    callback_chat = Some((arguments.len(), argument));
                } else {
                    arguments.push(argument);
                }
            } else {
                let expression = value.expression;
                setters.push(if value.optional {
                    quote! { if let Some(value) = #expression { request = request.#ident(value); } }
                } else {
                    quote! { request = request.#ident(#expression); }
                });
            }
        } else if required || shortcut.parameters.contains(&field.name) {
            let (ty, _) = builder_argument(
                mapping,
                &method.name,
                &method.params,
                field,
                &quote! { value },
            )?;
            let ty = external_types(ty, type_names);
            parameters.push(quote! { #ident: #ty });
            if required {
                arguments.push(quote! { #ident });
            } else {
                setters.push(quote! { request = request.#ident(#ident); });
            }
        }
    }
    if shortcut.reply {
        setters.push(quote! { request = request.reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id)); });
    }
    if shortcut.ephemeral {
        setters.push(ephemeral_setter(spec, mapping, event, shortcut.fallible)?);
    }
    let shortcut_name = field_ident(name)?;
    let bot_method = field_ident(&method.name.to_snake_case())?;
    let payload = format_ident!("{}", method.name.to_upper_camel_case());
    let inline = callback_chat.map(|(position, chat)| {
        let reply = inline_ephemeral_reply(&payload, &arguments);
        arguments.insert(position, chat);
        reply
    });
    let body = if setters.is_empty() {
        quote! { self.bot().#bot_method(#(#arguments),*) }
    } else {
        quote! {
            #inline
            let mut request = self.bot().#bot_method(#(#arguments),*);
            #(#setters)*
            request
        }
    };
    let (result, body) = if shortcut.fallible {
        (
            quote! { Result<paperplane_client::Request<paperplane_client::#payload>, crate::Rejection> },
            quote! { Ok({ #body }) },
        )
    } else {
        (
            quote! { paperplane_client::Request<paperplane_client::#payload> },
            body,
        )
    };
    let docs = documentation(&method.description, &method.name);
    Ok(quote! {
        #docs
        #[must_use = "requests do nothing until awaited"]
        pub fn #shortcut_name(&self, #(#parameters),*) -> #result {
            #body
        }
    })
}

fn bound_value(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    event: &str,
    binding: &Binding,
) -> Result<paths::BoundValue, MethodError> {
    match binding {
        Binding::Field { field } => paths::field(spec, mapping, event, field),
        Binding::Constant { value } => Ok(paths::BoundValue {
            expression: literal(value)?,
            optional: false,
        }),
    }
}

fn inline_ephemeral_reply(payload: &proc_macro2::Ident, arguments: &[TokenStream]) -> TokenStream {
    quote! {
        if self.inline_message_id.is_some() && self.message.is_none() {
            let parameters = paperplane_types::EphemeralMessageParameters::new()
                .callback_query_id(self.id.clone());
            let payload = paperplane_client::#payload::new(#(#arguments),*)
                .ephemeral_message_parameters(parameters);
            return Ok(paperplane_client::Request::new(self.bot().clone(), payload));
        }
    }
}

fn required_value(
    value: paths::BoundValue,
    fallible: bool,
    path: &str,
    parameter: &str,
) -> Result<TokenStream, MethodError> {
    let expression = value.expression;
    if !value.optional {
        return Ok(expression);
    }
    if !fallible {
        return Err(invalid(
            parameter,
            "optional event path cannot supply a required parameter",
        ));
    }
    Ok(quote! { (#expression).ok_or(crate::Rejection::MissingField { field: #path })? })
}

fn ephemeral_setter(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    event: &str,
    fallible: bool,
) -> Result<TokenStream, MethodError> {
    let receiver = required_value(
        paths::field(spec, mapping, event, "from.id")?,
        fallible,
        &format!("{event}.from.id"),
        "ephemeral_message_parameters",
    )?;
    let callback =
        (event == "CallbackQuery").then(|| quote! { .callback_query_id(self.id.clone()) });
    let receiver_required = spec.types.iter().any(|definition| {
        definition.name == "EphemeralMessageParameters"
            && matches!(&definition.kind, crate::spec::ir::TypeKind::Object { fields }
                if fields.iter().any(|field| field.name == "receiver_user_id" && field.required))
    });
    let parameters = if receiver_required {
        quote! { paperplane_types::EphemeralMessageParameters::new(#receiver) }
    } else {
        quote! { paperplane_types::EphemeralMessageParameters::new().receiver_user_id(#receiver) }
    };
    Ok(quote! {
        request = request.ephemeral_message_parameters(
            #parameters #callback
        );
    })
}

fn external_types(tokens: TokenStream, type_names: &BTreeSet<String>) -> TokenStream {
    super::render::external_paths(tokens, &|name| {
        if type_names.contains(name) {
            "paperplane_types"
        } else {
            "paperplane_client"
        }
    })
}

fn literal(value: &serde_json::Value) -> Result<TokenStream, MethodError> {
    match value {
        serde_json::Value::Bool(value) => Ok(quote! { #value }),
        serde_json::Value::String(value) => Ok(quote! { #value }),
        serde_json::Value::Number(value) => {
            if let Some(value) = value.as_i64() {
                Ok(quote! { #value })
            } else if let Some(value) = value.as_f64() {
                Ok(quote! { #value })
            } else {
                Err(invalid("shortcut", "unsupported numeric constant"))
            }
        }
        serde_json::Value::Array(values) => {
            let values = values.iter().map(literal).collect::<Result<Vec<_>, _>>()?;
            Ok(quote! { [#(#values),*] })
        }
        _ => Err(invalid("shortcut", "unsupported constant")),
    }
}
