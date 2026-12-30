use std::cmp::Reverse;
use std::collections::BTreeSet;

use paperplane_types::MessageEntity;

#[derive(Debug, Clone, Copy)]
pub(crate) enum Event<'a> {
    Text(&'a str),
    Open(&'a MessageEntity),
    Close(&'a MessageEntity),
}

type Piece = (usize, Reverse<usize>, usize);

pub(crate) fn events<'a>(text: &'a str, entities: &'a [MessageEntity]) -> Vec<Event<'a>> {
    let mut walker = Walker {
        text,
        entities,
        events: Vec::new(),
        open: Vec::new(),
        cursor: 0,
    };
    let mut pending = byte_ranges(text, entities);
    while let Some((start, Reverse(end), index)) = pending.pop_first() {
        walker.close_until(start);
        let end = match walker.open.last() {
            Some(&(parent_end, _)) if end > parent_end => {
                pending.insert((parent_end, Reverse(end), index));
                parent_end
            }
            _ => end,
        };
        walker.open(start, end, index);
    }
    walker.close_until(text.len());
    walker.text_until(text.len());
    walker.events
}

struct Walker<'a> {
    text: &'a str,
    entities: &'a [MessageEntity],
    events: Vec<Event<'a>>,
    open: Vec<(usize, usize)>,
    cursor: usize,
}

impl Walker<'_> {
    fn text_until(&mut self, position: usize) {
        if position > self.cursor {
            self.events
                .push(Event::Text(&self.text[self.cursor..position]));
            self.cursor = position;
        }
    }

    fn open(&mut self, start: usize, end: usize, index: usize) {
        self.text_until(start);
        self.events.push(Event::Open(&self.entities[index]));
        self.open.push((end, index));
    }

    fn close_until(&mut self, limit: usize) {
        while let Some(&(end, index)) = self.open.last().filter(|(end, _)| *end <= limit) {
            self.text_until(end);
            self.events.push(Event::Close(&self.entities[index]));
            self.open.pop();
        }
    }
}

fn byte_ranges(text: &str, entities: &[MessageEntity]) -> BTreeSet<Piece> {
    if entities.is_empty() {
        return BTreeSet::new();
    }
    let boundaries = utf16_boundaries(text);
    let byte_offset = |utf16_offset: usize| boundaries.get(utf16_offset).copied().flatten();
    entities
        .iter()
        .enumerate()
        .filter_map(|(index, entity)| {
            let start = usize::try_from(entity.offset).ok()?;
            let length = usize::try_from(entity.length).ok()?;
            let end = start.checked_add(length).filter(|end| *end > start)?;
            Some((byte_offset(start)?, Reverse(byte_offset(end)?), index))
        })
        .collect()
}

fn utf16_boundaries(text: &str) -> Vec<Option<usize>> {
    let mut boundaries = Vec::with_capacity(text.len() + 1);
    for (byte_offset, character) in text.char_indices() {
        boundaries.push(Some(byte_offset));
        if character.len_utf16() == 2 {
            boundaries.push(None);
        }
    }
    boundaries.push(Some(text.len()));
    boundaries
}

pub(crate) fn is_date_time_format(format: &str) -> bool {
    if format == "r" {
        return true;
    }
    let rest = format.strip_prefix('w').unwrap_or(format);
    let rest = rest.strip_prefix(['d', 'D']).unwrap_or(rest);
    let rest = rest.strip_prefix(['t', 'T']).unwrap_or(rest);
    rest.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trace(text: &str, entities: &[MessageEntity]) -> String {
        events(text, entities)
            .into_iter()
            .map(|event| match event {
                Event::Text(text) => text.to_owned(),
                Event::Open(entity) => format!("[{}", entity.kind.as_ref()),
                Event::Close(entity) => format!("{}]", entity.kind.as_ref()),
            })
            .collect()
    }

    #[test]
    fn crossing_entities_are_split_at_the_end_of_every_enclosing_entity() {
        let entities = [
            MessageEntity::new("bold", 0, 4),
            MessageEntity::new("italic", 1, 2),
            MessageEntity::new("code", 2, 5),
        ];
        assert_eq!(
            trace("abcdefgh", &entities),
            "[bolda[italicb[codeccode]italic][codedcode]bold][codeefgcode]h"
        );
    }

    #[test]
    fn equal_ranges_nest_in_entity_order_and_invalid_ranges_are_skipped() {
        let entities = [
            MessageEntity::new("bold", 0, 2),
            MessageEntity::new("italic", 0, 2),
            MessageEntity::new("code", 1, 1),
            MessageEntity::new("spoiler", 2, 1),
            MessageEntity::new("underline", i64::MAX, i64::MAX),
        ];
        assert_eq!(
            trace("😀x", &entities),
            "[bold[italic😀italic]bold][spoilerxspoiler]"
        );
        assert_eq!(trace("plain", &[]), "plain");
        assert_eq!(trace("", &entities), "");
    }

    #[test]
    fn date_time_formats_follow_the_bot_api_grammar() {
        for valid in ["", "r", "w", "d", "D", "t", "T", "wd", "wDT", "dt", "wT"] {
            assert!(is_date_time_format(valid), "{valid}");
        }
        for invalid in ["rw", "rr", "ww", "dD", "tw", "x", "wdtx", "Dw"] {
            assert!(!is_date_time_format(invalid), "{invalid}");
        }
    }
}
