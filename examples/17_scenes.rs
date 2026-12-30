use paperplane::prelude::*;

#[derive(Default, Serialize, Deserialize)]
struct Answers {
    name: String,
}

struct AskName;

impl Scene for AskName {
    const NAME: &'static str = "ask_name";

    fn handlers() -> SceneHandlers {
        SceneHandlers::new(Router::new().message(text(), save_name)).on_enter(ask_name)
    }
}

struct AskAge;

impl Scene for AskAge {
    const NAME: &'static str = "ask_age";

    fn handlers() -> SceneHandlers {
        let router = Router::new()
            .message(command("back"), back)
            .message(text(), save_age);
        SceneHandlers::new(router).on_enter(ask_age)
    }
}

async fn start(scenes: Scenes) -> HandlerResult {
    scenes.goto::<AskName>().await?;
    Ok(())
}

async fn ask_name(msg: Ctx<Message>) -> HandlerResult {
    msg.answer("Как тебя зовут?").await?;
    Ok(())
}

async fn save_name(Text(name): Text, scenes: Scenes) -> HandlerResult {
    scenes
        .update::<Answers>(|answers| answers.name = name)
        .await?;
    scenes.goto::<AskAge>().await?;
    Ok(())
}

async fn ask_age(msg: Ctx<Message>) -> HandlerResult {
    msg.answer("Сколько тебе лет? /back — исправить имя")
        .await?;
    Ok(())
}

async fn back(scenes: Scenes) -> HandlerResult {
    scenes.back().await?;
    Ok(())
}

async fn save_age(msg: Ctx<Message>, Text(age): Text, scenes: Scenes) -> HandlerResult {
    let Ok(age) = age.parse::<u8>() else {
        msg.reply("Нужно число от 0 до 255").await?;
        return Ok(());
    };
    let answers = scenes.data_of::<Answers>(AskName::NAME).await?;
    scenes.leave().await?;
    msg.answer(format!("Готово, {}! Возраст: {age}", answers.name))
        .await?;
    Ok(())
}

fn dispatcher() -> Dispatcher {
    Dispatcher::new(Router::new().message(command("survey"), start))
        .extension(FsmExtension::new(MemoryStorage::new()))
        .extension(SceneRegistry::new().scene::<AskName>().scene::<AskAge>())
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    dispatcher().run_polling(Bot::from_env()?).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use paperplane_test::prelude::*;

    use super::*;

    #[tokio::test]
    async fn the_survey_moves_between_scenes_and_can_step_back() {
        let bot = TestBot::from_dispatcher(dispatcher());
        let mut chat = bot.private_chat(fake::user());

        chat.send("/survey").await;
        chat.expect_message().text("Как тебя зовут?");

        chat.send("Иван").await;
        chat.expect_message().text_contains("Сколько тебе лет?");

        chat.send("/back").await;
        chat.expect_message().text("Как тебя зовут?");

        chat.send("Пётр").await;
        chat.expect_message().text_contains("Сколько тебе лет?");

        chat.send("много").await;
        chat.expect_message()
            .text("Нужно число от 0 до 255")
            .replies_to_last();

        chat.send("30").await;
        chat.expect_message().text("Готово, Пётр! Возраст: 30");
        chat.expect_no_more_requests();

        assert_eq!(chat.send("привет").await, RouteOutcome::Unhandled);
    }
}
