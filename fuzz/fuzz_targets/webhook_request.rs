#![no_main]

use std::sync::LazyLock;

use arbitrary::Unstructured;
use axum::body::Body;
use axum::http::{HeaderName, HeaderValue, Request};
use libfuzzer_sys::fuzz_target;
use paperplane_client::{Bot, HttpRequest, Transport, TransportError, TransportFuture};
use paperplane_dispatch::filters::{any, callback, command, commands, deep_link, regex};
use paperplane_dispatch::{Captures, CommandMatch, DeepLink, Dispatcher, HandlerResult, Router};
use paperplane_fuzz::{Cart, Command, text, word};
use paperplane_test::fake;
use paperplane_types::Update;
use tokio::runtime::{Builder, Runtime};
use tower::ServiceExt;

const SECRET_HEADER: &str = "X-Telegram-Bot-Api-Secret-Token";
const SECRET: &str = "fuzz-secret-token";
const USERNAME: &str = "fuzzbot";
const BODY_LIMIT: usize = 4096;
const METHODS: [&str; 5] = ["POST", "GET", "PUT", "DELETE", "PATCH"];
const PATHS: [&str; 5] = ["/", "/telegram", "//", "/%2e%2e", "/42"];
const SECRETS: [Option<&str>; 4] = [Some(SECRET), Some("fuzz-secret-toke"), Some(""), None];
const STATUSES: [u16; 7] = [200, 400, 401, 404, 405, 413, 500];

#[derive(Debug)]
struct OfflineTransport;

impl Transport for OfflineTransport {
    fn send(&self, _: HttpRequest) -> TransportFuture<'_> {
        Box::pin(std::future::ready(Err(TransportError::permanent(
            std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "fuzz targets do not access Telegram",
            ),
        ))))
    }
}

static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| {
    Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("a current-thread runtime starts without external resources")
});

static SERVICE: LazyLock<axum::Router> = LazyLock::new(|| {
    RUNTIME.block_on(async {
        let bot = Bot::with_transport(
            "42:fuzz-webhook-secret"
                .parse()
                .expect("the fuzzing token is well formed"),
            OfflineTransport,
        )
        .build();
        Dispatcher::new(router())
            .webhook(bot, "https://bot.example.com/")
            .secret_token(SECRET)
            .body_limit(BODY_LIMIT)
            .prepare()
            .expect("a single bot webhook with a valid secret token prepares")
            .into_router()
    })
});

#[derive(Debug)]
struct Case {
    method: &'static str,
    path: &'static str,
    secret: Option<&'static str>,
    header: Option<(String, String)>,
    body: Vec<u8>,
}

fuzz_target!(|data: &[u8]| {
    let mut source = Unstructured::new(data);
    let Ok(case) = case(&mut source) else {
        return;
    };
    let Some(request) = http_request(&case) else {
        return;
    };
    let response = RUNTIME
        .block_on(SERVICE.clone().oneshot(request))
        .expect("the webhook router answers every request");
    let status = response.status().as_u16();
    assert!(
        STATUSES.contains(&status),
        "the webhook answered {status} for {case:?}"
    );
    if case.method != "POST" || case.path != "/" || case.body.len() > BODY_LIMIT {
        return;
    }
    let expected: &[u16] = match (
        case.secret == Some(SECRET),
        serde_json::from_slice::<Update>(&case.body).is_ok(),
    ) {
        (false, _) => &[401],
        (true, false) => &[400],
        (true, true) => &[200, 500],
    };
    assert!(
        expected.contains(&status),
        "the webhook answered {status} instead of {expected:?} for {case:?}"
    );
});

fn case(source: &mut Unstructured<'_>) -> arbitrary::Result<Case> {
    Ok(Case {
        method: source.choose(&METHODS)?,
        path: source.choose(&PATHS)?,
        secret: *source.choose(&SECRETS)?,
        header: if source.ratio(1, 4)? {
            Some((word(source)?, word(source)?))
        } else {
            None
        },
        body: body(source)?,
    })
}

fn body(source: &mut Unstructured<'_>) -> arbitrary::Result<Vec<u8>> {
    if source.ratio(1, 3)? {
        return source.arbitrary();
    }
    let payload = text(source)?;
    let update = if source.ratio(1, 2)? {
        let mut message = fake::message();
        message.text = Some(payload);
        message.update(1)
    } else {
        let mut query = fake::callback_query();
        query.data = Some(payload);
        query.update(1)
    };
    Ok(serde_json::to_vec(&update).expect("a typed update serializes to JSON"))
}

fn http_request(case: &Case) -> Option<Request<Body>> {
    let mut builder = Request::builder().method(case.method).uri(case.path);
    if let Some(secret) = case.secret {
        builder = builder.header(SECRET_HEADER, secret);
    }
    if let Some((name, value)) = &case.header {
        let name = HeaderName::try_from(name.as_str()).ok()?;
        if name.as_str().eq_ignore_ascii_case(SECRET_HEADER) {
            return None;
        }
        builder = builder.header(name, HeaderValue::try_from(value.as_str()).ok()?);
    }
    builder.body(Body::from(case.body.clone())).ok()
}

async fn accepted(command: CommandMatch) -> HandlerResult {
    let _ = command.args.len();
    Ok(())
}

async fn typed(command: Command) -> HandlerResult {
    let _ = format!("{command:?}");
    Ok(())
}

async fn linked(link: DeepLink) -> HandlerResult {
    let _ = link.payload.len();
    Ok(())
}

async fn captured(captures: Captures) -> HandlerResult {
    let _ = captures.len();
    Ok(())
}

async fn unpacked(cart: Cart) -> HandlerResult {
    let _ = format!("{cart:?}");
    Ok(())
}

async fn ignored() -> HandlerResult {
    Ok(())
}

fn router() -> Router {
    Router::new()
        .message(commands::<Command>().bot_username(USERNAME), typed)
        .message(deep_link().bot_username(USERNAME), linked)
        .message(command("echo").bot_username(USERNAME), accepted)
        .message(
            regex(r"(?i)(\d+)\s*(?<unit>\w+)").expect("the fuzzing pattern compiles"),
            captured,
        )
        .message(any(), ignored)
        .callback_query(callback::<Cart>(), unpacked)
        .callback_query(any(), ignored)
}
