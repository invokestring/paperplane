mod pool;

use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;
use tokio::sync::Mutex;

use crate::storage::CheckpointLocks;
use crate::{Storage, StorageError, StorageKey};
use pool::Pool;

const LOCK_SHARDS: usize = 64;
const MAX_POOL_SIZE: usize = 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedisStorageConfig {
    prefix: String,
    pool_size: usize,
    state_ttl: Option<Duration>,
    data_ttl: Option<Duration>,
    timeout: Duration,
}

impl Default for RedisStorageConfig {
    fn default() -> Self {
        Self {
            prefix: "paperplane:fsm".into(),
            pool_size: 4,
            state_ttl: None,
            data_ttl: None,
            timeout: Duration::from_secs(5),
        }
    }
}

impl RedisStorageConfig {
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }

    #[must_use]
    pub fn pool_size(mut self, size: usize) -> Self {
        self.pool_size = size;
        self
    }

    #[must_use]
    pub fn state_ttl(mut self, ttl: impl Into<Duration>) -> Self {
        self.state_ttl = Some(ttl.into());
        self
    }

    #[must_use]
    pub fn data_ttl(mut self, ttl: impl Into<Duration>) -> Self {
        self.data_ttl = Some(ttl.into());
        self
    }

    #[must_use]
    pub fn timeout(mut self, timeout: impl Into<Duration>) -> Self {
        self.timeout = timeout.into();
        self
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RedisStorageError {
    #[error("invalid Redis storage configuration: {reason}")]
    Configuration { reason: &'static str },
    #[error("Redis data changed during the update; the callback was not repeated")]
    Conflict,
    #[error("Redis operation failed: {source}")]
    Redis {
        #[from]
        source: redis::RedisError,
    },
    #[error("Redis JSON data is invalid: {source}")]
    Json {
        #[from]
        source: serde_json::Error,
    },
}

#[derive(Clone)]
pub struct RedisStorage {
    inner: Arc<RedisInner>,
}

struct RedisInner {
    pool: Pool,
    prefix: String,
    state_ttl: Option<u64>,
    data_ttl: Option<u64>,
    locks: [Mutex<()>; LOCK_SHARDS],
    checkpoints: CheckpointLocks,
}

impl fmt::Debug for RedisStorage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RedisStorage")
            .field("pool", &self.inner.pool)
            .field("prefix", &self.inner.prefix)
            .field("state_ttl_ms", &self.inner.state_ttl)
            .field("data_ttl_ms", &self.inner.data_ttl)
            .finish_non_exhaustive()
    }
}

impl RedisStorage {
    pub async fn connect(url: &str, config: RedisStorageConfig) -> Result<Self, StorageError> {
        if config.pool_size == 0 || config.pool_size > MAX_POOL_SIZE {
            return Err(configuration("pool_size must be between 1 and 1024"));
        }
        if config.timeout.is_zero() {
            return Err(configuration("timeout must be positive"));
        }
        let state_ttl = ttl_millis(config.state_ttl)?;
        let data_ttl = ttl_millis(config.data_ttl)?;
        let pool = Pool::connect(url, config.pool_size, config.timeout).await?;
        Ok(Self {
            inner: Arc::new(RedisInner {
                pool,
                prefix: config.prefix,
                state_ttl,
                data_ttl,
                locks: std::array::from_fn(|_| Mutex::new(())),
                checkpoints: CheckpointLocks::default(),
            }),
        })
    }

    fn keys(&self, key: &StorageKey) -> Result<(String, String), StorageError> {
        let encoded = serde_json::to_string(key).map_err(json_error)?;
        let base = format!("{}:{encoded}", self.inner.prefix);
        Ok((format!("{base}:state"), format!("{base}:data")))
    }

    fn lock(&self, key: &StorageKey) -> &Mutex<()> {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        let index = hasher.finish() % u64::try_from(LOCK_SHARDS).expect("64 shards fit in u64");
        &self.inner.locks[usize::try_from(index).expect("shard index is less than 64")]
    }

    async fn read(&self, key: &str) -> Result<Option<String>, StorageError> {
        let mut lease = self.inner.pool.acquire().await?;
        let value = redis::cmd("GET")
            .arg(key)
            .query_async(lease.connection())
            .await
            .map_err(redis_error)?;
        lease.recycle();
        Ok(value)
    }

    async fn write(&self, command: &redis::Cmd) -> Result<(), StorageError> {
        let mut lease = self.inner.pool.acquire().await?;
        command
            .query_async::<()>(lease.connection())
            .await
            .map_err(redis_error)?;
        lease.recycle();
        Ok(())
    }
}

impl Storage for RedisStorage {
    async fn lock_checkpoint(&self, key: &StorageKey) -> Result<impl Send, StorageError> {
        Ok(self.inner.checkpoints.lock(key).await)
    }

    async fn get_state(&self, key: &StorageKey) -> Result<Option<String>, StorageError> {
        self.read(&self.keys(key)?.0).await
    }

    async fn set_state(&self, key: &StorageKey, state: Option<&str>) -> Result<(), StorageError> {
        self.write(&write_command(
            &self.keys(key)?.0,
            state,
            self.inner.state_ttl,
        ))
        .await
    }

    async fn get_data(&self, key: &StorageKey) -> Result<Option<Value>, StorageError> {
        decode(self.read(&self.keys(key)?.1).await?)
    }

    async fn set_data(&self, key: &StorageKey, data: Option<Value>) -> Result<(), StorageError> {
        let _guard = self.lock(key).lock().await;
        let data = data
            .map(|value| serde_json::to_string(&value))
            .transpose()
            .map_err(json_error)?;
        self.write(&write_command(
            &self.keys(key)?.1,
            data.as_deref(),
            self.inner.data_ttl,
        ))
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
        let _guard = self.lock(key).lock().await;
        let data_key = self.keys(key)?.1;
        let mut lease = self.inner.pool.acquire().await?;
        redis::cmd("WATCH")
            .arg(&data_key)
            .query_async::<()>(lease.connection())
            .await
            .map_err(redis_error)?;
        let current = redis::cmd("GET")
            .arg(&data_key)
            .query_async(lease.connection())
            .await
            .map_err(redis_error)?;
        let updated = update(decode(current)?)?;
        let encoded = updated
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(json_error)?;
        let mut transaction = redis::pipe();
        transaction
            .atomic()
            .add_command(write_command(
                &data_key,
                encoded.as_deref(),
                self.inner.data_ttl,
            ))
            .ignore();
        let result: Option<()> = transaction
            .query_async(lease.connection())
            .await
            .map_err(redis_error)?;
        lease.recycle();
        result.ok_or_else(|| StorageError::operation(RedisStorageError::Conflict))?;
        Ok(updated)
    }

    async fn clear(&self, key: &StorageKey) -> Result<(), StorageError> {
        let _guard = self.lock(key).lock().await;
        let (state, data) = self.keys(key)?;
        self.write(redis::cmd("DEL").arg(state).arg(data)).await
    }

    async fn close(&self) -> Result<(), StorageError> {
        self.inner.pool.close().await;
        Ok(())
    }
}

fn write_command(key: &str, value: Option<&str>, ttl: Option<u64>) -> redis::Cmd {
    let Some(value) = value else {
        let mut command = redis::cmd("DEL");
        command.arg(key);
        return command;
    };
    let mut command = redis::cmd("SET");
    command.arg(key).arg(value);
    if let Some(ttl) = ttl {
        command.arg("PX").arg(ttl);
    }
    command
}

fn decode(value: Option<String>) -> Result<Option<Value>, StorageError> {
    value
        .map(|value| serde_json::from_str(&value))
        .transpose()
        .map_err(json_error)
}

fn ttl_millis(ttl: Option<Duration>) -> Result<Option<u64>, StorageError> {
    ttl.map(|ttl| {
        let millis = ttl.as_nanos().div_ceil(1_000_000);
        if millis == 0 || millis > i64::MAX as u128 {
            return Err(configuration(
                "TTL must be positive and fit in signed 64-bit milliseconds",
            ));
        }
        u64::try_from(millis).map_err(|_| configuration("TTL exceeds u64 milliseconds"))
    })
    .transpose()
}

fn configuration(reason: &'static str) -> StorageError {
    StorageError::operation(RedisStorageError::Configuration { reason })
}

fn redis_error(source: redis::RedisError) -> StorageError {
    StorageError::operation(RedisStorageError::Redis { source })
}

fn json_error(source: serde_json::Error) -> StorageError {
    StorageError::operation(RedisStorageError::Json { source })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_configuration_builder_keeps_every_value_it_was_given() {
        let config = RedisStorageConfig::default()
            .prefix("bot:fsm")
            .pool_size(8)
            .state_ttl(Duration::from_secs(60))
            .data_ttl(Duration::from_secs(600))
            .timeout(Duration::from_millis(250));
        assert_eq!(
            config,
            RedisStorageConfig {
                prefix: "bot:fsm".to_owned(),
                pool_size: 8,
                state_ttl: Some(Duration::from_secs(60)),
                data_ttl: Some(Duration::from_secs(600)),
                timeout: Duration::from_millis(250),
            }
        );
    }
}
