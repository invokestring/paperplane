use std::error::Error as StdError;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use tokio::io::AsyncWrite;

use crate::HttpBody;

pub type TransportFuture<'a> =
    Pin<Box<dyn Future<Output = Result<HttpResponse, TransportError>> + Send + 'a>>;

pub type DownloadFuture<'a> = Pin<Box<dyn Future<Output = Result<(), TransportError>> + Send + 'a>>;

pub trait Transport: fmt::Debug + Send + Sync + 'static {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_>;

    fn download<'a>(
        &'a self,
        _request: DownloadRequest,
        _writer: &'a mut (dyn AsyncWrite + Unpin + Send),
    ) -> DownloadFuture<'a> {
        Box::pin(std::future::ready(Err(TransportError::permanent(
            std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "transport does not support file downloads",
            ),
        ))))
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DownloadRequest {
    pub url: String,
}

impl DownloadRequest {
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into() }
    }
}

impl fmt::Debug for DownloadRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DownloadRequest")
            .finish_non_exhaustive()
    }
}

pub struct HttpRequest {
    pub method: &'static str,
    pub url: String,
    pub body: HttpBody,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

#[derive(Debug, thiserror::Error)]
#[error("{source}")]
pub struct TransportError {
    #[source]
    source: Box<dyn StdError + Send + Sync>,
    retryable: bool,
}

impl TransportError {
    #[must_use]
    pub fn new(source: impl StdError + Send + Sync + 'static) -> Self {
        Self {
            source: Box::new(source),
            retryable: true,
        }
    }

    #[must_use]
    pub fn permanent(source: impl StdError + Send + Sync + 'static) -> Self {
        Self {
            source: Box::new(source),
            retryable: false,
        }
    }

    pub fn is_retryable(&self) -> bool {
        self.retryable
    }
}

impl fmt::Debug for HttpRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = formatter.debug_struct("HttpRequest");
        debug.field("method", &self.method);
        match &self.body {
            HttpBody::Json(bytes) => debug.field("body_len", &bytes.len()),
            HttpBody::Multipart(form) => debug
                .field("form_fields", &form.fields.len())
                .field("files", &form.files.len()),
        };
        debug.finish_non_exhaustive()
    }
}
