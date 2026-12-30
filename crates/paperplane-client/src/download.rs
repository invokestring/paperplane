use std::error::Error as StdError;
use std::io;
use std::path::{Component, Path, PathBuf};

use paperplane_types::File;
use tokio::io::{AsyncWrite, AsyncWriteExt};
use url::Url;

use crate::{Bot, DownloadRequest, Error, Token, Transport, TransportError};

pub(crate) async fn download<W: AsyncWrite + Unpin + Send>(
    transport: &dyn Transport,
    api_url: &str,
    token: &Token,
    file: &File,
    mut writer: W,
) -> Result<(), Error> {
    let path = file
        .file_path
        .as_deref()
        .filter(|path| !path.is_empty())
        .ok_or_else(|| {
            local_error(io::Error::new(
                io::ErrorKind::InvalidInput,
                "file has no download path",
            ))
        })?;
    if serves_local_files(api_url) && Path::new(path).is_absolute() {
        let mut reader = tokio::fs::File::open(path).await.map_err(local_error)?;
        tokio::io::copy(&mut reader, &mut writer)
            .await
            .map_err(local_error)?;
    } else {
        let request = DownloadRequest::new(file_url(api_url, token, path)?);
        transport
            .download(request, &mut writer)
            .await
            .map_err(|source| Error::Transport {
                method: "download",
                source,
            })?;
    }
    writer.flush().await.map_err(local_error)
}

pub(crate) async fn download_to_path(
    bot: &Bot,
    file: &File,
    destination: PathBuf,
) -> Result<(), Error> {
    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let temporary = tokio::task::spawn_blocking(move || {
        tempfile::Builder::new()
            .prefix(".paperplane-download-")
            .tempfile_in(parent)
    })
    .await
    .map_err(local_error)?
    .map_err(local_error)?;
    let (writer, path) = temporary.into_parts();
    let writer = tokio::fs::File::from_std(writer);
    bot.download(file, writer).await?;
    tokio::task::spawn_blocking(move || path.persist(destination).map_err(|error| error.error))
        .await
        .map_err(local_error)?
        .map_err(local_error)?;
    Ok(())
}

fn serves_local_files(api_url: &str) -> bool {
    api_url.trim_end_matches('/') != crate::PRODUCTION_API_URL
}

fn file_url(api_url: &str, token: &Token, path: &str) -> Result<String, Error> {
    if Path::new(path)
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(local_error(io::Error::new(
            io::ErrorKind::InvalidInput,
            "download path must contain only relative file components",
        )));
    }
    let mut url = Url::parse(api_url).map_err(local_error)?;
    url.set_query(None);
    url.set_fragment(None);
    url.path_segments_mut()
        .map_err(|()| {
            local_error(io::Error::new(
                io::ErrorKind::InvalidInput,
                "API URL must support path segments",
            ))
        })?
        .pop_if_empty()
        .push("file")
        .push(&format!("bot{}", token.expose_secret()))
        .extend(path.split('/'));
    Ok(url.into())
}

fn local_error(source: impl StdError + Send + Sync + 'static) -> Error {
    Error::Transport {
        method: "download",
        source: TransportError::permanent(source),
    }
}
