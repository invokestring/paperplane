#![cfg(all(feature = "fsm", feature = "throttle"))]

use std::fmt;
use std::sync::{Arc, Mutex};

use paperplane::client::{HttpRequest, SendMessage, Transport, TransportFuture};
use paperplane::prelude::*;
use paperplane::{Rate, Throttle};
use paperplane_test::{MockResponse, MockTransport};
use serde_json::json;
use tokio::time::Instant;

struct Clock {
    inner: MockTransport,
    started: Instant,
    seconds: Arc<Mutex<Vec<u64>>>,
}

impl fmt::Debug for Clock {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Clock")
    }
}

impl Transport for Clock {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        self.seconds
            .lock()
            .unwrap()
            .push(self.started.elapsed().as_secs());
        self.inner.send(request)
    }
}

#[tokio::test(start_paused = true)]
async fn a_broadcast_through_a_throttled_bot_keeps_to_the_global_rate() {
    let message: Message = serde_json::from_value(
        json!({"message_id": 1, "date": 1, "chat": {"id": 7, "type": "private"}}),
    )
    .unwrap();
    let responses = (0..6).map(|_| MockResponse::ok::<SendMessage>(&message).unwrap());
    let seconds = Arc::new(Mutex::new(Vec::new()));
    let clock = Clock {
        inner: MockTransport::new(responses),
        started: Instant::now(),
        seconds: Arc::clone(&seconds),
    };
    let bot = Bot::with_transport("42:broadcast-secret".parse().unwrap(), clock)
        .throttle(Throttle::new().global(Rate::per_second(2).unwrap()))
        .build();
    let report = Broadcast::new(bot, (1..=6).map(ChatId))
        .send(|bot, chat| bot.send_message(chat, "sale"))
        .await
        .unwrap();
    assert_eq!(report.delivered, 6);
    assert_eq!(*seconds.lock().unwrap(), [0, 0, 1, 1, 2, 2]);
}
