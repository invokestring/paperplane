#[tokio::test]
async fn dispatches_message() {
    let router =
        Router::new().message(
            any(),
            |event: Ctx<paperplane_types::Message>,
             update: Update,
             calls: Data<Arc<AtomicUsize>>| async move {
                assert_eq!(update.update_id, 37);
                assert_eq!(
                    serde_json::to_value(&*event).unwrap(),
                    serde_json::to_value(update).unwrap()["message"]
                );
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(()) as HandlerResult
            },
        );
    assert_factory(router, fake::message().update(37), "message").await;
}
#[tokio::test]
async fn dispatches_edited_message() {
    let router =
        Router::new().edited_message(
            any(),
            |event: Ctx<paperplane_types::Message>,
             update: Update,
             calls: Data<Arc<AtomicUsize>>| async move {
                assert_eq!(update.update_id, 37);
                assert_eq!(
                    serde_json::to_value(&*event).unwrap(),
                    serde_json::to_value(update).unwrap()["edited_message"]
                );
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(()) as HandlerResult
            },
        );
    assert_factory(router, fake::edited_message().update(37), "edited_message").await;
}
#[tokio::test]
async fn dispatches_channel_post() {
    let router =
        Router::new().channel_post(
            any(),
            |event: Ctx<paperplane_types::Message>,
             update: Update,
             calls: Data<Arc<AtomicUsize>>| async move {
                assert_eq!(update.update_id, 37);
                assert_eq!(
                    serde_json::to_value(&*event).unwrap(),
                    serde_json::to_value(update).unwrap()["channel_post"]
                );
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(()) as HandlerResult
            },
        );
    assert_factory(router, fake::channel_post().update(37), "channel_post").await;
}
#[tokio::test]
async fn dispatches_edited_channel_post() {
    let router =
        Router::new().edited_channel_post(
            any(),
            |event: Ctx<paperplane_types::Message>,
             update: Update,
             calls: Data<Arc<AtomicUsize>>| async move {
                assert_eq!(update.update_id, 37);
                assert_eq!(
                    serde_json::to_value(&*event).unwrap(),
                    serde_json::to_value(update).unwrap()["edited_channel_post"]
                );
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(()) as HandlerResult
            },
        );
    assert_factory(
        router,
        fake::edited_channel_post().update(37),
        "edited_channel_post",
    )
    .await;
}
#[tokio::test]
async fn dispatches_business_connection() {
    let router = Router::new().business_connection(
        any(),
        |event: Ctx<paperplane_types::BusinessConnection>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["business_connection"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(
        router,
        fake::business_connection().update(37),
        "business_connection",
    )
    .await;
}
#[tokio::test]
async fn dispatches_business_message() {
    let router =
        Router::new().business_message(
            any(),
            |event: Ctx<paperplane_types::Message>,
             update: Update,
             calls: Data<Arc<AtomicUsize>>| async move {
                assert_eq!(update.update_id, 37);
                assert_eq!(
                    serde_json::to_value(&*event).unwrap(),
                    serde_json::to_value(update).unwrap()["business_message"]
                );
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(()) as HandlerResult
            },
        );
    assert_factory(
        router,
        fake::business_message().update(37),
        "business_message",
    )
    .await;
}
#[tokio::test]
async fn dispatches_edited_business_message() {
    let router =
        Router::new().edited_business_message(
            any(),
            |event: Ctx<paperplane_types::Message>,
             update: Update,
             calls: Data<Arc<AtomicUsize>>| async move {
                assert_eq!(update.update_id, 37);
                assert_eq!(
                    serde_json::to_value(&*event).unwrap(),
                    serde_json::to_value(update).unwrap()["edited_business_message"]
                );
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(()) as HandlerResult
            },
        );
    assert_factory(
        router,
        fake::edited_business_message().update(37),
        "edited_business_message",
    )
    .await;
}
#[tokio::test]
async fn dispatches_deleted_business_messages() {
    let router = Router::new().deleted_business_messages(
        any(),
        |event: Ctx<paperplane_types::BusinessMessagesDeleted>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["deleted_business_messages"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(
        router,
        fake::deleted_business_messages().update(37),
        "deleted_business_messages",
    )
    .await;
}
#[tokio::test]
async fn dispatches_guest_message() {
    let router =
        Router::new().guest_message(
            any(),
            |event: Ctx<paperplane_types::Message>,
             update: Update,
             calls: Data<Arc<AtomicUsize>>| async move {
                assert_eq!(update.update_id, 37);
                assert_eq!(
                    serde_json::to_value(&*event).unwrap(),
                    serde_json::to_value(update).unwrap()["guest_message"]
                );
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(()) as HandlerResult
            },
        );
    assert_factory(router, fake::guest_message().update(37), "guest_message").await;
}
#[tokio::test]
async fn dispatches_message_reaction() {
    let router = Router::new().message_reaction(
        any(),
        |event: Ctx<paperplane_types::MessageReactionUpdated>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["message_reaction"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(
        router,
        fake::message_reaction().update(37),
        "message_reaction",
    )
    .await;
}
#[tokio::test]
async fn dispatches_message_reaction_count() {
    let router = Router::new().message_reaction_count(
        any(),
        |event: Ctx<paperplane_types::MessageReactionCountUpdated>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["message_reaction_count"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(
        router,
        fake::message_reaction_count().update(37),
        "message_reaction_count",
    )
    .await;
}
#[tokio::test]
async fn dispatches_inline_query() {
    let router = Router::new().inline_query(
        any(),
        |event: Ctx<paperplane_types::InlineQuery>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["inline_query"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(router, fake::inline_query().update(37), "inline_query").await;
}
#[tokio::test]
async fn dispatches_chosen_inline_result() {
    let router = Router::new().chosen_inline_result(
        any(),
        |event: Ctx<paperplane_types::ChosenInlineResult>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["chosen_inline_result"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(
        router,
        fake::chosen_inline_result().update(37),
        "chosen_inline_result",
    )
    .await;
}
#[tokio::test]
async fn dispatches_callback_query() {
    let router = Router::new().callback_query(
        any(),
        |event: Ctx<paperplane_types::CallbackQuery>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["callback_query"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(router, fake::callback_query().update(37), "callback_query").await;
}
#[tokio::test]
async fn dispatches_widget_query() {
    let router = Router::new().widget_query(
        any(),
        |event: Ctx<paperplane_types::WidgetQuery>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["widget_query"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(router, fake::widget_query().update(37), "widget_query").await;
}
#[tokio::test]
async fn dispatches_shared_widget_query() {
    let router = Router::new().shared_widget_query(
        any(),
        |event: Ctx<paperplane_types::SharedWidgetQuery>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["shared_widget_query"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(
        router,
        fake::shared_widget_query().update(37),
        "shared_widget_query",
    )
    .await;
}
#[tokio::test]
async fn dispatches_shipping_query() {
    let router = Router::new().shipping_query(
        any(),
        |event: Ctx<paperplane_types::ShippingQuery>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["shipping_query"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(router, fake::shipping_query().update(37), "shipping_query").await;
}
#[tokio::test]
async fn dispatches_pre_checkout_query() {
    let router = Router::new().pre_checkout_query(
        any(),
        |event: Ctx<paperplane_types::PreCheckoutQuery>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["pre_checkout_query"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(
        router,
        fake::pre_checkout_query().update(37),
        "pre_checkout_query",
    )
    .await;
}
#[tokio::test]
async fn dispatches_purchased_paid_media() {
    let router = Router::new().purchased_paid_media(
        any(),
        |event: Ctx<paperplane_types::PaidMediaPurchased>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["purchased_paid_media"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(
        router,
        fake::purchased_paid_media().update(37),
        "purchased_paid_media",
    )
    .await;
}
#[tokio::test]
async fn dispatches_poll() {
    let router = Router::new()
        .poll(
            any(),
            |
                event: Ctx<paperplane_types::Poll>,
                update: Update,
                calls: Data<Arc<AtomicUsize>>|
            async move {
                assert_eq!(update.update_id, 37);
                assert_eq!(
                    serde_json::to_value(& * event).unwrap(),
                    serde_json::to_value(update).unwrap() ["poll"]
                );
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(()) as HandlerResult
            },
        );
    assert_factory(router, fake::poll().update(37), "poll").await;
}
#[tokio::test]
async fn dispatches_poll_answer() {
    let router = Router::new().poll_answer(
        any(),
        |event: Ctx<paperplane_types::PollAnswer>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["poll_answer"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(router, fake::poll_answer().update(37), "poll_answer").await;
}
#[tokio::test]
async fn dispatches_my_chat_member() {
    let router = Router::new().my_chat_member(
        any(),
        |event: Ctx<paperplane_types::ChatMemberUpdated>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["my_chat_member"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(router, fake::my_chat_member().update(37), "my_chat_member").await;
}
#[tokio::test]
async fn dispatches_chat_member() {
    let router = Router::new().chat_member(
        any(),
        |event: Ctx<paperplane_types::ChatMemberUpdated>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["chat_member"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(router, fake::chat_member().update(37), "chat_member").await;
}
#[tokio::test]
async fn dispatches_chat_join_request() {
    let router = Router::new().chat_join_request(
        any(),
        |event: Ctx<paperplane_types::ChatJoinRequest>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["chat_join_request"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(
        router,
        fake::chat_join_request().update(37),
        "chat_join_request",
    )
    .await;
}
#[tokio::test]
async fn dispatches_chat_boost() {
    let router = Router::new().chat_boost(
        any(),
        |event: Ctx<paperplane_types::ChatBoostUpdated>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["chat_boost"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(router, fake::chat_boost().update(37), "chat_boost").await;
}
#[tokio::test]
async fn dispatches_removed_chat_boost() {
    let router = Router::new().removed_chat_boost(
        any(),
        |event: Ctx<paperplane_types::ChatBoostRemoved>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["removed_chat_boost"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(
        router,
        fake::removed_chat_boost().update(37),
        "removed_chat_boost",
    )
    .await;
}
#[tokio::test]
async fn dispatches_managed_bot() {
    let router = Router::new().managed_bot(
        any(),
        |event: Ctx<paperplane_types::ManagedBotUpdated>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["managed_bot"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(router, fake::managed_bot().update(37), "managed_bot").await;
}
#[tokio::test]
async fn dispatches_subscription() {
    let router = Router::new().subscription(
        any(),
        |event: Ctx<paperplane_types::BotSubscriptionUpdated>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["subscription"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(router, fake::subscription().update(37), "subscription").await;
}
#[tokio::test]
async fn dispatches_stopped_message_generation() {
    let router = Router::new().stopped_message_generation(
        any(),
        |event: Ctx<paperplane_types::MessageGenerationStopped>,
         update: Update,
         calls: Data<Arc<AtomicUsize>>| async move {
            assert_eq!(update.update_id, 37);
            assert_eq!(
                serde_json::to_value(&*event).unwrap(),
                serde_json::to_value(update).unwrap()["stopped_message_generation"]
            );
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        },
    );
    assert_factory(
        router,
        fake::stopped_message_generation().update(37),
        "stopped_message_generation",
    )
    .await;
}
