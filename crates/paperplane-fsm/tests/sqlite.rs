#![cfg(feature = "sqlite")]

#[path = "support/dispatcher.rs"]
mod dispatcher;
mod support;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use paperplane_fsm::{SqliteStorage, SqliteStorageError, Storage, StorageError, StorageKey};
use paperplane_types::UserId;
use rusqlite::Connection;
use serde_json::json;
use tokio::sync::Barrier;
use tokio::task::JoinSet;

fn database() -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("fsm.sqlite");
    (directory, path)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn sqlite_passes_the_shared_storage_and_dispatcher_contracts() {
    support::storage_contract(SqliteStorage::connect(":memory:").await.unwrap()).await;
    dispatcher::dispatcher_contract(SqliteStorage::connect(":memory:").await.unwrap()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn independent_file_connections_serialize_updates_and_preserve_saved_fields() {
    let (_directory, path) = database();
    let (first, second) =
        tokio::join!(SqliteStorage::connect(&path), SqliteStorage::connect(&path));
    let first = first.unwrap();
    let second = second.unwrap();
    let key = StorageKey::new(UserId(42));
    first.set_state(&key, Some("Signup:Name")).await.unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let mut tasks = JoinSet::new();
    for index in 0..100 {
        let storage = if index % 2 == 0 {
            first.clone()
        } else {
            second.clone()
        };
        let calls = Arc::clone(&calls);
        tasks.spawn(async move {
            storage
                .update_data(&StorageKey::new(UserId(42)), move |value| {
                    calls.fetch_add(1, Ordering::SeqCst);
                    let count = value.map_or(0, |value| value.as_u64().unwrap());
                    Ok(Some(json!(count + 1)))
                })
                .await
                .unwrap();
        });
    }
    while let Some(task) = tasks.join_next().await {
        task.unwrap();
    }
    assert_eq!(calls.load(Ordering::SeqCst), 100);
    assert_eq!(first.get_data(&key).await.unwrap(), Some(json!(100)));
    assert_eq!(
        first.get_state(&key).await.unwrap().as_deref(),
        Some("Signup:Name")
    );
    let cloned = first.clone();
    first.close().await.unwrap();
    assert!(matches!(
        cloned.get_data(&key).await,
        Err(StorageError::Closed)
    ));
    assert_eq!(second.get_data(&key).await.unwrap(), Some(json!(100)));
    second.close().await.unwrap();
    let reopened = SqliteStorage::connect(&path).await.unwrap();
    assert_eq!(
        reopened.get_state(&key).await.unwrap().as_deref(),
        Some("Signup:Name")
    );
    assert_eq!(reopened.get_data(&key).await.unwrap(), Some(json!(100)));
    reopened.clear(&key).await.unwrap();
    reopened.close().await.unwrap();
    let control = Connection::open(&path).unwrap();
    let rows: i64 = control
        .query_row("SELECT count(*) FROM paperplane_fsm_records", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(rows, 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn eight_concurrent_connections_migrate_a_new_database_once() {
    let (_directory, path) = database();
    let ready = Arc::new(Barrier::new(8));
    let mut tasks = JoinSet::new();
    for bot_id in 0..8 {
        let path = path.clone();
        let ready = Arc::clone(&ready);
        tasks.spawn(async move {
            ready.wait().await;
            let storage = SqliteStorage::connect(path).await.unwrap();
            storage
                .set_data(&StorageKey::new(UserId(bot_id)), Some(json!(bot_id)))
                .await
                .unwrap();
            storage.close().await.unwrap();
        });
    }
    while let Some(task) = tasks.join_next().await {
        task.unwrap();
    }
    let control = Connection::open(path).unwrap();
    let migrations: i64 = control
        .query_row(
            "SELECT count(*) FROM paperplane_fsm_migrations",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let records: i64 = control
        .query_row("SELECT count(*) FROM paperplane_fsm_records", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(migrations, 1);
    assert_eq!(records, 8);
}

#[tokio::test]
async fn connect_preserves_the_existing_database_journal_mode() {
    for mode in ["DELETE", "WAL"] {
        let (_directory, path) = database();
        let control = Connection::open(&path).unwrap();
        let selected: String = control
            .query_row(&format!("PRAGMA journal_mode = {mode}"), [], |row| {
                row.get(0)
            })
            .unwrap();
        drop(control);
        let storage = SqliteStorage::connect(&path).await.unwrap();
        let control = Connection::open(&path).unwrap();
        let actual: String = control
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .unwrap();
        assert_eq!(actual, selected);
        storage
            .set_data(&StorageKey::new(UserId(42)), Some(json!(7)))
            .await
            .unwrap();
        storage.close().await.unwrap();
    }
}

#[tokio::test]
async fn update_data_accepts_a_borrowing_fn_once_and_empty_records_are_removed() {
    let storage = SqliteStorage::connect(":memory:").await.unwrap();
    let key = StorageKey::new(UserId(42));
    let name = String::from("Иван");
    let mut calls = 0;
    let value = storage
        .update_data(&key, |_| {
            calls += 1;
            Ok(Some(json!({"name":name})))
        })
        .await
        .unwrap();
    assert_eq!(calls, 1);
    assert_eq!(value, Some(json!({"name":"Иван"})));
    storage.set_data(&key, None).await.unwrap();
    assert_eq!(storage.get_data(&key).await.unwrap(), None);
    storage.close().await.unwrap();
}

#[tokio::test]
async fn separate_memory_connections_are_isolated_and_close_rejects_callbacks() {
    let first = SqliteStorage::connect(":memory:").await.unwrap();
    let second = SqliteStorage::connect(":memory:").await.unwrap();
    let key = StorageKey::new(UserId(42));
    first.set_data(&key, Some(json!(7))).await.unwrap();
    assert_eq!(second.get_data(&key).await.unwrap(), None);
    first.close().await.unwrap();
    let calls = AtomicUsize::new(0);
    let error = first
        .update_data(&key, |_| {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(Some(json!(8)))
        })
        .await
        .unwrap_err();
    assert!(matches!(error, StorageError::Closed));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(second.get_data(&key).await.unwrap(), None);
    second.close().await.unwrap();
}

#[tokio::test]
async fn invalid_json_preserves_its_source_and_does_not_invoke_the_callback() {
    let (_directory, path) = database();
    let storage = SqliteStorage::connect(&path).await.unwrap();
    let key = StorageKey::new(UserId(42));
    storage.set_state(&key, Some("Signup:Name")).await.unwrap();
    storage.set_data(&key, Some(json!(7))).await.unwrap();
    let control = Connection::open(&path).unwrap();
    control
        .execute("UPDATE paperplane_fsm_records SET data = '{invalid'", [])
        .unwrap();
    let error = storage
        .update_data(&key, |_| panic!("invalid JSON must not reach the callback"))
        .await
        .unwrap_err();
    let source = std::error::Error::source(&error).unwrap();
    assert!(matches!(
        source.downcast_ref::<SqliteStorageError>(),
        Some(SqliteStorageError::Json { .. })
    ));
    assert!(
        std::error::Error::source(source)
            .unwrap()
            .is::<serde_json::Error>()
    );
    let original: String = control
        .query_row("SELECT data FROM paperplane_fsm_records", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(original, "{invalid");
    storage.set_data(&key, None).await.unwrap();
    assert_eq!(
        storage.get_state(&key).await.unwrap().as_deref(),
        Some("Signup:Name")
    );
    storage.close().await.unwrap();
}

#[tokio::test]
async fn migrations_preserve_application_schema_and_reject_changed_scripts() {
    let (_directory, path) = database();
    let control = Connection::open(&path).unwrap();
    control.execute_batch("CREATE TABLE _sqlx_migrations (application_record TEXT NOT NULL); INSERT INTO _sqlx_migrations VALUES ('keep'); PRAGMA user_version = 77;").unwrap();
    let storage = SqliteStorage::connect(&path).await.unwrap();
    let key = StorageKey::new(UserId(42));
    storage.set_data(&key, Some(json!(7))).await.unwrap();
    let application: String = control
        .query_row(
            "SELECT application_record FROM _sqlx_migrations",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(application, "keep");
    let version: i64 = control
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 77);
    let migrations: i64 = control
        .query_row(
            "SELECT count(*) FROM paperplane_fsm_migrations",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(migrations, 1);
    control
        .execute(
            "UPDATE paperplane_fsm_migrations SET script = 'changed'",
            [],
        )
        .unwrap();
    let error = SqliteStorage::connect(&path).await.unwrap_err();
    assert!(matches!(
        std::error::Error::source(&error)
            .unwrap()
            .downcast_ref::<SqliteStorageError>(),
        Some(SqliteStorageError::MigrationMismatch { version: 1 })
    ));
    assert_eq!(storage.get_data(&key).await.unwrap(), Some(json!(7)));
    storage.close().await.unwrap();
}

#[tokio::test]
async fn newer_migration_versions_are_rejected_without_changing_records() {
    let (_directory, path) = database();
    let storage = SqliteStorage::connect(&path).await.unwrap();
    let key = StorageKey::new(UserId(42));
    storage.set_data(&key, Some(json!(7))).await.unwrap();
    let control = Connection::open(&path).unwrap();
    control
        .execute("UPDATE paperplane_fsm_migrations SET version = 2", [])
        .unwrap();
    let error = SqliteStorage::connect(&path).await.unwrap_err();
    assert!(matches!(
        std::error::Error::source(&error)
            .unwrap()
            .downcast_ref::<SqliteStorageError>(),
        Some(SqliteStorageError::MigrationMismatch { version: 2 })
    ));
    assert_eq!(storage.get_data(&key).await.unwrap(), Some(json!(7)));
    storage.close().await.unwrap();
}

#[tokio::test]
async fn database_open_failures_preserve_the_database_error_source() {
    let directory = tempfile::tempdir().unwrap();
    let error = SqliteStorage::connect(directory.path()).await.unwrap_err();
    let source = std::error::Error::source(&error).unwrap();
    assert!(matches!(
        source.downcast_ref::<SqliteStorageError>(),
        Some(SqliteStorageError::Database { .. })
    ));
    assert!(
        std::error::Error::source(source)
            .unwrap()
            .is::<rusqlite::Error>()
    );
}
