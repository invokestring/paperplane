use std::fmt;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::io::AsyncRead;
use tokio::sync::Mutex;

pub type FileReader = Pin<Box<dyn AsyncRead + Send>>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InputFile {
    FileId(String),
    Url(String),
    Upload { name: String, source: UploadSource },
}

#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UploadSource {
    Bytes(Arc<[u8]>),
    Path(PathBuf),
    Reader(UploadReader),
}

#[derive(Clone)]
pub struct UploadReader {
    inner: Arc<Mutex<Option<FileReader>>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("upload reader has already been consumed")]
#[non_exhaustive]
pub struct ReaderConsumed;

impl InputFile {
    #[must_use]
    pub fn file_id(id: impl Into<String>) -> Self {
        Self::FileId(id.into())
    }

    #[must_use]
    pub fn url(url: impl Into<String>) -> Self {
        Self::Url(url.into())
    }

    #[must_use]
    pub fn bytes(name: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Self::Upload {
            name: name.into(),
            source: UploadSource::Bytes(bytes.into().into()),
        }
    }

    #[must_use]
    pub fn path(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned();
        Self::Upload {
            name,
            source: UploadSource::Path(path),
        }
    }

    #[must_use]
    pub fn reader(name: impl Into<String>, reader: impl AsyncRead + Send + 'static) -> Self {
        Self::Upload {
            name: name.into(),
            source: UploadSource::Reader(UploadReader::new(reader)),
        }
    }
}

impl UploadReader {
    #[must_use]
    pub fn new(reader: impl AsyncRead + Send + 'static) -> Self {
        Self {
            inner: Arc::new(Mutex::new(Some(Box::pin(reader)))),
        }
    }

    pub async fn take(&self) -> Result<FileReader, ReaderConsumed> {
        self.inner.lock().await.take().ok_or(ReaderConsumed)
    }
}

impl fmt::Debug for UploadReader {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("UploadReader")
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for UploadSource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bytes(bytes) => formatter
                .debug_struct("Bytes")
                .field("len", &bytes.len())
                .finish(),
            Self::Path(path) => formatter.debug_tuple("Path").field(path).finish(),
            Self::Reader(reader) => reader.fmt(formatter),
        }
    }
}

impl PartialEq for UploadReader {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }
}

impl Eq for UploadReader {}

impl Hash for UploadReader {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.inner).hash(state);
    }
}

impl From<String> for InputFile {
    fn from(value: String) -> Self {
        if value.starts_with("https://") || value.starts_with("http://") {
            Self::Url(value)
        } else {
            Self::FileId(value)
        }
    }
}

impl From<&str> for InputFile {
    fn from(value: &str) -> Self {
        Self::from(value.to_owned())
    }
}

impl From<&String> for InputFile {
    fn from(value: &String) -> Self {
        Self::from(value.as_str())
    }
}

impl Serialize for InputFile {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            Self::FileId(value) | Self::Url(value) => serializer.serialize_str(value),
            Self::Upload { .. } => Err(serde::ser::Error::custom(
                "uploads require multipart preparation",
            )),
        }
    }
}

impl<'de> Deserialize<'de> for InputFile {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        String::deserialize(deserializer).map(Self::from)
    }
}
