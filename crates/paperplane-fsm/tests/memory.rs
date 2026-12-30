mod support;

use paperplane_fsm::{MemoryStorage, Storage, StorageError, StorageKey};
use paperplane_types::{ChatId, UserId};
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn memory_storage_passes_the_shared_contract_and_1000_updates_in_100_chats() {
    support::storage_contract(MemoryStorage::new()).await;
}

#[tokio::test]
async fn cloned_storage_shares_records_and_shutdown_but_new_instances_are_isolated() {
    let first = MemoryStorage::new();
    let shared = first.clone();
    let separate = MemoryStorage::new();
    let key = StorageKey::new(UserId(42))
        .chat_id(ChatId(1))
        .user_id(UserId(7));
    first.set_state(&key, Some("Signup:Age")).await.unwrap();
    first.set_data(&key, Some(json!({"age":18}))).await.unwrap();
    assert_eq!(
        shared.get_state(&key).await.unwrap().as_deref(),
        Some("Signup:Age")
    );
    assert_eq!(
        shared.get_data(&key).await.unwrap(),
        Some(json!({"age":18}))
    );
    assert_eq!(separate.get_state(&key).await.unwrap(), None);
    first.close().await.unwrap();
    assert!(matches!(
        shared.get_data(&key).await,
        Err(StorageError::Closed)
    ));
    assert_eq!(separate.get_data(&key).await.unwrap(), None);
    separate.close().await.unwrap();
}
