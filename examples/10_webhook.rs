use paperplane::prelude::*;

const WEBHOOK_URL: &str = "https://bot.example.com/telegram";

fn router() -> Router {
    Router::new().message(text(), echo)
}

async fn echo(msg: Ctx<Message>, Text(text): Text) -> HandlerResult {
    msg.answer(text).await?;
    Ok(())
}

async fn app(
    dispatcher: &Dispatcher,
    bot: Bot,
    secret: String,
) -> paperplane::Result<axum::Router> {
    let webhook = dispatcher
        .webhook(bot, WEBHOOK_URL)
        .secret_token(secret)
        .drop_pending_updates(true)
        .register()
        .await?;
    Ok(axum::Router::new()
        .route("/health", axum::routing::get(|| async { "ok" }))
        .nest("/telegram", webhook.into_router()))
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    let bot = Bot::from_env()?;
    let dispatcher = Dispatcher::new(router());
    let app = app(&dispatcher, bot, std::env::var("WEBHOOK_SECRET")?).await?;

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(dispatcher.shutdown_on_signal())
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use paperplane::client::{SendMessage, SetWebhook};
    use paperplane_test::prelude::*;
    use tower::ServiceExt;

    use super::*;

    const SECRET_HEADER: &str = "X-Telegram-Bot-Api-Secret-Token";

    fn update(text: &str, secret: &str) -> Request<Body> {
        let update = fake::message()
            .chat(fake::chat().id(ChatId(7)))
            .text(text)
            .update(1);
        Request::post("/telegram")
            .header(SECRET_HEADER, secret)
            .body(Body::from(serde_json::to_vec(&update).unwrap()))
            .unwrap()
    }

    #[tokio::test]
    async fn telegram_posts_updates_to_the_route_inside_the_application() {
        let telegram = FakeTelegram::new();
        let bot = Bot::with_transport(telegram.token(), telegram.clone()).build();
        let dispatcher = Dispatcher::new(router());
        let app = app(&dispatcher, bot, "s3cret".to_owned()).await.unwrap();

        let health = Request::get("/health").body(Body::empty()).unwrap();
        let health = app.clone().oneshot(health).await.unwrap();
        assert_eq!(health.status(), StatusCode::OK);

        let forged = app.clone().oneshot(update("чужой", "guess")).await.unwrap();
        assert_eq!(forged.status(), StatusCode::UNAUTHORIZED);

        let delivered = app.oneshot(update("привет", "s3cret")).await.unwrap();
        assert_eq!(delivered.status(), StatusCode::OK);

        let journal = telegram.journal();
        let registration = journal.expect::<SetWebhook>();
        assert_eq!(registration.url, WEBHOOK_URL);
        assert_eq!(registration.drop_pending_updates, Some(true));
        assert_eq!(journal.expect::<SendMessage>().text, "привет");
        assert_eq!(journal.remaining_requests().unwrap(), 0);
    }
}
