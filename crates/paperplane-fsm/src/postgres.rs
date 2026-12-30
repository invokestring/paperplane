use std::borrow::Cow;
use std::fmt;
use std::sync::Arc;

use futures_util::future::BoxFuture;
use serde_json::Value;
use sqlx_core::error::{BoxDynError, Error as SqlxError};
use sqlx_core::migrate::{MigrateError, Migration, MigrationSource, MigrationType, Migrator};
use sqlx_core::query::query;
use sqlx_core::query_as::query_as;
use sqlx_core::query_scalar::query_scalar;
use sqlx_core::transaction::Transaction;
use sqlx_postgres::{PgPool, PgPoolOptions, Postgres};

use crate::storage::CheckpointLocks;
use crate::{Storage, StorageError, StorageKey};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PostgresStorageError {
    #[error("Postgres operation failed: {source}")]
    Database {
        #[from]
        source: SqlxError,
    },
    #[error("Postgres FSM migration failed: {source}")]
    Migration {
        #[from]
        source: MigrateError,
    },
    #[error("Postgres FSM JSON is invalid: {source}")]
    Json {
        #[from]
        source: serde_json::Error,
    },
}

#[derive(Clone)]
pub struct PostgresStorage {
    pool: PgPool,
    checkpoints: Arc<CheckpointLocks>,
}

impl fmt::Debug for PostgresStorage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PostgresStorage")
            .field("closed", &self.pool.is_closed())
            .finish_non_exhaustive()
    }
}

#[derive(Default)]
struct Record {
    state: Option<String>,
    data: Option<String>,
}

#[derive(Debug)]
struct FsmMigrations;

impl MigrationSource<'static> for FsmMigrations {
    fn resolve(self) -> BoxFuture<'static, Result<Vec<Migration>, BoxDynError>> {
        Box::pin(async {
            Ok(vec![Migration::new(
                1,
                Cow::Borrowed("FSM records"),
                MigrationType::Simple,
                Cow::Borrowed(include_str!("postgres/0001_records.sql")),
                false,
            )])
        })
    }
}

impl PostgresStorage {
    pub async fn connect(url: &str) -> Result<Self, StorageError> {
        let pool = PgPoolOptions::new()
            .after_connect(|connection, _| {
                Box::pin(async move {
                    query("SET search_path TO paperplane_fsm")
                        .execute(connection)
                        .await?;
                    Ok(())
                })
            })
            .connect(url)
            .await
            .map_err(database_error)?;
        let storage = Self {
            pool,
            checkpoints: Arc::default(),
        };
        let mut transaction = storage.begin("paperplane_fsm:schema").await?;
        query("CREATE SCHEMA IF NOT EXISTS paperplane_fsm")
            .execute(&mut *transaction)
            .await
            .map_err(database_error)?;
        transaction.commit().await.map_err(database_error)?;
        Migrator::new(FsmMigrations)
            .await
            .map_err(migration_error)?
            .run(&storage.pool)
            .await
            .map_err(migration_error)?;
        Ok(storage)
    }

    async fn begin(&self, key: &str) -> Result<Transaction<'static, Postgres>, StorageError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        query("SELECT pg_catalog.pg_advisory_xact_lock(pg_catalog.hashtextextended($1, 0))")
            .bind(key)
            .execute(&mut *transaction)
            .await
            .map_err(database_error)?;
        Ok(transaction)
    }
}

impl Storage for PostgresStorage {
    async fn lock_checkpoint(&self, key: &StorageKey) -> Result<impl Send, StorageError> {
        Ok(self.checkpoints.lock(key).await)
    }

    async fn get_state(&self, key: &StorageKey) -> Result<Option<String>, StorageError> {
        let state: Option<Option<String>> =
            query_scalar("SELECT state FROM paperplane_fsm.records WHERE storage_key = $1")
                .bind(encoded_key(key)?)
                .fetch_optional(&self.pool)
                .await
                .map_err(database_error)?;
        Ok(state.flatten())
    }

    async fn set_state(&self, key: &StorageKey, state: Option<&str>) -> Result<(), StorageError> {
        let key = encoded_key(key)?;
        let mut transaction = self.begin(&key).await?;
        let mut record = read_record(&mut transaction, &key).await?;
        record.state = state.map(str::to_owned);
        save_record(transaction, &key, record).await
    }

    async fn get_data(&self, key: &StorageKey) -> Result<Option<Value>, StorageError> {
        let data: Option<Option<String>> =
            query_scalar("SELECT data FROM paperplane_fsm.records WHERE storage_key = $1")
                .bind(encoded_key(key)?)
                .fetch_optional(&self.pool)
                .await
                .map_err(database_error)?;
        decode(data.flatten())
    }

    async fn set_data(&self, key: &StorageKey, data: Option<Value>) -> Result<(), StorageError> {
        let key = encoded_key(key)?;
        let mut transaction = self.begin(&key).await?;
        let mut record = read_record(&mut transaction, &key).await?;
        record.data = data
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(json_error)?;
        save_record(transaction, &key, record).await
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
        let mut transaction = self.begin(&key).await?;
        let mut record = read_record(&mut transaction, &key).await?;
        let updated = update(decode(record.data)?)?;
        record.data = updated
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(json_error)?;
        save_record(transaction, &key, record).await?;
        Ok(updated)
    }

    async fn clear(&self, key: &StorageKey) -> Result<(), StorageError> {
        let key = encoded_key(key)?;
        let transaction = self.begin(&key).await?;
        save_record(transaction, &key, Record::default()).await
    }

    async fn close(&self) -> Result<(), StorageError> {
        self.pool.close().await;
        Ok(())
    }
}

async fn read_record(
    transaction: &mut Transaction<'_, Postgres>,
    key: &str,
) -> Result<Record, StorageError> {
    let row: Option<(Option<String>, Option<String>)> =
        query_as("SELECT state, data FROM paperplane_fsm.records WHERE storage_key = $1")
            .bind(key)
            .fetch_optional(&mut **transaction)
            .await
            .map_err(database_error)?;
    Ok(match row {
        Some((state, data)) => Record { state, data },
        None => Record::default(),
    })
}

async fn save_record(
    mut transaction: Transaction<'_, Postgres>,
    key: &str,
    record: Record,
) -> Result<(), StorageError> {
    if record.state.is_none() && record.data.is_none() {
        query("DELETE FROM paperplane_fsm.records WHERE storage_key = $1")
            .bind(key)
            .execute(&mut *transaction)
            .await
            .map_err(database_error)?;
    } else {
        query("INSERT INTO paperplane_fsm.records (storage_key, state, data) VALUES ($1, $2, $3) ON CONFLICT (storage_key) DO UPDATE SET state = EXCLUDED.state, data = EXCLUDED.data")
            .bind(key).bind(record.state).bind(record.data).execute(&mut *transaction).await.map_err(database_error)?;
    }
    transaction.commit().await.map_err(database_error)
}

fn encoded_key(key: &StorageKey) -> Result<String, StorageError> {
    serde_json::to_string(key).map_err(json_error)
}

fn decode(data: Option<String>) -> Result<Option<Value>, StorageError> {
    data.map(|data| serde_json::from_str(&data))
        .transpose()
        .map_err(json_error)
}

fn database_error(source: SqlxError) -> StorageError {
    match source {
        SqlxError::PoolClosed => StorageError::Closed,
        source => StorageError::operation(PostgresStorageError::Database { source }),
    }
}

fn json_error(source: serde_json::Error) -> StorageError {
    StorageError::operation(PostgresStorageError::Json { source })
}

fn migration_error(source: MigrateError) -> StorageError {
    StorageError::operation(PostgresStorageError::Migration { source })
}
