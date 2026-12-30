use std::collections::HashMap;
use std::fmt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex as RegistryMutex, PoisonError, Weak};
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde_json::Value;
use tokio::sync::{Mutex, OwnedMutexGuard, oneshot};

use crate::storage::CheckpointLocks;
use crate::{Storage, StorageError, StorageKey};

const MIGRATION: &str = include_str!("sqlite/0001_records.sql");

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SqliteStorageError {
    #[error("SQLite operation failed: {source}")]
    Database {
        #[from]
        source: rusqlite::Error,
    },
    #[error("SQLite FSM JSON is invalid: {source}")]
    Json {
        #[from]
        source: serde_json::Error,
    },
    #[error("SQLite worker failed: {source}")]
    Worker {
        #[from]
        source: tokio::task::JoinError,
    },
    #[error("SQLite FSM migration {version} does not match this backend")]
    MigrationMismatch { version: i64 },
    #[error("SQLite FSM operation was cancelled")]
    Cancelled,
}

#[derive(Clone)]
pub struct SqliteStorage {
    inner: Arc<Mutex<Option<Connection>>>,
    writer: Option<Arc<Mutex<()>>>,
    checkpoints: Arc<CheckpointLocks>,
}

fn writer_queue(connection: &Connection) -> Option<Arc<Mutex<()>>> {
    type Registry = RegistryMutex<HashMap<String, Weak<Mutex<()>>>>;
    static WRITERS: LazyLock<Registry> = LazyLock::new(Registry::default);

    let path = connection.path().filter(|path| !path.is_empty())?;
    let mut writers = WRITERS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(writer) = writers.get(path).and_then(Weak::upgrade) {
        return Some(writer);
    }
    writers.retain(|_, writer| writer.strong_count() > 0);
    let writer = Arc::new(Mutex::new(()));
    writers.insert(path.to_owned(), Arc::downgrade(&writer));
    Some(writer)
}

impl fmt::Debug for SqliteStorage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SqliteStorage")
            .finish_non_exhaustive()
    }
}

#[derive(Default)]
struct Record {
    state: Option<String>,
    data: Option<String>,
}

struct Cancellation {
    cancelled: Arc<AtomicBool>,
}

impl Drop for Cancellation {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
    }
}

impl SqliteStorage {
    pub async fn connect(path: impl AsRef<Path> + Send) -> Result<Self, StorageError> {
        let path = path.as_ref().to_path_buf();
        let connection = tokio::task::spawn_blocking(move || {
            let connection = Connection::open(path).map_err(database_error)?;
            connection
                .busy_timeout(Duration::from_secs(5))
                .map_err(database_error)?;
            Ok::<_, StorageError>(connection)
        })
        .await
        .map_err(worker_error)??;
        let storage = Self {
            writer: writer_queue(&connection),
            inner: Arc::new(Mutex::new(Some(connection))),
            checkpoints: Arc::default(),
        };
        storage.write(migrate).await?;
        Ok(storage)
    }

    async fn writer_permit(&self) -> Option<OwnedMutexGuard<()>> {
        match &self.writer {
            Some(writer) => Some(Arc::clone(writer).lock_owned().await),
            None => None,
        }
    }

    async fn connection(&self) -> Result<OwnedMutexGuard<Option<Connection>>, StorageError> {
        let connection = Arc::clone(&self.inner).lock_owned().await;
        if connection.is_none() {
            return Err(StorageError::Closed);
        }
        Ok(connection)
    }

    async fn with_connection<T, F>(&self, operation: F) -> Result<T, StorageError>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection, &AtomicBool) -> Result<T, StorageError> + Send + 'static,
    {
        let mut connection = self.connection().await?;
        let cancellation = Cancellation {
            cancelled: Arc::new(AtomicBool::new(false)),
        };
        let cancelled = Arc::clone(&cancellation.cancelled);
        let result = tokio::task::spawn_blocking(move || {
            check_cancelled(&cancelled)?;
            let connection = connection
                .as_mut()
                .expect("an acquired SQLite lease contains its open connection");
            operation(connection, &cancelled)
        })
        .await
        .map_err(worker_error)?;
        drop(cancellation);
        result
    }

    async fn write<T, F>(&self, operation: F) -> Result<T, StorageError>
    where
        T: Send + 'static,
        F: FnOnce(&Transaction<'_>) -> Result<T, StorageError> + Send + 'static,
    {
        let permit = self.writer_permit().await;
        self.with_connection(move |connection, cancelled| {
            let _permit = permit;
            transaction(connection, cancelled, operation)
        })
        .await
    }

    async fn modify<F>(&self, key: &StorageKey, modify: F) -> Result<(), StorageError>
    where
        F: FnOnce(&mut Record) -> Result<(), StorageError> + Send + 'static,
    {
        let key = encoded_key(key)?;
        self.write(move |transaction| {
            let mut record = read_record(transaction, &key)?;
            modify(&mut record)?;
            save_record(transaction, &key, record)
        })
        .await
    }
}

impl Storage for SqliteStorage {
    async fn lock_checkpoint(&self, key: &StorageKey) -> Result<impl Send, StorageError> {
        Ok(self.checkpoints.lock(key).await)
    }

    async fn get_state(&self, key: &StorageKey) -> Result<Option<String>, StorageError> {
        let key = encoded_key(key)?;
        self.with_connection(move |connection, _| Ok(read_record(connection, &key)?.state))
            .await
    }

    async fn set_state(&self, key: &StorageKey, state: Option<&str>) -> Result<(), StorageError> {
        let state = state.map(str::to_owned);
        self.modify(key, move |record| {
            record.state = state;
            Ok(())
        })
        .await
    }

    async fn get_data(&self, key: &StorageKey) -> Result<Option<Value>, StorageError> {
        let key = encoded_key(key)?;
        self.with_connection(move |connection, _| decode(read_record(connection, &key)?.data))
            .await
    }

    async fn set_data(&self, key: &StorageKey, data: Option<Value>) -> Result<(), StorageError> {
        self.modify(key, move |record| {
            record.data = encode_data(data.as_ref())?;
            Ok(())
        })
        .await
    }

    async fn update_data<F>(
        &self,
        key: &StorageKey,
        update: F,
    ) -> Result<Option<Value>, StorageError>
    where
        F: FnOnce(Option<Value>) -> Result<Option<Value>, StorageError> + Send,
    {
        let key = encoded_key(key)?;
        let permit = self.writer_permit().await;
        let mut connection = self.connection().await?;
        let cancellation = Cancellation {
            cancelled: Arc::new(AtomicBool::new(false)),
        };
        let cancelled = Arc::clone(&cancellation.cancelled);
        let (current_sender, current_receiver) = oneshot::channel();
        let (updated_sender, updated_receiver) =
            oneshot::channel::<Result<Option<Value>, StorageError>>();
        let worker = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            let connection = connection
                .as_mut()
                .expect("an acquired SQLite lease contains its open connection");
            transaction(connection, &cancelled, |transaction| {
                let mut record = read_record(transaction, &key)?;
                let current = decode(record.data.take())?;
                check_cancelled(&cancelled)?;
                current_sender
                    .send(current)
                    .map_err(|_| cancelled_error())?;
                let updated = updated_receiver
                    .blocking_recv()
                    .map_err(|_| cancelled_error())??;
                check_cancelled(&cancelled)?;
                record.data = encode_data(updated.as_ref())?;
                save_record(transaction, &key, record)?;
                Ok(updated)
            })
        });
        let Ok(current) = current_receiver.await else {
            return worker.await.map_err(worker_error)?;
        };
        let delivered = updated_sender.send(update(current));
        let updated = worker.await.map_err(worker_error)??;
        delivered.map_err(|_| cancelled_error())?;
        drop(cancellation);
        Ok(updated)
    }

    async fn clear(&self, key: &StorageKey) -> Result<(), StorageError> {
        let key = encoded_key(key)?;
        self.write(move |transaction| save_record(transaction, &key, Record::default()))
            .await
    }

    async fn close(&self) -> Result<(), StorageError> {
        let mut connection = Arc::clone(&self.inner).lock_owned().await;
        tokio::task::spawn_blocking(move || {
            if let Some(open) = connection.take()
                && let Err((open, source)) = open.close()
            {
                *connection = Some(open);
                return Err(database_error(source));
            }
            Ok(())
        })
        .await
        .map_err(worker_error)?
    }
}

fn transaction<T>(
    connection: &mut Connection,
    cancelled: &AtomicBool,
    operation: impl FnOnce(&Transaction<'_>) -> Result<T, StorageError>,
) -> Result<T, StorageError> {
    check_cancelled(cancelled)?;
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(database_error)?;
    check_cancelled(cancelled)?;
    let result = operation(&transaction)?;
    check_cancelled(cancelled)?;
    transaction.commit().map_err(database_error)?;
    Ok(result)
}

fn read_record(connection: &Connection, key: &str) -> Result<Record, StorageError> {
    connection
        .query_row(
            "SELECT state, data FROM paperplane_fsm_records WHERE storage_key = ?1",
            [key],
            |row| {
                Ok(Record {
                    state: row.get(0)?,
                    data: row.get(1)?,
                })
            },
        )
        .optional()
        .map(Option::unwrap_or_default)
        .map_err(database_error)
}

fn save_record(connection: &Connection, key: &str, record: Record) -> Result<(), StorageError> {
    if record.state.is_none() && record.data.is_none() {
        connection
            .execute(
                "DELETE FROM paperplane_fsm_records WHERE storage_key = ?1",
                [key],
            )
            .map_err(database_error)?;
    } else {
        connection.execute(
            "INSERT INTO paperplane_fsm_records (storage_key, state, data) VALUES (?1, ?2, ?3) ON CONFLICT (storage_key) DO UPDATE SET state = excluded.state, data = excluded.data",
            (key, record.state, record.data),
        ).map_err(database_error)?;
    }
    Ok(())
}

fn migrate(transaction: &Transaction<'_>) -> Result<(), StorageError> {
    transaction.execute_batch("CREATE TABLE IF NOT EXISTS paperplane_fsm_migrations (version INTEGER PRIMARY KEY, script TEXT NOT NULL)").map_err(database_error)?;
    let migrations = {
        let mut statement = transaction
            .prepare("SELECT version, script FROM paperplane_fsm_migrations ORDER BY version")
            .map_err(database_error)?;
        statement
            .query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(database_error)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(database_error)?
    };
    for (version, script) in &migrations {
        if *version != 1 || script != MIGRATION {
            return Err(StorageError::operation(
                SqliteStorageError::MigrationMismatch { version: *version },
            ));
        }
    }
    if migrations.is_empty() {
        transaction
            .execute_batch(MIGRATION)
            .map_err(database_error)?;
        transaction
            .execute(
                "INSERT INTO paperplane_fsm_migrations (version, script) VALUES (1, ?1)",
                [MIGRATION],
            )
            .map_err(database_error)?;
    }
    Ok(())
}

fn check_cancelled(cancelled: &AtomicBool) -> Result<(), StorageError> {
    if cancelled.load(Ordering::Acquire) {
        Err(cancelled_error())
    } else {
        Ok(())
    }
}

fn encoded_key(key: &StorageKey) -> Result<String, StorageError> {
    serde_json::to_string(key).map_err(json_error)
}

fn encode_data(data: Option<&Value>) -> Result<Option<String>, StorageError> {
    data.map(serde_json::to_string)
        .transpose()
        .map_err(json_error)
}

fn decode(data: Option<String>) -> Result<Option<Value>, StorageError> {
    data.map(|data| serde_json::from_str(&data))
        .transpose()
        .map_err(json_error)
}

fn database_error(source: rusqlite::Error) -> StorageError {
    StorageError::operation(SqliteStorageError::Database { source })
}

fn json_error(source: serde_json::Error) -> StorageError {
    StorageError::operation(SqliteStorageError::Json { source })
}

fn worker_error(source: tokio::task::JoinError) -> StorageError {
    StorageError::operation(SqliteStorageError::Worker { source })
}

fn cancelled_error() -> StorageError {
    StorageError::operation(SqliteStorageError::Cancelled)
}

#[cfg(test)]
mod tests;
