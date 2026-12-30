use std::error::Error as _;
use std::time::Duration;

use paperplane_client::{
    ApiError, ApiErrorKind, Bot, Error, HttpRequest, HttpResponse, Transport, TransportFuture,
};
use paperplane_types::{ChatId, ResponseParameters};
use serde_json::json;

fn api(code: i32, description: &str) -> ApiError {
    ApiError::new(code, description)
}

macro_rules! classification {
    ($name:ident, $kind:ident, $code:literal, [$($description:literal),+ $(,)?]) => {
        #[test]
        fn $name() {
            for description in [$($description),+] {
                let error = api($code, description);
                assert_eq!(error.kind(), ApiErrorKind::$kind, "{description}");
                assert_eq!(error.description, description);
            }
        }
    };
}

classification!(
    recognizes_a_bot_blocked_by_the_user,
    BotBlocked,
    403,
    [
        "Forbidden: bot was blocked by the user",
        "bot was blocked by the user",
    ]
);
classification!(
    recognizes_a_bot_kicked_from_each_chat_kind,
    BotKicked,
    403,
    [
        "Forbidden: bot was kicked from the group chat",
        "Forbidden: bot was kicked from the supergroup chat",
        "Forbidden: bot was kicked from the channel chat",
    ]
);
classification!(
    recognizes_a_deactivated_user,
    UserDeactivated,
    403,
    ["Forbidden: user is deactivated",]
);
classification!(
    recognizes_a_missing_chat,
    ChatNotFound,
    400,
    ["Bad Request: chat not found", "chat not found",]
);
classification!(
    recognizes_an_unchanged_message_with_and_without_explanation,
    MessageNotModified,
    400,
    [
        "Bad Request: message is not modified",
        "message is not modified",
        "Bad Request: message is not modified: specified new message content and reply markup are exactly the same as a current content and reply markup of the message",
    ]
);
classification!(
    recognizes_a_missing_message_to_edit,
    MessageToEditNotFound,
    400,
    [
        "Bad Request: message to edit not found",
        "message to edit not found",
    ]
);
classification!(
    recognizes_an_expired_query_with_and_without_explanation,
    QueryTooOld,
    400,
    [
        "Bad Request: query is too old",
        "query is too old",
        "Bad Request: query is too old and response timeout expired or query ID is invalid",
    ]
);
classification!(
    recognizes_missing_chat_permissions,
    NotEnoughRights,
    400,
    [
        "Bad Request: not enough rights to send text messages to the chat",
        "Bad Request: not enough rights to delete messages in the chat",
    ]
);
classification!(
    recognizes_unauthorized_responses_by_status_code,
    Unauthorized,
    401,
    ["Unauthorized", "new authorization failure description",]
);

#[test]
fn a_constructed_error_starts_without_response_parameters_and_takes_them_from_the_setter() {
    let plain = api(429, "Too Many Requests");
    assert_eq!(plain.code, 429);
    assert_eq!(plain.description, "Too Many Requests");
    assert_eq!(plain.parameters, ResponseParameters::default());
    assert_eq!(plain.retry_after(), None);
    assert_eq!(plain.migrate_to_chat_id(), None);

    let mut carrier = api(429, "retry later");
    carrier.parameters.retry_after = Some(5);
    carrier.parameters.migrate_to_chat_id = Some(ChatId(-10042));
    let error = plain.parameters(carrier.parameters);
    assert_eq!(error.retry_after(), Some(Duration::from_secs(5)));
    assert_eq!(error.migrate_to_chat_id(), Some(ChatId(-10042)));
    assert_eq!(error.kind(), ApiErrorKind::RetryAfter);
    assert_eq!(error.to_string(), "429 Too Many Requests");
}

#[test]
fn structured_flood_wait_and_migration_do_not_depend_on_english_descriptions() {
    let mut flood = api(429, "новое описание ограничения");
    assert_eq!(flood.kind(), ApiErrorKind::RetryAfter);
    flood.parameters.retry_after = Some(7);
    assert_eq!(flood.kind(), ApiErrorKind::RetryAfter);
    assert_eq!(flood.retry_after(), Some(Duration::from_secs(7)));
    let mut migration = api(400, "новое описание миграции");
    migration.parameters.migrate_to_chat_id = Some(ChatId(-10042));
    assert_eq!(migration.kind(), ApiErrorKind::MigrateToChat);
    assert_eq!(migration.migrate_to_chat_id(), Some(ChatId(-10042)));
    flood.parameters.migrate_to_chat_id = Some(ChatId(-10042));
    assert_eq!(flood.kind(), ApiErrorKind::RetryAfter);
}

#[test]
fn unknown_descriptions_and_near_matches_remain_other() {
    for description in [
        "",
        "новая ошибка 👋",
        "Future: chat not found",
        "Bad Request: chat not found yet",
        "Bad Request: message is not modified by this method",
        "bot was blocked by the user temporarily",
        "Bad Request: query is too old for another operation",
        "not enough rights for a future operation",
    ] {
        assert_eq!(
            api(400, description).kind(),
            ApiErrorKind::Other,
            "{description}"
        );
    }
}

#[derive(Debug)]
struct Rejected;

impl Transport for Rejected {
    fn send(&self, _: HttpRequest) -> TransportFuture<'_> {
        Box::pin(async {
            Ok(HttpResponse { status:403, body:serde_json::to_vec(&json!({
                "ok":false,"error_code":403,"description":"Forbidden: bot was blocked by the user",
                "parameters":{"retry_after":9,"migrate_to_chat_id":null,"future":true}
            })).unwrap() })
        })
    }
}

#[tokio::test]
async fn decoded_errors_keep_their_kind_description_parameters_and_source() {
    let bot = Bot::with_transport(
        "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw".parse().unwrap(),
        Rejected,
    )
    .build();
    let error = bot.get_me().await.unwrap_err();
    let api = error.as_api().unwrap();
    assert_eq!(api.kind(), ApiErrorKind::BotBlocked);
    assert_eq!(api.description, "Forbidden: bot was blocked by the user");
    assert_eq!(api.retry_after(), Some(Duration::from_secs(9)));
    assert_eq!(error.method(), "getMe");
    assert_eq!(error.source().unwrap().to_string(), api.to_string());
    assert!(matches!(error, Error::Api { .. }));
}
