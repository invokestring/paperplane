use std::sync::{Arc, Mutex};

use paperplane_client::Bot;
use paperplane_dispatch::filters::{any, command};
use paperplane_dispatch::{Ctx, Data, Dispatcher, HandlerResult, Router};
use paperplane_fsm::{
    FsmExtension, MemoryStorage, Scene, SceneHandlers, SceneRegistry, Scenes, Wizard, WizardSteps,
};
use paperplane_test::MockTransport;
use paperplane_types::{Message, Update};
use serde::{Deserialize, Serialize};
use serde_json::json;

type Log = Arc<Mutex<Vec<String>>>;

fn note(log: &Log, line: impl Into<String>) {
    log.lock().unwrap().push(line.into());
}

#[derive(Default, Serialize, Deserialize)]
struct Profile {
    name: String,
    age: u8,
}

struct Signup;

impl Scene for Signup {
    const NAME: &'static str = "signup";

    fn handlers() -> SceneHandlers {
        Wizard::new()
            .step(
                |log: Data<Log>| async move {
                    note(&log, "ask name");
                    Ok(()) as HandlerResult
                },
                save_name,
            )
            .step(
                |log: Data<Log>| async move {
                    note(&log, "ask age");
                    Ok(()) as HandlerResult
                },
                save_age,
            )
            .into_handlers()
            .on_exit(|log: Data<Log>| async move {
                note(&log, "exit signup");
                Ok(()) as HandlerResult
            })
    }
}

fn text(message: &Message) -> String {
    message.text.clone().unwrap_or_default()
}

async fn save_name(
    msg: Ctx<Message>,
    steps: WizardSteps,
    scenes: Scenes,
    log: Data<Log>,
) -> HandlerResult {
    let name = text(&msg);
    note(&log, format!("name {name} at step {}", steps.step()));
    scenes
        .update::<Profile>(|profile| profile.name = name)
        .await?;
    steps.next().await?;
    Ok(())
}

async fn save_age(
    msg: Ctx<Message>,
    steps: WizardSteps,
    scenes: Scenes,
    log: Data<Log>,
) -> HandlerResult {
    match text(&msg).as_str() {
        "/back" => {
            steps.back().await?;
        }
        answer => {
            let Ok(age) = answer.parse::<u8>() else {
                note(&log, "not a number");
                steps.repeat().await?;
                return Ok(());
            };
            scenes
                .update::<Profile>(|profile| profile.age = age)
                .await?;
            let profile = scenes.data::<Profile>().await?;
            note(&log, format!("done {} {}", profile.name, profile.age));
            steps.next().await?;
        }
    }
    Ok(())
}

async fn outside(msg: Ctx<Message>, scenes: Scenes, log: Data<Log>) -> HandlerResult {
    let current = scenes
        .current()
        .await?
        .unwrap_or_else(|| "nothing".to_owned());
    note(&log, format!("outside {} in {current}", text(&msg)));
    Ok(())
}

fn bot() -> Bot {
    Bot::with_transport("42:wizard-secret".parse().unwrap(), MockTransport::new([])).build()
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

async fn run(texts: &[&str]) -> Vec<String> {
    let log = Log::default();
    let router = Router::new()
        .message(command("signup"), |scenes: Scenes| async move {
            scenes.goto::<Signup>().await?;
            Ok(()) as HandlerResult
        })
        .message(any(), outside);
    let dispatcher = Dispatcher::new(router)
        .data(Arc::clone(&log))
        .extension(FsmExtension::new(MemoryStorage::new()))
        .extension(SceneRegistry::new().scene::<Signup>());
    for (index, text) in texts.iter().enumerate() {
        let update_id = i64::try_from(index).unwrap() + 1;
        dispatcher
            .feed(bot(), message(update_id, text))
            .await
            .unwrap();
    }
    log.lock().unwrap().clone()
}

#[tokio::test]
async fn the_wizard_asks_each_step_in_turn_and_leaves_after_the_last() {
    assert_eq!(
        run(&["/signup", "Анна", "30", "hello"]).await,
        [
            "ask name",
            "name Анна at step 0",
            "ask age",
            "done Анна 30",
            "exit signup",
            "outside hello in nothing",
        ]
    );
}

#[tokio::test]
async fn a_step_can_be_repeated_or_stepped_back() {
    assert_eq!(
        run(&["/signup", "Анна", "много", "/back", "Мария", "25"]).await,
        [
            "ask name",
            "name Анна at step 0",
            "ask age",
            "not a number",
            "ask age",
            "ask name",
            "name Мария at step 0",
            "ask age",
            "done Мария 25",
            "exit signup",
        ]
    );
}

#[tokio::test]
async fn stepping_back_from_the_first_step_leaves_the_wizard() {
    struct Single;
    impl Scene for Single {
        const NAME: &'static str = "single";
        fn handlers() -> SceneHandlers {
            Wizard::new()
                .step(
                    |log: Data<Log>| async move {
                        note(&log, "ask");
                        Ok(()) as HandlerResult
                    },
                    |steps: WizardSteps| async move {
                        steps.back().await?;
                        Ok(()) as HandlerResult
                    },
                )
                .into_handlers()
        }
    }
    let log = Log::default();
    let router = Router::new()
        .message(command("go"), |scenes: Scenes| async move {
            scenes.goto::<Single>().await?;
            Ok(()) as HandlerResult
        })
        .message(any(), outside);
    let dispatcher = Dispatcher::new(router)
        .data(Arc::clone(&log))
        .extension(FsmExtension::new(MemoryStorage::new()))
        .extension(SceneRegistry::new().scene::<Single>());
    for (update_id, text) in [(1, "/go"), (2, "anything"), (3, "after")] {
        dispatcher
            .feed(bot(), message(update_id, text))
            .await
            .unwrap();
    }
    assert_eq!(*log.lock().unwrap(), ["ask", "outside after in nothing"]);
}

#[tokio::test]
async fn wizard_steps_are_only_available_inside_a_wizard_step() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let probe = Arc::clone(&seen);
    let router = Router::new().message(any(), move |steps: Option<WizardSteps>| {
        let probe = Arc::clone(&probe);
        async move {
            probe.lock().unwrap().push(steps.is_none());
            Ok(()) as HandlerResult
        }
    });
    Dispatcher::new(router)
        .extension(FsmExtension::new(MemoryStorage::new()))
        .extension(SceneRegistry::new())
        .feed(bot(), message(1, "x"))
        .await
        .unwrap();
    assert_eq!(*seen.lock().unwrap(), [true]);
}
