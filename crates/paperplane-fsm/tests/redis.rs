#![cfg(feature = "redis")]

#[path = "support/dispatcher.rs"]
mod dispatcher;
mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use paperplane_fsm::{RedisStorage, RedisStorageConfig, RedisStorageError, Storage, StorageKey};
use paperplane_types::{ChatId, UserId};
use serde_json::json;
use testcontainers::{Container, GenericImage, clients::Cli, core::WaitFor};

fn server(docker: &Cli) -> (Container<'_, GenericImage>, String) {
    let image = GenericImage::new("redis", "7.2.13-alpine")
        .with_exposed_port(6379)
        .with_wait_for(WaitFor::message_on_stdout("Ready to accept connections"));
    let container = docker.run(image);
    let port = container.get_host_port_ipv4(6379);
    let url = format!("redis://127.0.0.1:{port}/");
    (container, url)
}

fn key() -> StorageKey {
    StorageKey::new(UserId(42))
        .chat_id(ChatId(1))
        .user_id(UserId(7))
}

#[tokio::test]
async fn configuration_errors_are_reported_before_connecting() {
    for config in [
        RedisStorageConfig::default().pool_size(0),
        RedisStorageConfig::default().pool_size(1025),
        RedisStorageConfig::default().timeout(Duration::ZERO),
        RedisStorageConfig::default().state_ttl(Duration::ZERO),
        RedisStorageConfig::default().data_ttl(Duration::MAX),
    ] {
        let error = RedisStorage::connect("redis://127.0.0.1:1/", config)
            .await
            .unwrap_err();
        let source = std::error::Error::source(&error).unwrap();
        assert!(matches!(
            source.downcast_ref::<RedisStorageError>(),
            Some(RedisStorageError::Configuration { .. })
        ));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires docker"]
async fn redis_passes_the_shared_storage_contract() {
    let docker = Cli::default();
    let (_container, url) = server(&docker);
    let storage = RedisStorage::connect(&url, RedisStorageConfig::default().pool_size(4))
        .await
        .unwrap();
    support::storage_contract(storage).await;
    let storage = RedisStorage::connect(&url, RedisStorageConfig::default().prefix("dispatcher"))
        .await
        .unwrap();
    dispatcher::dispatcher_contract(storage).await;
}

#[tokio::test]
#[ignore = "requires docker"]
async fn state_and_data_expire_independently_and_updates_refresh_only_data() {
    let docker = Cli::default();
    let (_container, url) = server(&docker);
    let storage = RedisStorage::connect(
        &url,
        RedisStorageConfig::default()
            .prefix("ttl")
            .state_ttl(Duration::from_secs(5))
            .data_ttl(Duration::from_secs(30)),
    )
    .await
    .unwrap();
    let key = key();
    storage.set_state(&key, Some("Signup:Name")).await.unwrap();
    storage
        .set_data(&key, Some(json!({"count":1})))
        .await
        .unwrap();
    let client = redis::Client::open(url).unwrap();
    let mut connection = client.get_multiplexed_async_connection().await.unwrap();
    let keys: Vec<String> = redis::cmd("KEYS")
        .arg("ttl:*")
        .query_async(&mut connection)
        .await
        .unwrap();
    assert_eq!(keys.len(), 2);
    let state_key = keys.iter().find(|key| key.ends_with(":state")).unwrap();
    let data_key = keys.iter().find(|key| key.ends_with(":data")).unwrap();
    let state_ttl: i64 = redis::cmd("PTTL")
        .arg(state_key)
        .query_async(&mut connection)
        .await
        .unwrap();
    let data_ttl: i64 = redis::cmd("PTTL")
        .arg(data_key)
        .query_async(&mut connection)
        .await
        .unwrap();
    assert!((1..=5000).contains(&state_ttl));
    assert!((25000..=30000).contains(&data_ttl));
    let _: () = redis::cmd("PEXPIRE")
        .arg(data_key)
        .arg(1000)
        .query_async(&mut connection)
        .await
        .unwrap();
    storage
        .update_data(&key, |_| Ok(Some(json!(null))))
        .await
        .unwrap();
    let refreshed: i64 = redis::cmd("PTTL")
        .arg(data_key)
        .query_async(&mut connection)
        .await
        .unwrap();
    assert!((25000..=30000).contains(&refreshed));
    let _: () = redis::cmd("PEXPIRE")
        .arg(state_key)
        .arg(1)
        .query_async(&mut connection)
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while storage.get_state(&key).await.unwrap().is_some() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert_eq!(storage.get_data(&key).await.unwrap(), Some(json!(null)));
    let _: () = redis::cmd("PEXPIRE")
        .arg(data_key)
        .arg(1)
        .query_async(&mut connection)
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while storage.get_data(&key).await.unwrap().is_some() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    storage.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires docker"]
async fn independent_pools_detect_conflicts_without_repeating_the_callback() {
    let docker = Cli::default();
    let (_container, url) = server(&docker);
    let first = RedisStorage::connect(&url, RedisStorageConfig::default().pool_size(1))
        .await
        .unwrap();
    let second = RedisStorage::connect(&url, RedisStorageConfig::default())
        .await
        .unwrap();
    first.set_data(&key(), Some(json!(1))).await.unwrap();
    let (entered, ready) = tokio::sync::oneshot::channel();
    let (resume, wait) = std::sync::mpsc::channel();
    let calls = Arc::new(AtomicUsize::new(0));
    let observed = Arc::clone(&calls);
    let writer = first.clone();
    let task = tokio::spawn(async move {
        writer
            .update_data(&key(), move |current| {
                assert_eq!(current, Some(json!(1)));
                observed.fetch_add(1, Ordering::SeqCst);
                entered.send(()).unwrap();
                wait.recv_timeout(Duration::from_secs(10)).unwrap();
                Ok(Some(json!(2)))
            })
            .await
    });
    ready.await.unwrap();
    second.set_data(&key(), Some(json!(3))).await.unwrap();
    resume.send(()).unwrap();
    let error = task.await.unwrap().unwrap_err();
    assert!(matches!(
        std::error::Error::source(&error)
            .unwrap()
            .downcast_ref::<RedisStorageError>(),
        Some(RedisStorageError::Conflict)
    ));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(first.get_data(&key()).await.unwrap(), Some(json!(3)));
    let isolated = RedisStorage::connect(&url, RedisStorageConfig::default().prefix("other"))
        .await
        .unwrap();
    assert_eq!(isolated.get_data(&key()).await.unwrap(), None);
    first.close().await.unwrap();
    second.set_state(&key(), Some("still open")).await.unwrap();
    second.close().await.unwrap();
    isolated.close().await.unwrap();
}

#[tokio::test]
#[ignore = "requires docker"]
async fn pool_size_reconnects_between_operations_and_close_releases_every_connection() {
    let docker = Cli::default();
    let (_container, url) = server(&docker);
    let storage = RedisStorage::connect(&url, RedisStorageConfig::default().pool_size(3))
        .await
        .unwrap();
    let client = redis::Client::open(url).unwrap();
    let mut connection = client.get_multiplexed_async_connection().await.unwrap();
    let clients: String = redis::cmd("CLIENT")
        .arg("LIST")
        .query_async(&mut connection)
        .await
        .unwrap();
    assert_eq!(clients.lines().count(), 4);
    storage.set_data(&key(), Some(json!(7))).await.unwrap();
    let killed: usize = redis::cmd("CLIENT")
        .arg("KILL")
        .arg("TYPE")
        .arg("normal")
        .arg("SKIPME")
        .arg("yes")
        .query_async(&mut connection)
        .await
        .unwrap();
    assert_eq!(killed, 3);
    for _ in 0..3 {
        let error = storage.get_data(&key()).await.unwrap_err();
        assert!(matches!(
            std::error::Error::source(&error)
                .unwrap()
                .downcast_ref::<RedisStorageError>(),
            Some(RedisStorageError::Redis { .. })
        ));
    }
    for _ in 0..3 {
        assert_eq!(storage.get_data(&key()).await.unwrap(), Some(json!(7)));
    }
    let clients: String = redis::cmd("CLIENT")
        .arg("LIST")
        .query_async(&mut connection)
        .await
        .unwrap();
    assert_eq!(clients.lines().count(), 4);
    let clone = storage.clone();
    storage.close().await.unwrap();
    assert!(matches!(
        clone.get_data(&key()).await,
        Err(paperplane_fsm::StorageError::Closed)
    ));
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let clients: String = redis::cmd("CLIENT")
                .arg("LIST")
                .query_async(&mut connection)
                .await
                .unwrap();
            if clients.lines().count() == 1 {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    clone.close().await.unwrap();
}

#[tokio::test]
#[ignore = "requires docker"]
async fn corrupt_json_keeps_the_original_record_and_discards_the_watched_connection() {
    let docker = Cli::default();
    let (_container, url) = server(&docker);
    let storage = RedisStorage::connect(&url, RedisStorageConfig::default().pool_size(1))
        .await
        .unwrap();
    storage.set_data(&key(), Some(json!(7))).await.unwrap();
    let client = redis::Client::open(url).unwrap();
    let mut connection = client.get_multiplexed_async_connection().await.unwrap();
    let keys: Vec<String> = redis::cmd("KEYS")
        .arg("*:data")
        .query_async(&mut connection)
        .await
        .unwrap();
    assert_eq!(keys.len(), 1);
    let _: () = redis::cmd("SET")
        .arg(&keys[0])
        .arg("{invalid")
        .query_async(&mut connection)
        .await
        .unwrap();
    let error = storage
        .update_data(&key(), |_| {
            panic!("invalid JSON must not reach the callback")
        })
        .await
        .unwrap_err();
    let source = std::error::Error::source(&error).unwrap();
    assert!(matches!(
        source.downcast_ref::<RedisStorageError>(),
        Some(RedisStorageError::Json { .. })
    ));
    assert!(
        std::error::Error::source(source)
            .unwrap()
            .is::<serde_json::Error>()
    );
    let original: String = redis::cmd("GET")
        .arg(&keys[0])
        .query_async(&mut connection)
        .await
        .unwrap();
    assert_eq!(original, "{invalid");
    storage.set_data(&key(), Some(json!(8))).await.unwrap();
    assert_eq!(
        storage
            .update_data(&key(), |value| Ok(
                value.map(|value| json!(value.as_u64().unwrap() + 1))
            ))
            .await
            .unwrap(),
        Some(json!(9))
    );
    storage.close().await.unwrap();
}
