use paperplane_dispatch::filters::any;
use paperplane_dispatch::{Ctx, Dispatcher, HandlerResult, Router, WebhookReply};
use paperplane_fsm::{Fsm, FsmExtension, States, Storage};
use paperplane_types::Message;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Activity {
    Active,
}

impl States for Activity {
    fn group_name() -> &'static str {
        "Soak"
    }

    fn state_name(&self) -> &'static str {
        "Soak:Active"
    }

    fn from_state_name(name: &str) -> Option<Self> {
        (name == "Soak:Active").then_some(Self::Active)
    }
}

#[derive(Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
struct Counter {
    messages: u64,
    last_message_id: i64,
}

async fn echo(
    message: Ctx<Message>,
    fsm: Fsm<Activity, Counter>,
    reply: WebhookReply,
) -> HandlerResult {
    if fsm.state().await?.is_none() {
        fsm.set(Activity::Active).await?;
    }
    let before = fsm.data().await?;
    let message_id = message.message_id;
    fsm.update(move |counter| {
        counter.messages += 1;
        counter.last_message_id = message_id;
    })
    .await?;
    let expected = Counter {
        messages: before.messages + 1,
        last_message_id: message_id,
    };
    if fsm.data().await? != expected {
        return Err("the FSM did not preserve the message counter".into());
    }
    let text = message
        .text
        .as_deref()
        .ok_or("the soak update has no text")?;
    reply.send(message.answer(text.to_owned())).await?;
    Ok(())
}

pub(super) fn dispatcher(storage: impl Storage + 'static) -> Dispatcher {
    Dispatcher::new(Router::new().message(any(), echo)).extension(FsmExtension::new(storage))
}

#[cfg(test)]
mod tests {
    use paperplane_fsm::{MemoryStorage, StorageKey};
    use paperplane_types::{ChatId, UserId};
    use tokio::io::{AsyncWriteExt, BufReader};
    use tokio::net::{TcpListener, TcpStream};

    use super::*;
    use crate::http::{read_webhook_reply, update_request};

    #[tokio::test]
    async fn replies_follow_persisted_state_and_data_for_each_conversation() {
        let storage = MemoryStorage::new();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let task = tokio::spawn(crate::server::serve_dispatcher(
            listener,
            dispatcher(storage.clone()),
        ));
        let (reader, mut writer) = TcpStream::connect(address).await.unwrap().into_split();
        let mut reader = BufReader::new(reader);
        for update_id in [1, 2, 1_001] {
            writer.write_all(&update_request(update_id)).await.unwrap();
            assert_eq!(
                read_webhook_reply(&mut reader, update_id).await.unwrap(),
                200
            );
        }
        let key = StorageKey::new(UserId(4_200_000_000))
            .chat_id(ChatId(1_001))
            .user_id(UserId(1_001));
        assert_eq!(
            storage.get_state(&key).await.unwrap().as_deref(),
            Some("Soak:Active")
        );
        assert_eq!(
            storage.get_data(&key).await.unwrap(),
            Some(serde_json::json!({
                "messages": 2,
                "last_message_id": 1_001
            }))
        );
        task.abort();
    }
}
