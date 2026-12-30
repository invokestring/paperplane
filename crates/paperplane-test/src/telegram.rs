mod world;

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use paperplane_client::{
    DownloadFuture, DownloadRequest, HttpBody, HttpRequest, HttpResponse, Token, Transport,
    TransportError, TransportFuture,
};
use paperplane_types::User;
use serde_json::{Value, json};
use tokio::io::AsyncWrite;

pub(crate) use self::world::Parameters;
#[cfg(feature = "dispatch")]
pub(crate) use self::world::attachment_fields;
use self::world::{Refusal, World, bot_user};
use crate::generated::answers::ANSWERS;
use crate::transport::{State, write_download};
use crate::{Journal, MockError, MockResponse, RecordedRequest};

const TOKEN: &str = "42:paperplane-test-token";
const USERNAME: &str = "test_bot";
const VERBATIM_FIELDS: [&str; 3] = ["caption", "text", "emoji"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Answer {
    True,
    Message,
    MessageOrTrue,
    Messages,
    MessageId,
    MessageIds,
    User,
    Other,
}

pub(crate) fn answer(method: &str) -> Option<Answer> {
    ANSWERS
        .iter()
        .find(|(_, methods)| methods.contains(&method))
        .map(|(answer, _)| *answer)
}

#[cfg(feature = "dispatch")]
pub(crate) fn stored(value: &impl serde::Serialize) -> Value {
    serde_json::to_value(value)
        .expect("Bot API objects received from Telegram serialize into JSON without errors")
}

fn form_value(name: &str, text: &str) -> Value {
    if VERBATIM_FIELDS.contains(&name) {
        return Value::String(text.to_owned());
    }
    serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.to_owned()))
}

pub(crate) fn parameters(body: &HttpBody) -> Parameters {
    match body {
        HttpBody::Json(bytes) => serde_json::from_slice(bytes).unwrap_or_default(),
        HttpBody::Multipart(form) => form
            .fields
            .iter()
            .map(|(name, text)| (name.clone(), form_value(name, text)))
            .collect(),
        _ => Parameters::new(),
    }
}

fn envelope(outcome: Result<Value, Refusal>) -> HttpResponse {
    let (status, body) = match outcome {
        Ok(result) => (200, json!({"ok": true, "result": result})),
        Err(refusal) => (
            refusal.code,
            json!({"ok": false, "error_code": refusal.code, "description": refusal.description}),
        ),
    };
    HttpResponse {
        status,
        body: body.to_string().into_bytes(),
    }
}

fn poisoned<T>(_: T) -> TransportError {
    TransportError::permanent(MockError::Poisoned)
}

#[derive(Clone)]
pub struct FakeTelegram {
    token: Token,
    username: Arc<str>,
    journal: Arc<Mutex<State>>,
    world: Arc<Mutex<World>>,
    latency: Arc<Mutex<Duration>>,
}

impl Default for FakeTelegram {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeTelegram {
    #[must_use]
    pub fn new() -> Self {
        let token = Token::parse(TOKEN)
            .expect("the built-in test token has the `<bot id>:<secret>` format");
        Self::with_bot(token, USERNAME)
    }

    #[must_use]
    pub fn with_bot(token: Token, username: impl Into<String>) -> Self {
        let username = username.into();
        let me = bot_user(token.bot_id().0, &username);
        Self {
            token,
            username: username.into(),
            journal: Arc::new(Mutex::new(State::new([]))),
            world: Arc::new(Mutex::new(World::new(me))),
            latency: Arc::new(Mutex::new(Duration::ZERO)),
        }
    }

    pub fn set_latency(&self, latency: impl Into<Duration>) {
        *self.latency.lock().unwrap_or_else(PoisonError::into_inner) = latency.into();
    }

    fn latency(&self) -> Duration {
        *self.latency.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn token(&self) -> Token {
        self.token.clone()
    }

    pub fn me(&self) -> User {
        serde_json::from_value(bot_user(self.token.bot_id().0, &self.username))
            .expect("the fake bot user carries every required field of a Bot API user")
    }

    pub fn journal(&self) -> Journal {
        Journal::new(Arc::clone(&self.journal))
    }

    pub fn script(&self, response: MockResponse) -> Result<(), MockError> {
        self.journal
            .lock()
            .map(|mut state| state.enqueue(response))
            .map_err(|_| MockError::Poisoned)
    }

    #[track_caller]
    pub fn expect_script(&self, response: MockResponse) {
        let method = response.method;
        if let Err(error) = self.script(response) {
            panic!("failed to script the {method} response: {error}");
        }
    }

    fn world(&self) -> MutexGuard<'_, World> {
        self.world.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn record(
        &self,
        request: RecordedRequest,
    ) -> Result<Option<Result<HttpResponse, TransportError>>, TransportError> {
        let mut state = self.journal.lock().map_err(poisoned)?;
        let method = request.method();
        state.requests.push(request);
        Ok(state.take_scripted(method))
    }

    fn answer(&self, request: HttpRequest) -> Result<HttpResponse, TransportError> {
        let parameters = parameters(&request.body);
        let scripted = self.record(RecordedRequest::Api {
            method: request.method,
            body: request.body,
        })?;
        if let Some(outcome) = scripted {
            return outcome;
        }
        Ok(envelope(self.world().respond(request.method, &parameters)))
    }

    fn downloaded(&self, request: DownloadRequest) -> Result<HttpResponse, TransportError> {
        self.record(RecordedRequest::Download(request))?
            .unwrap_or_else(|| {
                Err(TransportError::permanent(MockError::Exhausted {
                    method: "download",
                }))
            })
    }
}

#[cfg(feature = "dispatch")]
impl FakeTelegram {
    pub(crate) fn inline_message_id(&self, message: &paperplane_types::Message) -> Option<String> {
        self.world().inline_message_id(
            message.chat.id.0,
            message.ephemeral_message_id.unwrap_or(message.message_id),
        )
    }

    pub(crate) fn inline_chat_id(&self, id: &str) -> Option<paperplane_types::ChatId> {
        self.world()
            .inline_chat_id(id)
            .map(paperplane_types::ChatId)
    }

    pub(crate) fn observe(&self, update: &paperplane_types::Update) {
        if let paperplane_types::UpdateKind::CallbackQuery(callback) = &update.kind {
            self.world()
                .observe_callback(callback.id.clone(), stored(callback));
        }
    }

    pub(crate) fn admit(&self, chat: &paperplane_types::Chat) {
        self.world().admit(chat.id.0, stored(chat));
    }

    pub(crate) fn allocate_chat_id(&self) -> paperplane_types::ChatId {
        paperplane_types::ChatId(self.world().allocate_chat_id())
    }

    pub(crate) fn receive(
        &self,
        chat_id: paperplane_types::ChatId,
        compose: impl FnOnce(i64) -> paperplane_types::Message,
    ) -> paperplane_types::Message {
        let mut world = self.world();
        let message_id = world.next_message_id(chat_id.0);
        let message = compose(message_id);
        world.remember(chat_id.0, message_id, stored(&message));
        message
    }

    pub(crate) fn history(
        &self,
        chat_id: paperplane_types::ChatId,
        user_id: Option<paperplane_types::UserId>,
    ) -> Vec<Value> {
        self.world().history(chat_id.0, user_id.map(|id| id.0))
    }
}

impl Transport for FakeTelegram {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        let latency = self.latency();
        let answer = self.answer(request);
        Box::pin(async move {
            if !latency.is_zero() {
                tokio::time::sleep(latency).await;
            }
            answer
        })
    }

    fn download<'a>(
        &'a self,
        request: DownloadRequest,
        writer: &'a mut (dyn AsyncWrite + Unpin + Send),
    ) -> DownloadFuture<'a> {
        Box::pin(async move { write_download(self.downloaded(request)?, writer).await })
    }
}

impl fmt::Debug for FakeTelegram {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FakeTelegram")
            .field("journal", &self.journal())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::{Answer, FakeTelegram, answer, form_value};
    use serde_json::json;

    #[test]
    fn the_built_in_token_belongs_to_the_built_in_bot_user() {
        let telegram = FakeTelegram::new();
        assert_eq!(telegram.token().bot_id(), telegram.me().id);
        assert!(telegram.me().is_bot);
    }

    #[test]
    fn a_custom_bot_takes_its_identity_from_the_token() {
        let telegram = FakeTelegram::with_bot("100:shop-secret".parse().unwrap(), "shop_bot");
        assert_eq!(telegram.token().bot_id(), telegram.me().id);
        assert_eq!(telegram.me().id.0, 100);
        assert_eq!(telegram.me().username.as_deref(), Some("shop_bot"));
    }

    #[test]
    fn generated_answers_follow_the_declared_return_types() {
        assert_eq!(answer("sendMessage"), Some(Answer::Message));
        assert_eq!(answer("editMessageText"), Some(Answer::MessageOrTrue));
        assert_eq!(answer("sendMediaGroup"), Some(Answer::Messages));
        assert_eq!(answer("copyMessage"), Some(Answer::MessageId));
        assert_eq!(answer("copyMessages"), Some(Answer::MessageIds));
        assert_eq!(answer("deleteMessage"), Some(Answer::True));
        assert_eq!(answer("getMe"), Some(Answer::User));
        assert_eq!(answer("getChat"), Some(Answer::Other));
        assert_eq!(answer("inventedMethod"), None);
    }

    #[test]
    fn form_fields_decode_as_json_except_free_text() {
        assert_eq!(form_value("chat_id", "42"), json!(42));
        assert_eq!(form_value("chat_id", "@news"), json!("@news"));
        assert_eq!(
            form_value("media", "[{\"type\":\"photo\"}]"),
            json!([{"type":"photo"}])
        );
        assert_eq!(form_value("caption", "42"), json!("42"));
    }
}
