use paperplane_client::{
    EditMessageText, ForwardMessages, GetMe, GetMeFull, GetUpdates, Method, SendMediaGroup,
    SendMessage, SendPoll, SetMySettings,
};
use paperplane_types::{
    CallbackQueryMode, ChatId, InlineKeyboardButton, InlineKeyboardMarkup, InputMediaPhoto,
    InputPollOption, Message, ParseMode, Update, User,
};
use serde_json::json;

#[test]
fn mandatory_arguments_keep_specification_order_and_optional_values_are_omitted() {
    assert_eq!(
        serde_json::to_value(SendMessage::new("hello")).unwrap(),
        json!({"text":"hello"})
    );
    let payload = SendMessage::new("hello").chat_id(ChatId(42));
    assert_eq!(SendMessage::NAME, "sendMessage");
    assert_eq!(
        serde_json::to_value(payload).unwrap(),
        json!({"chat_id":42,"text":"hello"})
    );
    let _: Option<<SendMessage as Method>::Response> = None::<Message>;
}

#[test]
fn zero_parameter_methods_serialize_an_object_and_have_their_actual_response() {
    assert_eq!(GetMe::NAME, "getMe");
    assert_eq!(serde_json::to_value(GetMe::new()).unwrap(), json!({}));
    assert_eq!(serde_json::to_value(GetMe::default()).unwrap(), json!({}));
    let _: Option<<GetMe as Method>::Response> = None::<User>;
    assert_eq!(GetMeFull::NAME, GetMe::NAME);
    assert_eq!(serde_json::to_value(GetMeFull::new()).unwrap(), json!({}));
    let _: Option<<GetMeFull as Method>::Response> = None::<paperplane_types::BotFullInfo>;
    let _: Option<<GetUpdates as Method>::Response> = None::<Vec<Update>>;
}

#[test]
fn bot_settings_send_only_the_requested_changes_including_resets() {
    let _: Option<<SetMySettings as Method>::Response> = None::<bool>;
    assert_eq!(SetMySettings::NAME, "setMySettings");
    assert_eq!(
        serde_json::to_value(SetMySettings::new()).unwrap(),
        json!({})
    );
    let settings = SetMySettings::new()
        .supports_inline_queries(false)
        .inline_query_placeholder("")
        .inline_feedback_share_denominator(0)
        .has_topic_sidebar(true)
        .callback_query_mode(CallbackQueryMode::Auto);
    assert_eq!(
        serde_json::to_value(settings).unwrap(),
        json!({
            "supports_inline_queries": false,
            "inline_query_placeholder": "",
            "inline_feedback_share_denominator": 0,
            "has_topic_sidebar": true,
            "callback_query_mode": "auto"
        })
    );
    for (name, mode) in [
        ("default", CallbackQueryMode::Default),
        ("inline", CallbackQueryMode::Inline),
        ("future", CallbackQueryMode::Unknown("future".into())),
    ] {
        assert_eq!(
            serde_json::from_value::<CallbackQueryMode>(json!(name)).unwrap(),
            mode
        );
        assert_eq!(serde_json::to_value(mode).unwrap(), name);
    }
}

#[test]
fn optional_method_arrays_distinguish_omission_from_an_explicit_empty_list() {
    assert_eq!(serde_json::to_value(GetUpdates::new()).unwrap(), json!({}));
    let payload = GetUpdates::new()
        .offset(12)
        .timeout(30)
        .allowed_updates(Vec::<String>::new());
    assert_eq!(
        serde_json::to_value(payload).unwrap(),
        json!({"offset":12,"timeout":30,"allowed_updates":[]})
    );
}

#[test]
fn array_arguments_and_setters_accept_iterators_of_convertible_values() {
    let payload = ForwardMessages::new(ChatId(1), ChatId(2), 1_i32..=2).message_ids([3_i32, 4]);
    assert_eq!(
        serde_json::to_value(payload).unwrap(),
        json!({"chat_id":1,"from_chat_id":2,"message_ids":[3,4]})
    );
    let poll =
        SendPoll::new(ChatId(1), "choose", [InputPollOption::new("yes")]).is_anonymous(false);
    assert_eq!(
        serde_json::to_value(poll).unwrap(),
        json!({"chat_id":1,"question":"choose","options":[{"text":"yes"}],"is_anonymous":false})
    );
}

#[test]
fn named_outgoing_variants_convert_to_method_parameter_unions() {
    let keyboard =
        InlineKeyboardMarkup::new([[InlineKeyboardButton::new("ok").callback_data("chosen")]]);
    let payload = SendMessage::new("hello")
        .chat_id(ChatId(42))
        .reply_markup(keyboard)
        .parse_mode(ParseMode::Html)
        .disable_notification(false);
    assert_eq!(
        serde_json::to_value(payload).unwrap(),
        json!({
            "chat_id":42,"text":"hello","parse_mode":"HTML","disable_notification":false,
            "reply_markup":{"inline_keyboard":[[{"text":"ok","callback_data":"chosen"}]]}
        })
    );
}

#[test]
fn conditional_message_or_true_responses_preserve_both_protocol_shapes() {
    let raw = json!({"message_id":1,"date":1,"chat":{"id":2,"type":"private"}});
    for raw in [json!(true), raw] {
        let response: <EditMessageText as Method>::Response =
            serde_json::from_value(raw.clone()).unwrap();
        assert_eq!(serde_json::to_value(response).unwrap(), raw);
    }
}

#[test]
fn media_groups_accept_each_supported_media_type_through_the_parameter_union() {
    let payload = SendMediaGroup::new(
        ChatId(1),
        [InputMediaPhoto::new("a"), InputMediaPhoto::new("b")],
    );
    assert_eq!(
        serde_json::to_value(payload).unwrap(),
        json!({
            "chat_id":1,"media":[{"type":"photo","media":"a"},{"type":"photo","media":"b"}]
        })
    );
    let _: Option<<SendMediaGroup as Method>::Response> = None::<Vec<Message>>;
}

#[test]
fn conditional_responses_preserve_unknown_shapes_but_reject_malformed_known_messages() {
    for raw in [
        json!(false),
        json!(["future"]),
        json!({"type":"future","data":{"kept":true}}),
    ] {
        let response: <EditMessageText as Method>::Response =
            serde_json::from_value(raw.clone()).unwrap();
        assert_eq!(serde_json::to_value(response).unwrap(), raw);
    }
    let malformed = json!({"message_id":"invalid","date":1,"chat":{"id":2,"type":"private"}});
    assert!(serde_json::from_value::<<EditMessageText as Method>::Response>(malformed).is_err());
}
