use std::collections::BTreeSet;

use heck::ToUpperCamelCase as _;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::{MethodError, invalid, result_field};
use crate::codegen::mapping::{TypeMapping, primitive_union};
use crate::codegen::render::RustItem;
use crate::overrides::ResolvedOverrides;
use crate::spec::analyze::analyze_unions;
use crate::spec::ir::{Discriminator, Field, Spec, TypeDef, TypeExpr, TypeKind};

struct Group {
    variants: Vec<TypeExpr>,
    aliases: BTreeSet<String>,
    field: String,
    anchor: String,
    description: String,
    result: bool,
}

pub(super) fn items(
    spec: &Spec,
    overrides: &ResolvedOverrides,
) -> Result<Vec<RustItem>, MethodError> {
    let mapping = TypeMapping::new(spec, overrides)?;
    let groups = groups(spec, &mapping)?;
    let mut names: BTreeSet<_> = spec
        .types
        .iter()
        .map(|ty| ty.name.clone())
        .chain(
            spec.methods
                .iter()
                .map(|method| method.name.to_upper_camel_case()),
        )
        .collect();
    let mut items = Vec::new();
    for group in groups {
        let name = name(&group)?;
        if !names.insert(name.clone()) {
            return Err(invalid(
                &group.anchor,
                format!("conflicting union name {name}"),
            ));
        }
        let body = if group
            .variants
            .iter()
            .all(|variant| matches!(variant, TypeExpr::Named(_)))
        {
            named(spec, overrides, &name, &group)?.body
        } else {
            message_or_true(spec, &name, &group)?
        };
        items.push(RustItem {
            name: name.clone(),
            anchor: group.anchor.clone(),
            section: "Available methods".into(),
            description: group.description.clone(),
            body,
        });
        for alias in group.aliases.iter().filter(|alias| **alias != name) {
            if !names.insert(alias.clone()) {
                return Err(invalid(
                    &group.anchor,
                    format!("conflicting union alias {alias}"),
                ));
            }
            let alias_ident = format_ident!("{alias}");
            let ident = format_ident!("{name}");
            items.push(RustItem {
                name: alias.clone(),
                anchor: group.anchor.clone(),
                section: "Available methods".into(),
                description: group.description.clone(),
                body: quote! { pub type #alias_ident = crate::#ident; },
            });
        }
    }
    Ok(items)
}

fn groups(spec: &Spec, mapping: &TypeMapping<'_>) -> Result<Vec<Group>, MethodError> {
    let mut groups = Vec::new();
    for method in &spec.methods {
        for field in &method.params {
            collect(spec, mapping, &mut groups, &method.name, field, false)?;
        }
        collect(
            spec,
            mapping,
            &mut groups,
            &method.name,
            &result_field(method)?,
            true,
        )?;
    }
    Ok(groups)
}

pub(in crate::codegen) fn definitions(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
) -> Result<Vec<TypeDef>, MethodError> {
    groups(spec, mapping)?
        .into_iter()
        .filter(|group| {
            group
                .variants
                .iter()
                .all(|variant| matches!(variant, TypeExpr::Named(_)))
        })
        .map(|group| named_definition(&name(&group)?, &group))
        .collect()
}

fn collect(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    groups: &mut Vec<Group>,
    parent: &str,
    field: &Field,
    result: bool,
) -> Result<(), MethodError> {
    let mut expression = &field.ty;
    while let TypeExpr::Array(item) = expression {
        expression = item;
    }
    let TypeExpr::OneOf(variants) = expression else {
        return Ok(());
    };
    if primitive_union(variants, &TypeExpr::Integer, &TypeExpr::String)
        || primitive_union(variants, &TypeExpr::InputFile, &TypeExpr::String)
    {
        return Ok(());
    }
    let alias = mapping.union_name(parent, field, variants)?;
    if spec.types.iter().any(|ty| ty.name == alias) {
        return Ok(());
    }
    if let Some(group) = groups.iter_mut().find(|group| {
        group.variants.len() == variants.len()
            && group
                .variants
                .iter()
                .all(|variant| variants.contains(variant))
    }) {
        group.aliases.insert(alias);
    } else {
        groups.push(Group {
            variants: variants.clone(),
            aliases: BTreeSet::from([alias]),
            field: field.name.clone(),
            anchor: parent.into(),
            description: field.description.clone(),
            result,
        });
    }
    Ok(())
}

fn name(group: &Group) -> Result<String, MethodError> {
    if group.result {
        group
            .variants
            .iter()
            .map(|variant| match variant {
                TypeExpr::Named(name) => Ok(name.clone()),
                TypeExpr::True => Ok("True".into()),
                _ => Err(invalid(
                    &group.anchor,
                    format!("unsupported method result union {variant:?}"),
                )),
            })
            .collect::<Result<Vec<_>, _>>()
            .map(|parts| parts.join("Or"))
    } else if group.aliases.len() > 1 {
        Ok(group.field.to_upper_camel_case())
    } else {
        Ok(group
            .aliases
            .first()
            .expect("each method union has a source alias")
            .clone())
    }
}

fn named(
    spec: &Spec,
    overrides: &ResolvedOverrides,
    name: &str,
    group: &Group,
) -> Result<RustItem, MethodError> {
    let mut model = spec.clone();
    model.types.push(named_definition(name, group)?);
    analyze_unions(&mut model).map_err(crate::codegen::unions::UnionError::from)?;
    let definition = model
        .types
        .last()
        .expect("method union was appended to the model");
    let mapping = TypeMapping::new(&model, overrides)?;
    Ok(crate::codegen::unions::render_union(
        &model, &mapping, definition,
    )?)
}

fn named_definition(name: &str, group: &Group) -> Result<TypeDef, MethodError> {
    let variants = group
        .variants
        .iter()
        .map(|variant| {
            if let TypeExpr::Named(name) = variant {
                Ok(name.clone())
            } else {
                Err(invalid(
                    &group.anchor,
                    "expected named method union variant",
                ))
            }
        })
        .collect::<Result<_, _>>()?;
    Ok(TypeDef {
        name: name.into(),
        section: "Available methods".into(),
        description: String::new(),
        kind: TypeKind::Union {
            variants,
            native_forms: vec![],
            discriminator: (group.field == "reply_markup").then_some(Discriminator::Untagged),
        },
    })
}

fn message_or_true(spec: &Spec, name: &str, group: &Group) -> Result<TokenStream, MethodError> {
    if !primitive_union(
        &group.variants,
        &TypeExpr::Named("Message".into()),
        &TypeExpr::True,
    ) {
        return Err(invalid(
            &group.anchor,
            format!("unsupported mixed method union {:?}", group.variants),
        ));
    }
    let Some(TypeDef {
        kind: TypeKind::Object { fields },
        ..
    }) = spec.types.iter().find(|ty| ty.name == "Message")
    else {
        return Err(invalid(&group.anchor, "expected an object Message result"));
    };
    let required: Vec<_> = fields
        .iter()
        .filter(|field| field.required)
        .map(|field| &field.name)
        .collect();
    if required.is_empty() {
        return Err(invalid(
            &group.anchor,
            "Message result needs required fields to identify its shape",
        ));
    }
    let name = format_ident!("{name}");
    Ok(quote! {
        #[derive(Debug, Clone, PartialEq)]
        #[non_exhaustive]
        pub enum #name {
            Message(Box<crate::Message>),
            True,
            Unknown(serde_json::Value),
        }
        impl serde::Serialize for #name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where S: serde::Serializer {
                match self {
                    Self::Message(value) => serde::Serialize::serialize(value, serializer),
                    Self::True => serde::Serialize::serialize(&true, serializer),
                    Self::Unknown(value) => serde::Serialize::serialize(value, serializer),
                }
            }
        }
        impl<'de> serde::Deserialize<'de> for #name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where D: serde::Deserializer<'de> {
                let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
                match value {
                    serde_json::Value::Bool(true) => Ok(Self::True),
                    serde_json::Value::Object(ref object) if #(object.contains_key(#required))&&* => serde_json::from_value(value).map(Self::Message).map_err(serde::de::Error::custom),
                    _ => Ok(Self::Unknown(value)),
                }
            }
        }
        impl From<crate::Message> for #name {
            fn from(value: crate::Message) -> Self { Self::Message(Box::new(value)) }
        }
    })
}
