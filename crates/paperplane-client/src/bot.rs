use std::env;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use paperplane_types::{ChatId, UserId};
use tokio::sync::Mutex;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use tracing::{Instrument, field};

#[cfg(feature = "reqwest")]
use crate::ReqwestTransport;
use crate::callback::CallbackAnswers;
use crate::draft::{DraftWatch, Drafts};
use crate::observe::{self, RetryReason};
use crate::replay::ReplayBody;
use crate::{
    Defaults, Error, HttpBody, HttpRequest, InvalidToken, Method, Retry, Token, Transport, envelope,
};

pub const PRODUCTION_API_URL: &str = "https://api.telegram.org";
pub const TOKEN_ENV_VAR: &str = "BOT_TOKEN";

const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const LONG_POLL_TIMEOUT_MARGIN: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Environment {
    #[default]
    Production,
    Test,
}

#[derive(Debug, Clone)]
pub struct Bot {
    inner: Arc<Inner>,
}

#[derive(Debug)]
struct Inner {
    token: Token,
    api_url: String,
    environment: Environment,
    transport: Arc<dyn Transport>,
    defaults: Defaults,
    retry: Retry,
    timeout: Duration,
    random: Mutex<fastrand::Rng>,
    callback_answers: Arc<CallbackAnswers>,
    drafts: Arc<Drafts>,
    #[cfg(feature = "throttle")]
    throttler: Option<crate::throttle::Throttler>,
}

#[derive(Debug)]
pub struct BotBuilder {
    token: Token,
    api_url: String,
    environment: Environment,
    transport: Arc<dyn Transport>,
    defaults: Defaults,
    retry: Retry,
    timeout: Duration,
    #[cfg(feature = "throttle")]
    throttle: Option<crate::Throttle>,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum BotFromEnvError {
    #[error("environment variable {} is not set", TOKEN_ENV_VAR)]
    Missing(#[source] env::VarError),
    #[error("environment variable {} is not valid unicode", TOKEN_ENV_VAR)]
    NotUnicode,
    #[error(
        "environment variable {} does not hold a valid bot token",
        TOKEN_ENV_VAR
    )]
    Invalid(#[source] InvalidToken),
}

pub(crate) fn token_from_env(
    value: Result<String, env::VarError>,
) -> Result<Token, BotFromEnvError> {
    match value {
        Ok(raw) => Token::parse(raw).map_err(BotFromEnvError::Invalid),
        Err(env::VarError::NotUnicode(_)) => Err(BotFromEnvError::NotUnicode),
        Err(source) => Err(BotFromEnvError::Missing(source)),
    }
}

impl Bot {
    pub async fn download<W: tokio::io::AsyncWrite + Unpin + Send>(
        &self,
        file: &paperplane_types::File,
        writer: W,
    ) -> Result<(), Error> {
        within_timeout(
            "download",
            self.inner.timeout,
            crate::download::download(
                &*self.inner.transport,
                &self.inner.api_url,
                &self.inner.token,
                file,
                writer,
            ),
        )
        .await
    }

    pub async fn download_to_path(
        &self,
        file: &paperplane_types::File,
        path: impl AsRef<std::path::Path> + Send,
    ) -> Result<(), Error> {
        crate::download::download_to_path(self, file, path.as_ref().to_path_buf()).await
    }

    pub async fn download_by_id(
        &self,
        file_id: impl Into<String> + Send,
        path: impl AsRef<std::path::Path> + Send,
    ) -> Result<(), Error> {
        let file = self.get_file(file_id).await?;
        self.download_to_path(&file, path).await
    }

    #[deprecated(since = "0.2.0", note = "use Bot::download_by_id")]
    pub async fn download_file(
        &self,
        file_id: impl Into<String> + Send,
        path: impl AsRef<std::path::Path> + Send,
    ) -> Result<(), Error> {
        self.download_by_id(file_id, path).await
    }

    #[cfg(feature = "reqwest")]
    pub fn new(token: Token) -> Self {
        Self::builder(token).build()
    }

    #[cfg(feature = "reqwest")]
    #[must_use]
    pub fn builder(token: Token) -> BotBuilder {
        Self::with_transport(token, ReqwestTransport::default())
    }

    #[cfg(feature = "reqwest")]
    pub fn from_env() -> Result<Self, BotFromEnvError> {
        Ok(Self::new(Token::from_env()?))
    }

    #[must_use]
    pub fn with_transport(token: Token, transport: impl Transport) -> BotBuilder {
        BotBuilder {
            token,
            api_url: PRODUCTION_API_URL.to_owned(),
            environment: Environment::Production,
            transport: Arc::new(transport),
            defaults: Defaults::default(),
            retry: Retry::default(),
            timeout: DEFAULT_REQUEST_TIMEOUT,
            #[cfg(feature = "throttle")]
            throttle: None,
        }
    }

    pub fn id(&self) -> UserId {
        self.inner.token.bot_id()
    }

    #[must_use]
    pub fn with_token(&self, token: Token) -> Self {
        let Inner {
            api_url,
            environment,
            transport,
            defaults,
            retry,
            timeout,
            ..
        } = &*self.inner;
        BotBuilder {
            token,
            api_url: api_url.clone(),
            environment: *environment,
            transport: Arc::clone(transport),
            defaults: defaults.clone(),
            retry: retry.clone(),
            timeout: *timeout,
            #[cfg(feature = "throttle")]
            throttle: self
                .inner
                .throttler
                .as_ref()
                .map(crate::throttle::Throttler::limits),
        }
        .build()
    }

    pub fn watch_callback_answer(
        &self,
        callback_query_id: impl Into<String>,
    ) -> crate::CallbackAnswerWatch {
        self.inner.callback_answers.watch(callback_query_id.into())
    }

    pub fn watch_draft(&self, chat_id: impl Into<ChatId>, draft_id: impl Into<i64>) -> DraftWatch {
        self.inner.drafts.watch(chat_id.into(), draft_id.into())
    }

    #[must_use = "the returned flag tells whether a matching draft was running"]
    pub fn stop_draft(&self, chat_id: impl Into<ChatId>, draft_id: impl Into<i64>) -> bool {
        self.inner.drafts.stop(chat_id.into(), draft_id.into())
    }

    pub fn execute<M: Method>(
        &self,
        method: &M,
    ) -> impl Future<Output = Result<M::Response, Error>> + Send + 'static + use<M> {
        self.execute_with_timeout(method, None)
    }

    async fn send_attempt(
        &self,
        name: &'static str,
        body: &ReplayBody,
        cancel: &CancellationToken,
        timeout: Duration,
    ) -> Result<crate::HttpResponse, Error> {
        within_timeout(name, timeout, async {
            let request = HttpRequest {
                method: name,
                url: self.method_url(name),
                body: body
                    .attempt(cancel)
                    .await
                    .map_err(|source| Error::Transport {
                        method: name,
                        source,
                    })?,
            };
            self.inner
                .transport
                .send(request)
                .await
                .map_err(|source| Error::Transport {
                    method: name,
                    source,
                })
        })
        .await
    }

    pub(crate) fn webhook_reply<M: Method>(&self, method: &M) -> Result<Option<Vec<u8>>, Error> {
        let encode = |source| Error::Encode {
            method: M::NAME,
            source,
        };
        let prepared = method
            .prepare_with_defaults(&self.inner.defaults)
            .map_err(encode)?;
        let crate::HttpBody::Json(body) = prepared else {
            return Ok(None);
        };
        let mut reply: serde_json::Map<String, serde_json::Value> =
            serde_json::from_slice(&body).map_err(encode)?;
        reply.insert("method".to_owned(), M::NAME.into());
        serde_json::to_vec(&reply).map(Some).map_err(encode)
    }

    pub(crate) fn execute_with_timeout<M: Method>(
        &self,
        method: &M,
        timeout: Option<Duration>,
    ) -> impl Future<Output = Result<M::Response, Error>> + Send + 'static + use<M> {
        let timeout = timeout.unwrap_or(self.inner.timeout);
        let timeout = method.timeout_hint().map_or(timeout, |hint| {
            timeout.max(hint.saturating_add(LONG_POLL_TIMEOUT_MARGIN))
        });
        let encoded = method
            .prepare_with_defaults(&self.inner.defaults)
            .map_err(|source| Error::Encode {
                method: M::NAME,
                source,
            });
        let callback_answer_id = method.callback_answer_id().map(str::to_owned);
        let bot = self.clone();
        async move {
            let span = tracing::info_span!(
                "request",
                method = M::NAME,
                attempts = field::Empty,
                outcome = field::Empty,
                elapsed_ms = field::Empty,
            );
            async move {
                let started = Instant::now();
                let mut attempts = 0;
                let result = bot
                    .send_with_retries::<M>(encoded, timeout, callback_answer_id, &mut attempts)
                    .await;
                observe::finished(M::NAME, started, attempts, &result);
                result
            }
            .instrument(span)
            .await
        }
    }

    async fn send_with_retries<M: Method>(
        &self,
        encoded: Result<HttpBody, Error>,
        timeout: Duration,
        callback_answer_id: Option<String>,
        attempt: &mut i64,
    ) -> Result<M::Response, Error> {
        let encoded = encoded?;
        #[cfg(feature = "throttle")]
        let throttled = self
            .inner
            .throttler
            .as_ref()
            .map(|throttler| (throttler, crate::throttle::Class::of(M::NAME, &encoded)));
        let body = ReplayBody::new(encoded, self.inner.retry.max_attempts > 1)
            .await
            .map_err(|source| Error::Transport {
                method: M::NAME,
                source,
            })?;
        loop {
            *attempt += 1;
            #[cfg(feature = "throttle")]
            if let Some((throttler, class)) = &throttled {
                throttler.admit(class).await;
            }
            let error = {
                let cancel = CancellationToken::new();
                let guard = cancel.clone().drop_guard();
                let result = self
                    .send_attempt(M::NAME, &body, &cancel, timeout)
                    .await
                    .and_then(|response| envelope::decode(M::NAME, &response, &self.inner.token));
                drop(guard);
                match result {
                    Ok(response) => {
                        if let Some(id) = &callback_answer_id
                            && M::confirms_callback_answer(&response)
                        {
                            self.inner.callback_answers.confirm(id);
                        }
                        return Ok(response);
                    }
                    Err(error) => error,
                }
            };
            if *attempt >= self.inner.retry.max_attempts || !body.can_retry() {
                return Err(error);
            }
            let Some((delay, reason)) = self.retry_delay(M::IDEMPOTENT, &error, *attempt).await
            else {
                return Err(error);
            };
            let Some(deadline) = Instant::now().checked_add(delay) else {
                return Err(error);
            };
            observe::retrying(M::NAME, *attempt, reason, delay);
            wait_before_retry(delay, deadline).await;
        }
    }

    async fn retry_delay(
        &self,
        idempotent: bool,
        error: &Error,
        attempt: i64,
    ) -> Option<(Duration, RetryReason)> {
        let (delay, reason) = match error {
            Error::Api { source, .. } if source.code == 429 => {
                (source.retry_after()?, RetryReason::FloodWait)
            }
            Error::Transport { source, .. } if idempotent && source.is_retryable() => {
                (self.backoff(attempt).await, RetryReason::Network)
            }
            Error::Timeout { .. } if idempotent => {
                (self.backoff(attempt).await, RetryReason::Timeout)
            }
            _ => return None,
        };
        u64::try_from(delay.as_millis())
            .is_ok()
            .then_some((delay, reason))
    }

    async fn backoff(&self, attempt: i64) -> Duration {
        self.inner
            .retry
            .backoff(attempt, &mut *self.inner.random.lock().await)
    }

    fn method_url(&self, method: &str) -> String {
        let Inner {
            token,
            api_url,
            environment,
            ..
        } = &*self.inner;
        let token = token.expose_secret();
        match environment {
            Environment::Production => format!("{api_url}/bot{token}/{method}"),
            Environment::Test => format!("{api_url}/bot{token}/test/{method}"),
        }
    }
}

impl BotBuilder {
    #[must_use]
    pub fn timeout(mut self, timeout: impl Into<Duration>) -> Self {
        self.timeout = timeout.into();
        self
    }

    #[must_use]
    pub fn retry(mut self, retry: impl Into<Retry>) -> Self {
        self.retry = retry.into();
        self
    }
    #[must_use]
    pub fn defaults(mut self, defaults: impl Into<Defaults>) -> Self {
        self.defaults = defaults.into();
        self
    }

    #[must_use]
    pub fn api_url(mut self, url: impl Into<String>) -> Self {
        let mut url = url.into();
        url.truncate(url.trim_end_matches('/').len());
        self.api_url = url;
        self
    }

    #[must_use]
    pub fn environment(mut self, environment: Environment) -> Self {
        self.environment = environment;
        self
    }

    #[cfg(feature = "throttle")]
    #[must_use]
    pub fn throttle(mut self, throttle: impl Into<crate::Throttle>) -> Self {
        self.throttle = Some(throttle.into());
        self
    }

    #[must_use]
    pub fn build(self) -> Bot {
        Bot {
            inner: Arc::new(Inner {
                token: self.token,
                api_url: self.api_url,
                environment: self.environment,
                transport: self.transport,
                defaults: self.defaults,
                retry: self.retry,
                timeout: self.timeout,
                random: Mutex::new(fastrand::Rng::new()),
                callback_answers: Arc::default(),
                drafts: Arc::default(),
                #[cfg(feature = "throttle")]
                throttler: self.throttle.map(crate::throttle::Throttler::new),
            }),
        }
    }
}

async fn wait_before_retry(delay: Duration, deadline: Instant) {
    if delay.is_zero() {
        tokio::task::yield_now().await;
    } else if tokio::runtime::Handle::try_current().is_ok() {
        tokio::time::sleep_until(deadline).await;
    } else {
        futures_timer::Delay::new(delay).await;
    }
}

async fn within_timeout<T>(
    method: &'static str,
    timeout: Duration,
    operation: impl Future<Output = Result<T, Error>>,
) -> Result<T, Error> {
    if tokio::runtime::Handle::try_current().is_ok() {
        tokio::time::timeout(timeout, operation)
            .await
            .map_err(|source| Error::Timeout {
                method,
                timeout,
                source: Box::new(source),
            })?
    } else {
        let elapsed = async { futures_timer::Delay::new(timeout).await };
        match futures_util::future::select(Box::pin(operation), Box::pin(elapsed)).await {
            futures_util::future::Either::Left((result, _)) => result,
            futures_util::future::Either::Right(((), _)) => Err(Error::Timeout {
                method,
                timeout,
                source: Box::new(DeadlineElapsed),
            }),
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("deadline has elapsed")]
struct DeadlineElapsed;

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::Mutex;

    use serde::Serialize;

    use super::*;
    use crate::{HttpResponse, TransportError, TransportFuture};

    const TOKEN: &str = "42:AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw";

    #[derive(Serialize)]
    struct SendDice {
        chat_id: i64,
    }

    impl Method for SendDice {
        const NAME: &'static str = "sendDice";

        type Response = serde_json::Value;
    }

    type Journal = Arc<Mutex<Vec<(String, Vec<u8>)>>>;

    #[derive(Debug)]
    struct ScriptedTransport {
        response: Option<HttpResponse>,
        journal: Journal,
    }

    impl Transport for ScriptedTransport {
        fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
            let crate::HttpBody::Json(body) = request.body else {
                panic!("JSON-only test methods must prepare a JSON request")
            };
            self.journal.lock().unwrap().push((request.url, body));
            let outcome = self
                .response
                .clone()
                .ok_or_else(|| TransportError::new(io::Error::other("connection reset")));
            Box::pin(async move { outcome })
        }
    }

    fn scripted(response: Option<HttpResponse>) -> (BotBuilder, Journal) {
        let journal = Journal::default();
        let transport = ScriptedTransport {
            response,
            journal: Arc::clone(&journal),
        };
        (
            Bot::with_transport(TOKEN.parse().unwrap(), transport),
            journal,
        )
    }

    fn ok_response() -> HttpResponse {
        HttpResponse {
            status: 200,
            body: br#"{"ok":true,"result":{"dice":6}}"#.to_vec(),
        }
    }

    #[tokio::test]
    async fn posts_json_payload_to_production_endpoint() {
        let (builder, journal) = scripted(Some(ok_response()));
        let result = builder
            .build()
            .execute(&SendDice { chat_id: 7 })
            .await
            .unwrap();

        assert_eq!(result["dice"], 6);
        let journal = journal.lock().unwrap();
        assert_eq!(
            journal[0].0,
            format!("https://api.telegram.org/bot{TOKEN}/sendDice")
        );
        assert_eq!(journal[0].1, br#"{"chat_id":7}"#);
    }

    #[tokio::test]
    async fn routes_test_environment_through_custom_server() {
        let (builder, journal) = scripted(Some(ok_response()));
        let bot = builder
            .api_url("http://localhost:8081/")
            .environment(Environment::Test)
            .build();
        bot.execute(&SendDice { chat_id: 7 }).await.unwrap();

        assert_eq!(
            journal.lock().unwrap()[0].0,
            format!("http://localhost:8081/bot{TOKEN}/test/sendDice")
        );
    }

    #[tokio::test]
    async fn wraps_transport_failures_with_method_name() {
        let (builder, _) = scripted(None);
        let error = builder
            .build()
            .execute(&SendDice { chat_id: 7 })
            .await
            .unwrap_err();
        assert!(matches!(
            error,
            Error::Transport {
                method: "sendDice",
                ..
            }
        ));
    }

    #[test]
    fn exposes_bot_id_from_token() {
        let (builder, _) = scripted(None);
        assert_eq!(builder.build().id(), UserId(42));
    }

    #[test]
    fn debug_output_never_contains_token_secret() {
        let (builder, _) = scripted(None);
        let printed = format!("{:?}", builder.build());
        assert!(!printed.contains("AAHdqTcvCH1vGWJxfSeofSAs0K5PALDsaw"));
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn a_token_variable_that_cannot_be_read_is_reported_without_its_value() {
        fn rendered(error: &(dyn std::error::Error + 'static)) -> String {
            let mut rendered = format!("{error} {error:?}");
            let mut source = error.source();
            while let Some(next) = source {
                rendered = format!("{rendered} {next} {next:?}");
                source = next.source();
            }
            rendered
        }

        let not_unicode = token_from_env(Err(env::VarError::NotUnicode(TOKEN.into()))).unwrap_err();
        assert!(matches!(not_unicode, BotFromEnvError::NotUnicode));
        let malformed = token_from_env(Ok(format!("{TOKEN} tail"))).unwrap_err();
        assert!(matches!(malformed, BotFromEnvError::Invalid(_)));
        for error in [not_unicode, malformed] {
            let printed = rendered(&error);
            assert!(!printed.contains(TOKEN), "{printed}");
            assert!(printed.contains(TOKEN_ENV_VAR), "{printed}");
        }
        assert!(matches!(
            token_from_env(Err(env::VarError::NotPresent)),
            Err(BotFromEnvError::Missing(env::VarError::NotPresent))
        ));
    }
}
