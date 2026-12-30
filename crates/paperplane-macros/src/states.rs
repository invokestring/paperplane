use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;

pub(super) fn expand(input: &syn::DeriveInput) -> darling::Result<TokenStream> {
    let syn::Data::Enum(data) = &input.data else {
        return Err(
            darling::Error::custom("States can only be derived for an enum")
                .with_span(&input.ident),
        );
    };
    if !input.generics.params.is_empty() {
        return Err(
            darling::Error::custom("States requires a concrete state enum")
                .with_span(&input.generics),
        );
    }
    let root = crate::shared::crate_path(input)?;
    if data.variants.is_empty() {
        return Err(
            darling::Error::custom("States requires at least one variant").with_span(&input.ident),
        );
    }
    for variant in &data.variants {
        crate::shared::reject_attributes(&variant.attrs, &["paperplane"])?;
        if !matches!(variant.fields, syn::Fields::Unit) {
            return Err(darling::Error::custom(
                "States variants must be unit variants; store data in Fsm<S, D>",
            )
            .with_span(&variant.fields));
        }
    }
    let api = quote! { #root::__private };
    let name = &input.ident;
    let group = name.unraw().to_string();
    let variants = data
        .variants
        .iter()
        .map(|variant| (&variant.ident, format!("{group}:{}", variant.ident.unraw())))
        .collect::<Vec<_>>();
    let state_names = variants
        .iter()
        .map(|(variant, wire)| quote! { Self::#variant => #wire });
    let from_names = variants
        .iter()
        .map(|(variant, wire)| quote! { #wire => ::core::option::Option::Some(Self::#variant) });
    Ok(quote! {
        impl #api::States for #name {
            fn group_name() -> &'static str { #group }

            fn state_name(&self) -> &'static str {
                match self { #(#state_names),* }
            }

            fn from_state_name(name: &str) -> ::core::option::Option<Self> {
                match name { #(#from_names),*, _ => ::core::option::Option::None }
            }
        }
    })
}
