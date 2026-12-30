#![cfg(feature = "fsm")]

use paperplane::prelude::*;
use paperplane_test::{MockTransport, fake};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Conversation {
    Started,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Profile {
    name: String,
    age: u8,
}

impl States for Conversation {
    fn group_name() -> &'static str {
        "Conversation"
    }
    fn state_name(&self) -> &'static str {
        "Conversation:Started"
    }
    fn from_state_name(name: &str) -> Option<Self> {
        (name == "Conversation:Started").then_some(Self::Started)
    }
}

#[tokio::test]
async fn the_facade_prelude_connects_a_default_memory_fsm_to_the_dispatcher() {
    let router = Router::new().message(any(), |fsm: Fsm<Conversation, Profile>| async move {
        assert_eq!(fsm.state().await?, None);
        fsm.set(Conversation::Started).await?;
        assert_eq!(fsm.state().await?, Some(Conversation::Started));
        let name = String::from("Иван");
        fsm.update(|profile| profile.name = name).await?;
        assert_eq!(fsm.data().await?.name, "Иван");
        fsm.clear().await?;
        Ok(()) as HandlerResult
    });
    let bot = Bot::with_transport("42:fsm-secret".parse().unwrap(), MockTransport::new([])).build();
    assert_eq!(
        Dispatcher::new(router)
            .extension(FsmExtension::default())
            .feed(bot, fake::message().update(1))
            .await
            .unwrap(),
        RouteOutcome::Handled
    );
}
