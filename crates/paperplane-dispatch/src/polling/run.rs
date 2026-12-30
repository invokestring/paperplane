use std::collections::VecDeque;
use std::future::Future;
use std::io;
use std::pin::Pin;
use std::task::{Context as TaskContext, Poll};
use std::time::Duration;

use futures_util::stream::{FuturesUnordered, StreamExt};
use paperplane_types::{Update, UpdateKind};
use tokio::time::{Instant, sleep_until};

use super::{BATCH_LIMIT, Polling, PollingError};
use crate::streaming::{STOPPED_MESSAGE_GENERATION, stop_watched_draft};
use crate::{
    Context, DispatchTask, ExecutionError, Extensions, HandlerError, RouteOutcome, UpdateExecutor,
};

const LOOKAHEAD_INTERVAL: Duration = Duration::from_millis(250);

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PollingRunError {
    #[error("polling source failed: {source}")]
    Source {
        #[source]
        source: PollingError,
    },
    #[error("handler for update {update_id} failed: {source}")]
    Handler {
        update_id: i64,
        #[source]
        source: HandlerError,
    },
    #[error("failed to receive an OS shutdown signal: {source}")]
    Signal {
        #[source]
        source: io::Error,
    },
    #[error("handlers did not finish within {timeout:?}")]
    ShutdownTimeout {
        timeout: Duration,
        #[source]
        source: tokio::time::error::Elapsed,
    },
    #[error("polling stopped with multiple failures: {source}")]
    Multiple {
        #[source]
        source: Box<Self>,
        other_errors: Vec<Self>,
    },
}

impl Polling {
    #[must_use]
    pub fn shutdown_timeout(mut self, timeout: impl Into<Duration>) -> Self {
        self.shutdown_timeout = timeout.into();
        self
    }

    pub async fn run(self, executor: &UpdateExecutor) -> Result<(), PollingRunError> {
        self.run_with(executor, &Extensions::default(), crate::shutdown_signal())
            .await
    }

    pub async fn run_until(
        self,
        executor: &UpdateExecutor,
        shutdown: impl Future<Output = ()> + Send,
    ) -> Result<(), PollingRunError> {
        self.run_with(executor, &Extensions::default(), async move {
            shutdown.await;
            Ok(())
        })
        .await
    }

    pub(crate) async fn run_with(
        mut self,
        executor: &UpdateExecutor,
        extensions: &Extensions,
        shutdown: impl Future<Output = io::Result<()>> + Send,
    ) -> Result<(), PollingRunError> {
        let mut work = Work::new(self.offset);
        let receives_stops = self.allowed_updates.contains(&STOPPED_MESSAGE_GENERATION);
        let album_timeout = executor.album_timeout();
        let mut last_lookahead = None;
        tokio::pin!(shutdown);
        loop {
            let assembling_album =
                album_timeout.is_some() && work.pending.iter().any(|update| update.album_part);
            let limit = if assembling_album {
                executor.limit().max(usize::from(BATCH_LIMIT))
            } else {
                executor.limit()
            };
            let admit = !self.buffered.is_empty() && work.pending.len() < limit;
            let has_space =
                work.acknowledgements.len() + self.buffered.len() < usize::from(BATCH_LIMIT);
            let lookahead =
                !work.pending.is_empty() && has_space && (assembling_album || receives_stops);
            let read = admit || lookahead || (self.buffered.is_empty() && work.pending.is_empty());
            let confirmed = work.confirmed;
            let acknowledgements = &work.acknowledgements;
            tokio::select! {
                biased;
                result = &mut shutdown => {
                    if let Err(source) = result { work.errors.push(PollingRunError::Signal { source }); }
                    break;
                }
                Some(completed) = work.pending.next(), if !work.pending.is_empty() => {
                    let failed = completed.result.is_err();
                    work.complete(completed, false);
                    if failed { break; }
                }
                result = async {
                    if admit {
                        return self.take_buffered().transpose();
                    }
                    if lookahead && let Some(last) = last_lookahead {
                        let interval = album_timeout
                            .filter(|_| assembling_album)
                            .map_or(LOOKAHEAD_INTERVAL, |timeout| {
                                (timeout / 2).clamp(Duration::from_millis(1), LOOKAHEAD_INTERVAL)
                            });
                        sleep_until(last + interval).await;
                    }
                    self.initialize().await?;
                    let timeout = if lookahead { 0 } else { self.timeout };
                    let batch = self.fetch_batch(confirmed, timeout).await?;
                    if lookahead {
                        self.buffer_new_updates(batch, confirmed, acknowledgements);
                    } else {
                        self.buffered.extend(batch);
                    }
                    Ok(None)
                }, if read => {
                    match result {
                        Ok(Some(update)) => {
                            let id = update.update_id;
                            let album_part = album_timeout.is_some() &&
                                matches!(&update.kind, UpdateKind::Message(message) if message.media_group_id.is_some());
                            let mut context = Context::new(self.bot.clone(), update);
                            context.extensions_mut().extend(extensions.clone());
                            work.admit(id, executor.submit(context), album_part);
                        }
                        Ok(None) => {
                            last_lookahead = lookahead.then(Instant::now);
                        }
                        Err(source) => {
                            work.errors.push(PollingRunError::Source { source });
                            break;
                        }
                    }
                }
            }
        }
        if let Err(source) = tokio::time::timeout(self.shutdown_timeout, work.drain(false)).await {
            work.errors.push(PollingRunError::ShutdownTimeout {
                timeout: self.shutdown_timeout,
                source,
            });
            for update in &work.pending {
                update.task.abort();
            }
            work.drain(true).await;
        }
        if let Err(source) = self.confirm_offset(work.confirmed).await {
            work.errors.push(PollingRunError::Source { source });
        }
        work.result()
    }

    fn buffer_new_updates(
        &mut self,
        updates: Vec<Update>,
        confirmed: Option<i64>,
        acknowledgements: &VecDeque<Acknowledgement>,
    ) {
        for update in updates {
            let id = update.update_id;
            if confirmed.is_some_and(|offset| id < offset)
                || acknowledgements.iter().any(|ack| ack.id == id)
                || self
                    .buffered
                    .iter()
                    .any(|buffered| buffered.update_id == id)
            {
                continue;
            }
            stop_watched_draft(&self.bot, &update);
            if self.buffered.len() + acknowledgements.len() < usize::from(BATCH_LIMIT) {
                self.buffered.push_back(update);
            }
        }
    }
}

struct PendingUpdate {
    id: i64,
    task: DispatchTask,
    album_part: bool,
}

struct CompletedUpdate {
    id: i64,
    result: Result<RouteOutcome, HandlerError>,
}

impl Future for PendingUpdate {
    type Output = CompletedUpdate;

    fn poll(mut self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Self::Output> {
        let id = self.id;
        Pin::new(&mut self.task)
            .poll(cx)
            .map(|result| CompletedUpdate { id, result })
    }
}

struct Acknowledgement {
    id: i64,
    done: bool,
}

struct Work {
    pending: FuturesUnordered<PendingUpdate>,
    acknowledgements: VecDeque<Acknowledgement>,
    confirmed: Option<i64>,
    errors: Vec<PollingRunError>,
}

impl Work {
    fn new(confirmed: Option<i64>) -> Self {
        Self {
            pending: FuturesUnordered::new(),
            acknowledgements: VecDeque::new(),
            confirmed,
            errors: Vec::new(),
        }
    }

    fn admit(&mut self, id: i64, task: DispatchTask, album_part: bool) {
        self.acknowledgements
            .push_back(Acknowledgement { id, done: false });
        self.pending.push(PendingUpdate {
            id,
            task,
            album_part,
        });
    }

    fn complete(&mut self, update: CompletedUpdate, aborting: bool) {
        let cancelled = update.result.as_ref().err().is_some_and(|error| {
            matches!(
                error.downcast_ref::<ExecutionError>(),
                Some(ExecutionError::Cancelled { .. })
            )
        });
        if !cancelled {
            let ack = self
                .acknowledgements
                .iter_mut()
                .find(|ack| ack.id == update.id && !ack.done)
                .expect("each dispatched update has an uncompleted acknowledgement");
            ack.done = true;
            while self.acknowledgements.front().is_some_and(|ack| ack.done) {
                let ack = self
                    .acknowledgements
                    .pop_front()
                    .expect("completed acknowledgement exists at the front");
                let offset = ack.id.checked_add(1).expect(
                    "Polling validated that the delivered update ID has a representable offset",
                );
                self.confirmed = Some(
                    self.confirmed
                        .map_or(offset, |previous| previous.max(offset)),
                );
            }
        }
        if let Err(source) = update.result
            && (!aborting || !cancelled)
        {
            self.errors.push(PollingRunError::Handler {
                update_id: update.id,
                source,
            });
        }
    }

    async fn drain(&mut self, aborting: bool) {
        while let Some(update) = self.pending.next().await {
            self.complete(update, aborting);
        }
    }

    fn result(mut self) -> Result<(), PollingRunError> {
        match self.errors.len() {
            0 => Ok(()),
            1 => Err(self.errors.remove(0)),
            _ => Err(PollingRunError::Multiple {
                source: Box::new(self.errors.remove(0)),
                other_errors: self.errors,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::future::ready;
    use std::sync::Arc;

    use paperplane_client::{Bot, DeleteWebhook, GetUpdates, Retry};
    use paperplane_test::{MockResponse, MockTransport};
    use tokio::sync::Notify;

    use super::*;
    use crate::{Concurrency, Data, HandlerResult, Router, filters::any};

    #[tokio::test(start_paused = true)]
    async fn signal_registration_failure_preserves_the_source_without_starting_polling() {
        let transport = MockTransport::new([]);
        let journal = transport.journal();
        let bot = Bot::with_transport("42:signal-secret".parse().unwrap(), transport).build();
        let router = Router::new();
        let executor = UpdateExecutor::new(router.clone(), Concurrency::default()).unwrap();
        let error = Polling::new(bot, &router)
            .run_with(
                &executor,
                &Extensions::default(),
                ready(Err(io::Error::other("signal registration failed"))),
            )
            .await
            .unwrap_err();
        let PollingRunError::Signal { source } = error else {
            panic!("expected signal error")
        };
        assert_eq!(source.to_string(), "signal registration failed");
        assert_eq!(journal.snapshot().unwrap(), []);
    }

    #[tokio::test(start_paused = true)]
    async fn source_context_receives_the_given_dependencies() {
        let stop = Arc::new(Notify::new());
        let shutdown = Arc::clone(&stop);
        let router = Router::new().message(any(), move |value: Data<u32>| {
            let shutdown = Arc::clone(&shutdown);
            async move {
                assert_eq!(*value, 42);
                shutdown.notify_one();
                Ok(()) as HandlerResult
            }
        });
        let update = serde_json::from_value(serde_json::json!({"update_id":7,"message":{"message_id":1,"date":1,"chat":{"id":7,"type":"private"}}})).unwrap();
        let transport = MockTransport::new([
            MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
            MockResponse::ok::<GetUpdates>(&vec![update]).unwrap(),
            MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
        ]);
        let bot = Bot::with_transport("42:signal-secret".parse().unwrap(), transport)
            .retry(Retry::disabled())
            .build();
        let executor = UpdateExecutor::new(router.clone(), Concurrency::default()).unwrap();
        let mut extensions = Extensions::default();
        extensions.insert(42_u32);
        Polling::new(bot, &router)
            .run_with(&executor, &extensions, async {
                stop.notified().await;
                Ok(())
            })
            .await
            .unwrap();
    }
}
