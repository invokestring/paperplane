use paperplane_types::{MessageEntity, MessageEntityType};

use crate::StyledText;

pub const MESSAGE_TEXT_LIMIT: usize = 4096;
pub const CAPTION_LIMIT: usize = 1024;

#[must_use]
pub fn split_text(text: impl Into<StyledText>, limit: usize) -> Vec<StyledText> {
    let (text, entities) = text.into().into_parts();
    let unbreakable = Unbreakable::new(&entities);
    let mut parts = Vec::new();
    let mut rest = text.as_str();
    let mut offset = 0;
    while !rest.is_empty() {
        let cut = next_cut(rest, limit, |units| unbreakable.contains(offset + units));
        parts.push(part(&rest[..cut.bytes], offset, cut.units, &entities));
        rest = &rest[cut.bytes..];
        offset += cut.units;
    }
    parts
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Cut {
    bytes: usize,
    units: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Boundary {
    Paragraph,
    Line,
    Sentence,
    Space,
    Character,
}

const BOUNDARY_KINDS: usize = 5;

fn boundary(previous: Option<char>, character: char) -> Boundary {
    match (previous, character) {
        (Some('\n'), '\n') => Boundary::Paragraph,
        (_, '\n') => Boundary::Line,
        (Some('.' | '!' | '?' | '…'), space) if space.is_whitespace() => Boundary::Sentence,
        (_, space) if space.is_whitespace() => Boundary::Space,
        _ => Boundary::Character,
    }
}

fn next_cut(text: &str, limit: usize, is_unbreakable: impl Fn(usize) -> bool) -> Cut {
    let mut preferred = [[None; BOUNDARY_KINDS]; 2];
    let mut last = None;
    let mut units = 0;
    let mut previous = None;
    for (byte, character) in text.char_indices() {
        units += character.len_utf16();
        let cut = Cut {
            bytes: byte + character.len_utf8(),
            units,
        };
        if units > limit {
            return preferred
                .into_iter()
                .flatten()
                .flatten()
                .next()
                .or(last)
                .unwrap_or(cut);
        }
        if 2 * units > limit {
            let kind = boundary(previous, character);
            preferred[usize::from(is_unbreakable(units))][kind as usize] = Some(cut);
        }
        last = Some(cut);
        previous = Some(character);
    }
    Cut {
        bytes: text.len(),
        units,
    }
}

#[derive(Debug)]
struct Unbreakable {
    starts: Vec<usize>,
    ends: Vec<usize>,
}

impl Unbreakable {
    fn new(entities: &[MessageEntity]) -> Self {
        let ranges = || {
            entities
                .iter()
                .filter(|entity| !survives_a_cut(&entity.kind))
                .filter_map(utf16_range)
        };
        let mut starts: Vec<usize> = ranges().map(|(start, _)| start).collect();
        let mut ends: Vec<usize> = ranges().map(|(_, end)| end).collect();
        starts.sort_unstable();
        ends.sort_unstable();
        Self { starts, ends }
    }

    fn contains(&self, position: usize) -> bool {
        let started = self.starts.partition_point(|start| *start < position);
        let ended = self.ends.partition_point(|end| *end <= position);
        started > ended
    }
}

fn survives_a_cut(kind: &MessageEntityType) -> bool {
    matches!(
        kind,
        MessageEntityType::Bold
            | MessageEntityType::Italic
            | MessageEntityType::Underline
            | MessageEntityType::Strikethrough
            | MessageEntityType::Spoiler
            | MessageEntityType::Blockquote
            | MessageEntityType::ExpandableBlockquote
    )
}

fn utf16_range(entity: &MessageEntity) -> Option<(usize, usize)> {
    let start = usize::try_from(entity.offset).ok()?;
    let length = usize::try_from(entity.length).ok()?;
    Some((start, start.checked_add(length)?))
}

fn part(text: &str, offset: usize, units: usize, entities: &[MessageEntity]) -> StyledText {
    let end = offset + units;
    let clipped = entities
        .iter()
        .filter_map(|entity| {
            let (entity_start, entity_end) = utf16_range(entity)?;
            let start = entity_start.max(offset);
            let end = entity_end.min(end);
            let mut piece = (start < end).then(|| entity.clone())?;
            piece.offset = i64::try_from(start - offset).ok()?;
            piece.length = i64::try_from(end - start).ok()?;
            Some(piece)
        })
        .collect();
    StyledText::from_nested_parts(text.to_owned(), clipped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundaries_are_ranked_from_paragraph_to_single_character() {
        assert_eq!(boundary(Some('\n'), '\n'), Boundary::Paragraph);
        assert_eq!(boundary(Some('a'), '\n'), Boundary::Line);
        assert_eq!(boundary(None, '\n'), Boundary::Line);
        assert_eq!(boundary(Some('…'), ' '), Boundary::Sentence);
        assert_eq!(boundary(Some('?'), '\t'), Boundary::Sentence);
        assert_eq!(boundary(Some('a'), '\u{a0}'), Boundary::Space);
        assert_eq!(boundary(Some('.'), 'a'), Boundary::Character);
        assert!((Boundary::Paragraph as usize) < (Boundary::Character as usize));
        assert_eq!(Boundary::Character as usize + 1, BOUNDARY_KINDS);
    }

    #[test]
    fn only_positions_strictly_inside_unbreakable_entities_are_avoided() {
        let unbreakable = Unbreakable::new(&[
            MessageEntity::new("bold", 0, 10),
            MessageEntity::new("code", 2, 3),
            MessageEntity::new("text_link", 5, 2).url("https://example.com"),
            MessageEntity::new("code", -1, 4),
        ]);
        let inside: Vec<usize> = (0..10)
            .filter(|position| unbreakable.contains(*position))
            .collect();
        assert_eq!(inside, [3, 4, 6]);
    }

    #[test]
    fn the_cut_falls_back_to_the_fullest_boundary_and_to_one_oversized_character() {
        let free = |_| false;
        assert_eq!(next_cut("a😀", 2, free), Cut { bytes: 1, units: 1 });
        assert_eq!(next_cut("😀a", 1, free), Cut { bytes: 4, units: 2 });
        assert_eq!(next_cut("abc", 3, free), Cut { bytes: 3, units: 3 });
        assert_eq!(
            next_cut("ab cd", 4, |units| units == 3),
            Cut { bytes: 4, units: 4 }
        );
    }
}
