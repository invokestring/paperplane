use regex::Regex;

use super::{AnalysisError, expression};
use crate::spec::ir::{Constraint, Field, LengthUnit, Spec, TypeExpr, TypeKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldReport {
    pub strings_without_enum: Vec<String>,
}

#[derive(Debug)]
struct FieldPatterns {
    links: Regex,
    enumeration: Regex,
    quoted: Regex,
    constant: Regex,
    range: Regex,
    default: Regex,
}

impl FieldPatterns {
    fn new() -> Self {
        Self {
            links: expression(r"\[([^\]]+)\]\([^)]*\)"),
            enumeration: expression(
                r"(?i)\b(?:can be (?:one of|either)|either|currently,? (?:can be|one of)|must be one of)\b",
            ),
            quoted: expression(r#"“([^”]+)”|"([^"]+)""#),
            constant: expression(
                r#"(?i)\b(?:always|must be)\s+(?:“(?P<curly>[^”]+)”|"(?P<quoted>[^"]+)"|_(?P<em>[A-Za-z0-9_]+)_|(?P<number>-?\d+)\b)"#,
            ),
            range: expression(
                r"(?P<min>-?\d+)\s*[-–]\s*(?P<max>-?\d+)(?:\s+(?P<unit>characters|bytes|items))?",
            ),
            default: expression(
                r#"(?i)\bDefaults to\s+(?P<value>-?\d+(?:\.\d+)?|_(?:True|False)_|True|False|“[^”]*”|"[^"]*")"#,
            ),
        }
    }

    fn string_values(&self, field: &mut Field, description: &str) -> Result<(), String> {
        if field.ty == TypeExpr::String
            && !has_string_values(field)
            && let Some(cue) = self.enumeration.find(description)
        {
            let clause = description[cue.end()..]
                .split(". ")
                .next()
                .expect("splitting a string always yields at least one part");
            let mut values = Vec::new();
            for capture in self.quoted.captures_iter(clause) {
                let value = capture
                    .get(1)
                    .or_else(|| capture.get(2))
                    .expect("quoted expressions capture one literal")
                    .as_str()
                    .to_owned();
                if !values.contains(&value) {
                    values.push(value);
                }
            }
            if values.is_empty() {
                return Err(
                    "enumeration phrase has no recognized literal list; add an override".into(),
                );
            }
            field.constraints.push(Constraint::Values(values));
        }
        Ok(())
    }

    fn annotate(&self, field: &mut Field) -> Result<(), String> {
        let description = self
            .links
            .replace_all(&field.description, "$1")
            .into_owned();
        self.string_values(field, &description)?;
        for capture in self.constant.captures_iter(&description) {
            let matched = capture
                .get(0)
                .expect("a regex capture always includes the full match");
            if !unconditional(&description, matched.start(), matched.end()) {
                continue;
            }
            if let Some(number) = capture.name("number")
                && description[number.end()..].starts_with(['-', '–'])
            {
                continue;
            }
            let value = ["curly", "quoted", "em", "number"]
                .iter()
                .find_map(|name| capture.name(name))
                .expect("constant expressions capture one value")
                .as_str();
            append(&mut field.constraints, Constraint::Constant(value.into()));
        }
        self.numeric_ranges(field, &description)?;
        for capture in self.default.captures_iter(&description) {
            let value = capture["value"].trim_matches(['_', '“', '”', '"']);
            append(&mut field.constraints, Constraint::Default(value.into()));
        }
        Ok(())
    }

    fn numeric_ranges(&self, field: &mut Field, description: &str) -> Result<(), String> {
        for capture in self.range.captures_iter(description) {
            let explicit_unit = capture.name("unit");
            if explicit_unit.is_none() {
                match field.ty {
                    TypeExpr::Integer | TypeExpr::Float => {}
                    TypeExpr::Array(_) => {
                        let start = capture
                            .get(0)
                            .expect("a regex capture always includes the full match")
                            .start();
                        let prefix = description[..start].trim_end().to_ascii_lowercase();
                        if ![" of", "include", "contain", "contains"]
                            .iter()
                            .any(|ending| prefix.ends_with(ending))
                        {
                            continue;
                        }
                    }
                    _ => continue,
                }
            }
            let min = capture["min"]
                .parse::<i64>()
                .map_err(|error| error.to_string())?;
            let max = capture["max"]
                .parse::<i64>()
                .map_err(|error| error.to_string())?;
            if min > max {
                return Err(format!("inverted range {min}-{max}; add an override"));
            }
            let unit = match explicit_unit.map(|unit| unit.as_str()) {
                Some("characters") => Some(LengthUnit::Characters),
                Some("bytes") => Some(LengthUnit::Bytes),
                Some("items") => Some(LengthUnit::Items),
                _ if matches!(field.ty, TypeExpr::Array(_)) => Some(LengthUnit::Items),
                _ => None,
            };
            let constraint = if let Some(unit) = unit {
                Constraint::Length {
                    min: u64::try_from(min).map_err(|error| error.to_string())?,
                    max: u64::try_from(max).map_err(|error| error.to_string())?,
                    unit,
                }
            } else {
                Constraint::Range { min, max }
            };
            append(&mut field.constraints, constraint);
        }
        Ok(())
    }
}

pub fn analyze_fields(spec: &mut Spec) -> Result<FieldReport, AnalysisError> {
    let patterns = FieldPatterns::new();
    let mut annotated = spec.clone();
    let mut issues = Vec::new();
    let mut report = FieldReport {
        strings_without_enum: Vec::new(),
    };
    for definition in &mut annotated.types {
        if let TypeKind::Object { fields } = &mut definition.kind {
            annotate_fields(
                &patterns,
                &definition.name,
                fields,
                &mut report,
                &mut issues,
            );
        }
    }
    for method in &mut annotated.methods {
        annotate_fields(
            &patterns,
            &method.name,
            &mut method.params,
            &mut report,
            &mut issues,
        );
    }
    if !issues.is_empty() {
        return Err(AnalysisError { issues });
    }
    report.strings_without_enum.sort();
    *spec = annotated;
    Ok(report)
}

fn annotate_fields(
    patterns: &FieldPatterns,
    parent: &str,
    fields: &mut [Field],
    report: &mut FieldReport,
    issues: &mut Vec<String>,
) {
    for field in fields {
        let location = format!("{parent}.{}", field.name);
        if let Err(error) = patterns.annotate(field) {
            issues.push(format!("{location}: {error}"));
        }
        if field.ty == TypeExpr::String && !has_string_values(field) {
            report.strings_without_enum.push(location);
        }
    }
}

fn has_string_values(field: &Field) -> bool {
    field
        .constraints
        .iter()
        .any(|constraint| matches!(constraint, Constraint::Values(_) | Constraint::Constant(_)))
}

fn append(constraints: &mut Vec<Constraint>, constraint: Constraint) {
    if !constraints.contains(&constraint) {
        constraints.push(constraint);
    }
}

fn unconditional(description: &str, start: usize, end: usize) -> bool {
    let suffix = description[end..]
        .trim_start_matches(|character: char| character.is_whitespace() || character == ',')
        .to_ascii_lowercase();
    if suffix
        .split_whitespace()
        .next()
        .is_some_and(|word| ["for", "if", "when", "unless"].contains(&word))
    {
        return false;
    }
    let prefix = description[..start]
        .rsplit(". ")
        .next()
        .expect("splitting a string always yields at least one part")
        .to_ascii_lowercase();
    !prefix
        .split(|character: char| !character.is_alphabetic())
        .any(|word| ["if", "when", "unless"].contains(&word))
}
