mod callback;
mod commands;
mod shared;
mod states;
mod translate;

use proc_macro::TokenStream;

#[proc_macro_derive(BotCommands, attributes(paperplane, commands, command))]
pub fn bot_commands(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as syn::DeriveInput);
    commands::expand(&input)
        .unwrap_or_else(darling::Error::write_errors)
        .into()
}

#[proc_macro_derive(CallbackData, attributes(paperplane, callback))]
pub fn callback_data(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as syn::DeriveInput);
    callback::expand(&input)
        .unwrap_or_else(darling::Error::write_errors)
        .into()
}

#[proc_macro_derive(States, attributes(paperplane))]
pub fn states(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as syn::DeriveInput);
    states::expand(&input)
        .unwrap_or_else(darling::Error::write_errors)
        .into()
}

#[proc_macro]
pub fn t(input: TokenStream) -> TokenStream {
    let Some(manifest) = std::env::var_os("CARGO_MANIFEST_DIR") else {
        return syn::Error::new(
            proc_macro2::Span::call_site(),
            "t! needs CARGO_MANIFEST_DIR to find translations; build the crate with Cargo",
        )
        .into_compile_error()
        .into();
    };
    translate::expand(input.into(), std::path::Path::new(&manifest))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
