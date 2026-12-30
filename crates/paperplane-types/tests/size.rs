use paperplane_types::{Update, UpdateKind};

#[test]
fn update_and_its_kind_fit_their_size_budgets() {
    assert!(
        size_of::<Update>() <= 64,
        "Update is {} bytes; budget is 64",
        size_of::<Update>()
    );
    assert!(
        size_of::<UpdateKind>() <= 56,
        "UpdateKind is {} bytes; budget is 56",
        size_of::<UpdateKind>()
    );
}
