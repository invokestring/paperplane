use std::collections::{BTreeMap, HashMap};

use super::AnalysisError;
use crate::spec::ir::{Constraint, Discriminator, Field, Spec, TypeDef, TypeExpr, TypeKind};

pub fn analyze_unions(spec: &mut Spec) -> Result<(), AnalysisError> {
    let types: HashMap<_, _> = spec
        .types
        .iter()
        .map(|definition| (definition.name.as_str(), definition))
        .collect();
    let mut issues = Vec::new();
    let mut annotations = Vec::new();
    let mut native_annotations = Vec::new();
    for (index, definition) in spec.types.iter().enumerate() {
        if let TypeKind::Union {
            variants,
            native_forms,
            discriminator,
        } = &definition.kind
        {
            if discriminator.is_none() {
                match infer(variants, &types) {
                    Ok(discriminator) => annotations.push((index, discriminator)),
                    Err(error) => issues.push(format!("{}: {error}", definition.name)),
                }
            }
            if native_forms.is_empty() {
                match infer_native_forms(definition) {
                    Ok(forms) if !forms.is_empty() => native_annotations.push((index, forms)),
                    Ok(_) => {}
                    Err(error) => issues.push(format!("{}: {error}", definition.name)),
                }
            }
        }
    }
    if !issues.is_empty() {
        return Err(AnalysisError { issues });
    }
    for (index, annotation) in annotations {
        if let TypeKind::Union { discriminator, .. } = &mut spec.types[index].kind {
            *discriminator = Some(annotation);
        }
    }
    for (index, forms) in native_annotations {
        if let TypeKind::Union { native_forms, .. } = &mut spec.types[index].kind {
            *native_forms = forms;
        }
    }
    Ok(())
}

fn infer_native_forms(definition: &TypeDef) -> Result<Vec<TypeExpr>, &'static str> {
    let paragraph = definition
        .description
        .split_once("\n\n")
        .map_or(definition.description.as_str(), |(paragraph, _)| paragraph);
    let hinted = paragraph.split_whitespace().any(|word| {
        matches!(
            word.trim_matches(|character: char| !character.is_ascii_alphanumeric()),
            "String" | "Integer" | "Float" | "Boolean" | "True" | "Array"
        )
    });
    if !hinted {
        return Ok(vec![]);
    }
    if paragraph.contains("a String for plain text")
        && paragraph.contains(&format!("an Array of [{}]", definition.name))
    {
        return Ok(vec![
            TypeExpr::String,
            TypeExpr::Array(Box::new(TypeExpr::Named(definition.name.clone()))),
        ]);
    }
    Err(
        "unrecognized native union forms; add explicit IR annotation or a supported description rule",
    )
}

fn infer(variants: &[String], types: &HashMap<&str, &TypeDef>) -> Result<Discriminator, String> {
    if variants.is_empty() {
        return Err("union has no variants".into());
    }
    let fields: Vec<_> = variants
        .iter()
        .map(|name| {
            let definition = types
                .get(name.as_str())
                .ok_or_else(|| format!("unknown variant {name}"))?;
            if let TypeKind::Object { fields } = &definition.kind {
                Ok(fields)
            } else {
                Err(format!(
                    "variant {name} is not an object; add an explicit discriminator override"
                ))
            }
        })
        .collect::<Result<_, _>>()?;
    for candidate in fields[0]
        .iter()
        .filter(|field| field.required && field.ty == TypeExpr::String)
    {
        let values: Option<Vec<_>> = fields
            .iter()
            .map(|fields| {
                let field = fields.iter().find(|field| {
                    field.name == candidate.name && field.required && field.ty == TypeExpr::String
                })?;
                literal(field)
            })
            .collect();
        let Some(values) = values else {
            continue;
        };
        let mut mapping: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (tag, name) in values.into_iter().zip(variants) {
            mapping.entry(tag.into()).or_default().push(name.clone());
        }
        if mapping.values().all(|variants| variants.len() == 1) {
            return Ok(Discriminator::Tagged {
                field: candidate.name.clone(),
                mapping: mapping
                    .into_iter()
                    .map(|(tag, mut variants)| (tag, variants.remove(0)))
                    .collect(),
            });
        }
        return Ok(Discriminator::TaggedAlternatives {
            field: candidate.name.clone(),
            mapping,
        });
    }
    Err("no common required constant string field; add an explicit discriminator or untagged override".into())
}

fn literal(field: &Field) -> Option<&str> {
    let mut constants = field.constraints.iter().filter_map(|constraint| {
        if let Constraint::Constant(value) = constraint {
            Some(value.as_str())
        } else {
            None
        }
    });
    let value = constants.next()?;
    constants.next().is_none().then_some(value)
}
