use std::fmt;

use quote::ToTokens;
use syn::{Attribute, Expr, ImplItem, Item, Lit, Meta, Visibility};

const REFERENCE: &str = "https://core.telegram.org/bots/api#";
const REFERENCE_LABEL: &str = "[Telegram Bot API](";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemKind {
    Description,
    Reference,
}

impl fmt::Display for ProblemKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Description => "documentation has no description",
            Self::Reference => "documentation has no link to core.telegram.org/bots/api",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub item: String,
    pub kind: ProblemKind,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inspection {
    pub items: usize,
    pub problems: Vec<Problem>,
}

pub fn inspect(file: &syn::File) -> Inspection {
    let mut inspection = Inspection::default();
    inspect_items(&file.items, &mut inspection);
    inspection
}

fn inspect_items(items: &[Item], inspection: &mut Inspection) {
    for item in items {
        match item {
            Item::Struct(item) => {
                inspection.record(&item.vis, &item.attrs, || format!("struct {}", item.ident));
            }
            Item::Enum(item) => {
                inspection.record(&item.vis, &item.attrs, || format!("enum {}", item.ident));
            }
            Item::Type(item) => {
                inspection.record(&item.vis, &item.attrs, || format!("type {}", item.ident));
            }
            Item::Trait(item) => {
                inspection.record(&item.vis, &item.attrs, || format!("trait {}", item.ident));
            }
            Item::Fn(item) => {
                inspection.record(&item.vis, &item.attrs, || format!("fn {}", item.sig.ident));
            }
            Item::Impl(item) if item.trait_.is_none() => {
                let owner = compact(&item.self_ty);
                for member in &item.items {
                    if let ImplItem::Fn(method) = member {
                        inspection.record(&method.vis, &method.attrs, || {
                            format!("fn {owner}::{}", method.sig.ident)
                        });
                    }
                }
            }
            Item::Mod(item) => {
                if let Some((_, items)) = &item.content {
                    inspect_items(items, inspection);
                }
            }
            _ => {}
        }
    }
}

impl Inspection {
    fn record(
        &mut self,
        visibility: &Visibility,
        attributes: &[Attribute],
        name: impl Fn() -> String,
    ) {
        if !matches!(visibility, Visibility::Public(_)) {
            return;
        }
        self.items += 1;
        let lines = documentation(attributes);
        for kind in missing(&lines) {
            self.problems.push(Problem { item: name(), kind });
        }
    }
}

fn compact(tokens: &impl ToTokens) -> String {
    tokens
        .to_token_stream()
        .to_string()
        .split_whitespace()
        .collect()
}

fn documentation(attributes: &[Attribute]) -> Vec<String> {
    attributes
        .iter()
        .filter_map(|attribute| match &attribute.meta {
            Meta::NameValue(pair) if pair.path.is_ident("doc") => match &pair.value {
                Expr::Lit(literal) => match &literal.lit {
                    Lit::Str(text) => Some(text.value()),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        })
        .collect()
}

pub fn missing(lines: &[String]) -> Vec<ProblemKind> {
    let mut problems = Vec::new();
    if !lines
        .iter()
        .any(|line| !line.trim().is_empty() && !is_reference_line(line))
    {
        problems.push(ProblemKind::Description);
    }
    if !lines.iter().any(|line| has_reference(line)) {
        problems.push(ProblemKind::Reference);
    }
    problems
}

fn has_reference(line: &str) -> bool {
    line.match_indices(REFERENCE).any(|(index, matched)| {
        line[index + matched.len()..]
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_alphanumeric())
    })
}

fn is_reference_line(line: &str) -> bool {
    line.trim()
        .strip_prefix(REFERENCE_LABEL)
        .and_then(|rest| rest.strip_prefix(REFERENCE))
        .and_then(|rest| rest.strip_suffix(')'))
        .is_some_and(|anchor| {
            !anchor.is_empty()
                && anchor
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || character == '-')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(source: &str) -> Vec<(String, ProblemKind)> {
        inspect(&syn::parse_str(source).unwrap())
            .problems
            .into_iter()
            .map(|problem| (problem.item, problem.kind))
            .collect()
    }

    #[test]
    fn accepts_a_description_followed_by_the_specification_link() {
        let source = r"
            /// This object represents a chat.
            ///
            /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
            pub struct Chat {}
            impl crate::Bot {
                /// Use this method to send text messages.
                ///
                /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
                pub fn send_message(&self) {}
            }
        ";
        let inspection = inspect(&syn::parse_str(source).unwrap());
        assert_eq!(inspection.items, 2);
        assert_eq!(inspection.problems, []);
    }

    #[test]
    fn reports_public_types_without_any_documentation() {
        assert_eq!(
            problems("pub enum ChatAction { Typing }"),
            [
                ("enum ChatAction".to_owned(), ProblemKind::Description),
                ("enum ChatAction".to_owned(), ProblemKind::Reference),
            ]
        );
    }

    #[test]
    fn a_bare_specification_link_is_not_a_description() {
        let source = r"
            /// [Telegram Bot API](https://core.telegram.org/bots/api#chat)
            pub struct Chat {}
        ";
        assert_eq!(
            problems(source),
            [("struct Chat".to_owned(), ProblemKind::Description)]
        );
    }

    #[test]
    fn a_description_without_the_specification_link_is_reported() {
        let source = r"
            /// Unique identifier, see https://core.telegram.org/bots/api# for details.
            pub type Identifier = i64;
        ";
        assert_eq!(
            problems(source),
            [("type Identifier".to_owned(), ProblemKind::Reference)]
        );
    }

    #[test]
    fn reports_public_methods_and_functions_with_their_owner() {
        let source = r"
            impl crate::Request<crate::GetUpdates> {
                pub fn offset(self) -> Self { self }
                fn private(self) {}
                pub(crate) fn internal(self) {}
            }
            pub fn user() {}
            pub mod nested {
                pub fn chat() {}
            }
        ";
        let items: Vec<_> = problems(source)
            .into_iter()
            .filter(|(_, kind)| *kind == ProblemKind::Reference)
            .map(|(item, _)| item)
            .collect();
        assert_eq!(
            items,
            [
                "fn crate::Request<crate::GetUpdates>::offset",
                "fn user",
                "fn chat"
            ]
        );
    }

    #[test]
    fn trait_implementations_and_private_items_are_not_inspected() {
        let source = r"
            struct Private;
            pub(crate) struct Internal;
            impl Default for Private {
                fn default() -> Self { Self }
            }
            #[test]
            fn constructs_message() {}
        ";
        assert_eq!(
            inspect(&syn::parse_str(source).unwrap()),
            Inspection::default()
        );
    }
}
