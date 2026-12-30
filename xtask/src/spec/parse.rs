use std::collections::HashSet;

use scraper::{ElementRef, Html, Selector};

use super::fetch::extract_version;
use super::ir::{Field, MethodDef, Spec, TypeDef, TypeExpr, TypeKind};
use super::markdown;
use crate::Result;

pub fn parse(html: &str) -> Result<Spec> {
    let document = Html::parse_document(html);
    let content = document
        .select(&selector("#dev_page_content"))
        .next()
        .ok_or("missing #dev_page_content")?;
    let content_html = content.html();
    let version = extract_version(&content_html).ok_or("missing or invalid Bot API version")?;
    let release_date = content
        .select(&selector("h4"))
        .find_map(|heading| parse_date(&plain(heading)))
        .ok_or("missing release date")?;
    let mut spec = Spec {
        version: version.into(),
        release_date,
        sections: Vec::new(),
        types: Vec::new(),
        methods: Vec::new(),
    };
    let elements: Vec<_> = content.children().filter_map(ElementRef::wrap).collect();
    let mut section = String::new();
    let mut names = HashSet::new();
    for (index, element) in elements.iter().enumerate() {
        match element.value().name() {
            "h3" => {
                section = plain(*element);
                spec.sections.push(section.clone());
            }
            "h4" => {
                let name = plain(*element);
                if section == "Recent changes" || !identifier(&name) {
                    continue;
                }
                if section.is_empty() {
                    return Err(format!("{name}: definition has no section").into());
                }
                if !names.insert(name.clone()) {
                    return Err(format!("duplicate definition: {name}").into());
                }
                let body = &elements[index + 1..];
                let end = body
                    .iter()
                    .position(|element| matches!(element.value().name(), "h3" | "h4"))
                    .unwrap_or(body.len());
                let body = &body[..end];
                let description = description(body);
                if name.as_bytes()[0].is_ascii_uppercase() {
                    let kind = type_kind(&name, body, &description)?;
                    spec.types.push(TypeDef {
                        name,
                        section: section.clone(),
                        description,
                        kind,
                    });
                } else {
                    let params = fields(&name, body, true)?.unwrap_or_default();
                    spec.methods.push(MethodDef {
                        name,
                        section: section.clone(),
                        description,
                        params,
                        returns: None,
                    });
                }
            }
            _ => {}
        }
    }
    Ok(spec)
}

fn selector(value: &str) -> Selector {
    Selector::parse(value).expect("all parser selectors are fixed valid CSS")
}

fn plain(element: ElementRef<'_>) -> String {
    element
        .text()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn identifier(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && name.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

fn description(body: &[ElementRef<'_>]) -> String {
    body.iter()
        .filter(|element| {
            matches!(
                element.value().name(),
                "p" | "blockquote" | "ul" | "ol" | "pre"
            )
        })
        .map(|element| markdown::render(*element).trim().to_owned())
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn type_kind(name: &str, body: &[ElementRef<'_>], description: &str) -> Result<TypeKind> {
    if let Some(fields) = fields(name, body, false)? {
        return Ok(TypeKind::Object { fields });
    }
    for list in body.iter().filter(|element| element.value().name() == "ul") {
        let variants: Option<Vec<_>> = list
            .select(&selector("li"))
            .map(|item| {
                let link = item.select(&selector("a")).next()?;
                let name = plain(link);
                (identifier(&name)
                    && name.as_bytes()[0].is_ascii_uppercase()
                    && plain(item) == name
                    && link.attr("href")
                        == Some(format!("#{}", name.to_ascii_lowercase()).as_str()))
                .then_some(name)
            })
            .collect();
        if let Some(variants) = variants.filter(|variants| !variants.is_empty()) {
            return Ok(TypeKind::Union {
                variants,
                native_forms: vec![],
                discriminator: None,
            });
        }
    }
    let lower = description.to_ascii_lowercase();
    if name == "InputFile"
        || lower.contains("currently holds no information")
        || lower.contains("a placeholder")
    {
        Ok(TypeKind::Marker)
    } else {
        Err(format!("{name}: no field table, union variants, or marker description").into())
    }
}

fn fields(name: &str, body: &[ElementRef<'_>], method: bool) -> Result<Option<Vec<Field>>> {
    let Some(table) = body
        .iter()
        .find(|element| element.value().name() == "table")
    else {
        return Ok(None);
    };
    let headers: Vec<_> = table.select(&selector("th")).map(plain).collect();
    let expected = if method {
        vec!["Parameter", "Type", "Required", "Description"]
    } else {
        vec!["Field", "Type", "Description"]
    };
    if headers != expected {
        return Err(format!("{name}: unexpected table headers: {headers:?}").into());
    }
    let mut fields = Vec::new();
    let mut names = HashSet::new();
    for row in table.select(&selector("tr")) {
        let cells: Vec<_> = row
            .children()
            .filter_map(ElementRef::wrap)
            .filter(|element| element.value().name() == "td")
            .collect();
        if cells.is_empty() {
            continue;
        }
        if cells.len() != expected.len() {
            return Err(format!(
                "{name}: expected {} cells, found {}",
                expected.len(),
                cells.len()
            )
            .into());
        }
        let field_name = plain(cells[0]);
        let location = format!("{name}.{field_name}");
        if !names.insert(field_name.clone()) {
            return Err(format!("{location}: duplicate field").into());
        }
        let ty = type_expr(&plain(cells[1])).map_err(|error| format!("{location}: {error}"))?;
        let description_cell = cells[cells.len() - 1];
        let required = if method {
            match plain(cells[2]).as_str() {
                "Yes" => true,
                "Optional" => false,
                value => return Err(format!("{location}: unknown Required value {value:?}").into()),
            }
        } else {
            !plain(description_cell).starts_with("Optional.")
        };
        fields.push(Field {
            name: field_name,
            ty,
            required,
            description: markdown::render(description_cell).trim().to_owned(),
            constraints: Vec::new(),
        });
    }
    Ok(Some(fields))
}

fn type_expr(source: &str) -> Result<TypeExpr> {
    if let Some(item) = source.strip_prefix("Array of ") {
        return Ok(TypeExpr::Array(Box::new(type_expr(item)?)));
    }
    let alternatives = source.replace(", ", " or ").replace(" and ", " or ");
    if alternatives.contains(" or ") {
        let variants = alternatives
            .split(" or ")
            .map(type_expr)
            .collect::<Result<Vec<_>>>()?;
        return Ok(TypeExpr::OneOf(variants));
    }
    match source {
        "Integer" => Ok(TypeExpr::Integer),
        "Float" => Ok(TypeExpr::Float),
        "Boolean" => Ok(TypeExpr::Boolean),
        "True" => Ok(TypeExpr::True),
        "String" => Ok(TypeExpr::String),
        "InputFile" => Ok(TypeExpr::InputFile),
        name if identifier(name) && name.as_bytes()[0].is_ascii_uppercase() => {
            Ok(TypeExpr::Named(name.into()))
        }
        _ => Err(format!("unrecognized type expression {source:?}").into()),
    }
}

fn parse_date(source: &str) -> Option<String> {
    let mut parts = source.split_whitespace();
    let month_name = parts.next()?;
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let month = months.iter().position(|name| *name == month_name)? + 1;
    let day: u8 = parts.next()?.strip_suffix(',')?.parse().ok()?;
    let year: u16 = parts.next()?.parse().ok()?;
    let leap_year =
        year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days = match month {
        2 if leap_year => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if parts.next().is_some() || !(1..=days).contains(&day) {
        return None;
    }
    Some(format!("{year:04}-{month:02}-{day:02}"))
}
