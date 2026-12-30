use std::collections::{BTreeMap, BTreeSet};

use crate::spec::ir::{Field, Spec, TypeExpr, TypeKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeGraph {
    references: BTreeMap<String, BTreeSet<String>>,
    inline: BTreeMap<String, BTreeSet<String>>,
    floats: BTreeSet<String>,
    outgoing: BTreeSet<String>,
    incoming: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid type graph: {locations}", locations = .issues.join("; "))]
pub struct GraphError {
    pub issues: Vec<String>,
}

impl TypeGraph {
    pub fn new(spec: &Spec) -> Result<Self, GraphError> {
        let mut issues = Vec::new();
        let mut known = BTreeSet::new();
        for definition in &spec.types {
            if !known.insert(definition.name.clone()) {
                issues.push(format!("duplicate type {}", definition.name));
            }
        }
        let mut references = BTreeMap::new();
        let mut inline = BTreeMap::new();
        let mut floats = BTreeSet::new();
        for definition in &spec.types {
            let mut all_edges = BTreeSet::new();
            let mut inline_edges = BTreeSet::new();
            match &definition.kind {
                TypeKind::Object { fields } => {
                    validate_fields(&definition.name, fields, &known, &mut issues);
                    for field in fields {
                        named(&field.ty, true, &mut all_edges);
                        named(&field.ty, false, &mut inline_edges);
                        if contains_float(&field.ty, &floats) {
                            floats.insert(definition.name.clone());
                        }
                    }
                }
                TypeKind::Union {
                    variants,
                    native_forms,
                    ..
                } => {
                    for variant in variants {
                        if !known.contains(variant) {
                            issues.push(format!("{}: unknown variant {variant}", definition.name));
                        }
                        all_edges.insert(variant.clone());
                        inline_edges.insert(variant.clone());
                    }
                    for form in native_forms {
                        validate_type(
                            &format!("{} native form", definition.name),
                            form,
                            &known,
                            &mut issues,
                        );
                        named(form, true, &mut all_edges);
                        named(form, false, &mut inline_edges);
                        if contains_float(form, &floats) {
                            floats.insert(definition.name.clone());
                        }
                    }
                }
                TypeKind::Marker => {}
            }
            references.insert(definition.name.clone(), all_edges);
            inline.insert(definition.name.clone(), inline_edges);
        }
        let (outgoing_roots, incoming_roots) = method_roots(spec, &known, &mut issues);
        if !issues.is_empty() {
            return Err(GraphError { issues });
        }
        loop {
            let additional: Vec<_> = references
                .iter()
                .filter(|(name, edges)| {
                    !floats.contains(*name) && edges.iter().any(|name| floats.contains(name))
                })
                .map(|(name, _)| name.clone())
                .collect();
            if additional.is_empty() {
                break;
            }
            floats.extend(additional);
        }
        let outgoing = reachable(outgoing_roots, &references);
        let incoming = reachable(incoming_roots, &references);
        Ok(Self {
            references,
            inline,
            floats,
            outgoing,
            incoming,
        })
    }

    pub fn recursive_edge(&self, source: &str, target: &str) -> bool {
        self.inline
            .get(source)
            .is_some_and(|edges| edges.contains(target))
            && reachable([target.to_owned()], &self.inline).contains(source)
    }

    pub fn contains_float(&self, name: &str) -> bool {
        self.floats.contains(name)
    }

    pub fn expression_contains_float(&self, ty: &TypeExpr) -> bool {
        contains_float(ty, &self.floats)
    }

    pub fn recursive_field(&self, source: &str, ty: &TypeExpr) -> bool {
        let mut targets = BTreeSet::new();
        named(ty, true, &mut targets);
        targets
            .into_iter()
            .any(|target| reachable([target], &self.references).contains(source))
    }

    pub fn outgoing(&self, name: &str) -> bool {
        self.outgoing.contains(name)
    }

    pub fn incoming(&self, name: &str) -> bool {
        self.incoming.contains(name)
    }
}

fn method_roots(
    spec: &Spec,
    known: &BTreeSet<String>,
    issues: &mut Vec<String>,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut outgoing = BTreeSet::new();
    let mut incoming = BTreeSet::new();
    if known.contains("Update") {
        incoming.insert("Update".into());
    }
    let mut methods = BTreeSet::new();
    for method in &spec.methods {
        if !methods.insert(&method.name) {
            issues.push(format!("duplicate method {}", method.name));
        }
        validate_fields(&method.name, &method.params, known, issues);
        for field in &method.params {
            named(&field.ty, true, &mut outgoing);
        }
        if let Some(returns) = &method.returns {
            validate_type(&format!("{} result", method.name), returns, known, issues);
            named(returns, true, &mut incoming);
        }
    }
    (outgoing, incoming)
}

fn named(ty: &TypeExpr, through_arrays: bool, names: &mut BTreeSet<String>) {
    match ty {
        TypeExpr::Named(name) => {
            names.insert(name.clone());
        }
        TypeExpr::Array(item) if through_arrays => named(item, true, names),
        TypeExpr::OneOf(variants) => {
            for variant in variants {
                named(variant, through_arrays, names);
            }
        }
        _ => {}
    }
}

fn contains_float(ty: &TypeExpr, floats: &BTreeSet<String>) -> bool {
    match ty {
        TypeExpr::Float => true,
        TypeExpr::Named(name) => floats.contains(name),
        TypeExpr::Array(item) => contains_float(item, floats),
        TypeExpr::OneOf(variants) => variants.iter().any(|ty| contains_float(ty, floats)),
        _ => false,
    }
}

fn validate_fields(
    parent: &str,
    fields: &[Field],
    known: &BTreeSet<String>,
    issues: &mut Vec<String>,
) {
    let mut names = BTreeSet::new();
    for field in fields {
        let location = format!("{parent}.{}", field.name);
        if !names.insert(&field.name) {
            issues.push(format!("duplicate field {location}"));
        }
        validate_type(&location, &field.ty, known, issues);
    }
}

fn validate_type(
    location: &str,
    ty: &TypeExpr,
    known: &BTreeSet<String>,
    issues: &mut Vec<String>,
) {
    let mut references = BTreeSet::new();
    named(ty, true, &mut references);
    for name in references.difference(known) {
        issues.push(format!("{location}: unknown type {name}"));
    }
}

fn reachable(
    roots: impl IntoIterator<Item = String>,
    edges: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeSet<String> {
    let mut pending: Vec<_> = roots.into_iter().collect();
    let mut visited = BTreeSet::new();
    while let Some(name) = pending.pop() {
        if visited.insert(name.clone())
            && let Some(next) = edges.get(&name)
        {
            pending.extend(next.iter().cloned());
        }
    }
    visited
}
