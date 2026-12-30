pub(super) mod unions;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use heck::ToUpperCamelCase as _;
use proc_macro2::{TokenStream, TokenTree};
use quote::{format_ident, quote};

use super::mapping::{FieldLocation, MappingError, TypeMapping, field_ident};
use super::render::{RenderError, RustItem, documentation, format_file};
use super::types::{ObjectError, builders};
use crate::overrides::ResolvedOverrides;
use crate::spec::ir::{Field, MethodDef, Spec, TypeDef, TypeKind};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MethodError {
    #[error("cannot map method types: {0}")]
    Mapping(#[from] MappingError),
    #[error("cannot generate method builders: {0}")]
    Builders(#[from] ObjectError),
    #[error("cannot generate method unions: {0}")]
    Unions(#[from] super::unions::UnionError),
    #[error("cannot render methods: {0}")]
    Render(#[from] RenderError),
    #[error("{location}: {message}")]
    Definition { location: String, message: String },
}

pub fn generate(
    spec: &Spec,
    overrides: &ResolvedOverrides,
) -> Result<BTreeMap<PathBuf, String>, MethodError> {
    let mut client = spec.clone();
    super::compatibility::retain_get_me(&mut client);
    super::compatibility::retain_text_quotations(&mut client)
        .map_err(super::unions::UnionError::from)?;
    let spec = &client;
    let mapping = TypeMapping::new(spec, overrides)?;
    let mut items = unions::items(spec, overrides)?;
    let definitions = super::uploads::definitions(&mapping, spec)?;
    let uploads = super::uploads::generate(spec, overrides, &definitions)?;
    let defaults = super::defaults::DefaultTypes::new(&mapping, spec, &definitions);
    for method in &spec.methods {
        let preparation =
            defaults.implementation(&mapping, method, uploads.methods.contains(&method.name))?;
        items.push(payload(
            &mapping,
            overrides,
            method,
            uploads.methods.contains(&method.name),
            &preparation,
        )?);
    }
    let mut known: BTreeSet<_> = spec.types.iter().map(|ty| ty.name.clone()).collect();
    known.extend(["UserId", "ChatId", "UnixTime", "Recipient", "FormattedText"].map(str::to_owned));
    known.extend(
        super::enums::string_enums(spec, overrides)
            .map_err(MappingError::from)?
            .into_iter()
            .map(|item| item.name),
    );
    let mut imported = BTreeSet::new();
    let bodies: Vec<_> = items
        .into_iter()
        .map(|item| {
            let docs = documentation(&item.description, &item.anchor);
            let body = item.body;
            imports(&body, &known, &mut imported);
            quote! { #docs #body }
        })
        .collect();
    let imports = if imported.is_empty() {
        TokenStream::new()
    } else {
        let names = imported.iter().map(|name| format_ident!("{name}"));
        quote! { use paperplane_types::{#(#names),*}; }
    };
    let path = PathBuf::from("methods.rs");
    let source = format_file(Path::new("methods.rs"), quote! { #imports #(#bodies)* })?;
    let mut files = super::requests::generate(&mapping, spec)?;
    files.insert(path, source);
    files.insert(PathBuf::from("uploads.rs"), uploads.source);
    files.insert(
        PathBuf::from("defaults.rs"),
        defaults.source(&mapping, &definitions)?,
    );
    Ok(files)
}

fn definition(method: &MethodDef) -> TypeDef {
    TypeDef {
        name: method.name.to_upper_camel_case(),
        section: method.section.clone(),
        description: method.description.clone(),
        kind: TypeKind::Object {
            fields: method.params.clone(),
        },
    }
}

fn payload(
    mapping: &TypeMapping<'_>,
    overrides: &ResolvedOverrides,
    method: &MethodDef,
    uploads: bool,
    defaults: &TokenStream,
) -> Result<RustItem, MethodError> {
    let definition = definition(method);
    let name = format_ident!("{}", definition.name);
    let mut seen = BTreeSet::new();
    let mut fields = Vec::new();
    for field in &method.params {
        let ident = field_ident(&field.name)?;
        if !seen.insert(ident.to_string()) {
            return Err(invalid(
                &method.name,
                format!("duplicate Rust field {ident}"),
            ));
        }
        let mapped = mapping.field(&method.name, field, FieldLocation::MethodParameter)?;
        let attributes = mapped.serde_attributes(&field.name);
        let ty = mapped.ty;
        let docs = documentation(&field.description, &method.name);
        fields.push(quote! { #docs #attributes pub #ident: #ty, });
    }
    let response = result_field(method)?;
    let response = mapping.value_type(&method.name, &response, &response.ty, false)?;
    let equality = if method
        .params
        .iter()
        .any(|field| mapping.graph().expression_contains_float(&field.ty))
    {
        TokenStream::new()
    } else {
        quote! { Eq, Hash, }
    };
    let builders = builders(
        mapping,
        &definition,
        &method.params,
        &method.name,
        FieldLocation::MethodParameter,
    )?;
    let redacted = super::secrets::redacting_debug(
        mapping,
        overrides,
        &name,
        &method.name,
        &method.params,
        FieldLocation::MethodParameter,
    )?;
    let derive_debug = if redacted.is_empty() {
        quote! { Debug, }
    } else {
        TokenStream::new()
    };
    let wire_name = super::compatibility::telegram_name(&method.name);
    let idempotent = if method.name.starts_with("get") {
        quote! { const IDEMPOTENT: bool = true; }
    } else {
        TokenStream::new()
    };
    let timeout_hint = timeout_hint(method);
    let preparation = if uploads {
        quote! {
            fn prepare_body(&self) -> Result<crate::HttpBody, serde_json::Error> {
                crate::multipart::prepare(self.clone())
            }
        }
    } else {
        TokenStream::new()
    };
    let callback_answer = if method.name == "answerCallbackQuery" {
        quote! {
            fn callback_answer_id(&self) -> Option<&str> {
                Some(&self.callback_query_id)
            }
            fn confirms_callback_answer(response: &Self::Response) -> bool {
                *response
            }
        }
    } else {
        TokenStream::new()
    };
    Ok(RustItem {
        name: definition.name,
        anchor: method.name.clone(),
        section: method.section.clone(),
        description: method.description.clone(),
        body: quote! {
            #[derive(#derive_debug Clone, PartialEq, #equality serde::Serialize, serde::Deserialize)]
            #[non_exhaustive]
            pub struct #name { #(#fields)* }
            #redacted
            #builders
            impl crate::Method for #name {
                const NAME: &'static str = #wire_name;
                #idempotent
                type Response = #response;
                #timeout_hint
                #callback_answer
                #preparation
                #defaults
            }
        },
    })
}

fn timeout_hint(method: &MethodDef) -> TokenStream {
    if method.name != "getUpdates" {
        return TokenStream::new();
    }
    quote! {
        fn timeout_hint(&self) -> Option<std::time::Duration> {
            self.timeout.and_then(|seconds| u64::try_from(seconds).ok())
                .map(std::time::Duration::from_secs)
        }
    }
}

pub(super) fn result_field(method: &MethodDef) -> Result<Field, MethodError> {
    Ok(Field {
        name: "result".into(),
        ty: method
            .returns
            .clone()
            .ok_or_else(|| invalid(&method.name, "missing method result"))?,
        required: true,
        description: method.description.clone(),
        constraints: vec![],
    })
}

pub(super) fn invalid(location: &str, message: impl Into<String>) -> MethodError {
    MethodError::Definition {
        location: location.into(),
        message: message.into(),
    }
}

fn imports(tokens: &TokenStream, known: &BTreeSet<String>, imported: &mut BTreeSet<String>) {
    let tokens: Vec<_> = tokens.clone().into_iter().collect();
    for window in tokens.windows(4) {
        if let [
            TokenTree::Ident(root),
            TokenTree::Punct(first),
            TokenTree::Punct(second),
            TokenTree::Ident(name),
        ] = window
            && root == "crate"
            && first.as_char() == ':'
            && second.as_char() == ':'
            && known.contains(&name.to_string())
        {
            imported.insert(name.to_string());
        }
    }
    for token in tokens {
        if let TokenTree::Group(group) = token {
            imports(&group.stream(), known, imported);
        }
    }
}
