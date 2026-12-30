use darling::ast::{Fields, Style};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;

use super::parse::{Callback, Field, Shape};

pub(super) fn callback(callback: &Callback) -> TokenStream {
    let root = &callback.root;
    let api = quote! { #root::__private };
    let name = &callback.ident;
    let prefix = &callback.prefix;
    let separator = &callback.separator;
    let packed = pack(&callback.shape);
    let unpacked = unpack(&callback.shape);
    let mutable = match &callback.shape {
        Shape::Struct(fields) if fields.is_empty() => None,
        _ => Some(quote! { mut }),
    };
    let extractor = crate::shared::extractor(name, &api, "typed callback data");
    quote! {
        impl #api::CallbackData for #name {
            fn pack(&self) -> ::core::result::Result<::std::string::String, #api::CallbackDataError> {
                let #mutable __paperplane_writer = #api::CallbackDataWriter::new(#prefix, #separator)?;
                #packed
                __paperplane_writer.finish()
            }

            fn unpack(data: &str) -> ::core::result::Result<::core::option::Option<Self>, #api::CallbackDataError> {
                let ::core::option::Option::Some(#mutable __paperplane_reader) = #api::CallbackDataReader::new(data, #prefix, #separator)? else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                #unpacked
            }
        }

        #extractor
    }
}

fn pack(shape: &Shape) -> TokenStream {
    match shape {
        Shape::Struct(fields) => pack_fields(quote! { Self }, fields),
        Shape::Enum(variants) => {
            let arms = variants.iter().map(|variant| {
                let ident = &variant.ident;
                let pattern = constructor(quote! { Self::#ident }, &variant.fields);
                let wire_name = &variant.wire_name;
                let writes = write_fields(&variant.fields);
                quote! {
                    #pattern => {
                        __paperplane_writer.push("variant", #wire_name)?;
                        #(#writes)*
                    }
                }
            });
            quote! { match self { #(#arms),* } }
        }
    }
}

fn pack_fields(path: TokenStream, fields: &Fields<Field>) -> TokenStream {
    if fields.is_empty() {
        return TokenStream::new();
    }
    let pattern = constructor(path, fields);
    let writes = write_fields(fields);
    quote! { let #pattern = self; #(#writes)* }
}

fn write_fields(fields: &Fields<Field>) -> Vec<TokenStream> {
    fields
        .iter()
        .enumerate()
        .map(|(index, field)| {
            let variable = format_ident!("__paperplane_field_{index}");
            let label = label(field, index);
            quote! { __paperplane_writer.push(#label, #variable)?; }
        })
        .collect()
}

fn unpack(shape: &Shape) -> TokenStream {
    match shape {
        Shape::Struct(fields) => read_fields(quote! { Self }, fields),
        Shape::Enum(variants) => {
            let arms = variants.iter().map(|variant| {
                let ident = &variant.ident;
                let wire_name = &variant.wire_name;
                let read = read_fields(quote! { Self::#ident }, &variant.fields);
                quote! { #wire_name => { #read } }
            });
            quote! {
                let __paperplane_variant: ::std::string::String = __paperplane_reader.parse("variant")?;
                match __paperplane_variant.as_str() {
                    #(#arms),*,
                    _ => ::core::result::Result::Ok(::core::option::Option::None)
                }
            }
        }
    }
}

fn read_fields(path: TokenStream, fields: &Fields<Field>) -> TokenStream {
    let reads = fields.iter().enumerate().map(|(index, field)| {
        let variable = format_ident!("__paperplane_field_{index}");
        let label = label(field, index);
        let ty = &field.ty;
        quote! { let #variable: #ty = __paperplane_reader.parse(#label)?; }
    });
    let value = constructor(path, fields);
    quote! {
        #(#reads)*
        __paperplane_reader.finish()?;
        ::core::result::Result::Ok(::core::option::Option::Some(#value))
    }
}

fn constructor(path: TokenStream, fields: &Fields<Field>) -> TokenStream {
    let values = fields.iter().enumerate().map(|(index, field)| {
        let variable = format_ident!("__paperplane_field_{index}");
        field.ident.as_ref().map_or_else(
            || quote! { #variable },
            |ident| quote! { #ident: #variable },
        )
    });
    match fields.style {
        Style::Unit => path,
        Style::Struct => quote! { #path { #(#values),* } },
        Style::Tuple => quote! { #path(#(#values),*) },
    }
}

fn label(field: &Field, index: usize) -> String {
    field.ident.as_ref().map_or_else(
        || (index + 1).to_string(),
        |ident| ident.unraw().to_string(),
    )
}
