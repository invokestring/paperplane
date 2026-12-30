mod emit;
mod parse;

use proc_macro2::TokenStream;

pub(super) fn expand(input: &syn::DeriveInput) -> darling::Result<TokenStream> {
    let callback = parse::callback(input)?;
    Ok(emit::callback(&callback))
}
