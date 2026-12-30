use std::cell::Cell;

use paperplane_types::{FormattedText, Html, MessageEntity};

#[test]
fn joining_visits_each_part_once_and_keeps_entity_offsets_and_explicit_empty_lists() {
    let visits = Cell::new(0);
    let parts = [
        FormattedText::new("😀"),
        FormattedText::with_entities("👩‍💻", [MessageEntity::new("bold", 0, 5)]),
        FormattedText::with_entities("", []),
        FormattedText::with_entities("!", [MessageEntity::new("italic", 0, 1)]),
    ];
    let joined =
        FormattedText::try_join(parts.into_iter().inspect(|_| visits.set(visits.get() + 1)))
            .unwrap();
    assert_eq!(visits.get(), 4);
    assert_eq!(joined.text(), "😀👩‍💻!");
    assert_eq!(
        joined.entities().unwrap(),
        [
            MessageEntity::new("bold", 2, 5),
            MessageEntity::new("italic", 7, 1)
        ]
    );
    joined.validate_entities().unwrap();
    assert_eq!(FormattedText::try_join([]).unwrap().entities(), None);
    assert_eq!(
        FormattedText::try_join([FormattedText::with_entities("", [])])
            .unwrap()
            .entities(),
        Some([].as_slice())
    );
}

#[test]
fn joining_stops_consuming_the_iterator_when_a_part_is_invalid() {
    let visits = Cell::new(0);
    let parts = [
        FormattedText::new("valid"),
        FormattedText::from(Html("<b>raw</b>")),
        FormattedText::new("unreached"),
    ];
    assert!(
        FormattedText::try_join(parts.into_iter().inspect(|_| visits.set(visits.get() + 1)))
            .is_err()
    );
    assert_eq!(visits.get(), 2);
}
