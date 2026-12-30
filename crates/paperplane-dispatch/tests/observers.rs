use std::sync::atomic::{AtomicUsize, Ordering};

use paperplane_client::Bot;
use paperplane_dispatch::{Context, Data, HandlerResult, RouteOutcome, Router};
use paperplane_test::MockTransport;

struct Calls {
    count: AtomicUsize,
}

async fn mark(calls: Data<Calls>) -> HandlerResult {
    calls.count.fetch_add(1, Ordering::SeqCst);
    Ok(())
}

async fn assert_observer(router: Router, source: &str, kind: &str) {
    assert_eq!(router.allowed_updates(), [kind]);
    let bot = Bot::with_transport(
        "42:observer-secret".parse().unwrap(),
        MockTransport::new([]),
    )
    .build();
    let mut context = Context::new(bot, serde_json::from_str(source).unwrap());
    context.extensions_mut().insert(Calls {
        count: AtomicUsize::new(0),
    });
    let calls = context.extensions().get_arc::<Calls>().unwrap();
    assert_eq!(
        router.dispatch(context).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls.count.load(Ordering::SeqCst), 1);
}

include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/generated/check_observers.rs"
));
