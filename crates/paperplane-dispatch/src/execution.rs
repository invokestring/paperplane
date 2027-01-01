use std::collections::{HashMap, VecDeque, hash_map::Entry};
use std::fmt;
use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::task::{Context as TaskContext, Poll};
use std::time::Duration;

use futures_util::FutureExt;
use paperplane_types::{Message, UpdateKind};
use tokio::sync::{mpsc, oneshot};
use tokio::task::{AbortHandle, Id, JoinSet};
use tokio::time::{Instant, sleep_until};

use crate::streaming::stop_watched_draft;
use crate::{
    Context, ErasedHandler, HandlerError, HandlerResult, MediaGroup, RouteOutcome, Router,
};

const MEDIA_GROUP_TIMEOUT: Duration = Duration::from_millis(500);
const MEDIA_GROUP_LIMIT: usize = 10;

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Concurrency {
    PerChat {
        limit: usize,
    },
    Unordered {
        limit: usize,
    },
    Sequential,
    Keyed {
        limit: usize,
        key: fn(&Context) -> Option<i64>,
    },
}

impl Default for Concurrency {
    fn default() -> Self {
        Self::per_chat(256)
    }
}

impl Concurrency {
    #[must_use]
    pub fn per_chat(limit: usize) -> Self {
        Self::PerChat { limit }
    }

    #[must_use]
    pub fn keyed(limit: usize, key: fn(&Context) -> Option<i64>) -> Self {
        Self::Keyed { limit, key }
    }

    fn limit(self) -> usize {
        match self {
            Self::PerChat { limit } | Self::Unordered { limit } | Self::Keyed { limit, .. } => {
                limit
            }
            Self::Sequential => 1,
        }
    }

    fn key(self, context: &Context) -> Option<QueueKey> {
        let key = match self {
            Self::PerChat { .. } => crate::generated::chat_event(context)
                .map(|chat| EventKey::Chat(chat.id.0))
                .or_else(|| {
                    crate::generated::user_event(context).map(|user| EventKey::User(user.id.0))
                }),
            Self::Keyed { key, .. } => key(context).map(EventKey::Custom),
            Self::Sequential | Self::Unordered { .. } => None,
        };
        key.map(|key| QueueKey {
            bot: context.bot().id().0,
            key,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("concurrency limit must be greater than zero")]
pub struct InvalidConcurrency;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ExecutionError {
    #[error("update processing panicked")]
    Panicked,
    #[error("handler exceeded its timeout of {timeout:?}")]
    TimedOut {
        timeout: Duration,
        #[source]
        source: tokio::time::error::Elapsed,
    },
    #[error("update task was cancelled by the runtime")]
    Cancelled {
        #[source]
        source: HandlerError,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum EventKey {
    Chat(i64),
    User(i64),
    Custom(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct QueueKey {
    bot: i64,
    key: EventKey,
}

type DispatchResult = Result<RouteOutcome, HandlerError>;

#[derive(Debug)]
enum Reply {
    Single {
        id: u64,
        sender: oneshot::Sender<DispatchResult>,
    },
    Album(Vec<Job>),
}

impl Reply {
    fn forget(&mut self, cancelled: u64) -> bool {
        match self {
            Self::Single { id, .. } => *id == cancelled,
            Self::Album(parts) => {
                parts.retain_mut(|part| !part.reply.forget(cancelled));
                parts.is_empty()
            }
        }
    }
}

#[derive(Debug)]
struct Job {
    context: Context,
    key: Option<QueueKey>,
    reply: Reply,
    order: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct AlbumKey {
    bot: i64,
    chat: i64,
    media_group_id: String,
}

#[derive(Debug)]
struct Album {
    parts: Vec<Job>,
    deadline: Instant,
}

#[derive(Debug)]
enum Command {
    Submit {
        context: Context,
        key: Option<QueueKey>,
        id: u64,
        sender: oneshot::Sender<DispatchResult>,
    },
    Cancel(u64),
    Close(oneshot::Sender<()>),
    AbortAll(oneshot::Sender<bool>),
}

#[derive(Debug, Default)]
struct Counts {
    pending: AtomicUsize,
    active: AtomicUsize,
    keys: AtomicUsize,
}

#[derive(Debug)]
struct Shared {
    router: Router,
    policy: Concurrency,
    next_id: AtomicU64,
    commands: OnceLock<mpsc::UnboundedSender<Command>>,
    counts: Arc<Counts>,
    closing: AtomicBool,
}

#[derive(Debug, Clone)]
pub struct UpdateExecutor {
    shared: Arc<Shared>,
    timeout: Option<Duration>,
    media_groups: Option<Duration>,
}

impl UpdateExecutor {
    pub fn new(router: Router, policy: Concurrency) -> Result<Self, InvalidConcurrency> {
        if policy.limit() == 0 {
            return Err(InvalidConcurrency);
        }
        Ok(Self {
            media_groups: router.has_media_groups().then_some(MEDIA_GROUP_TIMEOUT),
            shared: Arc::new(Shared {
                router,
                policy,
                next_id: AtomicU64::new(0),
                commands: OnceLock::new(),
                counts: Arc::default(),
                closing: AtomicBool::new(false),
            }),
            timeout: None,
        })
    }

    #[must_use]
    pub fn handler_timeout(mut self, timeout: impl Into<Duration>) -> Self {
        self.timeout = Some(timeout.into());
        self
    }

    #[must_use]
    pub fn media_group_timeout(mut self, timeout: impl Into<Duration>) -> Self {
        let timeout = timeout.into();
        self.media_groups = self.media_groups.map(|_| timeout);
        self
    }

    pub fn submit(&self, mut context: Context) -> DispatchTask {
        let key = self.shared.policy.key(&context);
        if let Some(timeout) = self.timeout {
            context.extensions_mut().insert(HandlerTimeout(timeout));
        }
        let id = self.shared.next_id.fetch_add(1, Ordering::Relaxed);
        let commands = self.shared.commands.get_or_init(|| {
            let (sender, receiver) = mpsc::unbounded_channel();
            let driver = Driver {
                router: self.shared.router.clone(),
                policy: self.shared.policy,
                waiting: VecDeque::new(),
                active: HashMap::new(),
                keys: HashMap::new(),
                blocked: 0,
                tasks: JoinSet::new(),
                counts: Arc::clone(&self.shared.counts),
                closed: false,
                idle: Vec::new(),
                albums: HashMap::new(),
                media_groups: self.media_groups,
                next_order: 0,
            };
            tokio::spawn(driver.run(receiver));
            sender
        });
        let (sender, receiver) = oneshot::channel();
        if !self.shared.closing.load(Ordering::Acquire) {
            stop_watched_draft(context.bot(), context.update());
            let _ = commands.send(Command::Submit {
                context,
                key,
                id,
                sender,
            });
        }
        DispatchTask {
            id,
            shared: Arc::clone(&self.shared),
            receiver,
            completed: false,
        }
    }

    pub fn pending(&self) -> usize {
        self.shared.counts.pending.load(Ordering::Relaxed)
    }

    pub fn active(&self) -> usize {
        self.shared.counts.active.load(Ordering::Relaxed)
    }

    pub fn active_keys(&self) -> usize {
        self.shared.counts.keys.load(Ordering::Relaxed)
    }

    pub(crate) fn limit(&self) -> usize {
        self.shared.policy.limit()
    }

    pub(crate) fn album_timeout(&self) -> Option<Duration> {
        self.media_groups
    }

    pub(crate) fn close(&self) -> impl Future<Output = Result<(), ExecutionError>> + Send + '_ {
        self.shared.closing.store(true, Ordering::Release);
        let receiver = self.shared.commands.get().map(|commands| {
            let (sender, receiver) = oneshot::channel();
            let _ = commands.send(Command::Close(sender));
            receiver
        });
        async move {
            if let Some(receiver) = receiver {
                receiver.await.map_err(|source| ExecutionError::Cancelled {
                    source: source.into(),
                })?;
            }
            Ok(())
        }
    }

    pub(crate) async fn abort_all(&self) -> Result<bool, ExecutionError> {
        if let Some(commands) = self.shared.commands.get() {
            let (sender, receiver) = oneshot::channel();
            let _ = commands.send(Command::AbortAll(sender));
            receiver.await.map_err(|source| ExecutionError::Cancelled {
                source: source.into(),
            })
        } else {
            Ok(false)
        }
    }
}

struct Flight {
    key: Option<QueueKey>,
    reply: Reply,
    abort: AbortHandle,
}

struct Driver {
    router: Router,
    policy: Concurrency,
    waiting: VecDeque<Job>,
    active: HashMap<Id, Flight>,
    keys: HashMap<QueueKey, VecDeque<Job>>,
    blocked: usize,
    tasks: JoinSet<DispatchResult>,
    counts: Arc<Counts>,
    closed: bool,
    idle: Vec<oneshot::Sender<()>>,
    albums: HashMap<AlbumKey, Album>,
    media_groups: Option<Duration>,
    next_order: u64,
}

impl Driver {
    async fn run(mut self, mut receiver: mpsc::UnboundedReceiver<Command>) {
        loop {
            self.schedule();
            if self.tasks.is_empty() && self.albums.is_empty() {
                let Some(command) = receiver.recv().await else {
                    break;
                };
                self.receive(command, &mut receiver);
                continue;
            }
            let deadline = self.albums.values().map(|album| album.deadline).min();
            tokio::select! {
                () = async { sleep_until(deadline.expect("the album timer is enabled")).await }, if deadline.is_some() => {
                    self.flush_albums(Some(Instant::now()));
                }
                command = receiver.recv() => {
                    let Some(command) = command else { break; };
                    self.receive(command, &mut receiver);
                }
                result = self.tasks.join_next_with_id(), if !self.tasks.is_empty() => {
                    let result = result.expect("nonempty join set yields a completion");
                    let (id, result) = match result {
                        Ok(result) => result,
                        Err(error) => (error.id(), Err(if error.is_panic() {
                            ExecutionError::Panicked
                        } else {
                            ExecutionError::Cancelled { source: error.into() }
                        }.into())),
                    };
                    let flight = self.active.remove(&id).expect("every spawned update has an active record");
                    self.complete(flight.reply, result);
                    if let Some(key) = flight.key {
                        self.release(key);
                    }
                }
            }
        }
    }

    fn receive(&mut self, first: Command, receiver: &mut mpsc::UnboundedReceiver<Command>) {
        self.command(first);
        for _ in 0..receiver.len() {
            let command = receiver
                .try_recv()
                .expect("only the driver removes queued commands");
            self.command(command);
        }
    }

    fn command(&mut self, command: Command) {
        match command {
            Command::Submit {
                context,
                key,
                id,
                sender,
            } => {
                if self.closed {
                    return;
                }
                let order = self.next_order;
                self.next_order += 1;
                let job = Job {
                    context,
                    key,
                    order,
                    reply: Reply::Single { id, sender },
                };
                if let Some((key, timeout)) = self.album_key(&job) {
                    self.collect(key, job, timeout);
                } else {
                    self.waiting.push_back(job);
                }
            }
            Command::Close(sender) => {
                self.closed = true;
                self.idle.push(sender);
                self.flush_albums(None);
            }
            Command::AbortAll(sender) => {
                let busy = !self.waiting.is_empty()
                    || !self.albums.is_empty()
                    || self
                        .active
                        .values()
                        .any(|flight| !flight.abort.is_finished());
                self.albums.clear();
                self.waiting.clear();
                if self.blocked > 0 {
                    for queue in self.keys.values_mut() {
                        queue.clear();
                    }
                    self.blocked = 0;
                }
                for flight in self.active.values() {
                    flight.abort.abort();
                }
                let _ = sender.send(busy);
            }
            Command::Cancel(id) => self.cancel(id),
        }
    }

    fn cancel(&mut self, id: u64) {
        self.albums.retain(|_, album| {
            album.parts.retain_mut(|part| !part.reply.forget(id));
            !album.parts.is_empty()
        });
        if self.blocked > 0 {
            for queue in self.keys.values_mut() {
                if let Some(index) = queue.iter_mut().position(|job| job.reply.forget(id)) {
                    queue.remove(index);
                    self.blocked -= 1;
                    return;
                }
            }
        }
        if let Some(index) = self.waiting.iter_mut().position(|job| job.reply.forget(id)) {
            self.waiting.remove(index);
        } else if let Some(flight) = self
            .active
            .values_mut()
            .find_map(|flight| flight.reply.forget(id).then_some(&flight.abort))
        {
            flight.abort();
        }
    }

    fn album_key(&self, job: &Job) -> Option<(AlbumKey, Duration)> {
        let timeout = self.media_groups?;
        let UpdateKind::Message(message) = &job.context.update().kind else {
            return None;
        };
        let key = AlbumKey {
            bot: job.context.bot().id().0,
            chat: message.chat.id.0,
            media_group_id: message.media_group_id.clone()?,
        };
        Some((key, timeout))
    }

    fn collect(&mut self, key: AlbumKey, job: Job, timeout: Duration) {
        let album = self.albums.entry(key).or_insert_with(|| Album {
            parts: Vec::new(),
            deadline: Instant::now(),
        });
        album.parts.push(job);
        album.deadline = if album.parts.len() < MEDIA_GROUP_LIMIT {
            Instant::now() + timeout
        } else {
            Instant::now()
        };
    }

    fn flush_albums(&mut self, due: Option<Instant>) {
        let ready: Vec<AlbumKey> = self
            .albums
            .iter()
            .filter(|(_, album)| due.is_none_or(|due| album.deadline <= due))
            .map(|(key, _)| key.clone())
            .collect();
        for key in ready {
            if let Some(album) = self.albums.remove(&key)
                && let Some(job) = album_job(album.parts)
            {
                let index = self
                    .waiting
                    .partition_point(|queued| queued.order < job.order);
                self.waiting.insert(index, job);
            }
        }
    }

    fn complete(&mut self, reply: Reply, result: DispatchResult) {
        match (reply, result) {
            (Reply::Single { sender, .. }, result) => {
                let _ = sender.send(result);
            }
            (Reply::Album(parts), Ok(RouteOutcome::Unhandled)) => {
                if let Some(order) = parts.iter().map(|part| part.order).min() {
                    let index = self.waiting.partition_point(|queued| queued.order < order);
                    for mut part in parts.into_iter().rev() {
                        part.order = order;
                        self.waiting.insert(index, part);
                    }
                }
            }
            (Reply::Album(parts), result) => {
                let handled = std::iter::repeat_with(|| Ok(RouteOutcome::Handled));
                for (part, result) in parts
                    .into_iter()
                    .zip(std::iter::once(result).chain(handled))
                {
                    self.complete(part.reply, result);
                }
            }
        }
    }

    fn can_start(&self, job: &Job) -> bool {
        if job.key.is_some_and(|key| self.keys.contains_key(&key)) {
            return false;
        }
        let sequential = matches!(self.policy, Concurrency::Sequential);
        (job.key.is_none() && !sequential)
            || !self.albums.values().any(|album| {
                album.parts.first().is_some_and(|part| {
                    part.order < job.order && (sequential || part.key == job.key)
                })
            })
    }

    fn start(&mut self, job: Job) {
        let abort = self
            .tasks
            .spawn(dispatch_job(self.router.clone(), job.context));
        self.active.insert(
            abort.id(),
            Flight {
                key: job.key,
                reply: job.reply,
                abort,
            },
        );
    }

    fn release(&mut self, key: QueueKey) {
        let Entry::Occupied(mut entry) = self.keys.entry(key) else {
            unreachable!("every active keyed task owns a queue");
        };
        if let Some(next) = entry.get_mut().pop_front() {
            self.blocked -= 1;
            self.start(next);
        } else {
            entry.remove();
        }
    }

    fn schedule(&mut self) {
        while self.active.len() < self.policy.limit() {
            let next = if self.media_groups.is_some() {
                self.waiting
                    .iter()
                    .position(|job| self.can_start(job))
                    .and_then(|index| self.waiting.remove(index))
            } else {
                self.waiting.pop_front()
            };
            let Some(job) = next else { break };
            if let Some(key) = job.key {
                match self.keys.entry(key) {
                    Entry::Vacant(entry) => {
                        entry.insert(VecDeque::new());
                    }
                    Entry::Occupied(mut entry) => {
                        entry.get_mut().push_back(job);
                        self.blocked += 1;
                        continue;
                    }
                }
            }
            self.start(job);
        }
        let collected: usize = self.albums.values().map(|album| album.parts.len()).sum();
        self.counts.pending.store(
            self.waiting.len() + self.blocked + collected,
            Ordering::Relaxed,
        );
        self.counts
            .active
            .store(self.active.len(), Ordering::Relaxed);
        self.counts.keys.store(self.keys.len(), Ordering::Relaxed);
        if self.waiting.is_empty() && self.active.is_empty() && self.albums.is_empty() {
            for sender in self.idle.drain(..) {
                let _ = sender.send(());
            }
        }
    }
}

fn album_job(mut parts: Vec<Job>) -> Option<Job> {
    let order = parts.first()?.order;
    parts.sort_by_key(|part| part_message(part).map(|message| message.message_id));
    let messages = parts.iter().filter_map(part_message).cloned().collect();
    let first = parts.first()?;
    let key = first.key;
    let mut context = first.context.clone();
    let group = MediaGroup::collect(context.bot(), messages)?;
    context.extensions_mut().insert(group);
    Some(Job {
        context,
        key,
        order,
        reply: Reply::Album(parts),
    })
}

fn part_message(part: &Job) -> Option<&Message> {
    match &part.context.update().kind {
        UpdateKind::Message(message) => Some(message),
        _ => None,
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        self.counts.pending.store(0, Ordering::Relaxed);
        self.counts.active.store(0, Ordering::Relaxed);
        self.counts.keys.store(0, Ordering::Relaxed);
    }
}

#[must_use = "dropping the task cancels its queued or running update"]
pub struct DispatchTask {
    id: u64,
    shared: Arc<Shared>,
    receiver: oneshot::Receiver<DispatchResult>,
    completed: bool,
}

impl fmt::Debug for DispatchTask {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DispatchTask")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl Future for DispatchTask {
    type Output = DispatchResult;

    fn poll(mut self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Self::Output> {
        let result = Pin::new(&mut self.receiver).poll(cx);
        if result.is_ready() {
            self.completed = true;
        }
        result.map(|result| {
            result.unwrap_or_else(|error| {
                Err(ExecutionError::Cancelled {
                    source: error.into(),
                }
                .into())
            })
        })
    }
}

impl Drop for DispatchTask {
    fn drop(&mut self) {
        if !self.completed {
            self.abort();
        }
    }
}

impl DispatchTask {
    pub fn abort(&self) {
        if let Some(commands) = self.shared.commands.get() {
            let _ = commands.send(Command::Cancel(self.id));
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct HandlerTimeout(Duration);

pub(crate) async fn isolate<T>(
    future: impl Future<Output = Result<T, HandlerError>>,
) -> Result<T, HandlerError> {
    AssertUnwindSafe(future)
        .catch_unwind()
        .await
        .unwrap_or_else(|_| Err(ExecutionError::Panicked.into()))
}

async fn route(router: Router, context: Context) -> Result<RouteOutcome, HandlerError> {
    isolate(async { router.dispatch(context).await }).await
}

#[cfg(feature = "metrics")]
async fn dispatch_job(router: Router, context: Context) -> Result<RouteOutcome, HandlerError> {
    let mut observation = crate::observe::UpdateObservation::start(&context);
    let result = route(router, context).await;
    observation.finish(&result);
    result
}

#[cfg(not(feature = "metrics"))]
async fn dispatch_job(router: Router, context: Context) -> Result<RouteOutcome, HandlerError> {
    route(router, context).await
}

#[cfg(feature = "metrics")]
pub(crate) async fn run_handler(
    handler: Arc<dyn ErasedHandler>,
    context: Context,
) -> HandlerResult {
    let timing = crate::observe::HandlerTiming::start(&context);
    timing.finish(run_within_timeout(handler, context).await)
}

#[cfg(not(feature = "metrics"))]
pub(crate) async fn run_handler(
    handler: Arc<dyn ErasedHandler>,
    context: Context,
) -> HandlerResult {
    run_within_timeout(handler, context).await
}

async fn run_within_timeout(handler: Arc<dyn ErasedHandler>, context: Context) -> HandlerResult {
    let timeout = context
        .extensions()
        .get::<HandlerTimeout>()
        .map(|timeout| timeout.0);
    let future = isolate(async move { handler.call(context).await });
    if let Some(timeout) = timeout {
        tokio::time::timeout(timeout, future)
            .await
            .map_err(|source| ExecutionError::TimedOut { timeout, source })?
    } else {
        future.await
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use paperplane_client::Bot;
    use paperplane_test::MockTransport;
    use serde_json::json;

    use super::*;
    use crate::filters::any;

    type Seen = Arc<Mutex<Vec<usize>>>;

    fn executor(seen: &Seen) -> UpdateExecutor {
        let seen = Arc::clone(seen);
        let router = Router::new().media_group(any(), move |group: MediaGroup| {
            let seen = Arc::clone(&seen);
            async move {
                seen.lock().unwrap().push(group.messages.len());
                Ok(()) as HandlerResult
            }
        });
        UpdateExecutor::new(router, Concurrency::default()).unwrap()
    }

    fn part(message_id: i64) -> Context {
        let bot =
            Bot::with_transport("42:album-secret".parse().unwrap(), MockTransport::new([])).build();
        let update = serde_json::from_value(json!({
            "update_id": message_id,
            "message": {
                "message_id": message_id,
                "date": 1,
                "chat": {"id": 7, "type": "private"},
                "media_group_id": "g"
            }
        }))
        .unwrap();
        Context::new(bot, update)
    }

    async fn complete_queued_task(
        result: DispatchResult,
    ) -> (DispatchResult, mpsc::UnboundedReceiver<Command>) {
        let executor = UpdateExecutor::new(Router::new(), Concurrency::default()).unwrap();
        let (sender, mut commands) = mpsc::unbounded_channel();
        executor.shared.commands.set(sender).unwrap();
        let task = executor.submit(part(1));
        let Command::Submit { sender, .. } = commands.try_recv().unwrap() else {
            panic!("a submitted update must contain a single completion sender")
        };
        sender.send(result).unwrap();
        (task.await, commands)
    }

    #[tokio::test]
    async fn dropping_a_completed_success_does_not_queue_a_cancellation() {
        let (result, mut commands) = complete_queued_task(Ok(RouteOutcome::Handled)).await;
        assert_eq!(result.unwrap(), RouteOutcome::Handled);
        assert!(commands.try_recv().is_err());
    }

    #[tokio::test]
    async fn dropping_a_completed_error_does_not_queue_a_cancellation() {
        let original =
            std::io::Error::new(std::io::ErrorKind::PermissionDenied, "original failure");
        let (result, mut commands) = complete_queued_task(Err(original.into())).await;
        let error = result.unwrap_err();
        assert_eq!(
            error.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::PermissionDenied
        );
        assert_eq!(error.to_string(), "original failure");
        assert!(commands.try_recv().is_err());
    }

    #[tokio::test(start_paused = true)]
    async fn closing_dispatches_collected_albums_before_the_executor_becomes_idle() {
        let seen = Seen::default();
        let executor = executor(&seen);
        let first = executor.submit(part(1));
        let second = executor.submit(part(2));
        tokio::task::yield_now().await;
        assert_eq!((executor.pending(), executor.active()), (2, 0));
        let started = Instant::now();
        executor.close().await.unwrap();
        assert_eq!(started.elapsed(), Duration::ZERO);
        assert_eq!(first.await.unwrap(), RouteOutcome::Handled);
        assert_eq!(second.await.unwrap(), RouteOutcome::Handled);
        assert_eq!(*seen.lock().unwrap(), [2]);
        assert_eq!(executor.pending(), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn abort_cancels_blocked_jobs_without_starting_them_and_releases_the_key() {
        let router = Router::new().message(any(), |update: paperplane_types::Update| async move {
            if update.update_id == 1 {
                std::future::pending::<()>().await;
            }
            Ok(()) as HandlerResult
        });
        let executor = UpdateExecutor::new(router, Concurrency::default()).unwrap();
        let tasks = [
            executor.submit(part(1)),
            executor.submit(part(2)),
            executor.submit(part(3)),
        ];
        tokio::task::yield_now().await;
        assert_eq!((executor.active(), executor.pending()), (1, 2));
        assert!(executor.abort_all().await.unwrap());
        for task in tasks {
            assert!(matches!(
                task.await.unwrap_err().downcast_ref::<ExecutionError>(),
                Some(ExecutionError::Cancelled { .. })
            ));
        }
        assert_eq!(
            executor.submit(part(4)).await.unwrap(),
            RouteOutcome::Handled
        );
        assert_eq!((executor.active_keys(), executor.pending()), (0, 0));
    }

    #[tokio::test(start_paused = true)]
    async fn aborting_drops_collected_albums_and_cancels_their_parts() {
        let seen = Seen::default();
        let executor = executor(&seen);
        let first = executor.submit(part(1));
        let second = executor.submit(part(2));
        tokio::task::yield_now().await;
        assert!(executor.abort_all().await.unwrap());
        for task in [first, second] {
            let error = task.await.unwrap_err();
            assert!(matches!(
                error.downcast_ref::<ExecutionError>(),
                Some(ExecutionError::Cancelled { .. })
            ));
        }
        assert!(seen.lock().unwrap().is_empty());
        assert!(!executor.abort_all().await.unwrap());
    }
}
