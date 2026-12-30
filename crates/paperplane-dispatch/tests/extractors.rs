use std::fmt::Debug;

use paperplane_client::Bot;
use paperplane_dispatch::{Context, Ctx, Data, FromContext, Rejection, Text};
use paperplane_test::MockTransport;
use paperplane_types::{
    CallbackQuery, Chat, Contact, Location, Message, PhotoSize, Poll, SuccessfulPayment, Update,
    UpdateKind, User, UserId,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

fn context(value: Value) -> Context {
    let bot = Bot::with_transport(
        "42:extractor-secret".parse().unwrap(),
        MockTransport::new([]),
    )
    .build();
    Context::new(bot, serde_json::from_value(value).unwrap())
}

fn message() -> Value {
    json!({
        "update_id": 1,
        "message": {
            "message_id": 3, "date": 1,
            "chat": {"id":20,"type":"private"},
            "from": {"id":7,"is_bot":false,"first_name":"sender"},
            "text":"hello"
        }
    })
}

fn callback() -> Value {
    let mut message = message();
    message["message"]["from"] = json!({"id":42,"is_bot":true,"first_name":"bot"});
    json!({
        "update_id": 2,
        "callback_query": {
            "id":"query", "chat_instance":"instance", "data":"click",
            "from":{"id":9,"is_bot":false,"first_name":"clicker"},
            "message":message["message"]
        }
    })
}

async fn assert_event<E>(source: &str, key: &str)
where
    E: FromContext + Sync + DeserializeOwned + PartialEq + Debug,
{
    let value: Value = serde_json::from_str(source).unwrap();
    let expected = Box::new(serde_json::from_value::<E>(value[key].clone()).unwrap());
    let context = context(value);
    assert_eq!(E::from_context(&context).await.unwrap(), *expected);
    let wrapped = Ctx::<E>::from_context(&context).await.unwrap();
    assert_eq!(&*wrapped, expected.as_ref());
    let optional = Option::<E>::from_context(&context).await.unwrap();
    assert_eq!(optional.as_ref(), Some(expected.as_ref()));
}

async fn assert_content<E>(source: &str, field: &str)
where
    E: FromContext + Sync + DeserializeOwned + PartialEq + Debug,
{
    let value: Value = serde_json::from_str(source).unwrap();
    let expected = Box::new(serde_json::from_value::<E>(value["message"][field].clone()).unwrap());
    let context = context(value);
    assert_eq!(E::from_context(&context).await.unwrap(), *expected);
    let wrapped = Ctx::<E>::from_context(&context).await.unwrap();
    assert_eq!(&*wrapped, expected.as_ref());
    let optional = Option::<E>::from_context(&context).await.unwrap();
    assert_eq!(optional.as_ref(), Some(expected.as_ref()));
}

async fn assert_text(source: &str) {
    let value: Value = serde_json::from_str(source).unwrap();
    let expected = value["message"]["text"].as_str().unwrap().to_owned();
    let context = context(value);
    assert_eq!(Text::from_context(&context).await.unwrap().0, expected);
}

#[tokio::test]
async fn independent_message_contents_remain_available_together() {
    let mut value = message();
    value["message"]["contact"] = json!({"phone_number":"123","first_name":"contact"});
    value["message"]["location"] = json!({"latitude":1.5,"longitude":2.5});
    value["message"]["successful_payment"] = json!({
        "currency":"XTR","total_amount":42,"invoice_payload":"invoice",
        "telegram_payment_charge_id":"telegram", "provider_payment_charge_id":"provider"
    });
    let context = context(value);
    assert_eq!(Text::from_context(&context).await.unwrap().0, "hello");
    assert_eq!(
        Contact::from_context(&context).await.unwrap().phone_number,
        "123"
    );
    assert_eq!(
        Location::from_context(&context)
            .await
            .unwrap()
            .latitude
            .to_bits(),
        1.5_f64.to_bits()
    );
    assert_eq!(
        SuccessfulPayment::from_context(&context)
            .await
            .unwrap()
            .total_amount,
        42
    );
}

#[tokio::test]
async fn text_preserves_empty_and_unicode_values_without_using_captions() {
    for text in ["", "привет 🦀"] {
        let mut value = message();
        value["message"]["text"] = text.into();
        assert_eq!(Text::from_context(&context(value)).await.unwrap().0, text);
    }
    let mut value = message();
    value["message"].as_object_mut().unwrap().remove("text");
    value["message"]["caption"] = "caption".into();
    let context = context(value);
    assert!(
        Option::<Text>::from_context(&context)
            .await
            .unwrap()
            .is_none()
    );
    assert!(matches!(
        Text::from_context(&context).await,
        Err(Rejection::MissingField { .. })
    ));
}

#[tokio::test]
async fn callback_sender_and_chat_come_from_the_callback_and_its_message() {
    for inaccessible in [false, true] {
        let mut value = callback();
        if inaccessible {
            value["callback_query"]["message"]["date"] = 0.into();
        }
        let context = context(value);
        assert_eq!(User::from_context(&context).await.unwrap().id, UserId(9));
        assert_eq!(Chat::from_context(&context).await.unwrap().id.0, 20);
        assert_eq!(
            CallbackQuery::from_context(&context).await.unwrap().id,
            "query"
        );
        assert!(
            Option::<Message>::from_context(&context)
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            Option::<Text>::from_context(&context)
                .await
                .unwrap()
                .is_none()
        );
    }
}

#[tokio::test]
async fn inline_callbacks_have_a_sender_without_an_invented_chat() {
    let mut value = callback();
    value["callback_query"]
        .as_object_mut()
        .unwrap()
        .remove("message");
    value["callback_query"]["inline_message_id"] = "inline".into();
    let context = context(value);
    assert_eq!(User::from_context(&context).await.unwrap().id, UserId(9));
    assert!(
        Option::<Chat>::from_context(&context)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn anonymous_channel_posts_keep_the_origin_chat_without_a_user_fallback() {
    let mut value = message();
    value["message"].as_object_mut().unwrap().remove("from");
    value["message"]["chat"] = json!({"id":30,"type":"channel","title":"origin"});
    value["message"]["sender_chat"] = json!({"id":40,"type":"channel","title":"actor"});
    value["message"]["left_chat_member"] = json!({"id":99,"is_bot":false,"first_name":"member"});
    let post = value.as_object_mut().unwrap().remove("message").unwrap();
    value["channel_post"] = post;
    let context = context(value);
    assert_eq!(Chat::from_context(&context).await.unwrap().id.0, 30);
    assert!(
        Option::<User>::from_context(&context)
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(Message::from_context(&context).await.unwrap().message_id, 3);
}

#[tokio::test]
async fn managed_bots_and_subscriptions_extract_the_actor_without_a_chat() {
    let actor = json!({"id":7,"is_bot":false,"first_name":"actor"});
    for (key, event) in [
        (
            "managed_bot",
            json!({"user":actor,"bot":{"id":42,"is_bot":true,"first_name":"bot"}}),
        ),
        (
            "subscription",
            json!({"user":actor,"invoice_payload":"invoice","state":"active"}),
        ),
    ] {
        let mut value = json!({"update_id":1});
        value[key] = event;
        let mut context = context(value);
        context.extensions_mut().insert(
            serde_json::from_value::<User>(json!({
                "id":99,"is_bot":false,"first_name":"dependency"
            }))
            .unwrap(),
        );
        assert_eq!(User::from_context(&context).await.unwrap().id, UserId(7));
        assert_eq!(
            Data::<User>::from_context(&context).await.unwrap().id,
            UserId(99)
        );
        assert!(
            Option::<Chat>::from_context(&context)
                .await
                .unwrap()
                .is_none()
        );
    }
}

#[tokio::test]
async fn poll_updates_and_message_poll_content_use_the_same_extractor() {
    let value: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/updates/generated/update_poll.json"
    )))
    .unwrap();
    let poll = value["poll"].clone();
    let expected = Poll::from_context(&context(value)).await.unwrap();
    let mut value = message();
    value["message"]["poll"] = poll;
    assert_eq!(Poll::from_context(&context(value)).await.unwrap(), expected);
}

#[tokio::test]
async fn photo_lists_select_the_present_content_field_and_reject_empty_lists() {
    for field in ["photo", "new_chat_photo"] {
        let mut value = message();
        value["message"][field] = json!([
            {"file_id":"photo","file_unique_id":"unique","width":10,"height":20}
        ]);
        let photos = Vec::<PhotoSize>::from_context(&context(value))
            .await
            .unwrap();
        assert_eq!(photos[0].file_id, "photo");
    }
    let mut value = message();
    value["message"]["photo"] = json!([]);
    assert!(
        Option::<Vec<PhotoSize>>::from_context(&context(value))
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn boost_senders_follow_the_source_and_preserve_absent_or_unknown_users() {
    let base: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/updates/generated/update_chat_boost.json"
    )))
    .unwrap();
    let user = json!({"id":7,"is_bot":false,"first_name":"booster"});
    for (source, expected) in [
        (json!({"source":"premium","user":user}), Some(UserId(7))),
        (json!({"source":"gift_code","user":user}), Some(UserId(7))),
        (
            json!({"source":"giveaway","giveaway_message_id":1,"user":user}),
            Some(UserId(7)),
        ),
        (
            json!({"source":"giveaway","giveaway_message_id":1,"is_unclaimed":true}),
            None,
        ),
        (json!({"source":"future","user":user}), None),
    ] {
        let mut value = base.clone();
        value["chat_boost"]["boost"]["source"] = source;
        let extracted = Option::<User>::from_context(&context(value)).await.unwrap();
        assert_eq!(extracted.map(|user| user.id), expected);
    }
}

#[tokio::test]
async fn anonymous_poll_voters_are_kept_without_using_the_voter_chat_as_the_origin() {
    let mut value: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/updates/generated/update_poll_answer.json"
    )))
    .unwrap();
    value["poll_answer"].as_object_mut().unwrap().remove("user");
    value["poll_answer"]["voter_chat"] = json!({"id":99,"type":"channel","title":"voter"});
    let context = context(value);
    assert!(
        Option::<User>::from_context(&context)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        Option::<Chat>::from_context(&context)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn unknown_updates_preserve_the_payload_without_guessing_known_extractors() {
    let value = json!({"update_id":1,"future_event":{
        "from":{"id":7,"is_bot":false,"first_name":"future"},
        "chat":{"id":20,"type":"private"},"text":"future"
    }});
    let context = context(value.clone());
    assert!(matches!(context.update().kind, UpdateKind::Unknown(_)));
    assert_eq!(
        serde_json::to_value(Update::from_context(&context).await.unwrap()).unwrap(),
        value
    );
    assert!(
        Option::<Message>::from_context(&context)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        Option::<User>::from_context(&context)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        Option::<Chat>::from_context(&context)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        Option::<Text>::from_context(&context)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        Option::<Contact>::from_context(&context)
            .await
            .unwrap()
            .is_none()
    );
    assert!(matches!(
        Result::<CallbackQuery, Rejection>::from_context(&context)
            .await
            .unwrap(),
        Err(Rejection::MissingEvent { .. })
    ));
}

#[test]
fn message_extractor_futures_carry_the_context_without_storing_the_owned_dto() {
    const MAX_EXTRACTOR_FUTURE_BYTES: usize = 128;
    let context = context(message());
    let sizes = [
        std::mem::size_of_val(&Message::from_context(&context)),
        std::mem::size_of_val(&Option::<Message>::from_context(&context)),
        std::mem::size_of_val(&Ctx::<Message>::from_context(&context)),
        std::mem::size_of_val(&Result::<Message, Rejection>::from_context(&context)),
    ];
    assert!(
        sizes.iter().all(|size| *size <= MAX_EXTRACTOR_FUTURE_BYTES),
        "{sizes:?}"
    );
}

include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/generated/check_extractors.rs"
));
