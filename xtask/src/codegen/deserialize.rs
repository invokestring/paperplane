use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::mapping::{FieldLocation, FieldShape, MappingError, TypeMapping, field_ident};
use crate::spec::ir::{Field, TypeDef, TypeExpr, TypeKind};

const STACK_FIELD_BUDGET: usize = 64;

pub(super) fn uses_heap_deserializer(mapping: &TypeMapping<'_>, definition: &TypeDef) -> bool {
    matches!(&definition.kind, TypeKind::Object { fields } if fields.len() > STACK_FIELD_BUDGET
        && fields.iter().any(|field| mapping.graph().recursive_field(&definition.name, &field.ty)))
}

pub(super) fn heap_deserializer(
    mapping: &TypeMapping<'_>,
    definition: &TypeDef,
    fields: &[Field],
) -> Result<TokenStream, MappingError> {
    let name: syn::Ident =
        syn::parse_str(&definition.name).map_err(|source| MappingError::Identifier {
            name: definition.name.clone(),
            source,
        })?;
    let DeserializerFields {
        declarations,
        initializers,
        outputs,
        assignments,
        keys,
        arms,
        sequence,
        wire_fields,
    } = deserializer_fields(mapping, definition, fields)?;
    let storage = field_storage(&name, &declarations, &initializers, &outputs, &assignments);
    let optional = optional_boxed_deserializer(&name);
    let map_style = if fields.len() > 80 {
        quote! { #[expect(clippy::too_many_lines, reason = "Bot API fields each require typed deserialization")] }
    } else {
        TokenStream::new()
    };
    let sequence_style = if fields.len() > 96 {
        quote! { #[expect(clippy::too_many_lines, reason = "Serde sequence representation retains every Bot API field in specification order")] }
    } else {
        TokenStream::new()
    };
    Ok(quote! {
        impl<'de> serde::Deserialize<'de> for #name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where D: serde::Deserializer<'de> {
                Self::deserialize_boxed(deserializer).map(|value| *value)
            }
        }
        impl #name {
            #optional
            #[expect(clippy::too_many_lines, reason = "Heap visitor retains all Bot API fields without recursive stack temporaries")]
            pub(crate) fn deserialize_boxed<'de, D>(deserializer: D) -> Result<Box<Self>, D::Error>
            where D: serde::Deserializer<'de> {
                #storage
                struct OptionalBoxedSeed;
                impl<'de> serde::de::DeserializeSeed<'de> for OptionalBoxedSeed {
                    type Value = Option<Box<#name>>;
                    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
                    where D: serde::Deserializer<'de> {
                        #name::deserialize_optional_boxed(deserializer)
                    }
                }
                #[derive(serde::Deserialize)]
                #[serde(field_identifier)]
                enum Key {
                    #(#keys)*
                    #[serde(other)]
                    Unknown,
                }
                struct Visitor;
                impl<'de> serde::de::Visitor<'de> for Visitor {
                    type Value = Box<#name>;
                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        formatter.write_str(stringify!(#name))
                    }
                    #map_style
                    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
                    where A: serde::de::MapAccess<'de> {
                        let mut fields = Fields::new();
                        while let Some(key) = map.next_key()? {
                            match key {
                                #(#arms)*
                                Key::Unknown => { map.next_value::<serde::de::IgnoredAny>()?; }
                            }
                        }
                        fields.finish()
                    }
                    #sequence_style
                    fn visit_seq<A>(self, mut sequence: A) -> Result<Self::Value, A::Error>
                    where A: serde::de::SeqAccess<'de> {
                        let mut fields = Fields::new();
                        #(#sequence)*
                        fields.finish()
                    }
                }
                deserializer.deserialize_struct(stringify!(#name), &[#(#wire_fields),*], Visitor)
            }
        }
    })
}

fn optional_boxed_deserializer(name: &syn::Ident) -> TokenStream {
    quote! {
        pub(crate) fn deserialize_optional_boxed<'de, D>(deserializer: D) -> Result<Option<Box<Self>>, D::Error>
        where D: serde::Deserializer<'de> {
            struct Visitor;
            impl<'de> serde::de::Visitor<'de> for Visitor {
                type Value = Option<Box<#name>>;
                fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    formatter.write_str(concat!("optional ", stringify!(#name)))
                }
                fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> { Ok(None) }
                fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> { Ok(None) }
                fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
                where D: serde::Deserializer<'de> {
                    #name::deserialize_boxed(deserializer).map(Some)
                }
            }
            deserializer.deserialize_option(Visitor)
        }
    }
}

fn field_storage(
    name: &syn::Ident,
    declarations: &[TokenStream],
    initializers: &[TokenStream],
    outputs: &[TokenStream],
    assignments: &[TokenStream],
) -> TokenStream {
    quote! {
        struct Fields { #(#declarations)* }
        impl Fields {
            #[inline(never)]
            #[expect(clippy::too_many_lines, reason = "Wide recursive DTO fields must be initialized outside the recursive stack frame")]
            fn new() -> Box<Self> {
                Box::new(Self { #(#initializers)* })
            }
            #[inline(never)]
            #[expect(clippy::too_many_lines, reason = "Required fields are checked after recursive parsing has returned")]
            fn finish<E: serde::de::Error>(&mut self) -> Result<Box<#name>, E> {
                let mut result = Box::new(#name { #(#outputs)* });
                #(#assignments)*
                Ok(result)
            }
            #[inline(never)]
            fn read_map<'de, A, S>(slot: &mut std::cell::OnceCell<S::Value>, map: &mut A, name: &'static str, seed: S) -> Result<(), A::Error>
            where A: serde::de::MapAccess<'de>, S: serde::de::DeserializeSeed<'de> {
                if slot.get().is_some() {
                    return Err(serde::de::Error::duplicate_field(name));
                }
                *slot = std::cell::OnceCell::from(map.next_value_seed(seed)?);
                Ok(())
            }
            #[inline(never)]
            fn read_sequence<'de, A, S>(slot: &mut std::cell::OnceCell<S::Value>, sequence: &mut A, seed: S) -> Result<(), A::Error>
            where A: serde::de::SeqAccess<'de>, S: serde::de::DeserializeSeed<'de> {
                if let Some(value) = sequence.next_element_seed(seed)? {
                    *slot = std::cell::OnceCell::from(value);
                }
                Ok(())
            }
        }
    }
}

struct DeserializerFields {
    declarations: Vec<TokenStream>,
    initializers: Vec<TokenStream>,
    outputs: Vec<TokenStream>,
    assignments: Vec<TokenStream>,
    keys: Vec<TokenStream>,
    arms: Vec<TokenStream>,
    sequence: Vec<TokenStream>,
    wire_fields: Vec<String>,
}

fn deserializer_fields(
    mapping: &TypeMapping<'_>,
    definition: &TypeDef,
    fields: &[Field],
) -> Result<DeserializerFields, MappingError> {
    let mut declarations = Vec::new();
    let mut initializers = Vec::new();
    let mut outputs = Vec::new();
    let mut assignments = Vec::new();
    let mut keys = Vec::new();
    let mut arms = Vec::new();
    let mut sequence = Vec::new();
    let mut wire_fields = Vec::new();
    for (index, field) in fields.iter().enumerate() {
        let ident = field_ident(&field.name)?;
        let key = format_ident!("F{index}");
        let wire = &field.name;
        let mapped = mapping.field(&definition.name, field, FieldLocation::Object)?;
        let sparse = mapped.shape == FieldShape::Optional
            && matches!(&field.ty, TypeExpr::Named(target) if !mapping.graph().recursive_edge(&definition.name, target));
        let ty = if sparse {
            let inner = mapped.value_ty;
            quote! { Option<Box<#inner>> }
        } else {
            mapped.ty
        };
        let seed = if field.ty == TypeExpr::Named(definition.name.clone())
            && mapped.shape == FieldShape::Optional
        {
            quote! { OptionalBoxedSeed }
        } else {
            quote! { std::marker::PhantomData::<#ty> }
        };
        let value = if mapped.shape == FieldShape::Value {
            quote! { self.#ident.take().ok_or_else(|| serde::de::Error::missing_field(#wire))? }
        } else {
            let present = if sparse {
                quote! { value.map(|item| *item) }
            } else {
                quote! { value }
            };
            assignments.push(quote! {
                if let Some(value) = self.#ident.take() {
                    result.#ident = #present;
                }
            });
            match mapped.shape {
                FieldShape::Optional => quote! { None },
                FieldShape::Flag => quote! { false },
                FieldShape::Sequence => quote! { Vec::new() },
                FieldShape::Value => unreachable!(),
            }
        };
        declarations.push(quote! { #ident: std::cell::OnceCell<#ty>, });
        initializers.push(quote! { #ident: std::cell::OnceCell::new(), });
        outputs.push(quote! { #ident: #value, });
        keys.push(quote! { #[serde(rename = #wire)] #key, });
        arms.push(quote! {
            Key::#key => { Fields::read_map(&mut fields.#ident, &mut map, #wire, #seed)?; }
        });
        sequence.push(quote! { Fields::read_sequence(&mut fields.#ident, &mut sequence, #seed)?; });
        wire_fields.push(wire.clone());
    }
    Ok(DeserializerFields {
        declarations,
        initializers,
        outputs,
        assignments,
        keys,
        arms,
        sequence,
        wire_fields,
    })
}
