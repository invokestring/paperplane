use std::collections::BTreeSet;
use std::sync::Arc;

use paperplane::prelude::*;
use tokio::sync::RwLock;

const ADMINS: [UserId; 1] = [UserId(42)];

#[derive(Debug, Clone, Default)]
struct Database {
    blocked: Arc<RwLock<BTreeSet<UserId>>>,
}

impl Database {
    async fn mark_blocked(&self, user: UserId) {
        self.blocked.write().await.insert(user);
    }

    async fn mark_active(&self, user: UserId) {
        self.blocked.write().await.remove(&user);
    }

    async fn is_blocked(&self, user: UserId) -> bool {
        self.blocked.read().await.contains(&user)
    }

    async fn blocked_count(&self) -> usize {
        self.blocked.read().await.len()
    }
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    tracing_subscriber::fmt().try_init()?;
    let token = token_from_env(std::env::var("BOT_TOKEN"))?;
    let bot = configure(Bot::builder(token));
    dispatcher(Database::default()).run_polling(bot).await?;
    Ok(())
}

fn token_from_env(value: Result<String, std::env::VarError>) -> paperplane::Result<Token> {
    let value = match value {
        Ok(value) => value,
        Err(std::env::VarError::NotPresent) => return Err(std::env::VarError::NotPresent.into()),
        Err(std::env::VarError::NotUnicode(_)) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "BOT_TOKEN is not valid Unicode",
            )
            .into());
        }
    };
    Ok(value.parse()?)
}

fn configure(builder: BotBuilder) -> Bot {
    builder
        .defaults(Defaults::new().link_preview(LinkPreview::disabled()))
        .retry(Retry::default().max_attempts(5))
        .build()
}

fn dispatcher(database: Database) -> Dispatcher {
    let router = Router::new()
        .layer(from_fn(measure))
        .include(admin::router().filter(from_users(ADMINS)))
        .include(shop::router())
        .error(api_error(ApiErrorKind::BotBlocked), forget_user)
        .error(any(), report);
    Dispatcher::new(router)
        .data(database)
        .concurrency(Concurrency::per_chat(1_000))
}

async fn measure(ctx: Context, next: Next) -> HandlerResult {
    let started = std::time::Instant::now();
    let outcome = next.run(ctx).await;
    tracing::info!(elapsed = ?started.elapsed(), "update handled");
    outcome
}

async fn forget_user(error: ErrorEvent, database: Data<Database>) -> HandlerResult {
    if let Some(user) = error.user() {
        database.mark_blocked(user.id).await;
    }
    Ok(())
}

async fn report(error: ErrorEvent) -> HandlerResult {
    tracing::error!(error = %error, update = ?error.update_id(), "handler failed");
    Ok(())
}

mod admin {
    use super::{Ctx, Data, Database, HandlerResult, Message, Router, command};

    pub(super) fn router() -> Router {
        Router::new().message(command("stats"), stats)
    }

    async fn stats(msg: Ctx<Message>, database: Data<Database>) -> HandlerResult {
        msg.answer(format!(
            "Заблокировали бота: {}",
            database.blocked_count().await
        ))
        .await?;
        Ok(())
    }
}

mod shop {
    use super::{Ctx, Data, Database, HandlerResult, Message, Router, User, command};

    pub(super) fn router() -> Router {
        Router::new().message(command("start"), start)
    }

    async fn start(msg: Ctx<Message>, user: User, database: Data<Database>) -> HandlerResult {
        let text = if database.is_blocked(user.id).await {
            "С возвращением!".to_owned()
        } else {
            format!("Привет, {}!", user.first_name)
        };
        msg.answer(text).await?;
        database.mark_active(user.id).await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use paperplane::client::SendMessage;
    use paperplane_test::{MockResponse, MockTransport, fake};
    use serde_json::json;

    fn incoming(user: i64, text: &str) -> Update {
        fake::message()
            .from(fake::user().id(UserId(user)))
            .text(text)
            .update(1)
    }

    #[test]
    fn token_configuration_errors_do_not_expose_the_value() {
        let secret = "42:settings-secret";
        let error = token_from_env(Err(std::env::VarError::NotUnicode(secret.into()))).unwrap_err();
        assert!(!format!("{error:?}").contains(secret));
        assert!(!error.to_string().contains(secret));
        assert!(error.to_string().contains("BOT_TOKEN"));
        let missing = token_from_env(Err(std::env::VarError::NotPresent)).unwrap_err();
        assert!(missing.is::<std::env::VarError>());
        let error = token_from_env(Ok("invalid-secret-value".into())).unwrap_err();
        assert!(!format!("{error:?}").contains("invalid-secret-value"));
    }

    #[tokio::test]
    async fn blocked_send_marks_only_the_originating_user_and_handles_the_error() {
        let database = Database::default();
        let transport = MockTransport::new([MockResponse::json::<SendMessage>(403, &json!({"ok":false,"error_code":403,"description":"Forbidden: bot was blocked by the user"})).unwrap()]);
        let bot = configure(Bot::with_transport(
            "42:settings-secret".parse().unwrap(),
            transport.clone(),
        ));
        assert_eq!(
            dispatcher(database.clone())
                .feed(bot, incoming(7, "/start"))
                .await
                .unwrap(),
            RouteOutcome::Handled
        );
        assert!(database.is_blocked(UserId(7)).await);
        assert!(!database.is_blocked(UserId(8)).await);
        let request = serde_json::to_value(transport.journal().expect::<SendMessage>()).unwrap();
        assert_eq!(request["link_preview_options"]["is_disabled"], true);
        transport.assert_finished();
    }

    #[tokio::test]
    async fn other_api_errors_reach_the_generic_error_observer() {
        let database = Database::default();
        let transport = MockTransport::new([MockResponse::json::<SendMessage>(
            400,
            &json!({"ok":false,"error_code":400,"description":"Bad Request: invalid message"}),
        )
        .unwrap()]);
        let bot = configure(Bot::with_transport(
            "42:settings-secret".parse().unwrap(),
            transport.clone(),
        ));
        assert_eq!(
            dispatcher(database.clone())
                .feed(bot, incoming(7, "/start"))
                .await
                .unwrap(),
            RouteOutcome::Handled
        );
        assert!(!database.is_blocked(UserId(7)).await);
        transport.assert_finished();
    }

    #[tokio::test]
    async fn administrator_route_reads_shared_state() {
        let database = Database::default();
        database.mark_blocked(UserId(7)).await;
        let response = fake::message().build();
        let transport = MockTransport::new([MockResponse::ok::<SendMessage>(&response).unwrap()]);
        let bot = configure(Bot::with_transport(
            "42:settings-secret".parse().unwrap(),
            transport.clone(),
        ));
        assert_eq!(
            dispatcher(database)
                .feed(bot, incoming(ADMINS[0].0, "/stats"))
                .await
                .unwrap(),
            RouteOutcome::Handled
        );
        let request = transport.journal().expect::<SendMessage>();
        assert_eq!(request.text, "Заблокировали бота: 1");
        transport.assert_finished();
    }

    #[tokio::test]
    async fn a_successful_return_clears_the_previously_blocked_state() {
        let database = Database::default();
        database.mark_blocked(UserId(7)).await;
        let transport = MockTransport::new([MockResponse::ok::<SendMessage>(
            &fake::message().build(),
        )
        .unwrap()]);
        let bot = configure(Bot::with_transport(
            "42:settings-secret".parse().unwrap(),
            transport.clone(),
        ));
        assert_eq!(
            dispatcher(database.clone())
                .feed(bot, incoming(7, "/start"))
                .await
                .unwrap(),
            RouteOutcome::Handled
        );
        assert_eq!(
            transport.journal().expect::<SendMessage>().text,
            "С возвращением!"
        );
        assert!(!database.is_blocked(UserId(7)).await);
        transport.assert_finished();
    }

    #[tokio::test]
    async fn ordinary_users_cannot_invoke_the_administrator_route() {
        let transport = MockTransport::new([]);
        let bot = configure(Bot::with_transport(
            "42:settings-secret".parse().unwrap(),
            transport.clone(),
        ));
        assert_eq!(
            dispatcher(Database::default())
                .feed(bot, incoming(7, "/stats"))
                .await
                .unwrap(),
            RouteOutcome::Unhandled
        );
        assert_eq!(transport.journal().snapshot().unwrap(), []);
    }
}

#[cfg(test)]
mod dialogs {
    use super::*;
    use paperplane::client::SendMessage;
    use paperplane_test::prelude::*;

    #[tokio::test]
    async fn a_user_who_blocked_the_bot_is_counted_and_welcomed_back() {
        let bot = TestBot::from_dispatcher(dispatcher(Database::default()));
        let mut chat = bot.private_chat(fake::user().id(UserId(7)).first_name("Анна"));
        let mut admin = bot.private_chat(fake::user().id(ADMINS[0]).first_name("Админ"));

        chat.send("/start").await;
        chat.expect_message().text("Привет, Анна!");
        assert_eq!(chat.send("/stats").await, RouteOutcome::Unhandled);

        let blocked =
            MockResponse::error::<SendMessage>(403, "Forbidden: bot was blocked by the user");
        bot.telegram().script(blocked.unwrap()).unwrap();
        chat.send("/start").await;

        admin.send("/stats").await;
        admin.expect_message().text("Заблокировали бота: 1");

        chat.send("/start").await;
        chat.expect_message().text("С возвращением!");
        admin.send("/stats").await;
        admin.expect_message().text("Заблокировали бота: 0");
    }
}
