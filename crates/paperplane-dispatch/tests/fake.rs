use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use paperplane_client::{AnswerCallbackQuery, Bot};
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{Ctx, Data, Dispatcher, HandlerResult, RouteOutcome, Router};
use paperplane_test::{MockResponse, MockTransport, fake};
use paperplane_types::{Update, UpdateKind};

async fn assert_factory(router: Router, update: Update, kind: &str) {
    assert_eq!(router.allowed_updates(), [kind]);
    let callback_id = match &update.kind {
        UpdateKind::CallbackQuery(query) => Some(query.id.clone()),
        _ => None,
    };
    let responses = callback_id
        .as_ref()
        .map(|_| MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap());
    let transport = MockTransport::new(responses);
    let bot = Bot::with_transport("42:fake-secret".parse().unwrap(), transport.clone()).build();
    let calls = Arc::new(AtomicUsize::new(0));
    let dispatcher = Dispatcher::new(router).data(Arc::clone(&calls));
    assert_eq!(
        dispatcher.feed(bot, update).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let journal = transport.journal();
    if let Some(id) = callback_id {
        assert_eq!(
            journal.expect::<AnswerCallbackQuery>().callback_query_id,
            id
        );
    }
    assert_eq!(journal.remaining_requests().unwrap(), 0);
    transport.assert_finished();
}

include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/generated/check_fakes.rs"
));
