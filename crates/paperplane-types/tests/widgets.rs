use paperplane_types::{
    AreaPosition, ContentType, MessageContent, SharedWidgetQuery, StoryArea, StoryAreaPosition,
    StoryAreaType, StoryAreaTypeLink, Update, UpdateKind, WidgetQueryType,
};

fn widget_query(shared: bool, kind: &serde_json::Value) -> serde_json::Value {
    let mut query = serde_json::json!({
        "id":"query-id",
        "from":{"id":42,"is_bot":false,"first_name":"Alice"},
        "type":kind,
        "data":"payload",
        "widget_id":"widget-id"
    });
    let key = if shared {
        "shared_widget_query"
    } else {
        query["chat_instance"] = "chat-instance".into();
        "widget_query"
    };
    let mut update = serde_json::json!({"update_id":37});
    update[key] = query;
    update
}

#[test]
fn widget_updates_preserve_each_known_query_kind() {
    let wallet = serde_json::json!({"address":"wallet-address","amount":"18446744073709551616"});
    let kinds = [
        serde_json::json!({"type":"data"}),
        serde_json::json!({"type":"sign_data","wallet":wallet,"sign_data":"signed-data"}),
        serde_json::json!({"type":"sent_transaction","wallet":wallet,"msg_hash":"message-hash"}),
    ];
    for shared in [false, true] {
        for (index, kind) in kinds.iter().enumerate() {
            let raw = widget_query(shared, kind);
            let update: Update = serde_json::from_value(raw.clone()).unwrap();
            let query_kind = match &update.kind {
                UpdateKind::WidgetQuery(query) => {
                    assert!(!shared);
                    assert!(query.chat.is_none());
                    assert!(query.message_id.is_none());
                    assert_eq!(query.from.id.0, 42);
                    &query.kind
                }
                UpdateKind::SharedWidgetQuery(query) => {
                    assert!(shared);
                    assert_eq!(query.widget_id, "widget-id");
                    assert_eq!(query.from.id.0, 42);
                    &query.kind
                }
                _ => panic!("expected widget query update"),
            };
            assert!(matches!(
                (index, query_kind),
                (0, WidgetQueryType::Data(_))
                    | (1, WidgetQueryType::SignData(_))
                    | (2, WidgetQueryType::SentTransaction(_))
            ));
            assert_eq!(serde_json::to_value(update).unwrap(), raw);
        }
    }
}

#[test]
fn widget_updates_preserve_future_query_kinds() {
    let future = serde_json::json!({"type":"future-query","new":{"values":[1,true]}});
    for shared in [false, true] {
        let raw = widget_query(shared, &future);
        let update: Update = serde_json::from_value(raw.clone()).unwrap();
        let kind = match &update.kind {
            UpdateKind::WidgetQuery(query) => &query.kind,
            UpdateKind::SharedWidgetQuery(query) => &query.kind,
            _ => panic!("expected widget query update"),
        };
        assert!(matches!(kind, WidgetQueryType::Unknown(value) if value == &future));
        assert_eq!(serde_json::to_value(update).unwrap(), raw);
    }
}

#[test]
fn widget_query_keeps_chat_and_inline_message_coordinates() {
    let mut raw = widget_query(false, &serde_json::json!({"type":"data"}));
    let query = &mut raw["widget_query"];
    query["chat"] = serde_json::json!({"id":-10042,"type":"supergroup"});
    query["message_id"] = 99.into();
    let update: Update = serde_json::from_value(raw.clone()).unwrap();
    let UpdateKind::WidgetQuery(query) = &update.kind else {
        panic!("expected widget query update");
    };
    assert_eq!(query.chat.as_ref().unwrap().id.0, -10042);
    assert_eq!(query.message_id, Some(99));
    assert_eq!(serde_json::to_value(update).unwrap(), raw);

    let mut raw = widget_query(false, &serde_json::json!({"type":"data"}));
    raw["widget_query"]["inline_message_id"] = "inline-message".into();
    raw["widget_query"]["chat_type"] = "future-chat-type".into();
    let update: Update = serde_json::from_value(raw.clone()).unwrap();
    let UpdateKind::WidgetQuery(query) = &update.kind else {
        panic!("expected widget query update");
    };
    assert_eq!(query.inline_message_id.as_deref(), Some("inline-message"));
    assert!(query.chat.is_none());
    assert_eq!(serde_json::to_value(update).unwrap(), raw);
}

#[test]
fn shared_widget_query_requires_its_widget_identifier() {
    let mut raw = widget_query(true, &serde_json::json!({"type":"data"}));
    let query = raw["shared_widget_query"].as_object_mut().unwrap();
    query.remove("widget_id");
    assert!(
        serde_json::from_value::<SharedWidgetQuery>(raw["shared_widget_query"].clone()).is_err()
    );
}

#[test]
fn new_message_content_fields_have_typed_views() {
    for (field, content, expected) in [
        (
            "widget",
            serde_json::json!({"html":"<p>widget</p>"}),
            ContentType::Widget,
        ),
        (
            "ton_wallet_transfer",
            serde_json::json!({"peer_address":"wallet-address","amount":"18446744073709551616","transaction_id":"transaction"}),
            ContentType::TonWalletTransfer,
        ),
        (
            "paid_messages_waived",
            serde_json::json!({}),
            ContentType::PaidMessagesWaived,
        ),
    ] {
        let mut message =
            serde_json::json!({"message_id":1,"date":0,"chat":{"id":42,"type":"private"}});
        message[field] = content;
        let raw = serde_json::json!({"update_id":1,"message":message});
        let update: Update = serde_json::from_value(raw.clone()).unwrap();
        let UpdateKind::Message(message) = &update.kind else {
            panic!("expected message update");
        };
        assert_eq!(message.content_type(), expected);
        assert!(matches!(
            (expected, message.content()),
            (ContentType::Widget, MessageContent::Widget(_))
                | (
                    ContentType::TonWalletTransfer,
                    MessageContent::TonWalletTransfer(_)
                )
                | (
                    ContentType::PaidMessagesWaived,
                    MessageContent::PaidMessagesWaived(_)
                )
        ));
        assert_eq!(serde_json::to_value(update).unwrap(), raw);
    }
}

#[test]
fn story_area_position_remains_source_compatible_with_area_position() {
    let legacy = StoryAreaPosition::new(1.0, 2.0, 3.0, 4.0, 5.0, 6.0);
    let position: AreaPosition = legacy;
    let legacy: StoryAreaPosition = position.clone();
    let area = StoryArea::new(
        legacy,
        StoryAreaType::from(StoryAreaTypeLink::new("https://example.com")),
    );
    assert_eq!(area.position, position);
    assert_eq!(
        serde_json::to_value(area.position).unwrap(),
        serde_json::json!({
            "x_percentage":1.0,"y_percentage":2.0,"width_percentage":3.0,
            "height_percentage":4.0,"rotation_angle":5.0,"corner_radius_percentage":6.0
        })
    );
}
