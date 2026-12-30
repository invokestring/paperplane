use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use quote::ToTokens;
use syn::{Fields, Item, Visibility};

use super::CoverageError;

#[derive(Default)]
pub(super) struct Sources {
    pub objects: BTreeMap<String, Object>,
    pub enums: BTreeMap<String, BTreeMap<String, String>>,
    pub methods: BTreeMap<String, Method>,
}

pub(super) struct Object {
    pub fields: BTreeMap<String, Field>,
    pub tuple: Vec<(String, bool)>,
}

pub(super) struct Field {
    pub ty: String,
    pub wire_name: String,
    pub public: bool,
    pub skipped: bool,
}

pub(super) struct Method {
    pub name: Option<String>,
    pub response: Option<String>,
}

pub(super) fn canonical(tokens: impl ToTokens) -> String {
    tokens
        .to_token_stream()
        .to_string()
        .replace(' ', "")
        .replace("paperplane_types::", "")
        .replace("crate::", "")
}

impl Sources {
    pub(super) fn read(root: &Path, names: &BTreeSet<String>) -> Result<Self, CoverageError> {
        let mut sources = Self::default();
        sources.directory(root, names)?;
        Ok(sources)
    }

    fn directory(&mut self, root: &Path, names: &BTreeSet<String>) -> Result<(), CoverageError> {
        let entries = std::fs::read_dir(root).map_err(|source| CoverageError::Read {
            path: root.into(),
            source,
        })?;
        let mut paths = Vec::new();
        for entry in entries {
            paths.push(
                entry
                    .map_err(|source| CoverageError::Read {
                        path: root.into(),
                        source,
                    })?
                    .path(),
            );
        }
        paths.sort();
        for path in paths {
            if path.is_dir() {
                self.directory(&path, names)?;
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let source =
                    std::fs::read_to_string(&path).map_err(|source| CoverageError::Read {
                        path: path.clone(),
                        source,
                    })?;
                let syntax = syn::parse_file(&source).map_err(|source| CoverageError::Syntax {
                    path: path.clone(),
                    source,
                })?;
                self.items(syntax.items, names)
                    .map_err(|source| CoverageError::Syntax { path, source })?;
            }
        }
        Ok(())
    }

    fn items(&mut self, items: Vec<Item>, names: &BTreeSet<String>) -> syn::Result<()> {
        for item in items {
            match item {
                Item::Struct(item)
                    if names.contains(&item.ident.to_string())
                        && matches!(item.vis, Visibility::Public(_)) =>
                {
                    let fields = item
                        .fields
                        .iter()
                        .filter_map(|field| field.ident.as_ref().map(|ident| (ident, field)))
                        .map(|(ident, field)| Ok((ident.to_string(), Field::parse(field)?)))
                        .collect::<syn::Result<_>>()?;
                    let tuple = item
                        .fields
                        .iter()
                        .filter(|field| field.ident.is_none())
                        .map(|field| {
                            (
                                canonical(&field.ty),
                                matches!(field.vis, Visibility::Public(_)),
                            )
                        })
                        .collect();
                    self.objects
                        .insert(item.ident.to_string(), Object { fields, tuple });
                }
                Item::Enum(item)
                    if names.contains(&item.ident.to_string())
                        && matches!(item.vis, Visibility::Public(_)) =>
                {
                    let variants = item
                        .variants
                        .into_iter()
                        .map(|variant| {
                            let ty = match variant.fields {
                                Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                                    canonical(&fields.unnamed[0].ty)
                                }
                                _ => String::new(),
                            };
                            (variant.ident.to_string(), ty)
                        })
                        .collect();
                    self.enums.insert(item.ident.to_string(), variants);
                }
                Item::Impl(item)
                    if item.trait_.as_ref().is_some_and(|(path, _)| {
                        path.segments
                            .last()
                            .is_some_and(|segment| segment.ident == "Method")
                    }) =>
                {
                    let target = canonical(&item.self_ty);
                    if names.contains(&target) {
                        let mut method = Method {
                            name: None,
                            response: None,
                        };
                        for member in item.items {
                            match member {
                                syn::ImplItem::Const(member) if member.ident == "NAME" => {
                                    if let syn::Expr::Lit(syn::ExprLit {
                                        lit: syn::Lit::Str(value),
                                        ..
                                    }) = member.expr
                                    {
                                        method.name = Some(value.value());
                                    }
                                }
                                syn::ImplItem::Type(member) if member.ident == "Response" => {
                                    method.response = Some(canonical(member.ty));
                                }
                                _ => {}
                            }
                        }
                        self.methods.insert(target, method);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}

impl Field {
    fn parse(field: &syn::Field) -> syn::Result<Self> {
        let mut result = Self {
            ty: canonical(&field.ty),
            wire_name: field
                .ident
                .as_ref()
                .expect("only named fields are inspected")
                .to_string()
                .trim_start_matches("r#")
                .into(),
            public: matches!(field.vis, Visibility::Public(_)),
            skipped: false,
        };
        for attribute in field
            .attrs
            .iter()
            .filter(|attribute| attribute.path().is_ident("serde"))
        {
            attribute.parse_nested_meta(|meta| {
                if meta.path.is_ident("rename") {
                    result.wire_name = meta.value()?.parse::<syn::LitStr>()?.value();
                } else if meta.input.peek(syn::Token![=]) {
                    let _: syn::Expr = meta.value()?.parse()?;
                } else if meta.path.is_ident("skip")
                    || meta.path.is_ident("skip_serializing")
                    || meta.path.is_ident("skip_deserializing")
                {
                    result.skipped = true;
                }
                Ok(())
            })?;
        }
        Ok(result)
    }
}
