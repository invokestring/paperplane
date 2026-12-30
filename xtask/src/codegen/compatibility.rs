use proc_macro2::TokenStream;
use quote::quote;

use crate::spec::analyze::{AnalysisError, analyze_unions};
use crate::spec::ir::{Spec, TypeExpr, TypeKind};

const QUOTATIONS: [(&str, &str); 2] = [
    (
        "RichBlockExpandableBlockQuotation",
        "RichBlockExpandableBlockQuotationWithBlocks",
    ),
    (
        "InputRichBlockExpandableBlockQuotation",
        "InputRichBlockExpandableBlockQuotationWithBlocks",
    ),
];

pub fn binding(name: &str) -> &str {
    if name == "GetMe" {
        return "GetMeFull";
    }
    QUOTATIONS
        .iter()
        .find(|(source, _)| *source == name)
        .map_or(name, |(_, rust)| rust)
}

pub(super) fn quotation_serde(name: &str) -> TokenStream {
    if name == "InputRichBlockExpandableBlockQuotation" {
        quote! { #[serde(try_from = "crate::quotation::TextQuotation", into = "crate::InputRichBlockExpandableBlockQuotationWithBlocks")] }
    } else {
        TokenStream::new()
    }
}

pub(super) fn telegram_name(name: &str) -> &str {
    if name == "getMeFull" {
        return "getMe";
    }
    QUOTATIONS
        .iter()
        .find(|(_, rust)| *rust == name)
        .map_or(name, |(source, _)| source)
}

pub(super) fn retain_user_fields(spec: &mut Spec) {
    let Some(info) = spec.types.iter().find(|ty| ty.name == "BotFullInfo") else {
        return;
    };
    let TypeKind::Object { fields } = &info.kind else {
        return;
    };
    let mut settings = fields.clone();
    if let Some(user) = spec.types.iter_mut().find(|ty| ty.name == "User")
        && let TypeKind::Object { fields } = &mut user.kind
    {
        settings.retain(|setting| !fields.iter().any(|field| field.name == setting.name));
        for field in &mut settings {
            field.required = false;
        }
        fields.extend(settings);
    }
}

pub(super) fn retain_text_quotations(spec: &mut Spec) -> Result<(), AnalysisError> {
    for (name, blocks_name) in QUOTATIONS {
        let Some(quote) = spec.types.iter_mut().find(|ty| ty.name == name) else {
            continue;
        };
        let mut blocks = quote.clone();
        let TypeKind::Object { fields } = &mut quote.kind else {
            continue;
        };
        let Some(content) = fields.iter_mut().find(|field| field.name == "blocks") else {
            continue;
        };
        content.name = "text".into();
        content.ty = TypeExpr::Named("RichText".into());
        blocks.name = blocks_name.into();
        for ty in &mut spec.types {
            if let TypeKind::Union {
                variants,
                discriminator,
                ..
            } = &mut ty.kind
                && variants.iter().any(|variant| variant == name)
            {
                variants.push(blocks_name.into());
                *discriminator = None;
            }
        }
        spec.types.push(blocks);
    }
    analyze_unions(spec)
}

pub(super) fn retain_get_me(spec: &mut Spec) {
    if let Some(method) = spec
        .methods
        .iter_mut()
        .find(|method| method.name == "getMe")
        && matches!(&method.returns, Some(TypeExpr::Named(name)) if name == "BotFullInfo")
    {
        let mut full = method.clone();
        full.name = "getMeFull".into();
        method.returns = Some(TypeExpr::Named("User".into()));
        method.description = method
            .description
            .replace("BotFullInfo", "User")
            .replace("#botfullinfo", "#user");
        spec.methods.push(full);
    }
}
