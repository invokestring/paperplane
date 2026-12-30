use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use paperplane::prelude::*;

const AUTHORIZATION_SCHEME: &str = "tma ";
const SESSION_LIFETIME: Duration = Duration::from_secs(3600);

#[derive(Clone)]
struct Backend {
    bot: Bot,
    token: Token,
    session_lifetime: Duration,
}

fn app(backend: Backend) -> axum::Router {
    axum::Router::new()
        .route("/orders", axum::routing::post(create_order))
        .with_state(backend)
}

fn now() -> paperplane::Result<UnixTime> {
    let elapsed = SystemTime::now().duration_since(UNIX_EPOCH)?;
    Ok(UnixTime(i64::try_from(elapsed.as_secs())?))
}

fn customer(backend: &Backend, headers: &HeaderMap) -> paperplane::Result<web_app::WebAppUser> {
    let init_data = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix(AUTHORIZATION_SCHEME))
        .ok_or("the request carries no Mini App init data")?;
    let data = web_app::validate(init_data, &backend.token)?;
    if data.is_expired(now()?, backend.session_lifetime) {
        return Err("the Mini App init data is too old".into());
    }
    data.user
        .ok_or_else(|| "the Mini App init data names no user".into())
}

async fn create_order(
    State(backend): State<Backend>,
    headers: HeaderMap,
    item: String,
) -> StatusCode {
    let customer = match customer(&backend, &headers) {
        Ok(customer) => customer,
        Err(error) => {
            tracing::warn!(%error, "order rejected");
            return StatusCode::UNAUTHORIZED;
        }
    };
    let confirmation = text!["Заказ принят: ", bold(item)];
    match backend
        .bot
        .send_message(ChatId(customer.id.0), confirmation)
        .await
    {
        Ok(_) => StatusCode::CREATED,
        Err(error) => {
            tracing::error!(%error, "order confirmation failed");
            StatusCode::BAD_GATEWAY
        }
    }
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    tracing_subscriber::fmt().try_init()?;
    let token: Token = std::env::var("BOT_TOKEN")?.parse()?;
    let backend = Backend {
        bot: Bot::new(token.clone()),
        token,
        session_lifetime: SESSION_LIFETIME,
    };
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    axum::serve(listener, app(backend)).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::Request;
    use paperplane::client::SendMessage;
    use paperplane_test::prelude::*;
    use tower::ServiceExt;

    use super::*;

    const TOKEN: &str = "42:AAbbCC_secret-token";
    const INIT_DATA: &str = "auth_date=1700000000&query_id=AAHdF6IQAAAAAN0XohDhrOrc&user=%7B%22id%22%3A279058397%2C%22first_name%22%3A%22%D0%90%D0%BD%D0%BD%D0%B0%22%2C%22last_name%22%3A%22%D0%9A%22%2C%22username%22%3A%22anna%22%2C%22language_code%22%3A%22ru%22%2C%22is_premium%22%3Atrue%2C%22allows_write_to_pm%22%3Atrue%7D&chat_type=private&chat_instance=-123&start_param=ref_7&hash=f1170e6dc0cbf7f2aee171719b4b8496a506edfd2a40dfbac1cfcbc5919abe8d";
    const CENTURY: Duration = Duration::from_hours(100 * 365 * 24);

    fn backend(session_lifetime: Duration) -> (Backend, FakeTelegram) {
        let telegram = FakeTelegram::with_bot(TOKEN.parse().unwrap(), "shop_bot");
        let backend = Backend {
            bot: Bot::with_transport(telegram.token(), telegram.clone()).build(),
            token: telegram.token(),
            session_lifetime,
        };
        (backend, telegram)
    }

    fn order(authorization: &str) -> Request<Body> {
        Request::post("/orders")
            .header("authorization", authorization)
            .body(Body::from("Кофе"))
            .unwrap()
    }

    #[tokio::test]
    async fn a_signed_order_is_confirmed_in_the_chat_with_the_customer() {
        let (backend, telegram) = backend(CENTURY);
        let response = app(backend)
            .oneshot(order(&format!("tma {INIT_DATA}")))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
        let confirmation = telegram.journal().expect::<SendMessage>();
        assert_eq!(
            serde_json::to_value(&confirmation).unwrap()["chat_id"],
            279_058_397
        );
        assert_eq!(confirmation.text, "Заказ принят: Кофе");
    }

    #[tokio::test]
    async fn forged_stale_and_missing_init_data_is_rejected_before_any_request() {
        let (fresh, telegram) = backend(CENTURY);
        let forged = INIT_DATA.replace("ref_7", "ref_8");
        for authorization in [
            format!("tma {forged}"),
            "tma ".to_owned(),
            INIT_DATA.to_owned(),
        ] {
            let response = app(fresh.clone()).oneshot(order(&authorization)).await;
            assert_eq!(response.unwrap().status(), StatusCode::UNAUTHORIZED);
        }
        let (strict, strict_telegram) = backend(SESSION_LIFETIME);
        let stale = app(strict)
            .oneshot(order(&format!("tma {INIT_DATA}")))
            .await;
        assert_eq!(stale.unwrap().status(), StatusCode::UNAUTHORIZED);
        assert_eq!(telegram.journal().remaining_requests().unwrap(), 0);
        assert_eq!(strict_telegram.journal().remaining_requests().unwrap(), 0);
    }
}
