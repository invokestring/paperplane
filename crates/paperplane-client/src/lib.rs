mod bot;
mod callback;
mod defaults;
mod download;
mod draft;
mod envelope;
mod error;
mod managed_bot;
mod method;
mod multipart;
mod observe;
mod replay;
mod request;
#[cfg(feature = "reqwest")]
mod reqwest_transport;
mod retry;
#[cfg(feature = "throttle")]
mod throttle;
mod token;
mod transport;
mod visit;

pub use bot::{Bot, BotBuilder, BotFromEnvError, Environment, PRODUCTION_API_URL, TOKEN_ENV_VAR};
pub use callback::CallbackAnswerWatch;
pub use defaults::Defaults;
pub use draft::DraftWatch;
pub use error::{ApiError, ApiErrorKind, Error};
pub use managed_bot::ManagedBotError;
pub use method::Method;
pub use multipart::{HttpBody, Multipart, MultipartFile};
pub use request::Request;
#[cfg(feature = "reqwest")]
pub use reqwest_transport::ReqwestTransport;
pub use retry::Retry;
#[cfg(feature = "throttle")]
pub use throttle::{InvalidRate, Rate, Throttle};
pub use token::{InvalidToken, Token};
pub use transport::{
    DownloadFuture, DownloadRequest, HttpRequest, HttpResponse, Transport, TransportError,
    TransportFuture,
};

include!("generated/methods.rs");
include!("generated/bot.rs");
