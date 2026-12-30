use std::collections::BTreeMap;

use darling::ast::Style;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;

use super::parse::{Command, Commands};
use super::publication::{Recipient, Scope, ScopeKind};

pub(super) fn commands(commands: &Commands) -> TokenStream {
    let root = &commands.root;
    let api = quote! { #root::__private };
    let name = &commands.ident;
    let branches = commands
        .variants
        .iter()
        .map(|command| branch(command, &api));
    let metadata = commands
        .variants
        .iter()
        .filter(|command| !command.hidden)
        .filter_map(|command| {
            let description = command.descriptions.iter().find(|description| {
                description.scope == Scope::default() && description.language_code.is_none()
            })?;
            let name = &command.name;
            let text = &description.text;
            Some(quote! { #api::BotCommand::new(#name, #text) })
        });
    let sets = command_sets(commands, &api);
    let extractor = crate::shared::extractor(name, &api, "typed command");
    quote! {
        impl #api::BotCommands for #name {
            fn parse(command: &#api::CommandMatch, ignore_case: bool)
                -> ::core::result::Result<::core::option::Option<Self>, #api::HandlerError>
            {
                #(#branches)*
                ::core::result::Result::Ok(::core::option::Option::None)
            }

            fn commands() -> ::std::vec::Vec<#api::BotCommand> {
                ::std::vec![#(#metadata),*]
            }

            fn command_sets() -> ::std::vec::Vec<#api::CommandSet> {
                ::std::vec![#(#sets),*]
            }
        }

        #extractor
    }
}

fn command_sets(commands: &Commands, api: &TokenStream) -> Vec<TokenStream> {
    let mut groups = BTreeMap::<(Scope, Option<String>), Vec<TokenStream>>::new();
    groups.insert((Scope::default(), None), Vec::new());
    for command in commands.variants.iter().filter(|command| !command.hidden) {
        for description in &command.descriptions {
            let name = &command.name;
            let text = &description.text;
            groups
                .entry((description.scope.clone(), description.language_code.clone()))
                .or_default()
                .push(quote! { #api::BotCommand::new(#name, #text) });
        }
    }
    groups
        .into_iter()
        .map(|((scope, language), metadata)| {
            let scope = scope_tokens(&scope, api).map(|scope| quote! { .scope(#scope) });
            let language = language.map(|language| quote! { .language_code(#language) });
            quote! { #api::CommandSet::new(::std::vec![#(#metadata),*]) #scope #language }
        })
        .collect()
}

fn scope_tokens(scope: &Scope, api: &TokenStream) -> Option<TokenStream> {
    let chat = scope.chat_id.as_ref().map(|recipient| match recipient {
        Recipient::Id(id) => quote! { #api::ChatId(#id) },
        Recipient::Username(username) => quote! { #username },
    });
    let user = scope.user_id.map(|id| quote! { #api::UserId(#id) });
    Some(match scope.kind {
        ScopeKind::Default => return None,
        ScopeKind::AllPrivateChats => quote! { #api::BotCommandScopeAllPrivateChats::new() },
        ScopeKind::AllGroupChats => quote! { #api::BotCommandScopeAllGroupChats::new() },
        ScopeKind::AllChatAdministrators => {
            quote! { #api::BotCommandScopeAllChatAdministrators::new() }
        }
        ScopeKind::Chat => quote! { #api::BotCommandScopeChat::new(#chat) },
        ScopeKind::ChatAdministrators => {
            quote! { #api::BotCommandScopeChatAdministrators::new(#chat) }
        }
        ScopeKind::ChatMember => quote! { #api::BotCommandScopeChatMember::new(#chat, #user) },
    })
}

fn branch(command: &Command, api: &TokenStream) -> TokenStream {
    let names = std::iter::once(&command.name).chain(command.aliases.iter());
    let matches = names.map(|name| quote! { command.name == #name || (ignore_case && command.name.eq_ignore_ascii_case(#name)) });
    let mut parsed = Vec::new();
    let mut values = Vec::new();
    for (index, field) in command.fields.iter().enumerate() {
        let variable = format_ident!("__paperplane_argument_{index}");
        let label = field.ident.as_ref().map_or_else(
            || (index + 1).to_string(),
            |ident| ident.unraw().to_string(),
        );
        let ty = &field.ty;
        let method = if field.rest {
            quote! { rest }
        } else {
            quote! { parse }
        };
        parsed.push(quote! { let #variable: #ty = __paperplane_arguments.#method(#label)?; });
        if let Some(ident) = &field.ident {
            values.push(quote! { #ident: #variable });
        } else {
            values.push(quote! { #variable });
        }
    }
    let ident = &command.ident;
    let value = match command.fields.style {
        Style::Struct => quote! { Self::#ident { #(#values),* } },
        Style::Tuple => quote! { Self::#ident(#(#values),*) },
        Style::Unit => quote! { Self::#ident },
    };
    let mutable = (!parsed.is_empty()).then(|| quote! { mut });
    quote! {
        if #(#matches)||* {
            let #mutable __paperplane_arguments = #api::CommandArguments::new(command);
            #(#parsed)*
            __paperplane_arguments.finish()?;
            return ::core::result::Result::Ok(::core::option::Option::Some(#value));
        }
    }
}
