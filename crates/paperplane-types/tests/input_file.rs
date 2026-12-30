use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::Cursor;
use std::path::PathBuf;

use paperplane_types::{InputFile, UploadSource};
use tokio::io::AsyncReadExt;

fn hash(value: &InputFile) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn file_ids_and_urls_round_trip_as_plain_strings() {
    for (file, value) in [
        (InputFile::file_id("file-id"), "file-id"),
        (
            InputFile::url("https://example.org/a.jpg"),
            "https://example.org/a.jpg",
        ),
        (
            InputFile::url("http://example.org/a.jpg"),
            "http://example.org/a.jpg",
        ),
    ] {
        assert_eq!(
            serde_json::to_value(&file).unwrap(),
            serde_json::json!(value)
        );
        assert_eq!(
            serde_json::from_value::<InputFile>(serde_json::json!(value)).unwrap(),
            file
        );
        assert_eq!(InputFile::from(value), file);
        assert_eq!(InputFile::from(value.to_owned()), file);
    }
    for value in [
        serde_json::json!(7),
        serde_json::json!({}),
        serde_json::Value::Null,
    ] {
        assert!(serde_json::from_value::<InputFile>(value).is_err());
    }
}

#[test]
fn bytes_and_paths_keep_their_name_and_source_without_eager_io() {
    let data = vec![0, 1, 2, 255];
    let file = InputFile::bytes("image.bin", data.clone());
    let InputFile::Upload {
        name,
        source: UploadSource::Bytes(bytes),
    } = &file
    else {
        panic!("expected bytes upload")
    };
    assert_eq!(name, "image.bin");
    assert_eq!(bytes.as_ref(), data);
    assert_eq!(file, file.clone());
    assert_eq!(file, InputFile::bytes("image.bin", data));
    assert_ne!(file, InputFile::bytes("other.bin", vec![0, 1, 2, 255]));
    let path = PathBuf::from("absent-directory").join("file.bin");
    let InputFile::Upload {
        name,
        source: UploadSource::Path(source),
    } = InputFile::path(&path)
    else {
        panic!("expected path upload")
    };
    assert_eq!(name, "file.bin");
    assert_eq!(source, path);
}

#[test]
fn uploads_cannot_silently_serialize_without_multipart_preparation() {
    for file in [
        InputFile::bytes("file.bin", vec![1, 2]),
        InputFile::path("absent.bin"),
    ] {
        let error = serde_json::to_string(&file).unwrap_err();
        assert!(error.to_string().contains("multipart"));
    }
}

#[tokio::test]
async fn cloned_reader_uploads_share_one_consumption_and_keep_stable_identity() {
    let file = InputFile::reader("stream.bin", Cursor::new(vec![1, 2, 3]));
    let cloned = file.clone();
    let before = hash(&file);
    assert_eq!(file, cloned);
    assert_ne!(
        file,
        InputFile::reader("stream.bin", Cursor::new(vec![1, 2, 3]))
    );
    let InputFile::Upload {
        source: UploadSource::Reader(reader),
        ..
    } = &file
    else {
        panic!("expected reader")
    };
    let InputFile::Upload {
        source: UploadSource::Reader(cloned_reader),
        ..
    } = &cloned
    else {
        panic!("expected cloned reader")
    };
    let mut stream = reader.take().await.unwrap();
    let mut bytes = vec![];
    stream.read_to_end(&mut bytes).await.unwrap();
    assert_eq!(bytes, [1, 2, 3]);
    assert!(cloned_reader.take().await.is_err());
    assert_eq!(hash(&file), before);
    assert_eq!(file, cloned);
    assert!(
        serde_json::to_value(file)
            .unwrap_err()
            .to_string()
            .contains("multipart")
    );
}

#[tokio::test]
async fn competing_reader_consumers_cannot_duplicate_the_stream() {
    let file = InputFile::reader("stream.bin", Cursor::new(vec![1]));
    let InputFile::Upload {
        source: UploadSource::Reader(reader),
        ..
    } = file
    else {
        panic!("expected reader")
    };
    let cloned = reader.clone();
    let (first, second) = tokio::join!(reader.take(), cloned.take());
    assert_eq!(usize::from(first.is_ok()) + usize::from(second.is_ok()), 1);
}

#[test]
fn reader_resources_live_until_the_last_upload_handle_is_dropped() {
    use std::pin::Pin;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::{Context, Poll};
    use tokio::io::{AsyncRead, ReadBuf};

    struct Reader(Arc<AtomicUsize>);

    impl AsyncRead for Reader {
        fn poll_read(
            self: Pin<&mut Self>,
            _: &mut Context<'_>,
            _: &mut ReadBuf<'_>,
        ) -> Poll<std::io::Result<()>> {
            Poll::Ready(Ok(()))
        }
    }
    impl Drop for Reader {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<InputFile>();
    let dropped = Arc::new(AtomicUsize::new(0));
    let file = InputFile::reader("stream.bin", Reader(dropped.clone()));
    let clone = file.clone();
    drop(file);
    assert_eq!(dropped.load(Ordering::SeqCst), 0);
    drop(clone);
    assert_eq!(dropped.load(Ordering::SeqCst), 1);
}
