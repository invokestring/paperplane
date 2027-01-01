use std::hint::black_box;
use std::time::Instant;

use paperplane_client::Bot;
use paperplane_dispatch::filters::text_eq;
use paperplane_dispatch::{Ctx, Dispatcher, HandlerResult, RouteOutcome, Router};
use paperplane_test::MockTransport;
use paperplane_types::{Message, Update};

fn main() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let bot =
        Bot::with_transport("42:batch-offline".parse().unwrap(), MockTransport::new([])).build();
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    rt.block_on(async {
        for routes in [1, 100] {
            let mut router = Router::new();
            for i in 0..routes {
                router = router.message(text_eq(format!("route-{i}")), move |msg: Ctx<Message>| async move {
                    assert_eq!(msg.message_id % routes, i);
                    assert_eq!(msg.from.as_ref().unwrap().id.0, 7);
                    assert!(black_box(msg.text.as_ref()).is_some());
                    HandlerResult::Ok(())
                });
            }
            let dispatcher = Dispatcher::new(router);
            let inputs: Vec<_> = (0..1000).map(|i| serde_json::to_vec(&serde_json::json!({
                "update_id": i + 1,
                "message": {
                    "message_id": i, "date": 1700000000, "chat": {"id": i % 50 + 1, "type": "private"},
                    "from": {"id": 7, "is_bot": false, "first_name": "Test", "language_code": "ru"},
                    "text": format!("route-{}", i % routes)
                }
            })).unwrap()).collect();
            for count in [1000, n] {
                let start = Instant::now();
                for input in inputs.iter().cycle().take(count) {
                    let update: Update = serde_json::from_slice(black_box(input)).unwrap();
                    let result = dispatcher.feed(bot.clone(), update).await.unwrap();
                    assert_eq!(result, RouteOutcome::Handled);
                }
                let elapsed = start.elapsed().as_nanos();
                println!("{routes},{count},{elapsed}");
            }
        }
    });
}
