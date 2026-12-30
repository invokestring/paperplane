use std::collections::BTreeSet;

use proc_macro2::TokenStream;
use quote::quote;

use super::{UnionError, identifier, invalid, native_variant_name};
use crate::spec::ir::{TypeDef, TypeExpr};

#[derive(Debug, Default)]
pub(super) struct NativeVariants {
    pub(super) declarations: Vec<TokenStream>,
    pub(super) conversions: Vec<TokenStream>,
    pub(super) dispatch: TokenStream,
    pub(super) names: BTreeSet<String>,
}

pub(super) fn variants(
    definition: &TypeDef,
    forms: &[TypeExpr],
) -> Result<NativeVariants, UnionError> {
    let name = identifier(&definition.name)?;
    let mut result = NativeVariants::default();
    for form in forms {
        let variant = native_variant_name(form)
            .ok_or_else(|| invalid(definition, format!("unsupported native form {form:?}")))?;
        let (declaration, conversions, dispatch) = match form {
            TypeExpr::String => (
                quote! { String(String), },
                quote! {
                    impl From<String> for #name {
                        fn from(value: String) -> Self { Self::String(value) }
                    }
                    impl From<&str> for #name {
                        fn from(value: &str) -> Self { Self::String(value.to_owned()) }
                    }
                },
                quote! {
                    if let serde_json::Value::String(value) = value {
                        return Ok(Self::String(value));
                    }
                },
            ),
            TypeExpr::Array(item) if matches!(item.as_ref(), TypeExpr::Named(parent) if parent == &definition.name) => {
                (
                    quote! { Array(Vec<crate::#name>), },
                    quote! {
                        impl From<Vec<crate::#name>> for #name {
                            fn from(value: Vec<crate::#name>) -> Self { Self::Array(value) }
                        }
                    },
                    quote! {
                        if value.is_array() {
                            return serde_json::from_value(value).map(Self::Array);
                        }
                    },
                )
            }
            _ => {
                return Err(invalid(
                    definition,
                    format!("unsupported native form {form:?}"),
                ));
            }
        };
        if !result.names.insert(variant.into()) {
            return Err(invalid(
                definition,
                format!("duplicate native variant {variant}"),
            ));
        }
        result.declarations.push(declaration);
        result.conversions.push(conversions);
        result.dispatch.extend(dispatch);
    }
    Ok(result)
}
