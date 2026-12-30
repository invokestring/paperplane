use std::fmt;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use redis::aio::MultiplexedConnection;
use tokio::sync::{Mutex, MutexGuard};

use crate::StorageError;

use super::redis_error;

pub(super) struct Pool {
    client: redis::Client,
    config: redis::AsyncConnectionConfig,
    slots: Vec<Mutex<Option<MultiplexedConnection>>>,
    next: AtomicUsize,
    closed: AtomicBool,
}

impl fmt::Debug for Pool {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Pool")
            .field("size", &self.slots.len())
            .field("closed", &self.closed.load(Ordering::Acquire))
            .finish_non_exhaustive()
    }
}

impl Pool {
    pub(super) async fn connect(
        url: &str,
        size: usize,
        timeout: Duration,
    ) -> Result<Self, StorageError> {
        let client = redis::Client::open(url).map_err(redis_error)?;
        let config = redis::AsyncConnectionConfig::new()
            .set_connection_timeout(Some(timeout))
            .set_response_timeout(Some(timeout));
        let mut slots = Vec::with_capacity(size);
        for _ in 0..size {
            let connection = client
                .get_multiplexed_async_connection_with_config(&config)
                .await
                .map_err(redis_error)?;
            slots.push(Mutex::new(Some(connection)));
        }
        Ok(Self {
            client,
            config,
            slots,
            next: AtomicUsize::new(0),
            closed: AtomicBool::new(false),
        })
    }

    pub(super) async fn acquire(&self) -> Result<Lease<'_>, StorageError> {
        if self.closed.load(Ordering::Acquire) {
            return Err(StorageError::Closed);
        }
        let index = self.next.fetch_add(1, Ordering::Relaxed) % self.slots.len();
        let mut slot = self.slots[index].lock().await;
        if self.closed.load(Ordering::Acquire) {
            return Err(StorageError::Closed);
        }
        let connection = match slot.take() {
            Some(connection) => connection,
            None => self
                .client
                .get_multiplexed_async_connection_with_config(&self.config)
                .await
                .map_err(redis_error)?,
        };
        Ok(Lease {
            slot,
            connection: Some(connection),
            clean: false,
        })
    }

    pub(super) async fn close(&self) {
        self.closed.store(true, Ordering::Release);
        for slot in &self.slots {
            slot.lock().await.take();
        }
    }
}

pub(super) struct Lease<'a> {
    slot: MutexGuard<'a, Option<MultiplexedConnection>>,
    connection: Option<MultiplexedConnection>,
    clean: bool,
}

impl Lease<'_> {
    pub(super) fn connection(&mut self) -> &mut MultiplexedConnection {
        self.connection
            .as_mut()
            .expect("a live lease owns its connection until Drop")
    }

    pub(super) fn recycle(&mut self) {
        self.clean = true;
    }
}

impl Drop for Lease<'_> {
    fn drop(&mut self) {
        if self.clean {
            *self.slot = self.connection.take();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use testcontainers::{GenericImage, clients::Cli, core::WaitFor};

    use super::Pool;

    #[tokio::test]
    #[ignore = "requires docker"]
    async fn cancellation_discards_watched_connections_and_successful_leases_reuse_them() {
        let docker = Cli::default();
        let container = docker.run(
            GenericImage::new("redis", "7.2.13-alpine")
                .with_exposed_port(6379)
                .with_wait_for(WaitFor::message_on_stdout("Ready to accept connections")),
        );
        let url = format!("redis://127.0.0.1:{}/", container.get_host_port_ipv4(6379));
        let pool = Arc::new(
            Pool::connect(&url, 1, Duration::from_secs(5))
                .await
                .unwrap(),
        );
        let (entered, ready) = tokio::sync::oneshot::channel();
        let writer = Arc::clone(&pool);
        let operation = tokio::spawn(async move {
            let mut lease = writer.acquire().await.unwrap();
            redis::cmd("WATCH")
                .arg("watched")
                .query_async::<()>(lease.connection())
                .await
                .unwrap();
            let id: i64 = redis::cmd("CLIENT")
                .arg("ID")
                .query_async(lease.connection())
                .await
                .unwrap();
            entered.send(id).unwrap();
            std::future::pending::<()>().await;
            lease.recycle();
        });
        let discarded_id = ready.await.unwrap();
        operation.abort();
        assert!(operation.await.unwrap_err().is_cancelled());
        let mut lease = pool.acquire().await.unwrap();
        let id: i64 = redis::cmd("CLIENT")
            .arg("ID")
            .query_async(lease.connection())
            .await
            .unwrap();
        assert_ne!(id, discarded_id);
        lease.recycle();
        drop(lease);
        let mut lease = pool.acquire().await.unwrap();
        let reused: i64 = redis::cmd("CLIENT")
            .arg("ID")
            .query_async(lease.connection())
            .await
            .unwrap();
        assert_eq!(reused, id);
        lease.recycle();
        drop(lease);
        pool.close().await;
        assert!(matches!(
            pool.acquire().await,
            Err(crate::StorageError::Closed)
        ));
    }
}
