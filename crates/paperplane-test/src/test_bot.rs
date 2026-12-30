use std::collections::BTreeSet;
use std::error::Error;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use paperplane_client::{Bot, BotBuilder, Retry};
use paperplane_dispatch::{BotUser, Dispatcher, DispatcherError, Extension, RouteOutcome, Router};
use paperplane_types::Update;

use crate::dialog::{Incoming, Outgoing, render};
use crate::telegram::stored;
use crate::{FakeTelegram, Journal};

const TIMER_TICK: Duration = Duration::from_millis(1);

#[derive(Debug)]
pub struct TestBot {
    dispatcher: Dispatcher,
    bot: Bot,
    telegram: FakeTelegram,
    updates: AtomicI64,
    checked: Mutex<BTreeSet<usize>>,
    incoming: Mutex<Vec<Incoming>>,
}

#[cfg(feature = "fsm")]
fn with_default_state_storage(dispatcher: Dispatcher) -> Dispatcher {
    dispatcher.extension(paperplane_fsm::FsmExtension::default())
}

#[cfg(not(feature = "fsm"))]
fn with_default_state_storage(dispatcher: Dispatcher) -> Dispatcher {
    dispatcher
}

fn causes(error: &(dyn Error + 'static)) -> String {
    let mut causes = vec![error.to_string()];
    let mut source = error.source();
    while let Some(cause) = source {
        causes.push(cause.to_string());
        source = cause.source();
    }
    causes.join(": ")
}

fn bot_builder(telegram: &FakeTelegram) -> BotBuilder {
    Bot::with_transport(telegram.token(), telegram.clone()).retry(Retry::disabled())
}

impl TestBot {
    #[must_use]
    pub fn new(router: Router) -> Self {
        Self::from_dispatcher(with_default_state_storage(Dispatcher::new(router)))
    }

    #[must_use]
    pub fn from_dispatcher(dispatcher: Dispatcher) -> Self {
        let telegram = FakeTelegram::new();
        let bot = bot_builder(&telegram).build();
        Self {
            dispatcher: dispatcher.data(BotUser(telegram.me())),
            bot,
            telegram,
            updates: AtomicI64::new(0),
            checked: Mutex::new(BTreeSet::new()),
            incoming: Mutex::new(Vec::new()),
        }
    }

    #[must_use]
    pub fn data<T: Send + Sync + 'static>(mut self, value: T) -> Self {
        self.dispatcher = self.dispatcher.data(value);
        self
    }

    #[must_use]
    pub fn extension<E: Extension>(mut self, extension: E) -> Self {
        self.dispatcher = self.dispatcher.extension(extension);
        self
    }

    #[must_use]
    pub fn configure_bot(mut self, configure: impl FnOnce(BotBuilder) -> BotBuilder) -> Self {
        self.bot = configure(bot_builder(&self.telegram)).build();
        self
    }

    pub fn bot(&self) -> &Bot {
        &self.bot
    }

    pub async fn advance(&self, duration: impl Into<Duration>) {
        tokio::time::sleep(duration.into() + TIMER_TICK).await;
    }

    pub fn telegram(&self) -> &FakeTelegram {
        &self.telegram
    }

    pub fn journal(&self) -> Journal {
        self.telegram.journal()
    }

    pub async fn feed(&self, update: Update) -> Result<RouteOutcome, DispatcherError> {
        self.remember(&update);
        self.telegram.observe(&update);
        self.dispatcher.feed(self.bot.clone(), update).await
    }

    pub fn transcript(&self) -> String {
        let requests: Vec<Outgoing> = self
            .requests()
            .into_iter()
            .enumerate()
            .map(|(index, request)| Outgoing::new(index, request))
            .collect();
        render(&self.incoming(), &requests)
    }

    fn remember(&self, update: &Update) {
        let event = Incoming {
            before: self.request_count(),
            update: stored(update),
        };
        self.incoming().push(event);
    }

    fn incoming(&self) -> MutexGuard<'_, Vec<Incoming>> {
        self.incoming.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) async fn deliver(&self, update: Update) -> RouteOutcome {
        match self.feed(update).await {
            Ok(outcome) => outcome,
            Err(error) => panic!("the bot failed to handle the update: {}", causes(&error)),
        }
    }

    pub(crate) fn next_update_id(&self) -> i64 {
        self.updates.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub(crate) fn request_count(&self) -> usize {
        self.requests().len()
    }

    pub(crate) fn unchecked(&self, since: usize) -> Vec<Outgoing> {
        let checked = self.checked();
        self.requests()
            .into_iter()
            .enumerate()
            .skip(since)
            .filter(|(index, _)| !checked.contains(index))
            .map(|(index, request)| Outgoing::new(index, request))
            .collect()
    }

    pub(crate) fn check(&self, index: usize) {
        self.checked().insert(index);
    }

    fn checked(&self) -> MutexGuard<'_, BTreeSet<usize>> {
        self.checked.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn requests(&self) -> Vec<crate::RecordedRequest> {
        match self.journal().snapshot() {
            Ok(requests) => requests,
            Err(error) => panic!("{error}"),
        }
    }
}
