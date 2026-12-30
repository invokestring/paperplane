use std::cmp::Reverse;

use crate::{MessageEntity, MessageEntityType};

use super::FormattedTextError;

#[derive(Debug)]
pub(super) struct EntityRange {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum EntityClass {
    Quote,
    Monospace,
    Continuous,
    Style,
    Unknown,
}

const ENTITY_CLASSES: [EntityClass; 5] = [
    EntityClass::Quote,
    EntityClass::Monospace,
    EntityClass::Continuous,
    EntityClass::Style,
    EntityClass::Unknown,
];

pub(super) fn validate_nesting(
    entities: &[MessageEntity],
    mut ranges: Vec<EntityRange>,
) -> Result<(), FormattedTextError> {
    ranges.sort_unstable_by_key(|range| {
        (
            range.start,
            Reverse(range.end),
            classify(&entities[range.index].kind),
            range.index,
        )
    });
    let mut parents: Vec<&EntityRange> = Vec::new();
    let mut depths = [0_usize; ENTITY_CLASSES.len()];
    for range in &ranges {
        while let Some(parent) = parents
            .last()
            .copied()
            .filter(|parent| parent.end <= range.start)
        {
            depths[classify(&entities[parent.index].kind) as usize] -= 1;
            parents.pop();
        }
        if let Some(parent) = parents.last()
            && range.end > parent.end
        {
            return Err(FormattedTextError::CrossingEntities {
                first: parent.index,
                second: range.index,
            });
        }
        let class = classify(&entities[range.index].kind);
        let forbidden = ENTITY_CLASSES
            .into_iter()
            .find(|&ancestor| depths[ancestor as usize] != 0 && !allowed(ancestor, class));
        if let Some(forbidden) = forbidden {
            let parent = parents
                .iter()
                .rev()
                .find(|parent| classify(&entities[parent.index].kind) == forbidden)
                .expect("a nonzero active entity-class depth implies an open ancestor");
            return Err(FormattedTextError::InvalidEntityNesting {
                outer: entities[parent.index].kind.clone(),
                inner: entities[range.index].kind.clone(),
            });
        }
        depths[class as usize] += 1;
        parents.push(range);
    }
    Ok(())
}

fn classify(kind: &MessageEntityType) -> EntityClass {
    match kind {
        MessageEntityType::Bold
        | MessageEntityType::Italic
        | MessageEntityType::Underline
        | MessageEntityType::Strikethrough
        | MessageEntityType::Spoiler => EntityClass::Style,
        MessageEntityType::Code | MessageEntityType::Pre => EntityClass::Monospace,
        MessageEntityType::Blockquote | MessageEntityType::ExpandableBlockquote => {
            EntityClass::Quote
        }
        MessageEntityType::Unknown(_) => EntityClass::Unknown,
        _ => EntityClass::Continuous,
    }
}

fn allowed(outer: EntityClass, inner: EntityClass) -> bool {
    outer == EntityClass::Unknown
        || match inner {
            EntityClass::Quote => outer == EntityClass::Style,
            EntityClass::Monospace => outer == EntityClass::Quote,
            EntityClass::Continuous => {
                matches!(outer, EntityClass::Quote | EntityClass::Style)
            }
            EntityClass::Style => outer != EntityClass::Monospace,
            EntityClass::Unknown => true,
        }
}
