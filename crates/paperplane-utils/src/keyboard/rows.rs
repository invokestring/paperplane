#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct Rows<T>(Vec<Vec<T>>);

impl<T> Default for Rows<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T> Rows<T> {
    pub(super) fn push_row(&mut self, buttons: impl IntoIterator<Item = impl Into<T>>) {
        let row: Vec<T> = buttons.into_iter().map(Into::into).collect();
        if !row.is_empty() {
            self.0.push(row);
        }
    }

    pub(super) fn push_each(&mut self, buttons: impl IntoIterator<Item = impl Into<T>>) {
        self.0
            .extend(buttons.into_iter().map(|button| vec![button.into()]));
    }

    pub(super) fn adjust(&mut self, sizes: impl IntoIterator<Item = usize>) {
        let mut sizes = sizes.into_iter().map(|size| size.max(1));
        let mut buttons = std::mem::take(&mut self.0).into_iter().flatten();
        let mut size = 1;
        loop {
            size = sizes.next().unwrap_or(size);
            let row: Vec<T> = buttons.by_ref().take(size).collect();
            if row.is_empty() {
                break;
            }
            self.0.push(row);
        }
    }

    pub(super) fn into_rows(self) -> Vec<Vec<T>> {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sizes(rows: &Rows<u8>) -> Vec<usize> {
        rows.0.iter().map(Vec::len).collect()
    }

    #[test]
    fn adjusting_repeats_the_last_size_and_keeps_the_original_order() {
        let mut rows = Rows::<u8>::default();
        rows.push_row([1_u8, 2]);
        rows.push_each([3_u8, 4, 5, 6, 7]);
        rows.adjust([3, 2]);
        assert_eq!(sizes(&rows), [3, 2, 2]);
        assert_eq!(rows.into_rows().concat(), [1, 2, 3, 4, 5, 6, 7]);
    }

    #[test]
    fn a_row_always_holds_at_least_one_button() {
        let mut rows = Rows::<u8>::default();
        rows.push_row([1_u8, 2, 3]);
        rows.push_row(Vec::<u8>::new());
        rows.adjust([0]);
        assert_eq!(sizes(&rows), [1, 1, 1]);
        rows.adjust([]);
        assert_eq!(sizes(&rows), [1, 1, 1]);
    }
}
