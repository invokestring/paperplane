use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use paperplane_client::{AnswerCallbackQuery, Bot};
use paperplane_dispatch::filters::{any, command};
use paperplane_dispatch::{
    Ctx, Data, Dispatcher, Extension, Extensions, HandlerResult, RouteOutcome, Router,
};
use paperplane_fsm::{
    FsmExtension, MemoryStorage, Scene, SceneError, SceneHandlers, SceneRegistry, Scenes,
};
use paperplane_test::{MockResponse, MockTransport};
use paperplane_types::{Message, Update, UpdateKind};
use serde::{Deserialize, Serialize};
use serde_json::json;

type Log = Arc<Mutex<Vec<String>>>;

fn note(log: &Log, line: impl Into<String>) {
    log.lock().unwrap().push(line.into());
}

#[derive(Default, Serialize, Deserialize)]
struct Answers {
    name: String,
}

struct Name;

impl Scene for Name {
    const NAME: &'static str = "name";

    fn handlers() -> SceneHandlers {
        SceneHandlers::new(
            Router::new()
                .message(command("skip"), skip_name)
                .message(any(), save_name),
        )
        .on_enter(|log: Data<Log>| async move {
            note(&log, "enter name");
            Ok(()) as HandlerResult
        })
        .on_exit(|log: Data<Log>| async move {
            note(&log, "exit name");
            Ok(()) as HandlerResult
        })
    }
}

struct Age;

impl Scene for Age {
    const NAME: &'static str = "age";

    fn handlers() -> SceneHandlers {
        SceneHandlers::new(
            Router::new()
                .message(command("back"), go_back)
                .message(any(), save_age)
                .callback_query(any(), |log: Data<Log>| async move {
                    note(&log, "age callback");
                    Ok(()) as HandlerResult
                }),
        )
        .on_enter(|log: Data<Log>, scenes: Scenes| async move {
            let answers: Answers = scenes.data_of::<Answers>(Name::NAME).await?;
            note(&log, format!("enter age after {}", answers.name));
            Ok(()) as HandlerResult
        })
    }
}

async fn save_name(msg: Ctx<Message>, scenes: Scenes, log: Data<Log>) -> HandlerResult {
    let name = msg.text.clone().unwrap_or_default();
    scenes
        .update::<Answers>(|answers| answers.name.clone_from(&name))
        .await?;
    note(&log, format!("name {name}"));
    scenes.goto::<Age>().await?;
    Ok(())
}

async fn skip_name(scenes: Scenes) -> HandlerResult {
    scenes.leave().await?;
    Ok(())
}

async fn save_age(msg: Ctx<Message>, scenes: Scenes, log: Data<Log>) -> HandlerResult {
    note(
        &log,
        format!("age {}", msg.text.clone().unwrap_or_default()),
    );
    scenes.leave().await?;
    Ok(())
}

async fn go_back(scenes: Scenes, log: Data<Log>) -> HandlerResult {
    scenes.back().await?;
    note(
        &log,
        format!("back in {}", scenes.current().await?.unwrap_or_default()),
    );
    Ok(())
}

async fn start(scenes: Scenes) -> HandlerResult {
    scenes.goto::<Name>().await?;
    Ok(())
}

async fn outside(msg: Ctx<Message>, log: Data<Log>, scenes: Scenes) -> HandlerResult {
    let current = scenes.current().await?;
    note(
        &log,
        format!(
            "outside {} in {}",
            msg.text.clone().unwrap_or_default(),
            current.unwrap_or_else(|| "nothing".to_owned())
        ),
    );
    Ok(())
}

fn router() -> Router {
    Router::new()
        .message(command("signup"), start)
        .message(any(), outside)
}

fn registry() -> SceneRegistry {
    SceneRegistry::new().scene::<Name>().scene::<Age>()
}

fn bot(transport: MockTransport) -> Bot {
    Bot::with_transport("42:scenes-secret".parse().unwrap(), transport).build()
}

fn message(update_id: i64, text: &str) -> Update {
    serde_json::from_value(json!({
        "update_id": update_id,
        "message": {
            "message_id": update_id,
            "date": 1,
            "chat": {"id": 7, "type": "private"},
            "from": {"id": 7, "is_bot": false, "first_name": "Анна"},
            "text": text
        }
    }))
    .unwrap()
}

fn callback(update_id: i64) -> Update {
    serde_json::from_value(json!({
        "update_id": update_id,
        "callback_query": {
            "id": "query",
            "from": {"id": 7, "is_bot": false, "first_name": "Анна"},
            "chat_instance": "instance",
            "message": {"message_id": 1, "date": 1, "chat": {"id": 7, "type": "private"}},
            "data": "press"
        }
    }))
    .unwrap()
}

fn dispatcher(log: &Log) -> Dispatcher {
    Dispatcher::new(router())
        .data(Arc::clone(log))
        .extension(FsmExtension::new(MemoryStorage::new()))
        .extension(registry())
}

async fn feed(dispatcher: &Dispatcher, updates: Vec<Update>) -> Vec<RouteOutcome> {
    let mut outcomes = Vec::new();
    for update in updates {
        let callback_id = match &update.kind {
            UpdateKind::CallbackQuery(query) => Some(query.id.clone()),
            _ => None,
        };
        let responses = callback_id
            .as_ref()
            .map(|_| MockResponse::ok::<AnswerCallbackQuery>(&true).unwrap());
        let transport = MockTransport::new(responses);
        outcomes.push(
            dispatcher
                .feed(bot(transport.clone()), update)
                .await
                .unwrap(),
        );
        let journal = transport.journal();
        if let Some(id) = callback_id {
            assert_eq!(
                journal.expect::<AnswerCallbackQuery>().callback_query_id,
                id
            );
        }
        assert_eq!(journal.remaining_requests().unwrap(), 0);
        transport.assert_finished();
    }
    outcomes
}

#[tokio::test]
async fn scene_handlers_take_updates_first_and_scenes_chain_with_enter_and_exit() {
    let log = Log::default();
    let dispatcher = dispatcher(&log);
    feed(
        &dispatcher,
        vec![
            message(1, "hello"),
            message(2, "/signup"),
            message(3, "Анна"),
            message(4, "30"),
            message(5, "again"),
        ],
    )
    .await;
    assert_eq!(
        *log.lock().unwrap(),
        [
            "outside hello in nothing",
            "enter name",
            "name Анна",
            "exit name",
            "enter age after Анна",
            "age 30",
            "outside again in nothing",
        ]
    );
}

#[tokio::test]
async fn back_returns_to_the_previous_scene_with_its_data() {
    let log = Log::default();
    let dispatcher = dispatcher(&log);
    feed(
        &dispatcher,
        vec![
            message(1, "/signup"),
            message(2, "Анна"),
            message(3, "/back"),
            message(4, "Мария"),
        ],
    )
    .await;
    assert_eq!(
        *log.lock().unwrap(),
        [
            "enter name",
            "name Анна",
            "exit name",
            "enter age after Анна",
            "enter name",
            "back in name",
            "name Мария",
            "exit name",
            "enter age after Мария",
        ]
    );
}

#[tokio::test]
async fn back_can_retry_after_the_exit_handler_fails() {
    struct FailsOnce;

    impl Scene for FailsOnce {
        const NAME: &'static str = "fails_once";

        fn handlers() -> SceneHandlers {
            SceneHandlers::new(Router::new()).on_exit(|attempted: Data<AtomicBool>| async move {
                if attempted.swap(true, Ordering::SeqCst) {
                    Ok(())
                } else {
                    Err("exit failed".into())
                }
            })
        }
    }

    let router = Router::new().message(any(), |scenes: Scenes| async move {
        scenes.goto::<Name>().await?;
        scenes.goto::<FailsOnce>().await?;
        assert!(matches!(
            scenes.back().await,
            Err(SceneError::Handler { stage: "exit", .. })
        ));
        assert_eq!(scenes.current().await?.as_deref(), Some(FailsOnce::NAME));
        scenes.back().await?;
        assert_eq!(scenes.current().await?.as_deref(), Some(Name::NAME));
        Ok(()) as HandlerResult
    });
    Dispatcher::new(router)
        .data(Log::default())
        .data(AtomicBool::new(false))
        .extension(FsmExtension::new(MemoryStorage::new()))
        .extension(SceneRegistry::new().scene::<Name>().scene::<FailsOnce>())
        .feed(bot(MockTransport::new([])), message(1, "start"))
        .await
        .unwrap();
}

#[tokio::test]
async fn updates_a_scene_does_not_handle_reach_the_main_router() {
    let log = Log::default();
    let dispatcher = dispatcher(&log);
    let outcomes = feed(&dispatcher, vec![message(1, "/signup"), callback(2)]).await;
    assert_eq!(outcomes, [RouteOutcome::Handled, RouteOutcome::Unhandled]);
    feed(&dispatcher, vec![message(3, "Анна"), callback(4)]).await;
    assert_eq!(
        *log.lock().unwrap(),
        [
            "enter name",
            "name Анна",
            "exit name",
            "enter age after Анна",
            "age callback",
        ]
    );
}

#[tokio::test]
async fn leaving_clears_the_history_so_back_outside_a_scene_does_nothing() {
    let log = Log::default();
    let dispatcher = dispatcher(&log);
    feed(
        &dispatcher,
        vec![message(1, "/signup"), message(2, "/skip")],
    )
    .await;
    assert_eq!(*log.lock().unwrap(), ["enter name", "exit name"]);
    let probe = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&probe);
    let router = Router::new().message(any(), move |scenes: Scenes| {
        let seen = Arc::clone(&seen);
        async move {
            scenes.back().await?;
            let current = scenes.current().await?;
            seen.lock().unwrap().push(current);
            Ok(()) as HandlerResult
        }
    });
    let plain = Dispatcher::new(router)
        .data(Arc::clone(&log))
        .extension(FsmExtension::new(MemoryStorage::new()))
        .extension(registry());
    plain
        .feed(bot(MockTransport::new([])), message(3, "x"))
        .await
        .unwrap();
    assert_eq!(*probe.lock().unwrap(), [None]);
}

#[tokio::test]
async fn going_to_an_unregistered_scene_is_an_error() {
    struct Unknown;
    impl Scene for Unknown {
        const NAME: &'static str = "unknown";
        fn handlers() -> SceneHandlers {
            SceneHandlers::new(Router::new())
        }
    }
    let errors = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&errors);
    let router = Router::new().message(any(), move |scenes: Scenes| {
        let seen = Arc::clone(&seen);
        async move {
            let failed = scenes.goto::<Unknown>().await.unwrap_err();
            seen.lock().unwrap().push(matches!(
                failed,
                SceneError::Unregistered { scene } if scene == "unknown"
            ));
            Ok(()) as HandlerResult
        }
    });
    let log = Log::default();
    Dispatcher::new(router)
        .data(Arc::clone(&log))
        .extension(FsmExtension::new(MemoryStorage::new()))
        .extension(registry())
        .feed(bot(MockTransport::new([])), message(1, "x"))
        .await
        .unwrap();
    assert_eq!(*errors.lock().unwrap(), [true]);
}

#[test]
fn update_kinds_used_only_inside_scenes_are_requested_from_telegram() {
    let root = Router::new().message(any(), outside);
    assert_eq!(root.allowed_updates(), ["message"]);
    let extended = registry().register(root, &mut Extensions::default());
    assert_eq!(extended.allowed_updates(), ["callback_query", "message"]);
}
