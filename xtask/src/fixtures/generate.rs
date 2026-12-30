use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use heck::{ToSnakeCase, ToUpperCamelCase};
use proc_macro2::TokenStream;
use quote::quote;
use serde_json::Value;

use super::samples::{SampleError, Samples};
use crate::codegen::binding;
use crate::codegen::enums::{EnumError, string_enums};
use crate::codegen::render::{RenderError, format_file, write_files};
use crate::codegen::unions::{native_variant_name, variant_name};
use crate::overrides::ResolvedOverrides;
use crate::spec::ir::{Discriminator, Field, Spec, TypeExpr, TypeKind};
use crate::spec::snapshot::{self, SnapshotError};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CaseKind {
    Update {
        variant: String,
    },
    MessageContent {
        field: String,
        variant: String,
        flag: bool,
    },
    Union {
        source: String,
        variant: String,
        untagged: bool,
    },
    Native {
        variant: String,
    },
    Unknown,
    UnknownUpdate,
    ExtraFields,
    Maximum,
    MethodMaximum {
        method: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureCase {
    pub path: PathBuf,
    pub ty: String,
    pub value: Value,
    pub kind: CaseKind,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum FixtureError {
    #[error("cannot map request fixture fields: {0}")]
    Mapping(#[from] crate::codegen::mapping::MappingError),
    #[error("cannot load fixture specification: {0}")]
    Snapshot(#[from] SnapshotError),
    #[error("cannot sample fixture: {0}")]
    Sample(#[from] SampleError),
    #[error("cannot resolve fixture enum types: {0}")]
    Enum(#[from] EnumError),
    #[error("cannot render fixture outputs: {0}")]
    Render(#[from] RenderError),
    #[error("cannot serialize fixture JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("{location}: {message}")]
    Definition { location: String, message: String },
    #[error("invalid fixture identifier {name}: {source}")]
    Identifier {
        name: String,
        #[source]
        source: syn::Error,
    },
}

pub fn cases(spec: &Spec, overrides: &ResolvedOverrides) -> Result<Vec<FixtureCase>, FixtureError> {
    let samples = Samples::new(spec)?;
    let mut cases = Vec::new();
    for definition in &spec.types {
        cases.push(FixtureCase {
            path: PathBuf::from("generated/types").join(format!("{}.json", definition.name)),
            ty: definition.name.clone(),
            value: samples.maximal_type(&definition.name)?,
            kind: CaseKind::Maximum,
        });
    }
    for method in &spec.methods {
        cases.push(FixtureCase {
            path: PathBuf::from("generated/methods")
                .join(format!("{}.json", method.name.to_upper_camel_case())),
            ty: method.name.to_upper_camel_case(),
            value: samples.maximal_method(method)?,
            kind: CaseKind::MethodMaximum {
                method: method.name.clone(),
            },
        });
    }
    for field in fields(spec, "Update")?
        .iter()
        .filter(|field| field.name != "update_id")
    {
        cases.push(case(
            "updates",
            &format!("update_{}", field.name),
            "Update",
            samples.with_field("Update", &field.name)?,
            CaseKind::Update {
                variant: field.name.to_upper_camel_case(),
            },
        ));
    }
    for name in &overrides.message_content {
        let field = fields(spec, "Message")?
            .iter()
            .find(|field| field.name == *name)
            .ok_or_else(|| invalid(name, "message content field does not exist"))?;
        cases.push(case(
            "updates",
            &format!("message_{name}"),
            "Update",
            serde_json::json!({"update_id":1,"message":samples.with_field("Message", name)?}),
            CaseKind::MessageContent {
                field: name.clone(),
                variant: name.to_upper_camel_case(),
                flag: field.ty == TypeExpr::True,
            },
        ));
    }
    union_cases(spec, &samples, &mut cases)?;
    for definition in string_enums(spec, overrides)? {
        cases.push(case(
            "enums",
            &format!("future_{}", definition.name.to_snake_case()),
            &definition.name,
            Value::String("paperplane_future_string".into()),
            CaseKind::Unknown,
        ));
    }
    future_updates(&samples, &mut cases)?;
    cases.sort_by(|left, right| left.path.cmp(&right.path));
    let mut seen = BTreeSet::new();
    for case in &cases {
        if !seen.insert(&case.path) {
            return Err(invalid(
                &case.path.to_string_lossy(),
                "duplicate fixture path",
            ));
        }
    }
    Ok(cases)
}

fn union_cases(
    spec: &Spec,
    samples: &Samples<'_>,
    cases: &mut Vec<FixtureCase>,
) -> Result<(), FixtureError> {
    for definition in &spec.types {
        let TypeKind::Union {
            variants,
            native_forms,
            discriminator,
        } = &definition.kind
        else {
            continue;
        };
        let discriminator = discriminator
            .as_ref()
            .ok_or_else(|| invalid(&definition.name, "missing union discriminator"))?;
        for source in variants {
            cases.push(case(
                "unions",
                &format!(
                    "known_{}_{}",
                    definition.name.to_snake_case(),
                    source.to_snake_case()
                ),
                &definition.name,
                samples.for_type(source)?,
                CaseKind::Union {
                    source: source.clone(),
                    variant: variant_name(&definition.name, binding(source)).into(),
                    untagged: *discriminator == Discriminator::Untagged,
                },
            ));
        }
        for form in native_forms {
            let variant = native_variant_name(form)
                .ok_or_else(|| invalid(&definition.name, "unsupported native form"))?;
            cases.push(case(
                "unions",
                &format!(
                    "known_{}_{}",
                    definition.name.to_snake_case(),
                    variant.to_snake_case()
                ),
                &definition.name,
                samples.for_expression(form)?,
                CaseKind::Native {
                    variant: variant.into(),
                },
            ));
        }
        let mut value = serde_json::json!({"paperplane_future_payload":[1,true,{"new":"value"}]});
        match discriminator {
            Discriminator::Tagged { field, .. }
            | Discriminator::TaggedAlternatives { field, .. }
            | Discriminator::Value { field, .. } => {
                insert(
                    &mut value,
                    field,
                    Value::String("paperplane_future_variant".into()),
                )?;
            }
            Discriminator::Untagged => {}
        }
        cases.push(case(
            "unions",
            &format!("future_{}", definition.name.to_snake_case()),
            &definition.name,
            value,
            CaseKind::Unknown,
        ));
    }
    Ok(())
}

fn future_updates(samples: &Samples<'_>, cases: &mut Vec<FixtureCase>) -> Result<(), FixtureError> {
    cases.push(case(
        "updates",
        "future_update",
        "Update",
        serde_json::json!({"update_id":1,"paperplane_future_update":{"new":[1,true]}}),
        CaseKind::UnknownUpdate,
    ));
    cases.push(case(
        "updates",
        "future_float_round_trip",
        "Update",
        serde_json::json!({"update_id":1,"future":{"number":1.777_777_777_777_777_7e47}}),
        CaseKind::UnknownUpdate,
    ));
    let mut pinned = samples.with_field("Message", "text")?;
    for _ in 0..32 {
        let mut message = samples.with_field("Message", "text")?;
        insert(&mut message, "pinned_message", pinned)?;
        pinned = message;
    }
    cases.push(case(
        "updates",
        "future_nested_messages",
        "Update",
        serde_json::json!({"update_id":1,"message":pinned,"future":true}),
        CaseKind::ExtraFields,
    ));
    let mut message = samples.with_field("Message", "text")?;
    insert(
        &mut message,
        "paperplane_future_nested",
        serde_json::json!({"unknown":true}),
    )?;
    let mut update = serde_json::json!({"update_id":1,"message":message});
    insert(
        &mut update,
        "paperplane_future_top_level",
        serde_json::json!([1, 2, 3]),
    )?;
    cases.push(case(
        "updates",
        "future_fields",
        "Update",
        update,
        CaseKind::ExtraFields,
    ));
    Ok(())
}

fn case(folder: &str, name: &str, ty: &str, value: Value, kind: CaseKind) -> FixtureCase {
    FixtureCase {
        path: PathBuf::from(folder)
            .join("generated")
            .join(format!("{name}.json")),
        ty: ty.into(),
        value,
        kind,
    }
}

pub(super) fn fields<'a>(spec: &'a Spec, name: &str) -> Result<&'a [Field], FixtureError> {
    let definition = spec
        .types
        .iter()
        .find(|definition| definition.name == name)
        .ok_or_else(|| invalid(name, "type does not exist"))?;
    if let TypeKind::Object { fields } = &definition.kind {
        Ok(fields)
    } else {
        Err(invalid(name, "expected object type"))
    }
}

fn insert(object: &mut Value, field: &str, value: Value) -> Result<(), FixtureError> {
    let fields = object
        .as_object_mut()
        .ok_or_else(|| invalid(field, "expected JSON object"))?;
    fields.insert(field.into(), value);
    Ok(())
}

pub fn run(root: &Path, check: bool) -> Result<(), FixtureError> {
    let parsed = snapshot::load(root)?;
    let cases = cases(&parsed.spec, &parsed.overrides)?;
    let mut groups: BTreeMap<PathBuf, BTreeMap<PathBuf, String>> = [
        "updates/generated",
        "unions/generated",
        "enums/generated",
        "generated",
        "generated/types",
        "generated/methods",
    ]
    .map(|path| (PathBuf::from(path), BTreeMap::new()))
    .into();
    for case in &cases {
        let parent = case
            .path
            .parent()
            .expect("fixture paths include their category");
        let name = case
            .path
            .file_name()
            .expect("fixture paths include a filename");
        let group = groups
            .get_mut(parent)
            .ok_or_else(|| invalid(&case.path.to_string_lossy(), "unknown fixture directory"))?;
        let mut json = serde_json::to_string_pretty(&case.value)?;
        json.push('\n');
        group.insert(PathBuf::from(name), json);
    }
    let registry = groups
        .get_mut(Path::new("generated"))
        .expect("the registry directory was explicitly inserted");
    let types: Vec<_> = cases
        .iter()
        .filter(|case| !matches!(case.kind, CaseKind::MethodMaximum { .. }))
        .collect();
    let methods: Vec<_> = cases
        .iter()
        .filter(|case| matches!(case.kind, CaseKind::MethodMaximum { .. }))
        .collect();
    registry.insert("check.rs".into(), registry_source(&types)?);
    registry.insert("check_methods.rs".into(), registry_source(&methods)?);
    registry.insert(
        "check_requests.rs".into(),
        super::requests::registry(&parsed.spec, &parsed.overrides)?,
    );
    registry.insert(
        "check_extractors.rs".into(),
        super::extractors::registry(&parsed.spec, &cases)?,
    );
    registry.insert(
        "check_observers.rs".into(),
        super::observers::registry(&parsed.spec, &cases)?,
    );
    registry.insert(
        "check_fakes.rs".into(),
        super::fakes::registry(&parsed.spec)?,
    );
    for (directory, files) in groups {
        let extension = if directory == Path::new("generated") {
            "rs"
        } else {
            "json"
        };
        write_files(
            &root.join("fixtures").join(directory),
            &files,
            check,
            extension,
            "cargo xtask fixtures generate",
        )?;
    }
    Ok(())
}

fn registry_source(cases: &[&FixtureCase]) -> Result<String, FixtureError> {
    let mut tests = Vec::new();
    let mut names = BTreeSet::new();
    for case in cases {
        let name = format!(
            "fixture_{}",
            case.path
                .with_extension("")
                .to_string_lossy()
                .to_snake_case()
        );
        if !names.insert(name.clone()) {
            return Err(invalid(&name, "duplicate fixture test name"));
        }
        let name = identifier(&name)?;
        let ty = identifier(binding(&case.ty))?;
        let path = format!("../{}", case.path.to_string_lossy().replace('\\', "/"));
        let assertion = assertion(case)?;
        tests.push(quote! {
            #[test]
            fn #name() {
                let source = include_str!(#path);
                let value = round_trip::<#ty>(source);
                #assertion
            }
        });
    }
    Ok(format_file(Path::new("check.rs"), quote! { #(#tests)* })?)
}

fn assertion(case: &FixtureCase) -> Result<TokenStream, FixtureError> {
    let ty = identifier(binding(&case.ty))?;
    Ok(match &case.kind {
        CaseKind::Update { variant } => {
            let variant = identifier(variant)?;
            quote! { assert!(matches!(value.kind, UpdateKind::#variant(_))); }
        }
        CaseKind::MessageContent { variant, flag, .. } => {
            let variant = identifier(variant)?;
            let payload = if *flag {
                TokenStream::new()
            } else {
                quote! { (_) }
            };
            quote! {
                let UpdateKind::Message(message) = value.kind else { panic!("expected message update") };
                assert!(matches!(message.content(), MessageContent::#variant #payload));
                assert_eq!(message.content_type(), ContentType::#variant);
            }
        }
        CaseKind::Union {
            source,
            variant,
            untagged,
        } => {
            let concrete = identifier(binding(source))?;
            let variant = identifier(if *untagged { "Unknown" } else { variant })?;
            quote! {
                let _: #concrete = round_trip(source);
                assert!(matches!(value, #ty::#variant(_)));
            }
        }
        CaseKind::Native { variant } => {
            let variant = identifier(variant)?;
            quote! { assert!(matches!(value, #ty::#variant(_))); }
        }
        CaseKind::Unknown => quote! {
            assert!(matches!(&value, #ty::Unknown(_)));
            preserves_json(&value, source);
        },
        CaseKind::UnknownUpdate => quote! {
            assert!(matches!(&value.kind, UpdateKind::Unknown(_)));
            preserves_json(&value, source);
        },
        CaseKind::ExtraFields => quote! { assert!(matches!(value.kind, UpdateKind::Message(_))); },
        CaseKind::Maximum => quote! { preserves_keys(&value, source); },
        CaseKind::MethodMaximum { method } => quote! {
            assert_eq!(<#ty as paperplane_client::Method>::NAME, #method);
            preserves_keys(&value, source);
        },
    })
}

fn identifier(name: &str) -> Result<syn::Ident, FixtureError> {
    syn::parse_str(name).map_err(|source| FixtureError::Identifier {
        name: name.into(),
        source,
    })
}

fn invalid(location: &str, message: impl Into<String>) -> FixtureError {
    FixtureError::Definition {
        location: location.into(),
        message: message.into(),
    }
}
