#![cfg(feature = "macros")]

use std::num::ParseIntError;
use std::sync::{Arc, Mutex};

use paperplane::client::AnswerCallbackQuery;
use paperplane::prelude::*;
use paperplane_test::{MockResponse, MockTransport, fake};

#[derive(Debug, Clone, PartialEq, Eq, CallbackData)]
#[callback(prefix = "buy")]
struct Buy {
    item: u32,
    quantity: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, CallbackData)]
#[callback(prefix = "shop", separator = "|")]
enum Shop {
    Reset,
    Select(u32),
    #[callback(rename = "edit")]
    Change {
        item: u32,
        quantity: u8,
    },
}

#[test]
fn derived_structs_and_enum_shapes_pack_and_unpack_their_declared_wire_format() {
    let buy = Buy {
        item: 7,
        quantity: 2,
    };
    assert_eq!(buy.pack().unwrap(), "buy:7:2");
    assert_eq!(Buy::unpack("buy:7:2").unwrap(), Some(buy));
    assert_eq!(Buy::unpack("other:bad").unwrap(), None);
    for (value, wire) in [
        (Shop::Reset, "shop|reset"),
        (Shop::Select(9), "shop|select|9"),
        (
            Shop::Change {
                item: 7,
                quantity: 3,
            },
            "shop|edit|7|3",
        ),
    ] {
        assert_eq!(value.pack().unwrap(), wire);
        assert_eq!(Shop::unpack(wire).unwrap(), Some(value));
    }
    assert_eq!(Shop::unpack("shop|future|data").unwrap(), None);
}

#[test]
fn invalid_fields_keep_their_source_and_extra_or_missing_fields_are_errors() {
    let error = Buy::unpack("buy:invalid:2").unwrap_err();
    assert!(matches!(
        &error,
        CallbackDataError::InvalidField { field: "item", .. }
    ));
    assert!(
        std::error::Error::source(&error)
            .unwrap()
            .downcast_ref::<ParseIntError>()
            .is_some()
    );
    for data in ["buy", "buy:1", "buy:1:2:3", "buy:1:256", "shop|reset|extra"] {
        assert!(
            if data.starts_with("buy") {
                Buy::unpack(data).is_err()
            } else {
                Shop::unpack(data).is_err()
            },
            "{data}"
        );
    }
}

#[test]
fn derived_pack_checks_bytes_and_separator_collisions_without_truncating() {
    #[derive(Debug, Clone, CallbackData)]
    #[callback(prefix = "p")]
    struct Text {
        text: String,
    }

    assert_eq!(
        Text {
            text: "é".repeat(31)
        }
        .pack()
        .unwrap()
        .len(),
        64
    );
    assert!(matches!(
        Text {
            text: format!("{}a", "é".repeat(31))
        }
        .pack(),
        Err(CallbackDataError::TooLong {
            bytes: 65,
            limit: 64
        })
    ));
    assert!(matches!(
        Text { text: "a:b".into() }.pack(),
        Err(CallbackDataError::SeparatorInField { field: "text" })
    ));
}

#[tokio::test]
async fn typed_callback_predicates_and_extraction_run_through_the_real_dispatcher() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let observed = Arc::clone(&seen);
    let router = Router::new().callback_query(
        callback::<Buy>()
            .when(|data| data.quantity > 1)
            .when(|data| data.item == 7),
        move |first: Buy, second: Buy| {
            let observed = Arc::clone(&observed);
            async move {
                assert_eq!(first, second);
                observed.lock().unwrap().push(first);
                Ok(()) as HandlerResult
            }
        },
    );
    let transport =
        MockTransport::new((0..4).map(|_| MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap()));
    let bot = Bot::with_transport("42:callback-secret".parse().unwrap(), transport.clone()).build();
    let dispatcher = Dispatcher::new(router);
    for (id, data, expected) in [
        (1, "buy:7:2", RouteOutcome::Handled),
        (2, "buy:7:1", RouteOutcome::Unhandled),
        (3, "buy:8:2", RouteOutcome::Unhandled),
        (4, "other:bad", RouteOutcome::Unhandled),
    ] {
        let callback_id = format!("callback-{id}");
        assert_eq!(
            dispatcher
                .feed(
                    bot.clone(),
                    fake::callback_query()
                        .id(callback_id.clone())
                        .data(data)
                        .update(id),
                )
                .await
                .unwrap(),
            expected
        );
        assert_eq!(
            transport
                .journal()
                .expect::<AnswerCallbackQuery>()
                .callback_query_id,
            callback_id
        );
    }
    assert_eq!(
        *seen.lock().unwrap(),
        [Buy {
            item: 7,
            quantity: 2
        }]
    );
    assert_eq!(transport.journal().snapshot().unwrap().len(), 4);
    assert_eq!(transport.journal().remaining_requests().unwrap(), 0);
    transport.assert_finished();
    let context = Context::new(bot, fake::callback_query().update(10));
    let future = Buy::from_context(&context);
    assert!(std::mem::size_of_val(&future) <= 128);
    assert!(matches!(
        future.await,
        Err(Rejection::MissingField {
            field: "typed callback data"
        })
    ));
}

#[test]
fn zero_field_struct_shapes_and_a_direct_dispatch_path_work() {
    #[derive(Debug, Clone, PartialEq, Eq, CallbackData)]
    #[paperplane(crate = "::paperplane::dispatch")]
    #[callback(prefix = "unit")]
    struct Unit;

    #[derive(Debug, Clone, PartialEq, Eq, CallbackData)]
    #[callback(prefix = "tuple")]
    struct Tuple();

    #[derive(Debug, Clone, PartialEq, Eq, CallbackData)]
    #[callback(prefix = "named")]
    struct Named {}

    assert_eq!(Unit.pack().unwrap(), "unit");
    assert_eq!(Unit::unpack("unit").unwrap(), Some(Unit));
    assert!(Unit::unpack("unit:extra").is_err());
    assert_eq!(Tuple().pack().unwrap(), "tuple");
    assert_eq!(Tuple::unpack("tuple").unwrap(), Some(Tuple()));
    assert_eq!(Named {}.pack().unwrap(), "named");
    assert_eq!(Named::unpack("named").unwrap(), Some(Named {}));
}

#[tokio::test]
async fn malformed_matching_data_preserves_the_error_and_does_not_run_predicates() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let checks = Arc::new(AtomicUsize::new(0));
    let observed = Arc::clone(&checks);
    let router = Router::new().callback_query(
        callback::<Buy>().when(move |_| {
            observed.fetch_add(1, Ordering::SeqCst);
            true
        }),
        |_: Buy| async { panic!("invalid callback must not reach the handler") },
    );
    let transport =
        MockTransport::new((0..2).map(|_| MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap()));
    let bot = Bot::with_transport("42:callback-secret".parse().unwrap(), transport.clone()).build();
    let dispatcher = Dispatcher::new(router);
    let error = dispatcher
        .feed(
            bot.clone(),
            fake::callback_query().data("buy:invalid:2").update(1),
        )
        .await
        .unwrap_err();
    let DispatcherError::Handler { source, .. } = error else {
        panic!("expected a handler-layer parse error")
    };
    let error = source.downcast_ref::<CallbackDataError>().unwrap();
    assert!(matches!(
        error,
        CallbackDataError::InvalidField { field: "item", .. }
    ));
    assert!(
        std::error::Error::source(error)
            .unwrap()
            .is::<ParseIntError>()
    );
    assert_eq!(
        dispatcher
            .feed(
                bot,
                fake::callback_query().game_short_name("game").update(2)
            )
            .await
            .unwrap(),
        RouteOutcome::Unhandled
    );
    assert_eq!(checks.load(Ordering::SeqCst), 0);
    let journal = transport.journal();
    for _ in 0..2 {
        assert_eq!(
            journal.expect::<AnswerCallbackQuery>().callback_query_id,
            "sample"
        );
    }
    assert_eq!(journal.remaining_requests().unwrap(), 0);
    transport.assert_finished();
}

#[tokio::test]
async fn large_callback_fields_are_parsed_once_and_extracted_with_a_small_future() {
    use std::fmt;
    use std::str::FromStr;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static PARSES: AtomicUsize = AtomicUsize::new(0);

    #[derive(Debug, Clone)]
    struct Payload([u8; 4096]);

    impl fmt::Display for Payload {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("payload")
        }
    }

    impl FromStr for Payload {
        type Err = &'static str;

        fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
            PARSES.fetch_add(1, Ordering::SeqCst);
            if value == "payload" {
                Ok(Self([9; 4096]))
            } else {
                Err("expected payload")
            }
        }
    }

    #[derive(Debug, Clone, CallbackData)]
    #[callback(prefix = "big")]
    struct Large {
        payload: Payload,
    }

    let router = Router::new().callback_query(
        callback::<Large>(),
        |first: Large, second: Large| async move {
            assert_eq!(first.payload.0, [9; 4096]);
            assert_eq!(first.payload.0, second.payload.0);
            Ok(()) as HandlerResult
        },
    );
    let transport = MockTransport::new([MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap()]);
    let bot = Bot::with_transport("42:callback-secret".parse().unwrap(), transport.clone()).build();
    assert_eq!(
        Dispatcher::new(router)
            .feed(
                bot.clone(),
                fake::callback_query().data("big:payload").update(1)
            )
            .await
            .unwrap(),
        RouteOutcome::Handled
    );
    assert_eq!(PARSES.load(Ordering::SeqCst), 1);
    let journal = transport.journal();
    assert_eq!(
        journal.expect::<AnswerCallbackQuery>().callback_query_id,
        "sample"
    );
    assert_eq!(journal.remaining_requests().unwrap(), 0);
    transport.assert_finished();
    let mut context = Context::new(bot, fake::callback_query().update(2));
    context.extensions_mut().insert(Large {
        payload: Payload([9; 4096]),
    });
    let future = Large::from_context(&context);
    assert!(std::mem::size_of_val(&future) <= 128);
    assert_eq!(future.await.unwrap().payload.0, [9; 4096]);
    assert_eq!(PARSES.load(Ordering::SeqCst), 1);
    assert!(
        Large::unpack("big:bad")
            .unwrap_err()
            .to_string()
            .contains("expected payload")
    );
}
