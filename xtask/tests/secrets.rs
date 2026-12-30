use std::collections::BTreeSet;
use std::path::Path;

use quote::ToTokens;
use xtask::codegen::methods::generate;
use xtask::overrides::Overrides;
use xtask::spec::ir::Spec;
use xtask::spec::parse::parse;

const PLACEHOLDER: &str = "\"<redacted>\"";

fn snapshot() -> Spec {
    parse(include_str!("../../spec/bot-api.html")).unwrap()
}

fn workspace() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn compact(tokens: &impl ToTokens) -> String {
    tokens
        .to_token_stream()
        .to_string()
        .split_whitespace()
        .collect()
}

fn payload_structs(source: &str) -> Vec<syn::ItemStruct> {
    syn::parse_file(source)
        .unwrap()
        .items
        .into_iter()
        .filter_map(|item| match item {
            syn::Item::Struct(item) => Some(item),
            _ => None,
        })
        .collect()
}

fn derives_debug(item: &syn::ItemStruct) -> bool {
    item.attrs.iter().any(|attribute| {
        attribute.path().is_ident("derive") && compact(&attribute.meta).contains("Debug")
    })
}

fn debug_implementation(source: &str, name: &str) -> Option<String> {
    syn::parse_file(source)
        .unwrap()
        .items
        .into_iter()
        .find_map(|item| match item {
            syn::Item::Impl(mut item)
                if item
                    .trait_
                    .as_ref()
                    .is_some_and(|(path, _)| compact(path).ends_with("fmt::Debug"))
                    && compact(&item.self_ty) == name =>
            {
                for member in &mut item.items {
                    let syn::ImplItem::Fn(function) = member else {
                        continue;
                    };
                    for statement in &mut function.block.stmts {
                        if let syn::Stmt::Expr(expression, _) = statement {
                            strip_trailing_call_commas(expression);
                        }
                    }
                }
                Some(compact(&item))
            }
            _ => None,
        })
}

fn strip_trailing_call_commas(mut expression: &mut syn::Expr) {
    while let syn::Expr::MethodCall(call) = expression {
        call.args.pop_punct();
        expression = &mut call.receiver;
    }
}

#[test]
fn only_payloads_with_secret_fields_replace_the_derived_debug() {
    let parsed = xtask::spec::snapshot::load(workspace()).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let source = &files[Path::new("methods.rs")];
    let redacting: BTreeSet<_> = payload_structs(source)
        .iter()
        .filter(|item| !derives_debug(item))
        .map(|item| item.ident.to_string())
        .collect();
    assert_eq!(
        redacting,
        BTreeSet::from([
            "CreateInvoiceLink".to_owned(),
            "SendInvoice".to_owned(),
            "SetWebhook".to_owned(),
        ])
    );
    for name in &redacting {
        assert!(debug_implementation(source, name).is_some(), "{name}");
    }
}

#[test]
fn the_generated_debug_hides_only_the_secret_value() {
    let parsed = xtask::spec::snapshot::load(workspace()).unwrap();
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let implementation =
        debug_implementation(&files[Path::new("methods.rs")], "SetWebhook").unwrap();
    assert!(
        implementation.contains(&format!(
            ".field(\"secret_token\",&self.secret_token.as_ref().map(|_|{PLACEHOLDER}))"
        )),
        "{implementation}"
    );
    assert!(
        implementation.contains(".field(\"url\",&self.url)"),
        "{implementation}"
    );
    assert!(
        implementation.contains(".field(\"ip_address\",&self.ip_address)"),
        "{implementation}"
    );
}

#[test]
fn a_required_secret_parameter_is_replaced_without_inspecting_the_value() {
    let mut parsed = xtask::spec::snapshot::load(workspace()).unwrap();
    parsed
        .overrides
        .secret_fields
        .insert("setWebhook.url".to_owned());
    let files = generate(&parsed.spec, &parsed.overrides).unwrap();
    let implementation =
        debug_implementation(&files[Path::new("methods.rs")], "SetWebhook").unwrap();
    assert!(
        implementation.contains(&format!(".field(\"url\",&{PLACEHOLDER})")),
        "{implementation}"
    );
    assert!(
        implementation.contains(".field(\"max_connections\",&self.max_connections)"),
        "{implementation}"
    );
}

#[test]
fn only_the_invoice_content_replaces_the_derived_debug_among_generated_types() {
    let parsed = xtask::spec::snapshot::load(workspace()).unwrap();
    let files = xtask::codegen::generate(&parsed.spec, &parsed.overrides).unwrap();
    let mut redacting = BTreeSet::new();
    for source in files.values() {
        redacting.extend(
            payload_structs(source)
                .iter()
                .filter(|item| !derives_debug(item))
                .map(|item| item.ident.to_string()),
        );
    }
    assert_eq!(
        redacting,
        BTreeSet::from(["InputInvoiceMessageContent".to_owned()])
    );
}

#[test]
fn a_secret_object_field_also_replaces_the_derived_debug() {
    let mut parsed = xtask::spec::snapshot::load(workspace()).unwrap();
    parsed
        .overrides
        .secret_fields
        .insert("WebhookInfo.ip_address".to_owned());
    let files = xtask::codegen::generate(&parsed.spec, &parsed.overrides).unwrap();
    let source = files
        .values()
        .find(|source| source.contains("pub struct WebhookInfo"))
        .unwrap();
    let implementation = debug_implementation(source, "WebhookInfo").unwrap();
    assert!(
        implementation.contains(&format!(
            ".field(\"ip_address\",&self.ip_address.as_ref().map(|_|{PLACEHOLDER}))"
        )),
        "{implementation}"
    );
    assert!(
        implementation.contains(".field(\"url\",&self.url)"),
        "{implementation}"
    );
    assert!(
        payload_structs(source)
            .iter()
            .filter(|item| item.ident == "WebhookInfo")
            .all(|item| !derives_debug(item))
    );
}

#[test]
fn the_checked_in_overrides_mark_every_specification_secret() {
    let mut spec = snapshot();
    let overrides = Overrides::from_toml(include_str!("../../codegen/overrides.toml")).unwrap();
    let resolved = overrides.resolve(&mut spec).unwrap();
    assert_eq!(
        resolved.secret_fields,
        BTreeSet::from([
            "InputInvoiceMessageContent.provider_token".to_owned(),
            "createInvoiceLink.provider_token".to_owned(),
            "sendInvoice.provider_token".to_owned(),
            "setWebhook.secret_token".to_owned(),
        ])
    );
}

#[test]
fn stale_duplicated_and_mistyped_secret_selectors_are_reported() {
    let overrides = Overrides::from_toml(
        r#"
        secret_fields = [
            "*.never_a_field",
            "setWebhook.max_connections",
            "*.secret_token",
            "*.secret_token",
            "setWebhook.secret_token",
        ]
    "#,
    )
    .unwrap();
    let mut spec = snapshot();
    let error = overrides.resolve(&mut spec).unwrap_err().to_string();
    for expected in [
        "unused secret field override *.never_a_field",
        "setWebhook.max_connections: secret field override requires String",
        "duplicate secret field override *.secret_token",
        "setWebhook.secret_token: overlapping secret field override setWebhook.secret_token",
    ] {
        assert!(error.contains(expected), "{expected} missing from {error}");
    }
}
