use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use paperplane_dispatch::filters::any;
use paperplane_dispatch::{
    Context, Dispatcher, Extension, FromContext, HandlerResult, Rejection, Router,
};
use paperplane_fsm::{Fsm, FsmError, FsmExtension, MemoryStorage, Storage, StorageError, Strategy};
use paperplane_types::{ChatId, UserId};
use serde::{Deserialize, Serialize};
use serde_json::json;
#[path = "support/dispatcher.rs"]
mod dispatcher;

use dispatcher::{Profile, Signup, bot, update};

#[path = "support/paused.rs"]
mod paused;

fn context<S: Storage + 'static>(storage: S, strategy: Strategy) -> Context {
    let mut context = Context::new(bot(), update(1, 100));
    let _router = FsmExtension::new(storage)
        .strategy(strategy)
        .register(Router::new(), context.extensions_mut());
    context
}

fn has_json_source(error: &(dyn Error + 'static)) -> bool {
    let mut current = Some(error);
    while let Some(error) = current {
        if error.is::<serde_json::Error>() {
            return true;
        }
        current = error.source();
    }
    false
}

#[tokio::test]
async fn typed_data_and_state_follow_the_api_vision_without_requiring_clone_on_data() {
    let storage = MemoryStorage::new();
    let context = context(storage.clone(), Strategy::UserInChat);
    let fsm = Fsm::<Signup, Profile>::from_context(&context)
        .await
        .unwrap();
    assert_eq!(fsm.state().await.unwrap(), None);
    assert_eq!(fsm.data().await.unwrap(), Profile::default());
    fsm.set(Signup::Name).await.unwrap();
    let name = String::from("Иван");
    fsm.update(|profile| profile.name = name).await.unwrap();
    fsm.set(Signup::Age).await.unwrap();
    fsm.clone()
        .update(|profile| profile.visits += 1)
        .await
        .unwrap();
    assert_eq!(fsm.state().await.unwrap(), Some(Signup::Age));
    assert_eq!(
        fsm.data().await.unwrap(),
        Profile {
            name: "Иван".into(),
            visits: 1
        }
    );
    assert_eq!(
        storage.get_state(fsm.key()).await.unwrap().as_deref(),
        Some("Signup:Age")
    );
    assert_eq!(
        storage.get_data(fsm.key()).await.unwrap(),
        Some(json!({"name":"Иван","visits":1}))
    );
    fsm.clear().await.unwrap();
    assert_eq!(fsm.state().await.unwrap(), None);
    assert_eq!(fsm.data().await.unwrap(), Profile::default());
}

#[tokio::test]
async fn missing_extension_and_identity_are_optional_but_store_failures_remain_errors() {
    let bare = Context::new(bot(), update(1, 100));
    assert!(matches!(
        Fsm::<Signup>::from_context(&bare).await,
        Err(Rejection::MissingExtension {
            extension: "FsmExtension"
        })
    ));
    assert!(
        Option::<Fsm<Signup>>::from_context(&bare)
            .await
            .unwrap()
            .is_none()
    );
    let storage = MemoryStorage::new();
    let configured = context(storage.clone(), Strategy::UserInChat);
    let fsm = Fsm::<Signup, [u8; 4096]>::from_context(&configured);
    assert!(std::mem::size_of_val(&fsm) <= 128);
    let fsm = fsm.await.unwrap();
    assert_eq!(fsm.key().bot_id, UserId(42));
    assert_eq!(fsm.key().chat_id, Some(ChatId(100)));
    let mut inline = Context::new(bot(),serde_json::from_value(json!({"update_id":2,"inline_query":{"id":"query","from":{"id":7,"is_bot":false,"first_name":"actor"},"query":"","offset":""}})).unwrap());
    let _router =
        FsmExtension::new(storage.clone()).register(Router::new(), inline.extensions_mut());
    assert!(
        Option::<Fsm<Signup>>::from_context(&inline)
            .await
            .unwrap()
            .is_none()
    );
    let _router = FsmExtension::new(storage.clone())
        .strategy(Strategy::GlobalUser)
        .register(Router::new(), inline.extensions_mut());
    assert_eq!(
        Fsm::<Signup>::from_context(&inline)
            .await
            .unwrap()
            .key()
            .chat_id,
        None
    );
    storage.close().await.unwrap();
    assert!(matches!(
        fsm.state().await,
        Err(FsmError::Storage {
            source: StorageError::Closed
        })
    ));
}

#[tokio::test]
async fn foreign_states_and_invalid_json_are_reported_without_mutating_the_record() {
    let storage = MemoryStorage::new();
    let context = context(storage.clone(), Strategy::UserInChat);
    let fsm = Fsm::<Signup, Profile>::from_context(&context)
        .await
        .unwrap();
    storage
        .set_state(fsm.key(), Some("Other:State"))
        .await
        .unwrap();
    assert!(
        matches!(fsm.state().await,Err(FsmError::UnknownState { group:"Signup",state }) if state == "Other:State")
    );
    let invalid = json!({"name":"Иван","visits":"invalid"});
    storage
        .set_data(fsm.key(), Some(invalid.clone()))
        .await
        .unwrap();
    assert!(has_json_source(&fsm.data().await.unwrap_err()));
    let calls = AtomicUsize::new(0);
    let error = fsm
        .update(|profile| {
            calls.fetch_add(1, Ordering::SeqCst);
            profile.visits += 1;
        })
        .await
        .unwrap_err();
    assert!(has_json_source(&error));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(storage.get_data(fsm.key()).await.unwrap(), Some(invalid));
    assert_eq!(
        storage.get_state(fsm.key()).await.unwrap().as_deref(),
        Some("Other:State")
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_thousand_shuffled_dispatcher_updates_keep_typed_state_consistent_in_a_hundred_chats() {
    dispatcher::dispatcher_contract(MemoryStorage::new()).await;
}

#[tokio::test]
async fn a_shared_storage_survives_another_dispatcher_and_is_closed_by_its_owner() {
    let storage = Arc::new(MemoryStorage::new());
    let router = Router::new().message(any(), |fsm: Fsm<Signup, Profile>| async move {
        fsm.update(|profile| profile.visits += 1).await?;
        Ok(()) as HandlerResult
    });
    let first = Dispatcher::new(router.clone()).extension(FsmExtension::new(Arc::clone(&storage)));
    first.feed(bot(), update(1, 100)).await.unwrap();
    first.shutdown();
    drop(first);
    let second = Dispatcher::new(router).extension(FsmExtension::new(Arc::clone(&storage)));
    second.feed(bot(), update(2, 100)).await.unwrap();
    let configured = context(storage.as_ref().clone(), Strategy::UserInChat);
    let fsm = Fsm::<Signup, Profile>::from_context(&configured)
        .await
        .unwrap();
    assert_eq!(fsm.data().await.unwrap().visits, 2);
    storage.close().await.unwrap();
    assert!(matches!(
        fsm.data().await,
        Err(FsmError::Storage {
            source: StorageError::Closed
        })
    ));
}

#[tokio::test]
async fn topic_business_and_callback_actor_fields_resolve_to_the_right_key() {
    let storage = MemoryStorage::new();
    let message = json!({"message_id":1,"date":1,"chat":{"id":-100,"type":"supergroup"},"from":{"id":99,"is_bot":false,"first_name":"author"},"message_thread_id":19,"business_connection_id":"connection"});
    let mut context = Context::new(bot(),serde_json::from_value(json!({"update_id":1,"callback_query":{"id":"callback","from":{"id":7,"is_bot":false,"first_name":"actor"},"chat_instance":"instance","message":message}})).unwrap());
    let _router = FsmExtension::new(storage.clone())
        .strategy(Strategy::UserInTopic)
        .destiny("dialog")
        .register(Router::new(), context.extensions_mut());
    let fsm = Fsm::<Signup>::from_context(&context).await.unwrap();
    assert_eq!(fsm.key().bot_id, UserId(42));
    assert_eq!(fsm.key().chat_id, Some(ChatId(-100)));
    assert_eq!(fsm.key().user_id, Some(UserId(7)));
    assert_eq!(fsm.key().message_thread_id, Some(19));
    assert_eq!(
        fsm.key().business_connection_id.as_deref(),
        Some("connection")
    );
    assert_eq!(fsm.key().destiny, "dialog");
    let message = json!({"message_id":1,"date":1,"chat":{"id":-100,"type":"supergroup"},"from":{"id":7,"is_bot":false,"first_name":"actor"},"message_thread_id":19,"business_connection_id":"connection"});
    let mut original = Context::new(
        bot(),
        serde_json::from_value(json!({"update_id":2,"business_message":message})).unwrap(),
    );
    let _router = FsmExtension::new(storage)
        .strategy(Strategy::UserInTopic)
        .destiny("dialog")
        .register(Router::new(), original.extensions_mut());
    assert_eq!(
        Fsm::<Signup>::from_context(&original).await.unwrap().key(),
        fsm.key()
    );
}

#[tokio::test]
async fn business_connection_and_deleted_messages_use_their_explicit_identity() {
    let storage = MemoryStorage::new();
    let mut connected = Context::new(bot(),serde_json::from_value(json!({"update_id":1,"business_connection":{"id":"connection","user":{"id":7,"is_bot":false,"first_name":"owner"},"user_chat_id":100,"date":1,"is_enabled":true}})).unwrap());
    let _router =
        FsmExtension::new(storage.clone()).register(Router::new(), connected.extensions_mut());
    let fsm = Fsm::<Signup>::from_context(&connected).await.unwrap();
    assert_eq!(fsm.key().chat_id, Some(ChatId(100)));
    assert_eq!(fsm.key().user_id, Some(UserId(7)));
    assert_eq!(
        fsm.key().business_connection_id.as_deref(),
        Some("connection")
    );
    let mut deleted = Context::new(bot(),serde_json::from_value(json!({"update_id":2,"deleted_business_messages":{"business_connection_id":"connection","chat":{"id":-100,"type":"supergroup"},"message_ids":[1]}})).unwrap());
    let _router =
        FsmExtension::new(storage.clone()).register(Router::new(), deleted.extensions_mut());
    assert!(
        Option::<Fsm<Signup>>::from_context(&deleted)
            .await
            .unwrap()
            .is_none()
    );
    let _router = FsmExtension::new(storage)
        .strategy(Strategy::Chat)
        .register(Router::new(), deleted.extensions_mut());
    let fsm = Fsm::<Signup>::from_context(&deleted).await.unwrap();
    assert_eq!(fsm.key().chat_id, Some(ChatId(-100)));
    assert_eq!(fsm.key().user_id, None);
    assert_eq!(
        fsm.key().business_connection_id.as_deref(),
        Some("connection")
    );
}

#[tokio::test]
async fn anonymous_and_inaccessible_origins_do_not_invent_users_or_topics() {
    let storage = MemoryStorage::new();
    let mut channel = Context::new(bot(),serde_json::from_value(json!({"update_id":1,"channel_post":{"message_id":1,"date":1,"chat":{"id":-100,"type":"channel"}}})).unwrap());
    let _router =
        FsmExtension::new(storage.clone()).register(Router::new(), channel.extensions_mut());
    assert!(
        Option::<Fsm<Signup>>::from_context(&channel)
            .await
            .unwrap()
            .is_none()
    );
    let _router = FsmExtension::new(storage.clone())
        .strategy(Strategy::Chat)
        .register(Router::new(), channel.extensions_mut());
    let fsm = Fsm::<Signup>::from_context(&channel).await.unwrap();
    assert_eq!(fsm.key().user_id, None);
    let mut callback = Context::new(bot(),serde_json::from_value(json!({"update_id":2,"callback_query":{"id":"callback","from":{"id":7,"is_bot":false,"first_name":"actor"},"chat_instance":"instance","message":{"message_id":1,"date":0,"chat":{"id":-100,"type":"supergroup"}}}})).unwrap());
    let _router = FsmExtension::new(storage)
        .strategy(Strategy::UserInTopic)
        .register(Router::new(), callback.extensions_mut());
    let fsm = Fsm::<Signup>::from_context(&callback).await.unwrap();
    assert_eq!(fsm.key().user_id, Some(UserId(7)));
    assert_eq!(fsm.key().message_thread_id, None);
    assert_eq!(fsm.key().business_connection_id, None);
}

#[tokio::test]
async fn serialization_failure_keeps_data_and_state_and_preserves_the_json_source() {
    #[derive(Debug, Default, Deserialize)]
    struct BadProfile {
        value: u32,
    }

    impl Serialize for BadProfile {
        fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
            Err(serde::ser::Error::custom(format!(
                "cannot serialize {}",
                self.value
            )))
        }
    }

    let storage = MemoryStorage::new();
    let context = context(storage.clone(), Strategy::UserInChat);
    let fsm = Fsm::<Signup, BadProfile>::from_context(&context)
        .await
        .unwrap();
    fsm.set(Signup::Name).await.unwrap();
    let calls = AtomicUsize::new(0);
    let error = fsm
        .update(|data| {
            calls.fetch_add(1, Ordering::SeqCst);
            data.value = 1;
        })
        .await
        .unwrap_err();
    assert!(has_json_source(&error));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(storage.get_data(fsm.key()).await.unwrap(), None);
    assert_eq!(
        storage.get_state(fsm.key()).await.unwrap().as_deref(),
        Some("Signup:Name")
    );
}

#[tokio::test]
async fn cancelling_an_update_drops_the_backend_future_and_owned_callback_without_writing() {
    use std::future::Future;
    use std::task::Poll;

    let storage = paused::PausedStorage::new();
    let configured = context(storage.clone(), Strategy::UserInChat);
    let fsm = Fsm::<Signup, Profile>::from_context(&configured)
        .await
        .unwrap();
    let captured_drops = Arc::new(AtomicUsize::new(0));
    let captured = paused::DropSignal(Arc::clone(&captured_drops));
    let calls = Arc::new(AtomicUsize::new(0));
    let observed = Arc::clone(&calls);
    let mut update = Box::pin(fsm.update(move |profile| {
        let _captured = captured;
        observed.fetch_add(1, Ordering::SeqCst);
        profile.visits += 1;
    }));
    std::future::poll_fn(|context| match update.as_mut().poll(context) {
        Poll::Pending => Poll::Ready(()),
        Poll::Ready(_) => panic!("backend must be waiting"),
    })
    .await;
    drop(update);
    assert_eq!(storage.dropped.load(Ordering::SeqCst), 1);
    assert_eq!(captured_drops.load(Ordering::SeqCst), 1);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(storage.inner.get_data(fsm.key()).await.unwrap(), None);
    let captured = paused::DropSignal(Arc::clone(&captured_drops));
    let mut update = Box::pin(fsm.update(move |profile| {
        let _captured = captured;
        profile.visits += 1;
    }));
    std::future::poll_fn(|context| match update.as_mut().poll(context) {
        Poll::Pending => Poll::Ready(()),
        Poll::Ready(_) => panic!("backend must be waiting"),
    })
    .await;
    storage.resume.notify_one();
    update.await.unwrap();
    assert_eq!(storage.dropped.load(Ordering::SeqCst), 2);
    assert_eq!(captured_drops.load(Ordering::SeqCst), 2);
    assert_eq!(fsm.data().await.unwrap().visits, 1);
}
