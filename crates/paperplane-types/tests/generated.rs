use paperplane_types::{
    ChatType, InputMedia, InputMediaPhoto, MaybeInaccessibleMessage, MessageContent, ParseMode,
    ReactionType, UnixTime, Update, UpdateKind,
};

#[test]
fn expandable_quotations_accept_both_message_formats_and_retain_unknown_blocks() {
    use paperplane_types::{RichBlock, RichBlockExpandableBlockQuotation, RichText};

    let legacy = serde_json::json!({"type":"expandable_blockquote","text":"old","credit":"user"});
    let RichBlock::ExpandableBlockQuotation(quote) =
        serde_json::from_value(legacy.clone()).unwrap()
    else {
        panic!("expected a text quotation")
    };
    let _: &RichBlockExpandableBlockQuotation = &quote;
    assert_eq!(quote.text, RichText::from("old"));
    assert_eq!(serde_json::to_value(quote).unwrap(), legacy);

    let current = serde_json::json!({
        "type":"expandable_blockquote",
        "blocks":[{"type":"paragraph","text":"new"},{"type":"future","data":42}],
        "credit":"user"
    });
    let block: RichBlock = serde_json::from_value(current.clone()).unwrap();
    let RichBlock::ExpandableBlockQuotationWithBlocks(quote) = &block else {
        panic!("expected a block quotation")
    };
    assert!(matches!(
        quote.blocks.as_slice(),
        [RichBlock::Paragraph(_), RichBlock::Unknown(_)]
    ));
    assert_eq!(quote.credit, Some(RichText::from("user")));
    assert_eq!(serde_json::to_value(block).unwrap(), current);
}

#[test]
fn text_quotation_builders_keep_the_public_text_and_send_a_paragraph() {
    use paperplane_types::{InputRichBlockExpandableBlockQuotation, RichText, RichTextBold};

    let quote = InputRichBlockExpandableBlockQuotation::new("initial")
        .text(RichTextBold::new(RichText::from("changed")))
        .credit("source");
    let _: &RichText = &quote.text;
    let json = serde_json::to_value(&quote).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "type":"expandable_blockquote",
            "blocks":[{"type":"paragraph","text":{"type":"bold","text":"changed"}}],
            "credit":"source"
        })
    );
    assert_eq!(
        serde_json::from_value::<InputRichBlockExpandableBlockQuotation>(json).unwrap(),
        quote
    );
    let mut quotes = std::collections::HashSet::new();
    assert!(quotes.insert(quote));
}

#[test]
fn invited_write_access_exposes_the_inviter_in_the_message() {
    let value = serde_json::json!({
        "update_id":4, "message":{"message_id":2,"date":1,"chat":{"id":7,"type":"private"},
        "write_access_allowed":{"inviter":{"id":9_000_000_000_i64, "is_bot":false, "first_name":"Ivan"}}}
    });
    let update: Update = serde_json::from_value(value.clone()).unwrap();
    let UpdateKind::Message(message) = &update.kind else {
        panic!("expected a message")
    };
    let inviter = message
        .write_access_allowed
        .as_ref()
        .unwrap()
        .inviter
        .as_ref()
        .unwrap();
    assert_eq!(inviter.id, paperplane_types::UserId(9_000_000_000));
    assert_eq!(serde_json::to_value(update).unwrap(), value);
}

#[test]
fn real_update_dtos_and_borrowed_content_round_trip_together() {
    let json = serde_json::json!({
        "update_id":1,
        "message":{"message_id":2,"date":0,"chat":{"id":3,"type":"private"},"text":"hi"}
    });
    let update: Update = serde_json::from_value(json.clone()).unwrap();
    let UpdateKind::Message(message) = &update.kind else {
        panic!("expected message")
    };
    assert_eq!(message.date, UnixTime(0));
    assert_eq!(message.chat.kind, ChatType::Private);
    assert!(matches!(message.content(), MessageContent::Text("hi")));
    assert_eq!(serde_json::to_value(update).unwrap(), json);
}

#[test]
fn outgoing_dtos_and_union_conversions_produce_telegram_wire_json() {
    let media = InputMediaPhoto::new("file-id")
        .caption("hi")
        .parse_mode(ParseMode::Html);
    let media = InputMedia::from(media);
    assert_eq!(
        serde_json::to_value(media).unwrap(),
        serde_json::json!({
            "type":"photo","media":"file-id","caption":"hi","parse_mode":"HTML"
        })
    );
}

#[test]
fn required_empty_poll_options_survive_serialization() {
    let mut update: serde_json::Value = serde_json::from_str(include_str!(
        "../../../fixtures/updates/generated/message_poll.json"
    ))
    .unwrap();
    let poll = &mut update["message"]["poll"];
    poll["options"] = serde_json::json!([]);
    let typed: paperplane_types::Poll = serde_json::from_value(poll.clone()).unwrap();
    assert_eq!(serde_json::to_value(typed).unwrap(), *poll);
}

#[test]
fn actual_numeric_union_and_future_variants_are_forward_compatible() {
    let inaccessible: MaybeInaccessibleMessage = serde_json::from_value(serde_json::json!({
        "message_id":2,"date":0,"chat":{"id":3,"type":"private"}
    }))
    .unwrap();
    assert!(matches!(
        inaccessible,
        MaybeInaccessibleMessage::InaccessibleMessage(_)
    ));
    let reaction: ReactionType =
        serde_json::from_value(serde_json::json!({"type":"emoji","emoji":"future-emoji"})).unwrap();
    let ReactionType::Emoji(emoji) = reaction else {
        panic!("expected emoji")
    };
    assert_eq!(emoji.emoji.as_ref(), "future-emoji");
    let raw = serde_json::json!({"update_id":5,"future":{"opaque":[1,true]}});
    let update: Update = serde_json::from_value(raw.clone()).unwrap();
    assert!(matches!(&update.kind, UpdateKind::Unknown(value) if value == &raw));
    assert_eq!(serde_json::to_value(update).unwrap(), raw);
}

#[test]
fn future_large_floating_numbers_keep_their_value_after_json_round_trip() {
    let update: Update = serde_json::from_value(serde_json::json!({
        "update_id": 1,
        "future": {"number": 1.777_777_777_777_777_7e47}
    }))
    .unwrap();
    let serialized = serde_json::to_string(&update).unwrap();
    let reparsed: Update = serde_json::from_str(&serialized).unwrap();
    assert_eq!(update, reparsed);
}

#[test]
fn update_envelopes_keep_duplicate_key_and_ambiguous_payload_semantics() {
    let update: Update = serde_json::from_str(
        r#"{"message":null,"update_id":false,"mess\u0061ge":{"message_id":7,"date":1,"chat":{"id":2,"type":"private"}},"update_id":9}"#,
    )
    .unwrap();
    assert_eq!(update.update_id, 9);
    assert!(matches!(update.kind, UpdateKind::Message(message) if message.message_id == 7));
    let raw = r#"{"message":null,"extra":{"a":1},"edited_message":false,"update_id":-2}"#;
    let update: Update = serde_json::from_str(raw).unwrap();
    assert!(
        matches!(&update.kind, UpdateKind::Unknown(value) if value == &serde_json::from_str::<serde_json::Value>(raw).unwrap())
    );
    assert!(serde_json::from_str::<Update>(r#"{"update_id":1,"update_id":null}"#).is_err());
}

#[test]
fn decoding_an_owned_update_reuses_the_message_text_buffer() {
    let json = serde_json::json!({
        "update_id": 1,
        "message": {
            "message_id": 1, "date": 1, "chat": {"id": 1, "type": "private"},
            "text": "a".repeat(4096)
        }
    });
    let original = json["message"]["text"].as_str().unwrap().as_ptr();
    let update: Update = serde_json::from_value(json).unwrap();
    let UpdateKind::Message(message) = update.kind else {
        panic!("expected a message")
    };
    let text = message.text.unwrap();
    assert_eq!(text.len(), 4096);
    assert_eq!(text.as_ptr(), original);
}

#[test]
fn nested_pinned_messages_round_trip_within_the_json_recursion_limit() {
    assert_nested_messages_round_trip("pinned_message");
}

#[test]
fn nested_reply_messages_round_trip_within_the_json_recursion_limit() {
    assert_nested_messages_round_trip("reply_to_message");
}

#[test]
fn nested_pinned_messages_clone_without_recursive_stack_temporaries() {
    assert_nested_messages_clone("pinned_message");
}

#[test]
fn nested_reply_messages_clone_without_recursive_stack_temporaries() {
    assert_nested_messages_clone("reply_to_message");
}

#[test]
fn nested_giveaway_messages_clone_without_recursive_stack_temporaries() {
    assert_nested_messages_clone("giveaway_completed");
}

fn assert_nested_messages_clone(field: &str) {
    let mut message = serde_json::json!({
        "message_id": 1, "date": 1, "chat": {"id": 1, "type": "private"}
    });
    for _ in 0..100 {
        let mut parent = serde_json::json!({
            "message_id": 1, "date": 1, "chat": {"id": 1, "type": "private"}
        });
        parent[field] = if field == "giveaway_completed" {
            serde_json::json!({"winner_count": 1, "giveaway_message": message})
        } else {
            message
        };
        message = parent;
    }
    let raw = serde_json::json!({"update_id": 1, "message": message});
    let update: Update = serde_json::from_value(raw.clone()).unwrap();
    let cloned = update.clone();
    assert_eq!(cloned, update);
    assert_eq!(serde_json::to_value(cloned).unwrap(), raw);
}

fn assert_nested_messages_round_trip(field: &str) {
    let mut message = serde_json::json!({
        "message_id": 1, "date": 1, "chat": {"id": 1, "type": "private"}
    });
    for _ in 0..100 {
        let mut parent = serde_json::json!({
            "message_id": 1, "date": 1, "chat": {"id": 1, "type": "private"}
        });
        parent[field] = message;
        message = parent;
    }
    let raw = serde_json::to_vec(&serde_json::json!({"update_id": 1, "message": message})).unwrap();
    let update: Update = serde_json::from_slice(&raw).unwrap();
    let encoded = serde_json::to_vec(&update).unwrap();
    let reparsed: Update = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(update, reparsed);
}

#[test]
fn heap_message_deserialization_checks_missing_duplicate_and_null_fields() {
    for raw in [
        r#"{"message_id":1,"date":1}"#,
        r#"{"message_id":1,"date":1,"chat":{"id":1,"type":"private"},"text":null,"text":"duplicate"}"#,
        r#"{"message_id":1,"date":1,"chat":{"id":1,"type":"private"},"photo":null}"#,
    ] {
        assert!(
            serde_json::from_str::<paperplane_types::Message>(raw).is_err(),
            "{raw}"
        );
        let parent = format!(
            r#"{{"message_id":2,"date":1,"chat":{{"id":1,"type":"private"}},"reply_to_message":{raw}}}"#
        );
        assert!(
            serde_json::from_str::<paperplane_types::Message>(&parent).is_err(),
            "{raw}"
        );
    }
    let message: paperplane_types::Message = serde_json::from_str(
        r#"{"message_id":1,"date":1,"chat":{"id":1,"type":"private"},"text":null,"future":true}"#,
    )
    .unwrap();
    assert!(message.text.is_none());
    assert_eq!(message.photo, []);
}

#[test]
fn heap_message_deserialization_keeps_the_serde_sequence_representation() {
    let specification: serde_json::Value =
        serde_json::from_str(include_str!("../../../spec/bot-api.json")).unwrap();
    let definition = specification["types"]
        .as_array()
        .unwrap()
        .iter()
        .find(|definition| definition["name"] == "Message")
        .unwrap();
    let raw: serde_json::Value = serde_json::from_str(include_str!(
        "../../../fixtures/generated/types/Message.json"
    ))
    .unwrap();
    let sequence: Vec<_> = definition["kind"]["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|field| raw[field["name"].as_str().unwrap()].clone())
        .collect();
    let object = serde_json::json!({"message_id":2,"date":1,"chat":{"id":1,"type":"private"},"reply_to_message":raw});
    let mut parent = object.clone();
    parent["reply_to_message"] = serde_json::Value::Array(sequence);
    let object: paperplane_types::Message = serde_json::from_value(object).unwrap();
    let sequence: paperplane_types::Message = serde_json::from_value(parent).unwrap();
    assert_eq!(object, sequence);
}

#[test]
fn nested_native_rich_text_arrays_round_trip_within_the_json_recursion_limit() {
    let raw = format!("{}\"text\"{}", "[".repeat(100), "]".repeat(100));
    let text: paperplane_types::RichText = serde_json::from_str(&raw).unwrap();
    let encoded = serde_json::to_vec(&text).unwrap();
    let reparsed: paperplane_types::RichText = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(text, reparsed);
}

#[test]
fn unix_timestamps_use_time_wrappers_and_video_offsets_remain_plain_integers() {
    let entity: paperplane_types::MessageEntity = serde_json::from_value(serde_json::json!({
        "type":"date_time","offset":0,"length":1,"unix_time":1
    }))
    .unwrap();
    assert_eq!(entity.unix_time, Some(UnixTime(1)));
    let text: paperplane_types::RichTextDateTime = serde_json::from_str(include_str!(
        "../../../fixtures/unions/generated/known_rich_text_rich_text_date_time.json"
    ))
    .unwrap();
    assert_eq!(text.unix_time, UnixTime(1));
    let video: paperplane_types::Video = serde_json::from_value(serde_json::json!({
        "file_id":"video","file_unique_id":"unique","width":640,"height":360,
        "duration":2,"start_timestamp":3
    }))
    .unwrap();
    assert_eq!(video.start_timestamp, Some(3_i64));
}

#[test]
fn rich_text_recognizes_plain_strings_and_nested_arrays_as_known_forms() {
    use paperplane_types::{RichText, RichTextBold};

    let raw = serde_json::json!(["plain", {"type":"bold","text":["nested","text"]}]);
    let rich: RichText = serde_json::from_value(raw.clone()).unwrap();
    let RichText::Array(parts) = &rich else {
        panic!("expected known array")
    };
    assert!(matches!(&parts[0], RichText::String(text) if text == "plain"));
    let RichText::Bold(bold) = &parts[1] else {
        panic!("expected bold")
    };
    assert!(matches!(bold.text.as_ref(), RichText::Array(parts) if parts.len() == 2));
    assert_eq!(serde_json::to_value(&rich).unwrap(), raw);
    let constructed = RichText::from(vec![
        RichText::from(String::from("plain")),
        RichTextBold::new(RichText::from(vec![
            RichText::from("nested"),
            RichText::from("text"),
        ]))
        .into(),
    ]);
    assert_eq!(constructed, rich);
    let unknown = serde_json::json!({"type":"paperplane_future_rich_text","extra":true});
    let rich: RichText = serde_json::from_value(unknown.clone()).unwrap();
    assert!(matches!(&rich, RichText::Unknown(value) if value == &unknown));
    assert_eq!(serde_json::to_value(rich).unwrap(), unknown);
}
