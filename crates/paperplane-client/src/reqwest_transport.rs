use std::io;

use bytes::Bytes;
use paperplane_types::UploadSource;
use reqwest::header::{CONTENT_TYPE, HeaderValue};
use reqwest::multipart::{Form, Part};
use tokio::io::{AsyncWrite, AsyncWriteExt};
use tokio_util::io::ReaderStream;

use crate::{
    DownloadFuture, DownloadRequest, HttpBody, HttpRequest, HttpResponse, Multipart, Transport,
    TransportError, TransportFuture,
};

const JSON: HeaderValue = HeaderValue::from_static("application/json");

#[derive(Debug, Clone, Default)]
pub struct ReqwestTransport {
    client: reqwest::Client,
}

impl ReqwestTransport {
    #[must_use]
    pub fn new(client: reqwest::Client) -> Self {
        Self { client }
    }
}

impl Transport for ReqwestTransport {
    fn download<'a>(
        &'a self,
        request: DownloadRequest,
        writer: &'a mut (dyn AsyncWrite + Unpin + Send),
    ) -> DownloadFuture<'a> {
        Box::pin(async move {
            let mut response = self
                .client
                .get(request.url)
                .send()
                .await
                .map_err(redacted)?
                .error_for_status()
                .map_err(redacted)?;
            while let Some(chunk) = response.chunk().await.map_err(redacted)? {
                writer
                    .write_all(&chunk)
                    .await
                    .map_err(TransportError::permanent)?;
            }
            Ok(())
        })
    }

    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        Box::pin(async move {
            let builder = self.client.post(request.url);
            let builder = match request.body {
                HttpBody::Json(bytes) => builder.header(CONTENT_TYPE, JSON).body(bytes),
                HttpBody::Multipart(form) => builder.multipart(multipart(form).await?),
            };
            let response = builder.send().await.map_err(redacted)?;
            let status = response.status().as_u16();
            let body = response.bytes().await.map_err(redacted)?;
            Ok(HttpResponse {
                status,
                body: body.to_vec(),
            })
        })
    }
}

async fn multipart(form: Multipart) -> Result<Form, TransportError> {
    let mut encoded = Form::new();
    for (name, value) in form.fields {
        encoded = encoded.text(name, value);
    }
    for file in form.files {
        let body = match file.source {
            UploadSource::Bytes(bytes) => reqwest::Body::from(Bytes::from_owner(bytes)),
            UploadSource::Path(path) => {
                let reader = tokio::fs::File::open(path)
                    .await
                    .map_err(TransportError::permanent)?;
                reqwest::Body::wrap_stream(ReaderStream::new(reader))
            }
            UploadSource::Reader(reader) => {
                let reader = reader.take().await.map_err(TransportError::permanent)?;
                reqwest::Body::wrap_stream(ReaderStream::new(reader))
            }
            _ => {
                return Err(TransportError::permanent(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "unsupported upload source",
                )));
            }
        };
        encoded = encoded.part(file.name, Part::stream(body).file_name(file.filename));
    }
    Ok(encoded)
}

fn redacted(error: reqwest::Error) -> TransportError {
    if error.is_builder() {
        TransportError::permanent(error.without_url())
    } else {
        TransportError::new(error.without_url())
    }
}
