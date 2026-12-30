use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use heck::ToUpperCamelCase;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::mapping::{FieldLocation, FieldShape, MappingError, TypeMapping, field_ident};
use super::render::{RenderError, documentation, external_paths, format_file};
use super::updates::{UpdateError, update_fields};
use crate::fixtures::samples::{SampleError, Samples};
use crate::overrides::ResolvedOverrides;
use crate::spec::ir::{Spec, TypeDef, TypeExpr, TypeKind};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum FactoryError {
    #[error("cannot map factory types: {0}")]
    Mapping(#[from] MappingError),
    #[error("cannot generate update factories: {0}")]
    Update(#[from] UpdateError),
    #[error("cannot sample factory defaults: {0}")]
    Sample(#[from] SampleError),
    #[error("cannot render factories: {0}")]
    Render(#[from] RenderError),
    #[error("{location}: {message}")]
    Definition { location: String, message: String },
}

pub fn generate(
    spec: &Spec,
    overrides: &ResolvedOverrides,
) -> Result<BTreeMap<PathBuf, String>, FactoryError> {
    let mut types = spec.clone();
    super::compatibility::retain_user_fields(&mut types);
    let spec = &types;
    let mapping = TypeMapping::new(spec, overrides)?;
    let samples = Samples::new(spec)?;
    let fields = update_fields(definition(spec, "Update")?)?;
    let mut selected = BTreeSet::new();
    let mut names = BTreeSet::new();
    let mut factories = Vec::new();
    for (name, function) in [
        ("User", "user"),
        ("Chat", "chat"),
        ("BotFullInfo", "bot_full_info"),
    ] {
        selected.insert(name);
        names.insert(function);
        factories.push(factory(spec, &samples, name, function, None)?);
    }
    let mut checks = Vec::new();
    for field in fields.iter().filter(|field| field.name != "update_id") {
        let TypeExpr::Named(name) = &field.ty else {
            return Err(invalid(&field.name, "update payload must be named"));
        };
        if !names.insert(&field.name) {
            return Err(invalid(&field.name, "duplicate factory name"));
        }
        selected.insert(name);
        let variant = format_ident!("{}", field.name.to_upper_camel_case());
        factories.push(factory(spec, &samples, name, &field.name, Some(&variant))?);
        let test = field_ident(&format!("constructs_{}", field.name))?;
        let function = field_ident(&field.name)?;
        let key = &field.name;
        checks.push(quote! {
            #[test]
            fn #test() {
                let update = crate::fake::#function().update(37);
                assert!(matches!(&update.kind, paperplane_types::UpdateKind::#variant(_)));
                let json = serde_json::to_value(&update).unwrap();
                assert_eq!(json["update_id"], 37);
                assert!(json.get(#key).is_some());
                assert_eq!(serde_json::from_value::<paperplane_types::Update>(json).unwrap(), update);
            }
        });
    }
    let mut implementations = Vec::new();
    for name in selected {
        implementations.push(setters(&mapping, definition(spec, name)?)?);
        implementations.push(conversions(spec, name)?);
    }
    let files = [
        ("fake.rs", quote! { #(#factories)* #(#implementations)* }),
        ("checks.rs", quote! { #(#checks)* }),
        ("answers.rs", answers(spec)),
        (
            "mod.rs",
            quote! { pub(crate) mod answers; pub(crate) mod fake; #[cfg(test)] mod checks; },
        ),
    ];
    files
        .into_iter()
        .map(|(path, body)| Ok((PathBuf::from(path), format_file(Path::new(path), body)?)))
        .collect()
}

fn answer_kind(returns: Option<&TypeExpr>) -> &'static str {
    let named = |expression: &TypeExpr, name: &str| matches!(expression, TypeExpr::Named(actual) if actual == name);
    match returns {
        Some(TypeExpr::True) => "True",
        Some(expression) if named(expression, "Message") => "Message",
        Some(expression) if named(expression, "MessageId") => "MessageId",
        Some(expression) if named(expression, "User") || named(expression, "BotFullInfo") => "User",
        Some(TypeExpr::Array(item)) if named(item, "Message") => "Messages",
        Some(TypeExpr::Array(item)) if named(item, "MessageId") => "MessageIds",
        Some(TypeExpr::OneOf(options))
            if options.len() == 2
                && options.iter().any(|option| named(option, "Message"))
                && options.contains(&TypeExpr::True) =>
        {
            "MessageOrTrue"
        }
        _ => "Other",
    }
}

fn answers(spec: &Spec) -> TokenStream {
    let mut methods_by_kind = BTreeMap::<&str, Vec<&str>>::new();
    for method in &spec.methods {
        methods_by_kind
            .entry(answer_kind(method.returns.as_ref()))
            .or_default()
            .push(&method.name);
    }
    let rows = methods_by_kind.iter().map(|(kind, methods)| {
        let kind = format_ident!("{kind}");
        quote! { (crate::telegram::Answer::#kind, &[#(#methods),*]), }
    });
    quote! {
        pub(crate) const ANSWERS: &[(crate::telegram::Answer, &[&str])] = &[#(#rows)*];
    }
}

fn factory(
    spec: &Spec,
    samples: &Samples<'_>,
    name: &str,
    function: &str,
    variant: Option<&syn::Ident>,
) -> Result<TokenStream, FactoryError> {
    let ty = field_ident(name)?;
    let function = field_ident(function)?;
    let docs = documentation(&definition(spec, name)?.description, name);
    let source = sample(spec, samples, name)?.to_string();
    let (result, kind) = variant.map_or_else(
        || (quote! { crate::fake::Fake<paperplane_types::#ty> }, quote! { () }),
        |variant| (quote! { crate::fake::Event<paperplane_types::#ty> }, quote! { paperplane_types::UpdateKind::#variant as fn(Box<paperplane_types::#ty>) -> paperplane_types::UpdateKind }),
    );
    Ok(quote! {
        #docs
        #[must_use]
        pub fn #function() -> #result {
            crate::fake::from_json(#source, #kind)
        }
    })
}

fn sample(
    spec: &Spec,
    samples: &Samples<'_>,
    name: &str,
) -> Result<serde_json::Value, FactoryError> {
    let mut value = samples.for_type(name)?;
    let fields = match &definition(spec, name)?.kind {
        TypeKind::Object { fields } => fields.as_slice(),
        TypeKind::Marker => &[],
        TypeKind::Union { .. } => return Err(invalid(name, "factory payload must be an object")),
    };
    if name == "User" {
        value["is_bot"] = false.into();
    }
    if fields
        .iter()
        .any(|field| field.name == "from" && field.ty == TypeExpr::Named("User".into()))
    {
        value["from"] = sample(spec, samples, "User")?;
    }
    if name == "CallbackQuery" {
        value["message"] = sample(spec, samples, "Message")?;
    }
    Ok(value)
}

fn setters(mapping: &TypeMapping<'_>, definition: &TypeDef) -> Result<TokenStream, FactoryError> {
    let name = &definition.name;
    let ty = field_ident(name)?;
    let fields = match &definition.kind {
        TypeKind::Object { fields } => fields.as_slice(),
        TypeKind::Marker => &[],
        TypeKind::Union { .. } => return Err(invalid(name, "factory payload must be an object")),
    };
    let mut methods = Vec::new();
    for field in fields {
        if ["new", "build", "boxed", "update"].contains(&field.name.as_str()) {
            return Err(invalid(
                &format!("{name}.{}", field.name),
                "field conflicts with a factory operation",
            ));
        }
        let ident = field_ident(&field.name)?;
        let mapped = mapping.field(name, field, FieldLocation::Object)?;
        let (parameter, value) =
            super::types::argument(mapping, name, field, &field.ty, false, &quote! { value })?;
        let parameter = external_paths(parameter, &|_| "paperplane_types");
        let value = external_paths(value, &|_| "paperplane_types");
        let value = if mapped.shape == FieldShape::Optional {
            quote! { Some(#value) }
        } else {
            value
        };
        let clear_other_address = match (name.as_str(), field.name.as_str()) {
            ("CallbackQuery", "inline_message_id") => quote! { self.inner.message = None; },
            ("CallbackQuery", "message") => quote! { self.inner.inline_message_id = None; },
            _ => TokenStream::new(),
        };
        let docs = documentation(&field.description, name);
        methods.push(quote! {
            #docs
            #[must_use]
            pub fn #ident(mut self, value: #parameter) -> Self {
                #clear_other_address
                self.inner.#ident = #value;
                self
            }
        });
    }
    Ok(quote! { impl<K> crate::fake::Fake<paperplane_types::#ty, K> { #(#methods)* } })
}

fn conversions(spec: &Spec, name: &str) -> Result<TokenStream, FactoryError> {
    let ty = field_ident(name)?;
    let mut implementations = vec![quote! {
        impl<K> From<crate::fake::Fake<paperplane_types::#ty, K>> for paperplane_types::#ty {
            fn from(value: crate::fake::Fake<paperplane_types::#ty, K>) -> Self { value.build() }
        }
        impl<K> From<crate::fake::Fake<paperplane_types::#ty, K>> for Box<paperplane_types::#ty> {
            fn from(value: crate::fake::Fake<paperplane_types::#ty, K>) -> Self { value.boxed() }
        }
    }];
    for definition in &spec.types {
        let TypeKind::Union { variants, .. } = &definition.kind else {
            continue;
        };
        if !variants.iter().any(|variant| variant == name) {
            continue;
        }
        let parent = field_ident(&definition.name)?;
        let variant = field_ident(super::unions::variant_name(&definition.name, name))?;
        implementations.push(quote! {
            impl<K> From<crate::fake::Fake<paperplane_types::#ty, K>> for paperplane_types::#parent {
                fn from(value: crate::fake::Fake<paperplane_types::#ty, K>) -> Self { Self::#variant(value.boxed()) }
            }
            impl<K> From<crate::fake::Fake<paperplane_types::#ty, K>> for Box<paperplane_types::#parent> {
                fn from(value: crate::fake::Fake<paperplane_types::#ty, K>) -> Self {
                    Box::new(paperplane_types::#parent::from(value))
                }
            }
        });
    }
    Ok(quote! { #(#implementations)* })
}

fn definition<'a>(spec: &'a Spec, name: &str) -> Result<&'a TypeDef, FactoryError> {
    spec.types
        .iter()
        .find(|definition| definition.name == name)
        .ok_or_else(|| invalid(name, "missing factory type"))
}

fn invalid(location: &str, message: &str) -> FactoryError {
    FactoryError::Definition {
        location: location.into(),
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::answer_kind;
    use crate::spec::ir::TypeExpr;

    fn named(name: &str) -> TypeExpr {
        TypeExpr::Named(name.to_owned())
    }

    #[test]
    fn answer_kinds_follow_the_declared_return_type() {
        let message_or_true = TypeExpr::OneOf(vec![named("Message"), TypeExpr::True]);
        let cases = [
            (Some(TypeExpr::True), "True"),
            (Some(named("Message")), "Message"),
            (Some(named("MessageId")), "MessageId"),
            (Some(named("User")), "User"),
            (Some(named("BotFullInfo")), "User"),
            (
                Some(TypeExpr::Array(Box::new(named("Message")))),
                "Messages",
            ),
            (
                Some(TypeExpr::Array(Box::new(named("MessageId")))),
                "MessageIds",
            ),
            (Some(message_or_true), "MessageOrTrue"),
            (Some(named("ChatFullInfo")), "Other"),
            (Some(TypeExpr::Boolean), "Other"),
            (None, "Other"),
        ];
        for (returns, expected) in cases {
            assert_eq!(answer_kind(returns.as_ref()), expected, "{returns:?}");
        }
    }
}
