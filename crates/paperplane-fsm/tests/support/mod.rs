use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use paperplane_fsm::{Storage, StorageError, StorageKey};
use paperplane_types::{ChatId, UserId};
use serde_json::json;
use tokio::task::JoinSet;

pub(crate) async fn storage_contract<S: Storage + 'static>(storage: S) {
    let storage = Arc::new(storage);
    let key = StorageKey::new(UserId(42))
        .chat_id(ChatId(1))
        .user_id(UserId(7));
    assert_eq!(storage.get_state(&key).await.unwrap(), None);
    assert_eq!(storage.get_data(&key).await.unwrap(), None);
    storage.set_state(&key, Some("Signup:Name")).await.unwrap();
    storage
        .set_data(&key, Some(json!({"name":"Иван","count":1})))
        .await
        .unwrap();
    assert_eq!(
        storage.get_state(&key).await.unwrap().as_deref(),
        Some("Signup:Name")
    );
    assert_eq!(
        storage.get_data(&key).await.unwrap(),
        Some(json!({"name":"Иван","count":1}))
    );
    storage.set_state(&key, None).await.unwrap();
    assert_eq!(storage.get_state(&key).await.unwrap(), None);
    assert!(storage.get_data(&key).await.unwrap().is_some());
    storage.set_state(&key, Some("Signup:Age")).await.unwrap();
    storage.set_data(&key, None).await.unwrap();
    assert_eq!(storage.get_data(&key).await.unwrap(), None);
    assert_eq!(
        storage.get_state(&key).await.unwrap().as_deref(),
        Some("Signup:Age")
    );
    round_trip_json_shapes(storage.as_ref(), &key).await;
    let calls = Arc::new(AtomicUsize::new(0));
    let observed = Arc::clone(&calls);
    let name = String::from("Пётр");
    let updated = storage
        .update_data(&key, move |current| {
            assert_eq!(current, None);
            observed.fetch_add(1, Ordering::SeqCst);
            let name = serde_json::Value::String(name);
            Ok(Some(json!({"name":name})))
        })
        .await
        .unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(updated, Some(json!({"name":"Пётр"})));
    assert_eq!(storage.get_data(&key).await.unwrap(), updated);
    let error = storage
        .update_data(&key, |_| {
            Err(StorageError::operation(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "denied",
            )))
        })
        .await
        .unwrap_err();
    assert_eq!(
        std::error::Error::source(&error)
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::PermissionDenied
    );
    assert_eq!(storage.get_data(&key).await.unwrap(), updated);
    assert_eq!(
        storage.get_state(&key).await.unwrap().as_deref(),
        Some("Signup:Age")
    );
    for other in [
        key.clone().destiny("other"),
        key.clone().business_connection_id("business"),
        key.clone().message_thread_id(3),
        key.clone().user_id(UserId(8)),
        key.clone().chat_id(ChatId(2)),
        StorageKey::new(UserId(43))
            .chat_id(ChatId(1))
            .user_id(UserId(7)),
    ] {
        assert_eq!(storage.get_state(&other).await.unwrap(), None);
        assert_eq!(storage.get_data(&other).await.unwrap(), None);
    }
    storage.clear(&key).await.unwrap();
    storage.clear(&key).await.unwrap();
    assert_eq!(storage.get_state(&key).await.unwrap(), None);
    assert_eq!(storage.get_data(&key).await.unwrap(), None);
    concurrent_updates(&storage).await;
    closed_storage(storage.as_ref(), &key).await;
}

async fn concurrent_updates<S: Storage + 'static>(storage: &Arc<S>) {
    let mut tasks = JoinSet::new();
    for id in 0..1000 {
        let storage = Arc::clone(storage);
        let key = StorageKey::new(UserId(42))
            .chat_id(ChatId((id * 37) % 100 + 100))
            .user_id(UserId(7));
        tasks.spawn(async move {
            storage
                .update_data(&key, |current| {
                    let count = current
                        .as_ref()
                        .and_then(|value| value.get("count"))
                        .map_or(0, |value| value.as_u64().unwrap());
                    Ok(Some(json!({"count":count + 1})))
                })
                .await
                .unwrap();
        });
    }
    while let Some(result) = tasks.join_next().await {
        result.unwrap();
    }
    for chat in 100..200 {
        let key = StorageKey::new(UserId(42))
            .chat_id(ChatId(chat))
            .user_id(UserId(7));
        assert_eq!(
            storage.get_data(&key).await.unwrap(),
            Some(json!({"count":10}))
        );
        storage.clear(&key).await.unwrap();
    }
}

async fn round_trip_json_shapes<S: Storage>(storage: &S, key: &StorageKey) {
    for value in [
        json!(null),
        json!(true),
        json!(-7),
        json!(1.5),
        json!("текст"),
        json!([1, "two", null]),
        json!({"nested":{"value":1}}),
    ] {
        storage.set_data(key, Some(value.clone())).await.unwrap();
        assert_eq!(storage.get_data(key).await.unwrap(), Some(value));
        assert_eq!(
            storage.get_state(key).await.unwrap().as_deref(),
            Some("Signup:Age")
        );
    }
    storage.set_data(key, None).await.unwrap();
}

async fn closed_storage<S: Storage>(storage: &S, key: &StorageKey) {
    storage.close().await.unwrap();
    storage.close().await.unwrap();
    assert!(matches!(
        storage.get_state(key).await,
        Err(StorageError::Closed)
    ));
    assert!(matches!(
        storage.get_data(key).await,
        Err(StorageError::Closed)
    ));
    assert!(matches!(
        storage.set_state(key, Some("closed")).await,
        Err(StorageError::Closed)
    ));
    assert!(matches!(
        storage.set_data(key, Some(json!({}))).await,
        Err(StorageError::Closed)
    ));
    assert!(matches!(
        storage.update_data(key, |_| Ok(None)).await,
        Err(StorageError::Closed)
    ));
    assert!(matches!(
        storage.clear(key).await,
        Err(StorageError::Closed)
    ));
}
