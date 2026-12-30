use std::collections::HashMap;
use std::fmt;
use std::future::{Future, IntoFuture};
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock, PoisonError, RwLock};

use axum::body::Bytes;
use axum::extract::{
    ConnectInfo, DefaultBodyLimit, FromRequest, Path, Request as HttpRequest, State,
};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use paperplane_client::{Bot, Error as ClientError, Request, SetWebhook};
use paperplane_types::{Update, UserId};
use subtle::ConstantTimeEq;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

use super::bots::Bots;
use super::polling::{ActiveRun, IntoBots, validate_bots};
use crate::filters::BotUserCache;

mod service;

use service::Service;

use crate::{
    Context, Dispatcher, DispatcherError, Extensions, HandlerError, LifecycleContext, RouteOutcome,
    UpdateExecutor, WebhookReply,
};

const SECRET_HEADER: &str = "x-telegram-bot-api-secret-token";
const SECRET_TOKEN_LIMIT: usize = 256;
const BODY_LIMIT: usize = 1024 * 1024;
const LISTEN_ADDRESS: &str = "0.0.0.0:8443";

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum WebhookError {
    #[error("webhook secret token must contain 1 to 256 characters from A-Z, a-z, 0-9, _ and -")]
    InvalidSecretToken,
    #[error("failed to prepare the dispatcher for the webhook: {source}")]
    Dispatcher {
        #[source]
        source: DispatcherError,
    },
    #[error("failed to register the webhook: {source}")]
    Register {
        #[source]
        source: ClientError,
    },
    #[error("Telegram did not confirm the webhook registration")]
    NotConfirmed,
    #[error(
        "this webhook serves one bot at its URL; put the bot id in the path to change its bots"
    )]
    BotIdNotInPath,
    #[error("failed to listen for webhook requests on {address}: {source}")]
    Bind {
        address: String,
        #[source]
        source: io::Error,
    },
    #[error("webhook server failed: {source}")]
    Serve {
        #[source]
        source: io::Error,
    },
}

#[derive(Clone)]
struct SecretToken(String);

impl SecretToken {
    fn validated(self) -> Result<Self, WebhookError> {
        let allowed = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-');
        if (1..=SECRET_TOKEN_LIMIT).contains(&self.0.len()) && self.0.bytes().all(allowed) {
            Ok(self)
        } else {
            Err(WebhookError::InvalidSecretToken)
        }
    }

    fn matches(&self, headers: &HeaderMap) -> bool {
        headers
            .get(SECRET_HEADER)
            .is_some_and(|provided| bool::from(provided.as_bytes().ct_eq(self.0.as_bytes())))
    }
}

impl fmt::Debug for SecretToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretToken(<redacted>)")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BotIdInPath {
    ForSeveralBots,
    Always,
}

#[derive(Debug, Clone)]
pub struct Webhook {
    url: String,
    secret_token: Option<SecretToken>,
    drop_pending_updates: bool,
    max_connections: Option<i64>,
    body_limit: usize,
    telegram_ips_only: bool,
    background: bool,
    bot_id_in_path: BotIdInPath,
    listen: String,
}

impl Webhook {
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            secret_token: None,
            drop_pending_updates: false,
            max_connections: None,
            body_limit: BODY_LIMIT,
            telegram_ips_only: false,
            background: false,
            bot_id_in_path: BotIdInPath::ForSeveralBots,
            listen: LISTEN_ADDRESS.to_owned(),
        }
    }

    #[must_use]
    pub fn listen(mut self, address: impl Into<String>) -> Self {
        self.listen = address.into();
        self
    }

    #[must_use]
    pub fn secret_token(mut self, secret_token: impl Into<String>) -> Self {
        self.secret_token = Some(SecretToken(secret_token.into()));
        self
    }

    #[must_use]
    pub fn drop_pending_updates(mut self, drop_pending_updates: impl Into<bool>) -> Self {
        self.drop_pending_updates = drop_pending_updates.into();
        self
    }

    #[must_use]
    pub fn max_connections(mut self, max_connections: impl Into<i64>) -> Self {
        self.max_connections = Some(max_connections.into());
        self
    }

    #[must_use]
    pub fn body_limit(mut self, body_limit: usize) -> Self {
        self.body_limit = body_limit;
        self
    }

    #[must_use]
    pub fn telegram_ips_only(mut self, telegram_ips_only: impl Into<bool>) -> Self {
        self.telegram_ips_only = telegram_ips_only.into();
        self
    }

    #[must_use]
    pub fn background(mut self, background: impl Into<bool>) -> Self {
        self.background = background.into();
        self
    }

    #[must_use]
    pub fn bot_id_in_path(mut self, bot_id_in_path: impl Into<bool>) -> Self {
        self.bot_id_in_path = if bot_id_in_path.into() {
            BotIdInPath::Always
        } else {
            BotIdInPath::ForSeveralBots
        };
        self
    }

    fn routes_by_bot_id(&self, bots: usize) -> bool {
        self.bot_id_in_path == BotIdInPath::Always || bots > 1
    }

    fn registration(
        &self,
        bot: &Bot,
        allowed_updates: Vec<&'static str>,
        by_bot_id: bool,
    ) -> Request<SetWebhook> {
        let url = if by_bot_id {
            bot_url(&self.url, bot.id())
        } else {
            self.url.clone()
        };
        let mut request = bot
            .set_webhook(url)
            .allowed_updates(allowed_updates)
            .drop_pending_updates(self.drop_pending_updates);
        if let Some(max_connections) = self.max_connections {
            request = request.max_connections(max_connections);
        }
        if let Some(secret_token) = &self.secret_token {
            request = request.secret_token(secret_token.0.clone());
        }
        request
    }

    fn handler(
        &self,
        dispatcher: &Dispatcher,
        targets: Targets,
    ) -> Result<WebhookHandler, WebhookError> {
        let secret_token = self
            .secret_token
            .clone()
            .map(SecretToken::validated)
            .transpose()?;
        let executor = dispatcher.executor().map_err(dispatcher_error)?.clone();
        Ok(WebhookHandler {
            body_limit: self.body_limit,
            state: Arc::new(Receiver {
                targets,
                executor,
                shutdown: dispatcher.shutdown.clone(),
                secret_token,
                telegram_ips_only: self.telegram_ips_only,
                background: self.background,
            }),
        })
    }
}

#[derive(Debug, Clone)]
struct Target {
    bot: Bot,
    extensions: Extensions,
}

impl Target {
    fn of(context: &LifecycleContext) -> Self {
        Self {
            bot: context.bot().clone(),
            extensions: context.extensions().clone(),
        }
    }
}

type TargetsByBotId = RwLock<HashMap<UserId, Target>>;

#[derive(Debug)]
enum Targets {
    Single(OnceLock<Target>),
    ByBotId(TargetsByBotId),
}

impl Targets {
    fn new(by_bot_id: bool) -> Self {
        if by_bot_id {
            Self::ByBotId(RwLock::default())
        } else {
            Self::Single(OnceLock::new())
        }
    }

    fn filled(targets: Vec<Target>, by_bot_id: bool) -> Result<Self, WebhookError> {
        validate_bots(targets.iter().map(|target| &target.bot)).map_err(dispatcher_error)?;
        let filled = Self::new(by_bot_id);
        for target in targets {
            filled.serve(target)?;
        }
        Ok(filled)
    }

    fn routes_by_bot_id(&self) -> bool {
        matches!(self, Self::ByBotId(_))
    }

    fn route(&self) -> &'static str {
        match self {
            Self::Single(_) => "/",
            Self::ByBotId(_) => "/{bot_id}",
        }
    }

    fn by_bot_id(&self) -> Result<&TargetsByBotId, WebhookError> {
        match self {
            Self::Single(_) => Err(WebhookError::BotIdNotInPath),
            Self::ByBotId(targets) => Ok(targets),
        }
    }

    fn serve(&self, target: Target) -> Result<(), WebhookError> {
        match self {
            Self::Single(only) => only.set(target).map_err(|_| WebhookError::BotIdNotInPath),
            Self::ByBotId(targets) => {
                targets
                    .write()
                    .unwrap_or_else(PoisonError::into_inner)
                    .insert(target.bot.id(), target);
                Ok(())
            }
        }
    }

    fn remove(&self, bot_id: UserId) -> Result<bool, WebhookError> {
        let removed = self
            .by_bot_id()?
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&bot_id);
        Ok(removed.is_some())
    }

    fn find(&self, bot_id: Option<&str>) -> Option<Target> {
        match (self, bot_id) {
            (Self::Single(only), None) => only.get().cloned(),
            (Self::ByBotId(targets), Some(bot_id)) => {
                let bot_id = UserId(bot_id.parse().ok()?);
                targets
                    .read()
                    .unwrap_or_else(PoisonError::into_inner)
                    .get(&bot_id)
                    .cloned()
            }
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct WebhookBuilder<'a> {
    dispatcher: &'a Dispatcher,
    targets: Vec<Target>,
    webhook: Webhook,
}

macro_rules! webhook_options {
    ($($option:ident: $value:ty),* $(,)?) => {
        impl WebhookBuilder<'_> {
            $(
                #[must_use]
                pub fn $option(mut self, value: $value) -> Self {
                    self.webhook = self.webhook.$option(value);
                    self
                }
            )*
        }
    };
}

webhook_options! {
    secret_token: impl Into<String>,
    drop_pending_updates: impl Into<bool>,
    max_connections: impl Into<i64>,
    body_limit: usize,
    telegram_ips_only: impl Into<bool>,
    background: impl Into<bool>,
    bot_id_in_path: impl Into<bool>,
}

impl WebhookBuilder<'_> {
    fn registrations(&self) -> Vec<Request<SetWebhook>> {
        let by_bot_id = self.webhook.routes_by_bot_id(self.targets.len());
        let allowed_updates = self.dispatcher.router().allowed_updates();
        self.targets
            .iter()
            .map(|target| {
                self.webhook
                    .registration(&target.bot, allowed_updates.clone(), by_bot_id)
            })
            .collect()
    }

    pub fn prepare(self) -> Result<WebhookHandler, WebhookError> {
        let by_bot_id = self.webhook.routes_by_bot_id(self.targets.len());
        let targets = Targets::filled(self.targets, by_bot_id)?;
        self.webhook.handler(self.dispatcher, targets)
    }

    pub async fn register(self) -> Result<WebhookHandler, WebhookError> {
        let registrations = self.registrations();
        let handler = self.prepare()?;
        for registration in registrations {
            confirmed(registration).await?;
        }
        Ok(handler)
    }
}

async fn confirmed(registration: Request<SetWebhook>) -> Result<(), WebhookError> {
    match registration.await {
        Ok(true) => Ok(()),
        Ok(false) => Err(WebhookError::NotConfirmed),
        Err(source) => Err(WebhookError::Register { source }),
    }
}

impl Dispatcher {
    pub fn webhook(&self, bot: Bot, url: impl Into<String>) -> WebhookBuilder<'_> {
        self.webhook_builder(vec![bot], Webhook::new(url))
    }

    pub fn webhooks(&self, bots: impl IntoBots, url: impl Into<String>) -> WebhookBuilder<'_> {
        self.webhook_builder(bots.into_bots(), Webhook::new(url).bot_id_in_path(true))
    }

    fn webhook_builder(&self, bots: Vec<Bot>, webhook: Webhook) -> WebhookBuilder<'_> {
        let targets = bots
            .into_iter()
            .map(|bot| {
                let mut extensions = self.extensions_for(bot.id());
                extensions.insert(BotUserCache::default());
                Target { bot, extensions }
            })
            .collect();
        WebhookBuilder {
            dispatcher: self,
            targets,
            webhook,
        }
    }

    pub async fn run_webhook(
        &self,
        bots: impl IntoBots + Send,
        webhook: Webhook,
    ) -> Result<(), WebhookError> {
        let listener =
            TcpListener::bind(&webhook.listen)
                .await
                .map_err(|source| WebhookError::Bind {
                    address: webhook.listen.clone(),
                    source,
                })?;
        self.serve_webhook(bots, webhook, listener, crate::shutdown_signal())
            .await
    }

    pub async fn serve_webhook(
        &self,
        bots: impl IntoBots + Send,
        webhook: Webhook,
        listener: TcpListener,
        shutdown: impl Future<Output = io::Result<()>> + Send,
    ) -> Result<(), WebhookError> {
        let bots = bots.into_bots();
        validate_bots(&bots).map_err(dispatcher_error)?;
        let by_bot_id = webhook.routes_by_bot_id(bots.len());
        let handler = webhook.handler(self, Targets::new(by_bot_id))?;
        let executor = self.executor().map_err(dispatcher_error)?;
        if self.shutdown.is_cancelled() {
            return Err(dispatcher_error(DispatcherError::ShuttingDown));
        }
        self.running
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| dispatcher_error(DispatcherError::AlreadyRunning))?;
        let _active = ActiveRun(self);
        let (membership, commands) = Bots::channel();
        let initial = bots
            .into_iter()
            .map(|bot| self.lifecycle_context(bot, &membership))
            .collect();
        let service = Service {
            dispatcher: self,
            receiver: Arc::clone(&handler.state),
            webhook: &webhook,
            bots: membership,
        };
        let listening = self.webhook_server(listener, handler, request_path(&webhook.url));
        let (contexts, served) = service.run(initial, listening, shutdown, commands).await;
        self.shutdown();
        let mut errors = Vec::new();
        let deadline = tokio::time::Instant::now() + self.shutdown_timeout;
        self.finish_executor(executor, deadline, &mut errors).await;
        for context in contexts {
            let bot_id = context.bot().id();
            if let Err(source) = self.router.run_shutdown(context).await {
                errors.push(DispatcherError::Shutdown { bot_id, source });
            }
        }
        served?;
        DispatcherError::finish(errors).map_err(dispatcher_error)
    }

    fn webhook_server(
        &self,
        listener: TcpListener,
        handler: WebhookHandler,
        path: &str,
    ) -> impl Future<Output = io::Result<()>> + Send + use<> {
        let app = if path == "/" {
            handler.into_router()
        } else {
            axum::Router::new().nest(path, handler.into_router())
        };
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(self.shutdown.clone().cancelled_owned())
        .into_future()
    }

    async fn prepare_bots(&self, contexts: &mut [LifecycleContext]) -> Result<bool, WebhookError> {
        for context in contexts {
            let bot = context.bot().clone();
            let prepared = self
                .prepare_bot(&bot, context, &self.shutdown)
                .await
                .map_err(dispatcher_error)?;
            if !prepared {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

fn dispatcher_error(source: DispatcherError) -> WebhookError {
    WebhookError::Dispatcher { source }
}

fn request_path(url: &str) -> &str {
    let location = url.split_once("://").map_or(url, |(_, location)| location);
    let path = location.find('/').map_or("", |start| &location[start..]);
    let path = path
        .split(['?', '#'])
        .next()
        .unwrap_or_default()
        .trim_end_matches('/');
    if path.is_empty() { "/" } else { path }
}

fn bot_url(url: &str, bot_id: UserId) -> String {
    let end = url.find(['?', '#']).unwrap_or(url.len());
    let (location, suffix) = url.split_at(end);
    format!("{}/{}{suffix}", location.trim_end_matches('/'), bot_id.0)
}

#[derive(Debug)]
struct Receiver {
    targets: Targets,
    executor: UpdateExecutor,
    shutdown: CancellationToken,
    secret_token: Option<SecretToken>,
    telegram_ips_only: bool,
    background: bool,
}

#[derive(Debug, Clone)]
pub struct WebhookHandler {
    state: Arc<Receiver>,
    body_limit: usize,
}

impl WebhookHandler {
    pub fn into_router(self) -> axum::Router {
        axum::Router::new()
            .route(self.state.targets.route(), post(receive))
            .layer(DefaultBodyLimit::max(self.body_limit))
            .with_state(self.state)
    }
}

async fn receive(
    State(receiver): State<Arc<Receiver>>,
    bot_id: Option<Path<String>>,
    request: HttpRequest,
) -> Response {
    let bot_id = bot_id.as_ref().map(|Path(bot_id)| bot_id.as_str());
    match accept(&receiver, bot_id, request).await {
        Ok(context) => dispatch(&receiver, context).await,
        Err(status) => status.into_response(),
    }
}

async fn accept(
    receiver: &Receiver,
    bot_id: Option<&str>,
    request: HttpRequest,
) -> Result<Context, StatusCode> {
    if receiver.shutdown.is_cancelled() {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    if receiver.telegram_ips_only && !from_telegram(&request) {
        return Err(StatusCode::FORBIDDEN);
    }
    let authorized = receiver
        .secret_token
        .as_ref()
        .is_none_or(|secret_token| secret_token.matches(request.headers()));
    if !authorized {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let target = receiver.targets.find(bot_id).ok_or(StatusCode::NOT_FOUND)?;
    let body = Bytes::from_request(request, &())
        .await
        .map_err(|rejection| rejection.status())?;
    let update = serde_json::from_slice::<Update>(&body).map_err(|_| StatusCode::BAD_REQUEST)?;
    let mut context = Context::new(target.bot, update);
    context.extensions_mut().extend(target.extensions);
    Ok(context)
}

async fn dispatch(receiver: &Receiver, mut context: Context) -> Response {
    let update_id = context.update().update_id;
    if receiver.background {
        let task = receiver.executor.submit(context);
        tokio::spawn(async move { status(update_id, task.await) });
        return StatusCode::OK.into_response();
    }
    let reply = WebhookReply::open();
    context.extensions_mut().insert(reply.clone());
    match status(update_id, receiver.executor.submit(context).await) {
        StatusCode::OK => match reply.body() {
            Some(body) => ([(CONTENT_TYPE, "application/json")], body).into_response(),
            None => StatusCode::OK.into_response(),
        },
        failure => failure.into_response(),
    }
}

fn status(update_id: i64, result: Result<RouteOutcome, HandlerError>) -> StatusCode {
    match result {
        Ok(_) => StatusCode::OK,
        Err(error) => {
            tracing::error!(update_id, error = %error, "webhook update failed");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

fn from_telegram(request: &HttpRequest) -> bool {
    request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .is_some_and(|ConnectInfo(peer)| is_telegram_address(peer.ip()))
}

fn is_telegram_address(address: IpAddr) -> bool {
    let IpAddr::V4(address) = address.to_canonical() else {
        return false;
    };
    match address.octets() {
        [149, 154, third, _] => (160..=175).contains(&third),
        [91, 108, third, _] => (4..=7).contains(&third),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    #[test]
    fn the_secret_token_never_appears_in_debug_output() {
        let webhook = Webhook::new("https://bot.example.com/telegram").secret_token("s3cret-value");
        let printed = format!("{webhook:?}");
        assert!(!printed.contains("s3cret-value"), "{printed}");
        assert!(printed.contains("<redacted>"), "{printed}");
        assert!(printed.contains("https://bot.example.com/telegram"));
    }

    #[test]
    fn the_header_must_equal_the_token_byte_for_byte() {
        let token = SecretToken("s3cret".to_owned()).validated().unwrap();
        let headers = |value: &'static str| {
            let mut headers = HeaderMap::new();
            headers.insert(SECRET_HEADER, HeaderValue::from_static(value));
            headers
        };
        assert!(token.matches(&headers("s3cret")));
        for other in ["s3cre", "s3cret ", "S3cret", ""] {
            assert!(!token.matches(&headers(other)), "{other:?}");
        }
        assert!(!token.matches(&HeaderMap::new()));
    }

    #[test]
    fn only_the_two_documented_telegram_networks_are_recognised() {
        let recognised = |address: &str| is_telegram_address(address.parse().unwrap());
        for address in [
            "149.154.160.0",
            "149.154.175.255",
            "91.108.4.0",
            "91.108.7.255",
            "::ffff:149.154.167.50",
        ] {
            assert!(recognised(address), "{address}");
        }
        for address in [
            "149.154.159.255",
            "149.154.176.0",
            "91.108.3.255",
            "91.108.8.0",
            "149.155.160.1",
            "127.0.0.1",
            "2001:db8::1",
            "::ffff:8.8.8.8",
            "::1",
        ] {
            assert!(!recognised(address), "{address}");
        }
    }

    #[test]
    fn the_served_path_is_taken_from_the_webhook_url() {
        for (url, path) in [
            ("https://bot.example.com/telegram", "/telegram"),
            ("https://bot.example.com/a/b/?x=1#y", "/a/b"),
            ("https://bot.example.com", "/"),
            ("https://bot.example.com/", "/"),
            ("https://bot.example.com:8443/hook?secret=/x", "/hook"),
            ("bot.example.com/hook", "/hook"),
        ] {
            assert_eq!(request_path(url), path, "{url}");
        }
    }

    #[test]
    fn the_bot_id_is_appended_to_the_path_before_the_query_and_fragment() {
        for (url, expected) in [
            (
                "https://bot.example.com/hook",
                "https://bot.example.com/hook/42",
            ),
            (
                "https://bot.example.com/hook/",
                "https://bot.example.com/hook/42",
            ),
            ("https://bot.example.com", "https://bot.example.com/42"),
            (
                "https://bot.example.com/a/b/?x=/1#y",
                "https://bot.example.com/a/b/42?x=/1#y",
            ),
            (
                "https://bot.example.com#top",
                "https://bot.example.com/42#top",
            ),
        ] {
            assert_eq!(bot_url(url, UserId(42)), expected, "{url}");
        }
    }
}
