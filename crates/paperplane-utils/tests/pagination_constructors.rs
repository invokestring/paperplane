use paperplane_utils::keyboard::{Pagination, PaginationError};

#[test]
fn try_new_reports_a_zero_page_size_instead_of_silently_clamping_it() {
    assert_eq!(
        Pagination::try_new(3, 0),
        Err(PaginationError::ZeroPageSize)
    );
    assert_eq!(
        PaginationError::ZeroPageSize.to_string(),
        "page size must be greater than zero"
    );
    assert_eq!(Pagination::new(3, 0).pages(), 3);
}

#[test]
fn try_new_agrees_with_new_on_every_usable_page_size() {
    for (items, per_page) in [(0, 1), (3, 10), (23, 10), (usize::MAX, usize::MAX)] {
        assert_eq!(
            Pagination::try_new(items, per_page),
            Ok(Pagination::new(items, per_page))
        );
    }
}

#[test]
fn the_renamed_neighbours_report_the_pages_around_the_current_one() {
    let pagination = Pagination::try_new(23, 10).unwrap();
    assert_eq!(
        (pagination.previous_page(), pagination.next_page()),
        (None, Some(2))
    );
    let second = pagination.page(2);
    assert_eq!(
        (second.previous_page(), second.next_page()),
        (Some(1), Some(3))
    );
    let last = pagination.page(3);
    assert_eq!((last.previous_page(), last.next_page()), (Some(2), None));
    let single = Pagination::try_new(3, 10).unwrap();
    assert_eq!((single.previous_page(), single.next_page()), (None, None));
}
