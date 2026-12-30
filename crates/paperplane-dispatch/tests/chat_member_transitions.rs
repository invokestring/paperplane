use paperplane_client::Bot;
use paperplane_dispatch::filters::{ChatMemberTransitions, chat_member_transition};
use paperplane_dispatch::{Context, Filter, FilterOutcome};
use paperplane_test::MockTransport;
use paperplane_types::UpdateKind;
use serde_json::{Value, json};

fn administrator() -> Value {
    serde_json::from_str::<Value>(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/generated/types/ChatMemberAdministrator.json"
    )))
    .unwrap()
}

fn member(status: &str) -> Value {
    json!({
        "status": status,
        "user": {"id": 9, "is_bot": false, "first_name": "member"}
    })
}

fn transition(old: &Value, new: &Value) -> Context {
    let bot = Bot::with_transport(
        "42:transitions-secret".parse().unwrap(),
        MockTransport::new([]),
    )
    .build();
    Context::new(
        bot,
        serde_json::from_value(json!({
            "update_id": 11,
            "chat_member": {
                "chat": {"id": -20, "type": "group", "title": "room"},
                "from": {"id": 7, "is_bot": false, "first_name": "actor"},
                "date": 1,
                "old_chat_member": old,
                "new_chat_member": new
            }
        }))
        .unwrap(),
    )
}

async fn matches(transitions: ChatMemberTransitions, context: &Context) -> bool {
    let UpdateKind::ChatMember(event) = &context.update().kind else {
        panic!("the fixture carries a chat member update")
    };
    match chat_member_transition(transitions)
        .check(event.as_ref(), context)
        .await
        .unwrap()
    {
        FilterOutcome::Matched(data) => {
            assert!(data.is_empty());
            true
        }
        FilterOutcome::Rejected => false,
        _ => panic!("a filter either matches or rejects"),
    }
}

#[tokio::test]
async fn associated_constants_select_one_transition_each() {
    let joined = transition(&member("left"), &member("member"));
    let left = transition(&member("member"), &member("left"));
    let promoted = transition(&member("member"), &administrator());
    for (event, expected) in [
        (&joined, [true, false, false]),
        (&left, [false, true, false]),
        (&promoted, [false, false, true]),
    ] {
        assert_eq!(
            matches(ChatMemberTransitions::JOIN, event).await,
            expected[0]
        );
        assert_eq!(
            matches(ChatMemberTransitions::LEAVE, event).await,
            expected[1]
        );
        assert_eq!(
            matches(ChatMemberTransitions::PROMOTED, event).await,
            expected[2]
        );
    }
}

#[tokio::test]
async fn associated_constants_combine_with_the_same_bitwise_or() {
    let joined = transition(&member("left"), &member("member"));
    let promoted = transition(&member("member"), &administrator());
    let departures = ChatMemberTransitions::LEAVE | ChatMemberTransitions::PROMOTED;
    assert!(!matches(departures, &joined).await);
    assert!(matches(departures, &promoted).await);
    assert!(matches(ChatMemberTransitions::JOIN | departures, &joined).await);
    assert_eq!(
        ChatMemberTransitions::JOIN | ChatMemberTransitions::JOIN,
        ChatMemberTransitions::JOIN
    );
}
