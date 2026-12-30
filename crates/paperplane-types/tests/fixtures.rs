use paperplane_types::*;

include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/assertions.rs"
));

fn preserves_json<T: Serialize>(value: &T, source: &str) {
    assert_eq!(
        serde_json::to_value(value).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
}

include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/generated/check.rs"
));
