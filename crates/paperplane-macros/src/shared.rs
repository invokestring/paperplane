use darling::FromDeriveInput;
use proc_macro2::TokenStream;
use quote::quote;

#[derive(FromDeriveInput)]
#[darling(attributes(paperplane))]
struct CrateOptions {
    #[darling(rename = "crate")]
    crate_path: Option<syn::Path>,
}

pub(super) fn crate_path(input: &syn::DeriveInput) -> darling::Result<syn::Path> {
    let root = CrateOptions::from_derive_input(input)?
        .crate_path
        .unwrap_or_else(|| syn::parse_quote!(::paperplane));
    if root
        .segments
        .iter()
        .any(|segment| !matches!(segment.arguments, syn::PathArguments::None))
    {
        return Err(darling::Error::custom(
            "crate must be a module path without generic arguments",
        )
        .with_span(&root));
    }
    Ok(root)
}

pub(super) fn extractor(name: &syn::Ident, api: &TokenStream, field: &str) -> TokenStream {
    quote! {
        impl #api::FromContext for #name {
            fn from_context(context: &#api::Context)
                -> impl ::core::future::Future<Output = ::core::result::Result<Self, #api::Rejection>> + ::core::marker::Send
            {
                ::core::future::poll_fn(move |_| {
                    ::core::task::Poll::Ready(context.extensions().get::<Self>().cloned().ok_or(
                        #api::Rejection::MissingField { field: #field }
                    ))
                })
            }
        }
    }
}

pub(super) fn reject_attributes(
    attributes: &[syn::Attribute],
    names: &[&str],
) -> darling::Result<()> {
    for attribute in attributes {
        if names.iter().any(|name| attribute.path().is_ident(name)) {
            return Err(
                darling::Error::custom("attribute is not supported at this location")
                    .with_span(attribute),
            );
        }
    }
    Ok(())
}
