use std::collections::HashSet;

use regex::{Captures, Regex};

use super::ir::{Spec, TypeExpr};

mod fields;
mod unions;

pub use fields::{FieldReport, analyze_fields};
pub use unions::analyze_unions;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unresolved specification descriptions: {locations}", locations = .issues.join("; "))]
pub struct AnalysisError {
    pub issues: Vec<String>,
}

#[derive(Debug)]
struct ReturnPatterns {
    links: Regex,
    forward: Regex,
    backward: Regex,
    clauses: Regex,
    indirect: Regex,
    alternative: Regex,
}

impl ReturnPatterns {
    fn new() -> Self {
        Self {
            links: expression(r"\[([^\]]+)\]\([^)]*\)"),
            forward: expression(
                r"\b[Rr]eturns\s+(?:(?:a|an|the|sent|uploaded|new|edited|created|revoked)\s+)*(?P<array>Array of )?(?P<ty>[A-Z][A-Za-z0-9]*)",
            ),
            backward: expression(
                r"(?P<array>Array of )?(?P<ty>[A-Z][A-Za-z0-9]*)(?: objects?)?(?: of the sent messages| that were sent)? is returned",
            ),
            clauses: expression(r"\b[Rr]eturns\b[^.\n]*"),
            indirect: expression(
                r"(?:\bas\s+|\bin (?:the )?form of\s+)(?:(?:a|an)\s+)?(?P<array>Array of )?(?P<ty>[A-Z][A-Za-z0-9]*)",
            ),
            alternative: expression(r"^\s+or\s+(?P<array>Array of )?(?P<ty>[A-Z][A-Za-z0-9]*)"),
        }
    }

    fn infer(&self, description: &str, known_types: &HashSet<&str>) -> Result<TypeExpr, String> {
        let plain = self
            .links
            .replace_all(description, "$1")
            .replace(['*', '_', '`'], "");
        let mut candidates = self.candidates(&plain, known_types);
        candidates.sort_by_key(|(offset, _)| *offset);
        let mut results = Vec::new();
        let mut previous_offset = None;
        for (offset, candidate) in candidates {
            let candidate = candidate?;
            if !results.contains(&candidate) {
                if let Some(previous) = previous_offset {
                    let between: &str = &plain[previous..offset];
                    let clause = between
                        .rsplit(". ")
                        .next()
                        .expect("splitting a string always yields at least one part");
                    if !clause.contains("otherwise") && !clause.contains(" or ") {
                        return Err("multiple result types without an explicit alternative; add an override".into());
                    }
                }
                results.push(candidate);
                previous_offset = Some(offset);
            }
        }
        match results.len() {
            0 => Err("no recognized result phrase; add an explicit result override".into()),
            1 => Ok(results.remove(0)),
            _ => Ok(TypeExpr::OneOf(results)),
        }
    }

    fn candidates(
        &self,
        plain: &str,
        known_types: &HashSet<&str>,
    ) -> Vec<(usize, Result<TypeExpr, String>)> {
        let mut candidates: Vec<_> = self
            .forward
            .captures_iter(plain)
            .chain(self.backward.captures_iter(plain))
            .map(|capture| {
                (
                    capture
                        .get(0)
                        .expect("a regex capture always includes the full match")
                        .start(),
                    captured_type(&capture, known_types),
                )
            })
            .collect();
        for clause in self.clauses.find_iter(plain) {
            for capture in self.indirect.captures_iter(clause.as_str()) {
                candidates.push((
                    clause.start()
                        + capture
                            .get(0)
                            .expect("a regex capture always includes the full match")
                            .start(),
                    captured_type(&capture, known_types),
                ));
            }
        }
        for capture in self.forward.captures_iter(plain) {
            let mut end = capture
                .get(0)
                .expect("a regex capture always includes the full match")
                .end();
            while let Some(alternative) = self.alternative.captures(&plain[end..]) {
                let name = alternative
                    .name("ty")
                    .expect("the alternative expression always captures a type");
                candidates.push((end + name.start(), captured_type(&alternative, known_types)));
                end += alternative
                    .get(0)
                    .expect("a regex capture always includes the full match")
                    .end();
            }
        }
        candidates
    }
}

pub fn analyze(spec: &mut Spec) -> Result<FieldReport, AnalysisError> {
    let mut annotated = spec.clone();
    let mut issues = Vec::new();
    if let Err(error) = analyze_methods(&mut annotated) {
        issues.extend(error.issues);
    }
    let report = match analyze_fields(&mut annotated) {
        Ok(report) => Some(report),
        Err(error) => {
            issues.extend(error.issues);
            None
        }
    };
    if let Err(error) = analyze_unions(&mut annotated) {
        issues.extend(error.issues);
    }
    if !issues.is_empty() {
        return Err(AnalysisError { issues });
    }
    *spec = annotated;
    Ok(report
        .expect("a missing field report always adds analysis issues, which were returned above"))
}

pub fn analyze_methods(spec: &mut Spec) -> Result<(), AnalysisError> {
    let patterns = ReturnPatterns::new();
    let known_types: HashSet<_> = spec
        .types
        .iter()
        .map(|definition| definition.name.as_str())
        .collect();
    let mut issues = Vec::new();
    let results: Vec<_> = spec
        .methods
        .iter()
        .map(|method| {
            if let Some(returns) = &method.returns {
                return Some(returns.clone());
            }
            match patterns.infer(&method.description, &known_types) {
                Ok(returns) => Some(returns),
                Err(error) => {
                    issues.push(format!("{}: {error}", method.name));
                    None
                }
            }
        })
        .collect();
    if !issues.is_empty() {
        return Err(AnalysisError { issues });
    }
    for (method, returns) in spec.methods.iter_mut().zip(results) {
        method.returns = returns;
    }
    Ok(())
}

fn expression(source: &str) -> Regex {
    Regex::new(source).expect("analyzer expressions are fixed valid regular expressions")
}

fn captured_type(capture: &Captures<'_>, known_types: &HashSet<&str>) -> Result<TypeExpr, String> {
    let name = &capture["ty"];
    let ty = match name {
        "Integer" => TypeExpr::Integer,
        "Float" => TypeExpr::Float,
        "Boolean" => TypeExpr::Boolean,
        "True" => TypeExpr::True,
        "String" => TypeExpr::String,
        name if known_types.contains(name) => TypeExpr::Named(name.into()),
        _ => {
            return Err(format!(
                "unknown result type {name}; add an explicit result override"
            ));
        }
    };
    Ok(if capture.name("array").is_some() {
        TypeExpr::Array(Box::new(ty))
    } else {
        ty
    })
}
