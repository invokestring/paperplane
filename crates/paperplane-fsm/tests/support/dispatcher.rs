use std::sync::Arc;

use paperplane_client::Bot;
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{
    Context, Dispatcher, Extension, FromContext, HandlerResult, RouteOutcome, Router,
};
use paperplane_fsm::{Fsm, FsmExtension, States, Storage};
use paperplane_test::MockTransport;
use paperplane_types::{Message, Update};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::task::JoinSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Signup {
    Name,
    Age,
}

impl States for Signup {
    fn group_name() -> &'static str {
        "Signup"
    }
    fn state_name(&self) -> &'static str {
        match self {
            Self::Name => "Signup:Name",
            Self::Age => "Signup:Age",
        }
    }
    fn from_state_name(name: &str) -> Option<Self> {
        match name {
            "Signup:Name" => Some(Self::Name),
            "Signup:Age" => Some(Self::Age),
            _ => None,
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Profile {
    pub(crate) name: String,
    pub(crate) visits: u32,
}

pub(crate) fn bot() -> Bot {
    Bot::with_transport("42:fsm-secret".parse().unwrap(), MockTransport::new([])).build()
}

pub(crate) fn update(id: i64, chat: i64) -> Update {
    serde_json::from_value(json!({"update_id":id,"message":{"message_id":id,"date":1,"chat":{"id":chat,"type":"private"},"from":{"id":7,"is_bot":false,"first_name":"actor"}}})).unwrap()
}

pub(crate) async fn dispatcher_contract<S: Storage + Clone + 'static>(storage: S) {
    let router = Router::new().message(
        any(),
        |fsm: Fsm<Signup, Profile>, _: paperplane_dispatch::Ctx<Message>| async move {
            let profile = fsm.data().await?;
            let expected = if profile.visits == 0 {
                None
            } else if profile.visits % 2 == 0 {
                Some(Signup::Name)
            } else {
                Some(Signup::Age)
            };
            assert_eq!(fsm.state().await?, expected);
            tokio::task::yield_now().await;
            fsm.update(|profile| profile.visits += 1).await?;
            fsm.set(if profile.visits % 2 == 0 {
                Signup::Age
            } else {
                Signup::Name
            })
            .await?;
            Ok(()) as HandlerResult
        },
    );
    let dispatcher =
        Arc::new(Dispatcher::new(router).extension(FsmExtension::new(storage.clone())));
    let mut tasks = JoinSet::new();
    for index in 0..1000 {
        let dispatcher = Arc::clone(&dispatcher);
        let ordinal = (index * 37) % 1000;
        tasks.spawn(async move {
            assert_eq!(
                dispatcher
                    .feed(bot(), update(ordinal + 1, ordinal % 100 + 100))
                    .await
                    .unwrap(),
                RouteOutcome::Handled
            );
        });
    }
    while let Some(result) = tasks.join_next().await {
        result.unwrap();
    }
    for chat in 100..200 {
        let mut context = Context::new(bot(), update(1001, chat));
        let _router =
            FsmExtension::new(storage.clone()).register(Router::new(), context.extensions_mut());
        let fsm = Fsm::<Signup, Profile>::from_context(&context)
            .await
            .unwrap();
        assert_eq!(fsm.data().await.unwrap().visits, 10);
        assert_eq!(fsm.state().await.unwrap(), Some(Signup::Name));
    }
    storage.close().await.unwrap();
}
