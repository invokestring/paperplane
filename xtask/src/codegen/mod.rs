mod cloning;
mod compatibility;
pub mod content;
mod defaults;
mod deserialize;
pub mod enums;
pub mod extractors;
pub mod fakes;
mod formatted;
pub mod graph;
pub mod mapping;
pub mod methods;
pub mod observers;
pub mod render;
mod requests;
mod secrets;
pub mod shortcuts;
pub mod types;
pub mod unions;
pub mod updates;
mod uploads;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use quote::quote;

use crate::overrides::ResolvedOverrides;
use crate::spec::ir::Spec;
use crate::spec::snapshot::{self, SnapshotError};
pub use compatibility::binding;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CodegenError {
    #[error("cannot generate test factories: {0}")]
    Factories(#[from] fakes::FactoryError),
    #[error("cannot load specification: {0}")]
    Snapshot(#[from] SnapshotError),
    #[error("cannot generate objects: {0}")]
    Objects(#[from] types::ObjectError),
    #[error("cannot generate unions: {0}")]
    Unions(#[from] unions::UnionError),
    #[error("cannot generate string enums: {0}")]
    Enums(#[from] enums::EnumError),
    #[error("cannot generate context extractors: {0}")]
    Extractors(#[from] extractors::ExtractorError),
    #[error("cannot generate router observers: {0}")]
    Observers(#[from] observers::ObserverError),
    #[error("cannot generate updates: {0}")]
    Updates(#[from] updates::UpdateError),
    #[error("cannot generate message content: {0}")]
    Content(#[from] content::ContentError),
    #[error("cannot generate methods: {0}")]
    Methods(#[from] methods::MethodError),
    #[error("cannot render generated Rust: {0}")]
    Render(#[from] render::RenderError),
}

pub fn generate(
    spec: &Spec,
    overrides: &ResolvedOverrides,
) -> Result<BTreeMap<PathBuf, String>, CodegenError> {
    let mut types = spec.clone();
    compatibility::retain_user_fields(&mut types);
    compatibility::retain_text_quotations(&mut types).map_err(unions::UnionError::from)?;
    let spec = &types;
    let mut items = types::objects(spec, overrides)?;
    items.extend(unions::unions(spec, overrides)?);
    items.extend(unions::field_unions(spec, overrides)?);
    items.extend(enums::string_enums(spec, overrides)?);
    items.extend(updates::updates(spec, overrides)?);
    items.extend(content::message_content(spec, overrides)?);
    Ok(render::render(&items)?)
}

pub fn run(root: &Path, check: bool) -> Result<(), CodegenError> {
    let mut parsed = snapshot::load(root)?;
    parsed
        .overrides
        .describe_undocumented_types(&mut parsed.spec);
    let files = generate(&parsed.spec, &parsed.overrides)?;
    let methods = methods::generate(&parsed.spec, &parsed.overrides)?;
    let fakes = fakes::generate(&parsed.spec, &parsed.overrides)?;
    let mut dispatch = extractors::generate(&parsed.spec, &parsed.overrides)?;
    dispatch.extend(observers::generate(&parsed.spec, &parsed.overrides)?);
    dispatch.extend(shortcuts::generate(&parsed.spec, &parsed.overrides)?);
    dispatch.insert(
        PathBuf::from("mod.rs"),
        render::format_file(
            Path::new("mod.rs"),
            quote! {
                mod extractors;
                mod observers;
                mod shortcuts;
                pub(crate) use extractors::{chat_event, message_event, user_event};
                pub(crate) use observers::event_kind;
            },
        )?,
    );
    render::write_generated(
        &root.join("crates/paperplane-types/src/generated"),
        &files,
        check,
    )?;
    render::write_generated(
        &root.join("crates/paperplane-client/src/generated"),
        &methods,
        check,
    )?;
    render::write_generated(
        &root.join("crates/paperplane-dispatch/src/generated"),
        &dispatch,
        check,
    )?;
    render::write_generated(
        &root.join("crates/paperplane-test/src/generated"),
        &fakes,
        check,
    )?;
    Ok(())
}
