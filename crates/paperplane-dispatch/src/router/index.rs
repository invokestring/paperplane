use std::collections::HashMap;
use std::fmt;

use paperplane_types::UpdateKind;

use super::Route;
use crate::Context;
use crate::filters::RouteKey;

#[derive(Clone, Default)]
pub(super) struct Routes {
    pub(super) ordered: Vec<Route>,
    pub(super) index: Option<Box<Index>>,
}

impl fmt::Debug for Routes {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.ordered.fmt(formatter)
    }
}

impl Routes {
    pub(super) fn push(&mut self, route: Route) {
        let position = self.ordered.len();
        if position == 1 {
            Index::register(&mut self.index, self.ordered[0].filter.route_key(), 0);
        }
        if position != 0 {
            Index::register(&mut self.index, route.filter.route_key(), position);
        }
        self.ordered.push(route);
    }
}

#[derive(Clone, Default)]
pub(super) struct Index {
    exact: HashMap<Box<str>, Vec<usize>>,
    commands: HashMap<Box<str>, Vec<usize>>,
    other: Vec<usize>,
}

impl Index {
    fn register(slot: &mut Option<Box<Self>>, key: Option<RouteKey<'_>>, position: usize) {
        if let Some(key) = key {
            let index = slot.get_or_insert_with(|| {
                Box::new(Index {
                    other: (0..position).collect(),
                    ..Index::default()
                })
            });
            let (table, name) = match key {
                RouteKey::Exact(name) => (&mut index.exact, name),
                RouteKey::Command(name) => (&mut index.commands, name),
            };
            if let Some(positions) = table.get_mut(name) {
                positions.push(position);
            } else {
                table.insert(name.into(), vec![position]);
            }
        } else if let Some(index) = slot {
            index.other.push(position);
        }
    }
    pub(super) fn candidates(&self, context: &Context) -> impl Iterator<Item = usize> + '_ {
        let text = match &context.update().kind {
            UpdateKind::CallbackQuery(query) => query.data.as_deref(),
            _ => crate::generated::message_event(context).and_then(|event| event.text.as_deref()),
        };
        let exact = text.and_then(|key| self.exact.get(key));
        let commands = if self.commands.is_empty() {
            None
        } else {
            text.and_then(|text| {
                let mut chars = text.chars();
                chars.next()?;
                let name = chars
                    .as_str()
                    .split(|c: char| c == '@' || c.is_whitespace())
                    .next()?;
                self.commands.get(name)
            })
        };
        let mut lists = [
            self.other.as_slice(),
            exact.map_or(&[][..], Vec::as_slice),
            commands.map_or(&[][..], Vec::as_slice),
        ];
        std::iter::from_fn(move || {
            let list = lists
                .iter_mut()
                .filter(|list| !list.is_empty())
                .min_by_key(|list| list[0])?;
            let (&next, rest) = list.split_first()?;
            *list = rest;
            Some(next)
        })
    }
}
