mod source;

use std::collections::BTreeSet;
use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

use heck::ToUpperCamelCase;
use quote::quote;

use crate::codegen::binding;
use crate::codegen::mapping::{FieldLocation, MappingError, TypeMapping, field_ident};
use crate::codegen::unions::{native_variant_name, variant_name};
use crate::overrides::ResolvedOverrides;
use crate::spec::ir::{Field, Spec, TypeExpr, TypeKind};
use source::{Sources, canonical};

const CORE_TYPES: [&str; 4] = ["UserId", "ChatId", "UnixTime", "Recipient"];

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CoverageError {
    #[error("cannot load coverage specification: {0}")]
    Snapshot(#[from] super::snapshot::SnapshotError),
    #[error("cannot map coverage fields: {0}")]
    Mapping(#[from] MappingError),
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot parse {path}: {source}")]
    Syntax {
        path: PathBuf,
        #[source]
        source: syn::Error,
    },
    #[error("generated code is outdated: {0}")]
    Codegen(#[from] crate::codegen::CodegenError),
    #[error("generated fixtures are outdated: {0}")]
    Fixtures(#[from] crate::fixtures::generate::FixtureError),
    #[error("specification coverage is incomplete:\n{0}")]
    Incomplete(String),
    #[error("cannot run typed coverage tests: {0}")]
    TestLaunch(#[source] std::io::Error),
    #[error("typed coverage tests failed: {0}")]
    Tests(ExitStatus),
    #[error("typed coverage executed {actual} cases; expected {expected}")]
    TestCount { expected: usize, actual: usize },
    #[error("cannot write coverage report: {0}")]
    Output(#[source] std::io::Error),
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Count {
    pub covered: usize,
    pub total: usize,
}

impl fmt::Display for Count {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let percent = if self.total == 0 {
            10_000
        } else {
            self.covered as u128 * 10_000 / self.total as u128
        };
        write!(
            formatter,
            "{}/{} ({}.{:02}%)",
            self.covered,
            self.total,
            percent / 100,
            percent % 100
        )
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Report {
    pub types: Count,
    pub fields: Count,
    pub methods: Count,
    pub parameters: Count,
    pub type_issues: Vec<String>,
    pub method_issues: Vec<String>,
}

impl Report {
    pub fn complete(&self, types_only: bool) -> bool {
        self.type_issues.is_empty() && (types_only || self.method_issues.is_empty())
    }
}

impl fmt::Display for Report {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "types: {}\nfields: {}\nmethods: {}\nparameters: {}",
            self.types, self.fields, self.methods, self.parameters
        )
    }
}

pub fn inspect(
    root: &Path,
    spec: &Spec,
    overrides: &ResolvedOverrides,
) -> Result<Report, CoverageError> {
    let names: BTreeSet<_> = spec
        .types
        .iter()
        .map(|definition| binding(&definition.name).to_owned())
        .chain(["UpdateKind".into()])
        .chain(CORE_TYPES.map(str::to_owned))
        .collect();
    let types = Sources::read(&root.join("crates/paperplane-types/src"), &names)?;
    let names = spec
        .methods
        .iter()
        .map(|method| binding(&method.name.to_upper_camel_case()).to_owned())
        .collect();
    let methods = Sources::read(&root.join("crates/paperplane-client/src"), &names)?;
    let mapping = TypeMapping::new(spec, overrides)?;
    let mut report = Report::default();
    audit_types(spec, &mapping, &types, &mut report)?;
    audit_methods(spec, &mapping, &methods, &mut report)?;
    audit_core(spec, &mapping, &types, &mut report)?;
    Ok(report)
}

fn audit_core(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    sources: &Sources,
    report: &mut Report,
) -> Result<(), CoverageError> {
    let fields = spec
        .types
        .iter()
        .flat_map(|definition| {
            let fields = if let TypeKind::Object { fields } = &definition.kind {
                fields.as_slice()
            } else {
                &[]
            };
            fields
                .iter()
                .map(move |field| (definition.name.as_str(), field, FieldLocation::Object))
        })
        .chain(spec.methods.iter().flat_map(|method| {
            method
                .params
                .iter()
                .map(move |field| (method.name.as_str(), field, FieldLocation::MethodParameter))
        }));
    let mut required = BTreeSet::new();
    for (parent, field, location) in fields {
        let ty = canonical(mapping.field(parent, field, location)?.ty);
        required.extend(
            ty.split(|character: char| !character.is_ascii_alphanumeric() && character != '_')
                .filter(|name| CORE_TYPES.contains(name))
                .map(str::to_owned),
        );
    }
    if required.contains("Recipient") {
        required.insert("ChatId".into());
        variant(
            sources,
            "Recipient",
            "Id",
            "ChatId",
            &mut report.type_issues,
        );
        variant(
            sources,
            "Recipient",
            "Username",
            "String",
            &mut report.type_issues,
        );
    }
    for name in required.iter().filter(|name| name.as_str() != "Recipient") {
        let valid = sources
            .objects
            .get(name)
            .is_some_and(|object| object.tuple == [("i64".into(), true)]);
        if !valid {
            report
                .type_issues
                .push(format!("{name}: expected a public i64 newtype"));
        }
    }
    Ok(())
}

fn audit_types(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    sources: &Sources,
    report: &mut Report,
) -> Result<(), CoverageError> {
    report.types.total = spec.types.len();
    for definition in &spec.types {
        let name = binding(&definition.name);
        let present = match &definition.kind {
            TypeKind::Object { .. } => sources.objects.contains_key(name),
            TypeKind::Union { .. } => sources.enums.contains_key(name),
            TypeKind::Marker => {
                sources.objects.contains_key(name) || sources.enums.contains_key(name)
            }
        };
        if present {
            report.types.covered += 1;
        } else {
            report
                .type_issues
                .push(format!("{name}: missing public type"));
        }
        match &definition.kind {
            TypeKind::Object { fields } => {
                for field in fields {
                    report.fields.total += 1;
                    let valid = if name == "Update" && field.name != "update_id" {
                        let ty = mapping.field(name, field, FieldLocation::Object)?.value_ty;
                        variant(
                            sources,
                            "UpdateKind",
                            &field.name.to_upper_camel_case(),
                            &canonical(quote! { Box<#ty> }),
                            &mut report.type_issues,
                        )
                    } else {
                        audit_field(
                            sources,
                            mapping,
                            name,
                            &definition.name,
                            field,
                            FieldLocation::Object,
                            &mut report.type_issues,
                        )?
                    };
                    report.fields.covered += usize::from(valid);
                }
                if name == "Update" {
                    let correct = sources
                        .objects
                        .get(name)
                        .and_then(|object| object.fields.get("kind"))
                        .is_some_and(|field| field.ty == "UpdateKind" && field.public);
                    if !correct {
                        report
                            .type_issues
                            .push("Update.kind: expected public UpdateKind".into());
                    }
                }
            }
            TypeKind::Union {
                variants,
                native_forms,
                ..
            } => {
                audit_union(
                    name,
                    variants,
                    native_forms,
                    mapping,
                    sources,
                    &mut report.type_issues,
                )?;
            }
            TypeKind::Marker => {}
        }
    }
    Ok(())
}

fn audit_union(
    name: &str,
    variants: &[String],
    native_forms: &[TypeExpr],
    mapping: &TypeMapping<'_>,
    sources: &Sources,
    issues: &mut Vec<String>,
) -> Result<(), CoverageError> {
    for source in variants {
        let source = binding(source);
        variant(
            sources,
            name,
            variant_name(name, source),
            &format!("Box<{source}>"),
            issues,
        );
    }
    for form in native_forms {
        let expected = mapping.value_type(
            name,
            &Field {
                name: "native".into(),
                ty: form.clone(),
                required: true,
                description: String::new(),
                constraints: vec![],
            },
            form,
            false,
        )?;
        if let Some(variant_name) = native_variant_name(form) {
            variant(sources, name, variant_name, &canonical(expected), issues);
        } else {
            issues.push(format!("{name}: unsupported native form {form:?}"));
        }
    }
    variant(sources, name, "Unknown", "serde_json::Value", issues);
    Ok(())
}

fn audit_methods(
    spec: &Spec,
    mapping: &TypeMapping<'_>,
    sources: &Sources,
    report: &mut Report,
) -> Result<(), CoverageError> {
    report.methods.total = spec.methods.len();
    for method in &spec.methods {
        let payload = binding(&method.name.to_upper_camel_case()).to_owned();
        let expected = if let Some(returns) = &method.returns {
            Some(canonical(mapping.value_type(
                &method.name,
                &Field {
                    name: "result".into(),
                    ty: returns.clone(),
                    required: true,
                    description: String::new(),
                    constraints: vec![],
                },
                returns,
                false,
            )?))
        } else {
            None
        };
        let valid = sources.objects.contains_key(&payload)
            && sources.methods.get(&payload).is_some_and(|actual| {
                actual.name.as_deref() == Some(method.name.as_str())
                    && expected.is_some()
                    && actual.response == expected
            });
        if valid {
            report.methods.covered += 1;
        } else {
            report.method_issues.push(format!(
                "{}: missing or invalid public payload, Method::NAME or Method::Response",
                method.name
            ));
        }
        for parameter in &method.params {
            report.parameters.total += 1;
            report.parameters.covered += usize::from(audit_field(
                sources,
                mapping,
                &payload,
                &method.name,
                parameter,
                FieldLocation::MethodParameter,
                &mut report.method_issues,
            )?);
        }
    }
    Ok(())
}

fn audit_field(
    sources: &Sources,
    mapping: &TypeMapping<'_>,
    parent: &str,
    spec_parent: &str,
    field: &Field,
    location: FieldLocation,
    issues: &mut Vec<String>,
) -> Result<bool, CoverageError> {
    let expected = canonical(mapping.field(spec_parent, field, location)?.ty);
    let name = field_ident(&field.name)?.to_string();
    let valid = sources
        .objects
        .get(parent)
        .and_then(|object| object.fields.get(&name))
        .is_some_and(|actual| {
            actual.public
                && !actual.skipped
                && actual.wire_name == field.name
                && actual.ty == expected
        });
    if !valid {
        issues.push(format!(
            "{parent}.{}: expected public {name}: {expected} with wire name {}",
            field.name, field.name
        ));
    }
    Ok(valid)
}

fn variant(
    sources: &Sources,
    parent: &str,
    name: &str,
    expected: &str,
    issues: &mut Vec<String>,
) -> bool {
    let valid = sources
        .enums
        .get(parent)
        .and_then(|variants| variants.get(name))
        .is_some_and(|ty| ty == expected);
    if !valid {
        issues.push(format!("{parent}::{name}: expected payload {expected}"));
    }
    valid
}

pub fn run(
    root: &Path,
    types_only: bool,
    output: &mut impl Write,
) -> Result<Report, CoverageError> {
    let parsed = super::snapshot::load(root)?;
    let report = inspect(root, &parsed.spec, &parsed.overrides)?;
    writeln!(output, "{report}").map_err(CoverageError::Output)?;
    output.flush().map_err(CoverageError::Output)?;
    if !report.complete(types_only) {
        return Err(CoverageError::Incomplete(format!(
            "{report}\n{}",
            report
                .type_issues
                .iter()
                .chain(if types_only {
                    [].iter()
                } else {
                    report.method_issues.iter()
                })
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        )));
    }
    crate::codegen::run(root, true)?;
    crate::fixtures::generate::run(root, true)?;
    typed_tests(
        root,
        "paperplane-types",
        "fixture_generated_types_",
        parsed.spec.types.len(),
        output,
    )?;
    if !types_only {
        typed_tests(
            root,
            "paperplane-client",
            "fixture_generated_methods_",
            parsed.spec.methods.len(),
            output,
        )?;
    }
    Ok(report)
}

fn typed_tests(
    root: &Path,
    package: &str,
    filter: &str,
    expected: usize,
    output: &mut impl Write,
) -> Result<(), CoverageError> {
    let tests = Command::new("cargo")
        .args([
            "test", "--quiet", "-p", package, "--test", "fixtures", filter,
        ])
        .current_dir(root)
        .env("CARGO_TARGET_DIR", root.join("target/ci"))
        .output()
        .map_err(CoverageError::TestLaunch)?;
    output
        .write_all(&tests.stdout)
        .map_err(CoverageError::Output)?;
    output
        .write_all(&tests.stderr)
        .map_err(CoverageError::Output)?;
    if !tests.status.success() {
        return Err(CoverageError::Tests(tests.status));
    }
    verify_test_count(&String::from_utf8_lossy(&tests.stdout), expected)
}

fn verify_test_count(output: &str, expected: usize) -> Result<(), CoverageError> {
    let actual = output
        .lines()
        .find_map(|line| {
            line.strip_prefix("test result: ok. ")?
                .split_once(" passed;")?
                .0
                .parse::<usize>()
                .ok()
        })
        .unwrap_or(0);
    if actual != expected {
        return Err(CoverageError::TestCount { expected, actual });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_test_gate_requires_every_maximum_case_to_execute_successfully() {
        assert!(
            verify_test_count(
                "test result: ok. 400 passed; 0 failed; 0 ignored; 0 measured; 354 filtered out",
                400
            )
            .is_ok()
        );
        for output in [
            "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 754 filtered out",
            "test result: ok. 399 passed; 0 failed; 0 ignored; 0 measured; 355 filtered out",
            "test result: FAILED. 399 passed; 1 failed; 0 ignored; 0 measured; 354 filtered out",
            "",
        ] {
            assert!(verify_test_count(output, 400).is_err(), "{output}");
        }
    }
}
