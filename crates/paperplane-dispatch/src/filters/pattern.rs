use std::collections::BTreeMap;
use std::future::Future;
use std::ops::Range;
use std::sync::Arc;
use std::task::Poll;

use paperplane_types::Message;
use regex::Regex;

use super::{Filter, FilterExpr, FilterOutcome, FilterResult};
use crate::{Context, Extensions, FromContext, Rejection};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Captures {
    text: Arc<str>,
    groups: Arc<[Option<Range<usize>>]>,
    names: Arc<BTreeMap<String, usize>>,
}

impl Captures {
    pub fn get(&self, index: usize) -> Option<&str> {
        self.groups
            .get(index)?
            .as_ref()
            .map(|range| &self.text[range.clone()])
    }

    pub fn name(&self, name: &str) -> Option<&str> {
        self.get(*self.names.get(name)?)
    }

    pub fn len(&self) -> usize {
        self.groups.len()
    }

    pub fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }
}

impl FromContext for Captures {
    fn from_context(context: &Context) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::poll_fn(move |_| {
            Poll::Ready(context.extensions().get::<Self>().cloned().ok_or(
                Rejection::MissingField {
                    field: "regex captures",
                },
            ))
        })
    }
}

#[derive(Debug, Clone)]
pub struct RegexFilter {
    regex: Regex,
    names: Arc<BTreeMap<String, usize>>,
}

pub fn regex(pattern: &str) -> Result<FilterExpr<RegexFilter>, regex::Error> {
    let regex = Regex::new(pattern)?;
    let names = regex
        .capture_names()
        .enumerate()
        .filter_map(|(index, name)| name.map(|name| (name.to_owned(), index)))
        .collect();
    Ok(FilterExpr::new(RegexFilter {
        regex,
        names: Arc::new(names),
    }))
}

impl Filter<Message> for RegexFilter {
    fn check(
        &self,
        event: &Message,
        _context: &Context,
    ) -> impl Future<Output = FilterResult> + Send {
        std::future::poll_fn(move |_| {
            let Some((text, captures)) = event
                .text
                .as_deref()
                .and_then(|text| self.regex.captures(text).map(|captures| (text, captures)))
            else {
                return Poll::Ready(Ok(FilterOutcome::Rejected));
            };
            let groups = captures
                .iter()
                .map(|group| group.map(|group| group.range()))
                .collect();
            let captures = Captures {
                text: Arc::from(text),
                groups,
                names: Arc::clone(&self.names),
            };
            let mut data = Extensions::default();
            data.insert(captures);
            Poll::Ready(Ok(FilterOutcome::Matched(data)))
        })
    }
}
