use paperplane_types::{
    CallbackData, CallbackDataError, CallbackDataReader, CallbackDataWriter, InlineKeyboardMarkup,
};
use paperplane_utils::keyboard::*;
use proptest::prelude::*;

#[derive(Debug, Clone, PartialEq)]
struct Catalog {
    section: String,
    page: usize,
}

impl CallbackData for Catalog {
    fn pack(&self) -> Result<String, CallbackDataError> {
        let mut writer = CallbackDataWriter::new("catalog", ":")?;
        writer.push("section", &self.section)?;
        writer.push("page", &self.page)?;
        writer.finish()
    }

    fn unpack(data: &str) -> Result<Option<Self>, CallbackDataError> {
        let Some(mut reader) = CallbackDataReader::new(data, "catalog", ":")? else {
            return Ok(None);
        };
        let section = reader.parse("section")?;
        let page = reader.parse("page")?;
        reader.finish()?;
        Ok(Some(Self { section, page }))
    }
}

fn page_of(section: &str) -> impl Fn(usize) -> Catalog {
    let section = section.to_owned();
    move |page| Catalog {
        section: section.clone(),
        page,
    }
}

fn navigation(markup: &InlineKeyboardMarkup) -> Vec<(&str, &str)> {
    markup
        .inline_keyboard
        .last()
        .into_iter()
        .flatten()
        .map(|button| {
            (
                button.text.as_str(),
                button.callback_data.as_deref().unwrap_or_default(),
            )
        })
        .collect()
}

#[test]
fn pages_are_counted_from_one_and_cover_every_item_exactly_once() {
    let pagination = Pagination::new(23, 10);
    assert_eq!(pagination.pages(), 3);
    assert_eq!(pagination.current(), 1);
    assert_eq!(pagination.range(), 0..10);
    assert_eq!(pagination.previous_page(), None);
    assert_eq!(pagination.next_page(), Some(2));
    let second = pagination.page(2);
    assert_eq!(second.range(), 10..20);
    assert_eq!(
        (second.previous_page(), second.next_page()),
        (Some(1), Some(3))
    );
    let last = pagination.page(3);
    assert_eq!(last.range(), 20..23);
    assert_eq!((last.previous_page(), last.next_page()), (Some(2), None));
    assert_eq!(Pagination::new(20, 10).pages(), 2);
    assert_eq!(Pagination::new(20, 10).page(2).range(), 10..20);
}

#[test]
fn out_of_range_pages_and_degenerate_sizes_are_clamped_instead_of_failing() {
    let pagination = Pagination::new(23, 10);
    assert_eq!(pagination.page(0).current(), 1);
    assert_eq!(pagination.page(99).current(), 3);
    assert_eq!(pagination.page(usize::MAX).range(), 20..23);
    let empty = Pagination::new(0, 10);
    assert_eq!((empty.pages(), empty.current()), (1, 1));
    assert_eq!(empty.range(), 0..0);
    assert_eq!((empty.previous_page(), empty.next_page()), (None, None));
    let unsized_page = Pagination::new(3, 0);
    assert_eq!(unsized_page.pages(), 3);
    assert_eq!(unsized_page.page(2).range(), 1..2);
    let huge = Pagination::new(usize::MAX, usize::MAX).page(2);
    assert_eq!(huge.range(), 0..usize::MAX);
}

#[test]
fn the_navigation_row_offers_only_existing_neighbour_pages() {
    let pagination = Pagination::new(45, 10);
    let row = |page| {
        let markup = InlineKeyboard::new()
            .row([Button::url("Сайт", "https://example.com")])
            .pagination(pagination.page(page), page_of("чай"))
            .build()
            .unwrap();
        assert_eq!(markup.inline_keyboard.len(), 2);
        navigation(&markup)
            .into_iter()
            .map(|(text, data)| (text.to_owned(), data.to_owned()))
            .collect::<Vec<_>>()
    };
    assert_eq!(row(1), [("2 ›".to_owned(), "catalog:чай:2".to_owned())]);
    assert_eq!(
        row(3),
        [
            ("‹ 2".to_owned(), "catalog:чай:2".to_owned()),
            ("4 ›".to_owned(), "catalog:чай:4".to_owned())
        ]
    );
    assert_eq!(row(5), [("‹ 4".to_owned(), "catalog:чай:4".to_owned())]);
    let single = InlineKeyboard::new()
        .row([Button::pay("pay")])
        .pagination(Pagination::new(3, 10), page_of("чай"))
        .build()
        .unwrap();
    assert_eq!(single.inline_keyboard.len(), 1);
}

#[test]
fn navigation_data_obeys_the_callback_limit_like_any_other_button() {
    let keyboard =
        InlineKeyboard::new().pagination(Pagination::new(30, 10), page_of(&"я".repeat(40)));
    assert!(matches!(
        keyboard.build(),
        Err(KeyboardError::CallbackData {
            ref text,
            source: CallbackDataError::TooLong { .. }
        }) if text == "2 ›"
    ));
    let separator =
        InlineKeyboard::new().pagination(Pagination::new(30, 10).page(2), page_of("a:b"));
    assert!(matches!(
        separator.build(),
        Err(KeyboardError::CallbackData { ref text, .. }) if text == "‹ 1"
    ));
}

proptest! {
    #[test]
    fn page_ranges_partition_the_items_in_order(items in 0_usize..500, per_page in 0_usize..40) {
        let pagination = Pagination::new(items, per_page);
        let mut covered = 0;
        for page in 1..=pagination.pages() {
            let current = pagination.page(page);
            prop_assert_eq!(current.current(), page);
            let range = current.range();
            prop_assert_eq!(range.start, covered);
            prop_assert!(range.len() <= per_page.max(1));
            prop_assert!(!range.is_empty() || items == 0);
            prop_assert_eq!(current.previous_page(), page.checked_sub(1).filter(|page| *page > 0));
            prop_assert_eq!(current.next_page(), Some(page + 1).filter(|next| *next <= pagination.pages()));
            covered = range.end;
        }
        prop_assert_eq!(covered, items);
    }
}
