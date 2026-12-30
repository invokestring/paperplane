#[test]
fn the_facade_exposes_the_client_error_kind() {
    let kind: paperplane::ApiErrorKind = paperplane::client::ApiErrorKind::BotBlocked;
    assert_eq!(kind, paperplane::ApiErrorKind::BotBlocked);
}
