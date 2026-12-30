mod emit;
mod parse;
mod publication;

use proc_macro2::TokenStream;

pub(super) fn expand(input: &syn::DeriveInput) -> darling::Result<TokenStream> {
    let commands = parse::commands(input)?;
    Ok(emit::commands(&commands))
}
