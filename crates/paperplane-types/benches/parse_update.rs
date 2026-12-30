use paperplane_types::Update;

fn main() {
    divan::main();
}

fn parse(source: &str) -> Update {
    serde_json::from_str(divan::black_box(source))
        .expect("generated update fixtures are validated by the fixture integration tests")
}

#[divan::bench]
fn text() -> Update {
    parse(include_str!(
        "../../../fixtures/updates/generated/message_text.json"
    ))
}

#[divan::bench]
fn photo() -> Update {
    parse(include_str!(
        "../../../fixtures/updates/generated/message_photo.json"
    ))
}

#[divan::bench]
fn callback_query() -> Update {
    parse(include_str!(
        "../../../fixtures/updates/generated/update_callback_query.json"
    ))
}

#[divan::bench]
fn unknown() -> Update {
    parse(include_str!(
        "../../../fixtures/updates/generated/future_update.json"
    ))
}
