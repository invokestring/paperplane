use std::ops::Range;

use paperplane_types::CallbackData;

use super::inline::{Button, InlineKeyboard};

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PaginationError {
    #[error("page size must be greater than zero")]
    ZeroPageSize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pagination {
    items: usize,
    per_page: usize,
    current: usize,
}

impl Pagination {
    #[must_use]
    pub fn new(items: usize, per_page: usize) -> Self {
        Self {
            items,
            per_page: per_page.max(1),
            current: 1,
        }
    }

    pub fn try_new(items: usize, per_page: usize) -> Result<Self, PaginationError> {
        if per_page == 0 {
            return Err(PaginationError::ZeroPageSize);
        }
        Ok(Self::new(items, per_page))
    }

    #[must_use]
    pub fn page(mut self, page: usize) -> Self {
        self.current = page.clamp(1, self.pages());
        self
    }

    pub fn pages(&self) -> usize {
        self.items.div_ceil(self.per_page).max(1)
    }

    pub fn current(&self) -> usize {
        self.current
    }

    pub fn range(&self) -> Range<usize> {
        let start = (self.current - 1).saturating_mul(self.per_page);
        start..start.saturating_add(self.per_page).min(self.items)
    }

    pub fn previous_page(&self) -> Option<usize> {
        self.current.checked_sub(1).filter(|page| *page > 0)
    }

    pub fn next_page(&self) -> Option<usize> {
        self.current
            .checked_add(1)
            .filter(|page| *page <= self.pages())
    }

    #[deprecated(since = "0.2.0", note = "используйте Pagination::previous_page")]
    pub fn previous(&self) -> Option<usize> {
        self.previous_page()
    }

    #[deprecated(since = "0.2.0", note = "используйте Pagination::next_page")]
    pub fn next(&self) -> Option<usize> {
        self.next_page()
    }
}

impl InlineKeyboard {
    #[must_use]
    pub fn pagination<T: CallbackData>(
        self,
        pagination: Pagination,
        data: impl Fn(usize) -> T,
    ) -> Self {
        let previous = pagination
            .previous_page()
            .map(|page| Button::callback(format!("‹ {page}"), data(page)));
        let next = pagination
            .next_page()
            .map(|page| Button::callback(format!("{page} ›"), data(page)));
        self.row(previous.into_iter().chain(next))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_current_page_never_leaves_the_existing_pages() {
        let pagination = Pagination::new(5, 2);
        assert_eq!(pagination.pages(), 3);
        for (requested, expected) in [(0, 1), (1, 1), (3, 3), (4, 3)] {
            assert_eq!(pagination.page(requested).current(), expected);
        }
        assert_eq!(pagination.page(3).range(), 4..5);
    }
}
