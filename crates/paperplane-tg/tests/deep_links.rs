#![cfg(all(feature = "utils", feature = "dispatch"))]

use std::sync::{Arc, Mutex};

use paperplane::prelude::*;
use paperplane_test::{MockTransport, fake};

#[tokio::test]
async fn a_generated_start_link_comes_back_through_the_deep_link_extractor() {
    let order = "заказ №7";
    let link = deep_link::start("paperplane_bot", deep_link::encode_payload(order)).unwrap();
    let payload = link
        .strip_prefix("https://t.me/paperplane_bot?start=")
        .unwrap()
        .to_owned();
    let seen = Arc::new(Mutex::new(None));
    let captured = Arc::clone(&seen);
    let router = Router::new().message(deep_link(), move |link: DeepLink| {
        let captured = Arc::clone(&captured);
        async move {
            let decoded = deep_link::decode_payload(&link.payload)?;
            *captured.lock().unwrap() = Some((link.kind, String::from_utf8(decoded)?));
            Ok(()) as HandlerResult
        }
    });
    let bot =
        Bot::with_transport("42:link-secret".parse().unwrap(), MockTransport::new([])).build();
    let update = fake::message().text(format!("/start {payload}")).update(1);
    assert_eq!(
        Dispatcher::new(router).feed(bot, update).await.unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(
        seen.lock().unwrap().take(),
        Some((DeepLinkKind::Start, order.to_owned()))
    );
    assert_eq!(
        deep_link::startgroup("@paperplane_bot", "").unwrap(),
        "https://t.me/paperplane_bot?startgroup"
    );
}
