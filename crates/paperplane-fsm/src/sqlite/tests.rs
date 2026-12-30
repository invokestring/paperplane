use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use paperplane_types::UserId;
use rusqlite::Connection;
use serde_json::json;

use super::SqliteStorage;
use crate::{Storage, StorageError, StorageKey};

#[tokio::test]
async fn writers_on_the_same_file_queue_in_order_without_blocking_readers() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("fsm.sqlite");
    let first = SqliteStorage::connect(&path).await.unwrap();
    let second = SqliteStorage::connect(&path).await.unwrap();
    let key = StorageKey::new(UserId(42));
    first.set_data(&key, Some(json!(0))).await.unwrap();

    let blocked = first.inner.lock().await;
    let mut earlier = std::pin::pin!(first.update_data(&key, |current| {
        assert_eq!(current, Some(json!(0)));
        Ok(Some(json!(1)))
    }));
    assert!(futures_util::poll!(&mut earlier).is_pending());
    let mut later = std::pin::pin!(second.set_data(&key, Some(json!(2))));
    assert!(futures_util::poll!(&mut later).is_pending());
    assert_eq!(second.get_data(&key).await.unwrap(), Some(json!(0)));

    drop(blocked);
    assert_eq!(earlier.await.unwrap(), Some(json!(1)));
    later.await.unwrap();
    assert_eq!(first.get_data(&key).await.unwrap(), Some(json!(2)));
}

#[tokio::test]
async fn cancelling_while_waiting_for_the_connection_does_not_invoke_the_callback() {
    let storage = SqliteStorage::connect(":memory:").await.unwrap();
    let key = StorageKey::new(UserId(42));
    let locked = storage.inner.lock().await;
    let calls = AtomicUsize::new(0);
    let mut operation = Box::pin(storage.update_data(&key, |_| {
        calls.fetch_add(1, Ordering::SeqCst);
        Ok(Some(json!(7)))
    }));
    assert!(futures_util::poll!(&mut operation).is_pending());
    drop(operation);
    drop(locked);
    assert_eq!(storage.get_data(&key).await.unwrap(), None);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    storage.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelling_a_database_lock_wait_rolls_back_before_close_finishes() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("fsm.sqlite");
    let storage = SqliteStorage::connect(&path).await.unwrap();
    let key = StorageKey::new(UserId(42));
    storage.set_state(&key, Some("Signup:Name")).await.unwrap();
    storage.set_data(&key, Some(json!(7))).await.unwrap();
    let control = Connection::open(&path).unwrap();
    control.execute_batch("BEGIN IMMEDIATE").unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let observed = Arc::clone(&calls);
    let writer = storage.clone();
    let operation = tokio::spawn(async move {
        writer
            .update_data(&StorageKey::new(UserId(42)), move |_| {
                observed.fetch_add(1, Ordering::SeqCst);
                Ok(Some(json!(8)))
            })
            .await
    });
    tokio::time::timeout(Duration::from_secs(5), async {
        while storage.inner.try_lock().is_ok() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    operation.abort();
    assert!(operation.await.unwrap_err().is_cancelled());
    let closing = storage.clone();
    let close = tokio::spawn(async move { closing.close().await });
    control.execute_batch("COMMIT").unwrap();
    close.await.unwrap().unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(matches!(
        storage.get_data(&key).await,
        Err(StorageError::Closed)
    ));
    let reopened = SqliteStorage::connect(&path).await.unwrap();
    assert_eq!(reopened.get_data(&key).await.unwrap(), Some(json!(7)));
    assert_eq!(
        reopened.get_state(&key).await.unwrap().as_deref(),
        Some("Signup:Name")
    );
    reopened.close().await.unwrap();
}

#[tokio::test]
async fn a_panicking_callback_rolls_back_and_releases_the_connection() {
    let storage = SqliteStorage::connect(":memory:").await.unwrap();
    let key = StorageKey::new(UserId(42));
    storage.set_data(&key, Some(json!(7))).await.unwrap();
    let writer = storage.clone();
    let operation = tokio::spawn(async move {
        writer
            .update_data(&StorageKey::new(UserId(42)), |_| panic!("callback failure"))
            .await
    });
    assert!(operation.await.unwrap_err().is_panic());
    assert_eq!(storage.get_data(&key).await.unwrap(), Some(json!(7)));
    storage.close().await.unwrap();
}
