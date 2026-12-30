use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex as SourceMutex};

use bytes::Bytes;
use futures_util::stream;
use paperplane_types::{FileReader, UploadReader, UploadSource};
use tempfile::TempPath;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufWriter, ReadBuf};
use tokio::sync::Mutex;
use tokio_util::io::StreamReader;
use tokio_util::sync::CancellationToken;

use crate::{HttpBody, TransportError};

const CHUNK_SIZE: usize = 32 * 1024;

pub(crate) struct ReplayBody {
    body: HttpBody,
    readers: Vec<Recording>,
}

struct Recording {
    index: usize,
    original: Arc<SourceMutex<Option<FileReader>>>,
    state: Arc<Mutex<ReaderState>>,
    failed: Arc<AtomicBool>,
}

struct ReaderState {
    original: Arc<SourceMutex<Option<FileReader>>>,
    writer: BufWriter<File>,
    path: TempPath,
    written: u64,
    pending: Option<Pending>,
    complete: bool,
}

struct Pending {
    bytes: Bytes,
    offset: usize,
}

struct AttemptReader {
    reader: File,
    state: Arc<Mutex<ReaderState>>,
    failed: Arc<AtomicBool>,
    cancel: CancellationToken,
    position: u64,
}

impl ReplayBody {
    pub(crate) async fn new(body: HttpBody, enabled: bool) -> Result<Self, TransportError> {
        let mut readers = Vec::new();
        if enabled && let HttpBody::Multipart(form) = &body {
            for (index, file) in form.files.iter().enumerate() {
                if let UploadSource::Reader(reader) = &file.source {
                    let original = reader.take().await.map_err(TransportError::permanent)?;
                    let original = Arc::new(SourceMutex::new(Some(original)));
                    let temporary = tokio::task::spawn_blocking(|| {
                        tempfile::Builder::new()
                            .prefix("paperplane-retry-")
                            .tempfile()
                    })
                    .await
                    .map_err(TransportError::permanent)?
                    .map_err(TransportError::permanent)?;
                    let (writer, path) = temporary.into_parts();
                    readers.push(Recording {
                        index,
                        original: Arc::clone(&original),
                        state: Arc::new(Mutex::new(ReaderState {
                            original,
                            writer: BufWriter::with_capacity(CHUNK_SIZE, File::from_std(writer)),
                            path,
                            written: 0,
                            pending: None,
                            complete: false,
                        })),
                        failed: Arc::new(AtomicBool::new(false)),
                    });
                }
            }
        }
        Ok(Self { body, readers })
    }

    pub(crate) fn can_retry(&self) -> bool {
        self.readers
            .iter()
            .all(|recording| !recording.failed.load(Ordering::SeqCst))
    }

    pub(crate) async fn attempt(
        &self,
        cancel: &CancellationToken,
    ) -> Result<HttpBody, TransportError> {
        let mut body = self.body.clone();
        if let HttpBody::Multipart(form) = &mut body {
            for recording in &self.readers {
                let path = recording.state.lock().await.path.to_path_buf();
                let reader = File::open(path).await.map_err(TransportError::permanent)?;
                let attempt = AttemptReader {
                    reader,
                    state: Arc::clone(&recording.state),
                    failed: Arc::clone(&recording.failed),
                    cancel: cancel.clone(),
                    position: 0,
                };
                let chunks = stream::try_unfold(attempt, |mut attempt| async move {
                    let cancel = attempt.cancel.clone();
                    let result = tokio::select! {
                        biased;
                        () = cancel.cancelled() => Ok(None),
                        result = attempt.chunk() => result,
                    };
                    match result {
                        Ok(Some(bytes)) => Ok(Some((bytes, attempt))),
                        Ok(None) => Ok(None),
                        Err(error) => {
                            attempt.failed.store(true, Ordering::SeqCst);
                            Err(error)
                        }
                    }
                });
                form.files[recording.index].source =
                    UploadSource::Reader(UploadReader::new(StreamReader::new(Box::pin(chunks))));
            }
        }
        Ok(body)
    }
}

impl Drop for ReplayBody {
    fn drop(&mut self) {
        for recording in &self.readers {
            drop(
                recording
                    .original
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .take(),
            );
        }
    }
}

impl ReaderState {
    async fn finish_pending(&mut self) -> io::Result<()> {
        while let Some(pending) = &mut self.pending {
            let count = self.writer.write(&pending.bytes[pending.offset..]).await?;
            if count == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "retry spool stopped accepting data",
                ));
            }
            pending.offset += count;
            if pending.offset == pending.bytes.len() {
                let count = u64::try_from(pending.bytes.len()).map_err(io::Error::other)?;
                self.written = self
                    .written
                    .checked_add(count)
                    .ok_or_else(|| io::Error::other("upload exceeds retry offset range"))?;
                self.pending = None;
            }
        }
        Ok(())
    }
}

impl AttemptReader {
    async fn chunk(&mut self) -> io::Result<Option<Bytes>> {
        let mut state = self.state.lock().await;
        state.finish_pending().await?;
        let bytes = if self.position < state.written {
            state.writer.flush().await?;
            let remaining = state.written - self.position;
            let capacity = usize::try_from(
                remaining.min(u64::try_from(CHUNK_SIZE).map_err(io::Error::other)?),
            )
            .map_err(io::Error::other)?;
            let mut bytes = vec![0; capacity];
            let count = self.reader.read(&mut bytes).await?;
            if count == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "retry spool ended before its recorded offset",
                ));
            }
            bytes.truncate(count);
            Bytes::from(bytes)
        } else if state.complete {
            return Ok(None);
        } else {
            let mut bytes = vec![0; CHUNK_SIZE];
            let count = std::future::poll_fn(|context| {
                let mut original = state
                    .original
                    .lock()
                    .map_err(|_| io::Error::other("upload source lock was poisoned"))?;
                let Some(reader) = original.as_mut() else {
                    return std::task::Poll::Ready(Ok(0));
                };
                let mut buffer = ReadBuf::new(&mut bytes);
                reader
                    .as_mut()
                    .poll_read(context, &mut buffer)
                    .map_ok(|()| buffer.filled().len())
            })
            .await?;
            if count == 0 {
                state.complete = true;
                return Ok(None);
            }
            bytes.truncate(count);
            let bytes = Bytes::from(bytes);
            state.pending = Some(Pending {
                bytes: bytes.clone(),
                offset: 0,
            });
            state.finish_pending().await?;
            bytes
        };
        self.position = self
            .position
            .checked_add(u64::try_from(bytes.len()).map_err(io::Error::other)?)
            .ok_or_else(|| io::Error::other("upload exceeds retry offset range"))?;
        Ok(Some(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Multipart, MultipartFile};

    struct Broken;

    impl tokio::io::AsyncRead for Broken {
        fn poll_read(
            self: std::pin::Pin<&mut Self>,
            _: &mut std::task::Context<'_>,
            _: &mut tokio::io::ReadBuf<'_>,
        ) -> std::task::Poll<io::Result<()>> {
            std::task::Poll::Ready(Err(io::Error::other("source failed")))
        }
    }

    #[tokio::test]
    async fn a_failed_source_prevents_retrying_a_truncated_recording() {
        let source = UploadSource::Reader(UploadReader::new(Broken));
        let body = HttpBody::Multipart(Multipart::new(
            [],
            [MultipartFile::new("file", "file.bin", source)],
        ));
        let replay = ReplayBody::new(body, true).await.unwrap();
        let HttpBody::Multipart(form) = replay.attempt(&CancellationToken::new()).await.unwrap()
        else {
            panic!("expected multipart")
        };
        let UploadSource::Reader(reader) = &form.files[0].source else {
            panic!("expected reader")
        };
        let mut stream = reader.take().await.unwrap();
        assert!(replay.can_retry());
        let error = stream.read_to_end(&mut Vec::new()).await.unwrap_err();
        assert_eq!(error.to_string(), "source failed");
        assert!(!replay.can_retry());
    }

    #[tokio::test]
    async fn retry_spool_is_removed_when_its_last_reader_is_dropped() {
        let source = UploadSource::Reader(UploadReader::new(std::io::Cursor::new(
            b"saved prefix and tail",
        )));
        let body = HttpBody::Multipart(Multipart::new(
            [],
            [MultipartFile::new("file", "file.bin", source)],
        ));
        let replay = ReplayBody::new(body, true).await.unwrap();
        let path = replay.readers[0].state.lock().await.path.to_path_buf();
        assert!(path.exists());
        let cancel = CancellationToken::new();
        let HttpBody::Multipart(form) = replay.attempt(&cancel).await.unwrap() else {
            panic!("expected multipart")
        };
        let UploadSource::Reader(reader) = &form.files[0].source else {
            panic!("expected reader")
        };
        let mut stream = reader.take().await.unwrap();
        let mut prefix = [0; 5];
        stream.read_exact(&mut prefix).await.unwrap();
        assert_eq!(&prefix, b"saved");
        cancel.cancel();
        drop(replay);
        assert!(path.exists());
        drop(stream);
        assert!(!path.exists());
    }
}
