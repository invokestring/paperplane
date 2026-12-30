#![cfg(all(feature = "fsm", feature = "macros"))]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use paperplane::prelude::*;
use paperplane_test::MockTransport;
use serde_json::json;
use tokio::task::JoinSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, States)]
enum Signup {
    Name,
    Age,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, States)]
enum Other {
    Ready,
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
struct Profile {
    name: String,
    age: u8,
}

fn bot() -> Bot {
    Bot::with_transport("42:states-secret".parse().unwrap(), MockTransport::new([])).build()
}

fn update(id: i64, chat: i64, text: &str) -> Update {
    serde_json::from_value(json!({"update_id":id,"message":{"message_id":id,"date":1,"chat":{"id":chat,"type":"supergroup"},"from":{"id":7,"is_bot":false,"first_name":"actor"},"text":text}})).unwrap()
}

fn context(storage: MemoryStorage) -> Context {
    let mut context = Context::new(bot(), update(1, -100, "text"));
    let _router = FsmExtension::new(storage).register(Router::new(), context.extensions_mut());
    context
}

#[test]
fn derived_state_names_match_the_architecture_and_reject_foreign_and_future_variants() {
    assert_eq!(Signup::group_name(), "Signup");
    assert_eq!(Signup::Name.state_name(), "Signup:Name");
    assert_eq!(Signup::Age.state_name(), "Signup:Age");
    assert_eq!(Signup::from_state_name("Signup:Age"), Some(Signup::Age));
    assert_eq!(Signup::from_state_name("Other:Ready"), None);
    assert_eq!(Signup::from_state_name("Signup:Future"), None);
}

#[tokio::test]
async fn state_filters_distinguish_unset_known_other_and_unknown_raw_states() {
    let storage = MemoryStorage::new();
    let context = context(storage.clone());
    let fsm = Fsm::<Signup>::from_context(&context).await.unwrap();
    for (raw, exact, group, empty, other) in [
        (None, false, false, true, false),
        (Some("Signup:Name"), true, true, false, false),
        (Some("Signup:Age"), false, true, false, false),
        (Some("Other:Ready"), false, false, false, true),
        (Some("Signup:Future"), false, false, false, false),
        (Some(""), false, false, false, false),
    ] {
        storage.set_state(fsm.key(), raw).await.unwrap();
        assert_eq!(
            matches!(
                state(Signup::Name)
                    .check(context.update(), &context)
                    .await
                    .unwrap(),
                FilterOutcome::Matched(_)
            ),
            exact
        );
        assert_eq!(
            matches!(
                state_in::<Signup>()
                    .check(context.update(), &context)
                    .await
                    .unwrap(),
                FilterOutcome::Matched(_)
            ),
            group
        );
        assert_eq!(
            matches!(
                no_state().check(context.update(), &context).await.unwrap(),
                FilterOutcome::Matched(_)
            ),
            empty
        );
        assert_eq!(
            matches!(
                state_in::<Other>()
                    .check(context.update(), &context)
                    .await
                    .unwrap(),
                FilterOutcome::Matched(_)
            ),
            other
        );
    }
}

#[tokio::test]
async fn state_routes_follow_signup_order_and_skip_reaches_the_group_fallback() {
    let storage = MemoryStorage::new();
    let profiles = Arc::new(Mutex::new(Vec::new()));
    let saved = Arc::clone(&profiles);
    let fallback = Arc::new(AtomicUsize::new(0));
    let observed = Arc::clone(&fallback);
    let router = Router::new()
        .message(
            command("start") & no_state(),
            |fsm: Fsm<Signup, Profile>| async move {
                fsm.set(Signup::Name).await?;
                Ok(()) as HandlerResult
            },
        )
        .message(
            state(Signup::Name) & text(),
            |Text(name): Text, fsm: Fsm<Signup, Profile>| async move {
                fsm.update(|data| data.name = name).await?;
                fsm.set(Signup::Age).await?;
                Ok(()) as HandlerResult
            },
        )
        .message(
            state(Signup::Age) & text(),
            move |Text(age): Text, fsm: Fsm<Signup, Profile>| {
                let saved = Arc::clone(&saved);
                async move {
                    let Ok(age) = age.parse::<u8>() else {
                        return Err(Skip.into());
                    };
                    fsm.update(|data| data.age = age).await?;
                    let profile = fsm.data().await?;
                    saved.lock().unwrap().push(profile);
                    fsm.clear().await?;
                    Ok(()) as HandlerResult
                }
            },
        )
        .message(state_in::<Signup>(), move || {
            let observed = Arc::clone(&observed);
            async move {
                observed.fetch_add(1, Ordering::SeqCst);
                Ok(()) as HandlerResult
            }
        });
    let dispatcher = Dispatcher::new(router).extension(FsmExtension::new(storage.clone()));
    for (id, text) in [(1, "/start"), (2, "Иван"), (3, "many"), (4, "23")] {
        assert_eq!(
            dispatcher
                .feed(bot(), update(id, -100, text))
                .await
                .unwrap(),
            RouteOutcome::Handled
        );
    }
    assert_eq!(fallback.load(Ordering::SeqCst), 1);
    assert_eq!(
        *profiles.lock().unwrap(),
        [Profile {
            name: "Иван".into(),
            age: 23
        }]
    );
    assert_eq!(
        dispatcher
            .feed(bot(), update(5, -100, "idle"))
            .await
            .unwrap(),
        RouteOutcome::Unhandled
    );
    let configured = context(storage);
    assert_eq!(
        Fsm::<Signup>::from_context(&configured)
            .await
            .unwrap()
            .state()
            .await
            .unwrap(),
        None
    );
}

#[tokio::test]
async fn missing_extension_and_backend_errors_are_preserved_and_missing_identity_rejects() {
    let calls = Arc::new(AtomicUsize::new(0));
    let observed = Arc::clone(&calls);
    let router = Router::new().message(no_state(), move || {
        let observed = Arc::clone(&observed);
        async move {
            observed.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        }
    });
    let error = Dispatcher::new(router.clone())
        .feed(bot(), update(1, -100, "text"))
        .await
        .unwrap_err();
    let DispatcherError::Handler { source, .. } = error else {
        panic!("expected missing extension error")
    };
    assert!(matches!(
        source.downcast_ref::<Rejection>(),
        Some(Rejection::MissingExtension {
            extension: "FsmExtension"
        })
    ));
    let storage = MemoryStorage::new();
    storage.close().await.unwrap();
    let error = Dispatcher::new(router)
        .extension(FsmExtension::new(storage))
        .feed(bot(), update(2, -100, "text"))
        .await
        .unwrap_err();
    let DispatcherError::Handler { source, .. } = error else {
        panic!("expected storage error")
    };
    assert!(matches!(
        source.downcast_ref::<StorageError>(),
        Some(StorageError::Closed)
    ));
    let observed = Arc::clone(&calls);
    let router = Router::new().channel_post(no_state(), move || {
        let observed = Arc::clone(&observed);
        async move {
            observed.fetch_add(1, Ordering::SeqCst);
            Ok(()) as HandlerResult
        }
    });
    let anonymous=serde_json::from_value(json!({"update_id":3,"channel_post":{"message_id":1,"date":1,"chat":{"id":-100,"type":"channel"}}})).unwrap();
    assert_eq!(
        Dispatcher::new(router)
            .extension(FsmExtension::default())
            .feed(bot(), anonymous)
            .await
            .unwrap(),
        RouteOutcome::Unhandled
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn global_user_state_filters_serialize_a_thousand_updates_across_a_hundred_chats_with_the_user_key()
 {
    #[derive(Default, Serialize, Deserialize)]
    struct Counter {
        visits: u32,
    }

    let storage = MemoryStorage::new();
    let router = Router::new().message(
        no_state() | state_in::<Signup>(),
        |fsm: Fsm<Signup, Counter>| async move {
            let count = fsm.data().await?.visits;
            let expected = if count == 0 {
                None
            } else if count % 2 == 0 {
                Some(Signup::Name)
            } else {
                Some(Signup::Age)
            };
            assert_eq!(fsm.state().await?, expected);
            tokio::task::yield_now().await;
            fsm.update(|data| data.visits += 1).await?;
            fsm.set(if count % 2 == 0 {
                Signup::Age
            } else {
                Signup::Name
            })
            .await?;
            Ok(()) as HandlerResult
        },
    );
    let dispatcher = Arc::new(
        Dispatcher::new(router)
            .extension(FsmExtension::new(storage.clone()).strategy(Strategy::GlobalUser))
            .concurrency(Concurrency::keyed(1000, |ctx| {
                ctx.sender().map(|user| user.id.0)
            })),
    );
    let mut tasks = JoinSet::new();
    for index in 0..1000 {
        let dispatcher = Arc::clone(&dispatcher);
        let ordinal = (index * 37) % 1000;
        tasks.spawn(async move {
            assert_eq!(
                dispatcher
                    .feed(bot(), update(ordinal + 1, -100 - ordinal % 100, "advance"))
                    .await
                    .unwrap(),
                RouteOutcome::Handled
            );
        });
    }
    while let Some(result) = tasks.join_next().await {
        result.unwrap();
    }
    let mut context = Context::new(bot(), update(1001, -100, "inspect"));
    let _router = FsmExtension::new(storage)
        .strategy(Strategy::GlobalUser)
        .register(Router::new(), context.extensions_mut());
    let fsm = Fsm::<Signup, Counter>::from_context(&context)
        .await
        .unwrap();
    assert_eq!(fsm.data().await.unwrap().visits, 1000);
    assert_eq!(fsm.state().await.unwrap(), Some(Signup::Name));
}
