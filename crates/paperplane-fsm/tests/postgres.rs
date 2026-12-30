#![cfg(feature = "postgres")]

#[path = "support/dispatcher.rs"]
mod dispatcher;
mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use paperplane_fsm::{PostgresStorage, PostgresStorageError, Storage, StorageError, StorageKey};
use paperplane_types::UserId;
use serde_json::json;
use sqlx_core::migrate::MigrateError;
use sqlx_core::query::query;
use sqlx_core::query_scalar::query_scalar;
use sqlx_postgres::PgPool;
use testcontainers::{Container, GenericImage, clients::Cli, core::WaitFor};
use tokio::task::JoinSet;

fn server(docker: &Cli) -> (Container<'_, GenericImage>, String) {
    let image = GenericImage::new("postgres", "17-alpine")
        .with_exposed_port(5432)
        .with_env_var("POSTGRES_PASSWORD", "paperplane-test-only")
        .with_wait_for(WaitFor::message_on_stderr("listening on IPv4 address"));
    let container = docker.run(image);
    let port = container.get_host_port_ipv4(5432);
    let url = format!("postgres://postgres:paperplane-test-only@127.0.0.1:{port}/postgres");
    (container, url)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires docker"]
async fn postgres_passes_the_shared_storage_and_dispatcher_contracts() {
    let docker = Cli::default();
    let (_container, url) = server(&docker);
    let storage = PostgresStorage::connect(&url).await.unwrap();
    support::storage_contract(storage).await;
    let storage = PostgresStorage::connect(&url).await.unwrap();
    dispatcher::dispatcher_contract(storage).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires docker"]
async fn independent_pools_serialize_updates_and_migrations_preserve_application_schema() {
    let docker = Cli::default();
    let (_container, url) = server(&docker);
    let control = PgPool::connect(&url).await.unwrap();
    query("CREATE TABLE public._sqlx_migrations (application_record TEXT NOT NULL)")
        .execute(&control)
        .await
        .unwrap();
    query("INSERT INTO public._sqlx_migrations VALUES ('keep')")
        .execute(&control)
        .await
        .unwrap();
    let (first, second) = tokio::join!(
        PostgresStorage::connect(&url),
        PostgresStorage::connect(&url)
    );
    let first = first.unwrap();
    let second = second.unwrap();
    let mut tasks = JoinSet::new();
    for index in 0..100 {
        let storage = if index % 2 == 0 {
            first.clone()
        } else {
            second.clone()
        };
        tasks.spawn(async move {
            storage
                .update_data(&StorageKey::new(UserId(42)), |value| {
                    let count = value.map_or(0, |value| value.as_u64().unwrap());
                    Ok(Some(json!(count + 1)))
                })
                .await
                .unwrap();
        });
    }
    while let Some(result) = tasks.join_next().await {
        result.unwrap();
    }
    let key = StorageKey::new(UserId(42));
    assert_eq!(first.get_data(&key).await.unwrap(), Some(json!(100)));
    first.set_state(&key, Some("Signup:Name")).await.unwrap();
    let clone = Arc::new(first.clone());
    first.close().await.unwrap();
    assert!(matches!(
        clone.get_data(&key).await,
        Err(StorageError::Closed)
    ));
    assert_eq!(second.get_data(&key).await.unwrap(), Some(json!(100)));
    second.close().await.unwrap();
    let reopened = PostgresStorage::connect(&url).await.unwrap();
    assert_eq!(
        reopened.get_state(&key).await.unwrap().as_deref(),
        Some("Signup:Name")
    );
    assert_eq!(reopened.get_data(&key).await.unwrap(), Some(json!(100)));
    let application: String =
        query_scalar("SELECT application_record FROM public._sqlx_migrations")
            .fetch_one(&control)
            .await
            .unwrap();
    assert_eq!(application, "keep");
    let migrations: i64 =
        query_scalar("SELECT count(*) FROM paperplane_fsm._sqlx_migrations WHERE success")
            .fetch_one(&control)
            .await
            .unwrap();
    assert_eq!(migrations, 1);
    reopened.clear(&key).await.unwrap();
    let empty: i64 = query_scalar("SELECT count(*) FROM paperplane_fsm.records")
        .fetch_one(&control)
        .await
        .unwrap();
    assert_eq!(empty, 0);
    reopened.close().await.unwrap();
    control.close().await;
}

#[tokio::test]
#[ignore = "requires docker"]
async fn cancellation_while_waiting_for_a_key_rolls_back_without_invoking_the_callback() {
    let docker = Cli::default();
    let (_container, url) = server(&docker);
    let storage = PostgresStorage::connect(&url).await.unwrap();
    let control = PgPool::connect(&url).await.unwrap();
    let key = StorageKey::new(UserId(42));
    let mut lock = control.begin().await.unwrap();
    query("SELECT pg_catalog.pg_advisory_xact_lock(pg_catalog.hashtextextended($1, 0))")
        .bind(serde_json::to_string(&key).unwrap())
        .execute(&mut *lock)
        .await
        .unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let observed = Arc::clone(&calls);
    let writer = storage.clone();
    let operation = tokio::spawn(async move {
        writer
            .update_data(&StorageKey::new(UserId(42)), move |_| {
                observed.fetch_add(1, Ordering::SeqCst);
                Ok(Some(json!(1)))
            })
            .await
    });
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let waiting: i64 = query_scalar("SELECT count(*) FROM pg_catalog.pg_stat_activity WHERE wait_event = 'advisory' AND query LIKE 'SELECT pg_catalog.pg_advisory_xact_lock%'")
                .fetch_one(&control).await.unwrap();
            if waiting > 0 { break; }
            tokio::task::yield_now().await;
        }
    }).await.unwrap();
    operation.abort();
    assert!(operation.await.unwrap_err().is_cancelled());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    lock.commit().await.unwrap();
    assert_eq!(storage.get_data(&key).await.unwrap(), None);
    storage
        .update_data(&key, |_| {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(Some(json!(2)))
        })
        .await
        .unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(storage.get_data(&key).await.unwrap(), Some(json!(2)));
    storage.close().await.unwrap();
    control.close().await;
}

#[tokio::test]
#[ignore = "requires docker"]
async fn invalid_json_and_changed_migration_checksums_preserve_sources_and_saved_data() {
    let docker = Cli::default();
    let (_container, url) = server(&docker);
    let storage = PostgresStorage::connect(&url).await.unwrap();
    let control = PgPool::connect(&url).await.unwrap();
    let key = StorageKey::new(UserId(42));
    storage.set_state(&key, Some("Signup:Name")).await.unwrap();
    storage.set_data(&key, Some(json!(7))).await.unwrap();
    query("UPDATE paperplane_fsm.records SET data = '{invalid'")
        .execute(&control)
        .await
        .unwrap();
    let error = storage
        .update_data(&key, |_| panic!("invalid JSON must not reach the callback"))
        .await
        .unwrap_err();
    let source = std::error::Error::source(&error).unwrap();
    assert!(matches!(
        source.downcast_ref::<PostgresStorageError>(),
        Some(PostgresStorageError::Json { .. })
    ));
    assert!(
        std::error::Error::source(source)
            .unwrap()
            .is::<serde_json::Error>()
    );
    let original: String = query_scalar("SELECT data FROM paperplane_fsm.records")
        .fetch_one(&control)
        .await
        .unwrap();
    assert_eq!(original, "{invalid");
    storage.set_data(&key, None).await.unwrap();
    assert_eq!(
        storage.get_state(&key).await.unwrap().as_deref(),
        Some("Signup:Name")
    );
    query("UPDATE paperplane_fsm._sqlx_migrations SET checksum = decode('00', 'hex')")
        .execute(&control)
        .await
        .unwrap();
    let error = PostgresStorage::connect(&url).await.unwrap_err();
    let source = std::error::Error::source(&error).unwrap();
    assert!(matches!(
        source.downcast_ref::<PostgresStorageError>(),
        Some(PostgresStorageError::Migration { .. })
    ));
    assert!(matches!(
        std::error::Error::source(source)
            .unwrap()
            .downcast_ref::<MigrateError>(),
        Some(MigrateError::VersionMismatch(1))
    ));
    assert_eq!(
        storage.get_state(&key).await.unwrap().as_deref(),
        Some("Signup:Name")
    );
    storage.close().await.unwrap();
    control.close().await;
}
