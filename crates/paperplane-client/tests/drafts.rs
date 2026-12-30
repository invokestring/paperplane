use std::time::Duration;

use paperplane_client::Bot;
use paperplane_test::MockTransport;
use paperplane_types::ChatId;

fn bot() -> Bot {
    Bot::with_transport("42:draft-secret".parse().unwrap(), MockTransport::new([])).build()
}

#[tokio::test(start_paused = true)]
async fn stopping_a_watched_draft_wakes_its_watch_only() {
    let bot = bot();
    let first = bot.watch_draft(ChatId(7), 100);
    let second = bot.watch_draft(ChatId(7), 200);
    let elsewhere = bot.watch_draft(ChatId(8), 100);
    assert_eq!(first.draft_id(), 100);
    assert!(!first.is_stopped());
    assert!(
        tokio::time::timeout(Duration::from_secs(1), first.stopped())
            .await
            .is_err()
    );
    assert!(bot.clone().stop_draft(ChatId(7), 100));
    assert!(first.is_stopped());
    first.stopped().await;
    assert!(!second.is_stopped());
    assert!(!elsewhere.is_stopped());
    assert!(!bot.stop_draft(ChatId(7), 300));
}

#[tokio::test]
async fn a_dropped_watch_is_forgotten_and_does_not_disturb_its_replacement() {
    let bot = bot();
    let original = bot.watch_draft(ChatId(7), 100);
    let replacement = bot.watch_draft(ChatId(7), 100);
    drop(original);
    assert!(bot.stop_draft(ChatId(7), 100));
    assert!(replacement.is_stopped());
    drop(replacement);
    assert!(!bot.stop_draft(ChatId(7), 100));
    let other_bot = bot.with_token("43:other-secret".parse().unwrap());
    let watched = bot.watch_draft(ChatId(7), 100);
    assert!(!other_bot.stop_draft(ChatId(7), 100));
    assert!(!watched.is_stopped());
}
