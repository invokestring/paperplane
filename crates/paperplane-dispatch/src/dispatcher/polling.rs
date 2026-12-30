use std::collections::HashSet;
use std::future::Future;
use std::io;
use std::sync::atomic::Ordering;

use futures_util::stream::{FuturesUnordered, StreamExt};
use paperplane_client::Bot;
use paperplane_types::UserId;
use tokio_util::sync::CancellationToken;

use super::bots::{Answer, Bots, BotsError};
use super::members::{Entrance, Members};
use super::{Dispatcher, DispatcherError};
use crate::{BotUser, LifecycleContext, Polling, UpdateExecutor};

#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a collection of paperplane bots",
    note = "pass a Bot, an array of Bot, or Vec<Bot>"
)]
pub trait IntoBots {
    fn into_bots(self) -> Vec<Bot>;
}

impl IntoBots for Bot {
    fn into_bots(self) -> Vec<Bot> {
        vec![self]
    }
}

impl IntoBots for Vec<Bot> {
    fn into_bots(self) -> Vec<Bot> {
        self
    }
}

impl<const N: usize> IntoBots for [Bot; N] {
    fn into_bots(self) -> Vec<Bot> {
        Vec::from(self)
    }
}

pub(super) fn validate_bots<'a>(
    bots: impl IntoIterator<Item = &'a Bot>,
) -> Result<(), DispatcherError> {
    let mut ids = HashSet::new();
    for bot in bots {
        if !ids.insert(bot.id()) {
            return Err(DispatcherError::DuplicateBot { bot_id: bot.id() });
        }
    }
    if ids.is_empty() {
        return Err(DispatcherError::NoBots);
    }
    Ok(())
}

struct BotRun {
    bot_id: UserId,
    context: Option<LifecycleContext>,
    result: Result<(), DispatcherError>,
}

fn announce(done: Answer<()>, prepared: Result<bool, DispatcherError>) -> bool {
    match prepared {
        Ok(true) => {
            let _ = done.send(Ok(()));
            true
        }
        Ok(false) => false,
        Err(source) => {
            let _ = done.send(Err(BotsError::Dispatcher { source }));
            false
        }
    }
}

pub(super) struct ActiveRun<'a>(pub(super) &'a Dispatcher);

impl Drop for ActiveRun<'_> {
    fn drop(&mut self) {
        self.0.shutdown();
        self.0.running.store(false, Ordering::Release);
    }
}

impl Dispatcher {
    pub async fn run_polling(&self, bots: impl IntoBots + Send) -> Result<(), DispatcherError> {
        self.run_with_shutdown(bots.into_bots(), crate::shutdown_signal())
            .await
    }

    pub async fn run_polling_until(
        &self,
        bots: impl IntoBots + Send,
        shutdown: impl Future<Output = ()> + Send,
    ) -> Result<(), DispatcherError> {
        self.run_with_shutdown(bots.into_bots(), async move {
            shutdown.await;
            Ok(())
        })
        .await
    }

    async fn run_with_shutdown(
        &self,
        bots: Vec<Bot>,
        shutdown: impl Future<Output = io::Result<()>> + Send,
    ) -> Result<(), DispatcherError> {
        validate_bots(&bots)?;
        let executor = self.executor()?;
        if self.shutdown.is_cancelled() {
            return Ok(());
        }
        self.running
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| DispatcherError::AlreadyRunning)?;
        let _active = ActiveRun(self);
        let (handle, mut commands) = Bots::channel();
        let mut members = Members::new(self.shutdown.clone());
        let enter = |entrance: Entrance| self.run_bot(entrance, executor, &handle);
        let mut runs: FuturesUnordered<_> = bots
            .into_iter()
            .map(|bot| enter(members.admit(bot, None)))
            .collect();
        let mut errors = Vec::new();
        let mut contexts = Vec::new();
        tokio::pin!(shutdown);
        loop {
            tokio::select! {
                biased;
                result = &mut shutdown => {
                    if let Err(source) = result { errors.push(DispatcherError::Signal { source }); }
                    self.shutdown();
                    break;
                }
                () = self.shutdown.cancelled() => break,
                Some(command) = commands.recv() => runs.extend(members.apply(command).map(enter)),
                finished = runs.next() => {
                    let Some(run) = finished else { break };
                    contexts.extend(run.context);
                    if let Err(error) = run.result { errors.push(error); self.shutdown(); break; }
                    runs.extend(members.finish(run.bot_id).map(enter));
                }
            }
        }
        drop((commands, members));
        let deadline = tokio::time::Instant::now() + self.shutdown_timeout;
        while let Some(run) = runs.next().await {
            contexts.extend(run.context);
            if let Err(error) = run.result {
                errors.push(error);
            }
        }
        self.finish_executor(executor, deadline, &mut errors).await;
        for context in contexts {
            let bot_id = context.bot().id();
            if let Err(source) = self.router.run_shutdown(context).await {
                errors.push(DispatcherError::Shutdown { bot_id, source });
            }
        }
        DispatcherError::finish(errors)
    }

    pub(super) async fn finish_executor(
        &self,
        executor: &UpdateExecutor,
        deadline: tokio::time::Instant,
        errors: &mut Vec<DispatcherError>,
    ) {
        let closed = executor.close();
        tokio::pin!(closed);
        match tokio::time::timeout_at(deadline, &mut closed).await {
            Ok(Ok(())) => {}
            Ok(Err(source)) => errors.push(DispatcherError::Drain { source }),
            Err(source) => {
                match executor.abort_all().await {
                    Ok(true) => errors.push(DispatcherError::ShutdownTimeout {
                        timeout: self.shutdown_timeout,
                        source,
                    }),
                    Ok(false) => {}
                    Err(source) => errors.push(DispatcherError::Drain { source }),
                }
                if let Err(source) = closed.await {
                    errors.push(DispatcherError::Drain { source });
                }
            }
        }
    }

    async fn run_bot(&self, entrance: Entrance, executor: &UpdateExecutor, bots: &Bots) -> BotRun {
        let Entrance { bot, stop, joining } = entrance;
        let bot_id = bot.id();
        if self.shutdown.is_cancelled() {
            return BotRun {
                bot_id,
                context: None,
                result: Ok(()),
            };
        }
        let joined = joining.is_some();
        let mut context = self.lifecycle_context(bot.clone(), bots);
        let prepared = self.prepare_bot(&bot, &mut context, &stop).await;
        let ready = match joining {
            Some(done) => Ok(announce(done, prepared)),
            None => prepared,
        };
        let result = match ready {
            Ok(true) => self.poll(&bot, executor, &context, &stop).await,
            Ok(false) => Ok(()),
            Err(error) => Err(error),
        };
        if result.is_err() && !joined && !stop.is_cancelled() {
            self.shutdown();
        }
        if self.shutdown.is_cancelled() {
            return BotRun {
                bot_id,
                context: Some(context),
                result,
            };
        }
        self.detach(context, result).await;
        BotRun {
            bot_id,
            context: None,
            result: Ok(()),
        }
    }

    async fn poll(
        &self,
        bot: &Bot,
        executor: &UpdateExecutor,
        context: &LifecycleContext,
        stop: &CancellationToken,
    ) -> Result<(), DispatcherError> {
        Polling::new(bot.clone(), &self.router())
            .drop_pending_updates(self.drop_pending_updates)
            .shutdown_timeout(self.shutdown_timeout)
            .run_with(executor, context.extensions(), async {
                stop.cancelled().await;
                Ok(())
            })
            .await
            .map_err(|source| DispatcherError::Polling {
                bot_id: bot.id(),
                source,
            })
    }

    pub(super) async fn detach(
        &self,
        context: LifecycleContext,
        result: Result<(), DispatcherError>,
    ) {
        let bot_id = context.bot().id();
        let closed = self
            .router
            .run_shutdown(context)
            .await
            .map_err(|source| DispatcherError::Shutdown { bot_id, source });
        for error in [result, closed].into_iter().filter_map(Result::err) {
            tracing::error!(bot_id = bot_id.0, error = %error, "bot left the dispatcher with an error");
        }
    }

    pub(super) fn lifecycle_context(&self, bot: Bot, bots: &Bots) -> LifecycleContext {
        let extensions = self.extensions_for(bot.id());
        let mut context = LifecycleContext::new(bot);
        context.extensions_mut().extend(extensions);
        context.extensions_mut().insert(bots.clone());
        context
    }

    pub(super) async fn prepare_bot(
        &self,
        bot: &Bot,
        context: &mut LifecycleContext,
        shutdown: &CancellationToken,
    ) -> Result<bool, DispatcherError> {
        let me = tokio::select! {
            biased;
            () = shutdown.cancelled() => return Ok(false),
            result = BotUser::fetch(bot) => result?,
        };
        context.extensions_mut().insert(me);
        for set in self.commands.iter().flatten() {
            let mut request = bot.set_my_commands(set.commands.iter().cloned());
            if let Some(scope) = &set.scope {
                request = request.scope(scope.clone());
            }
            if let Some(language_code) = &set.language_code {
                request = request.language_code(language_code.clone());
            }
            let published = tokio::select! {
                biased;
                () = shutdown.cancelled() => return Ok(false),
                result = request => result.map_err(|source| DispatcherError::Commands { bot_id: bot.id(), source })?,
            };
            if !published {
                return Err(DispatcherError::CommandsNotPublished { bot_id: bot.id() });
            }
        }
        tokio::select! {
            biased;
            () = shutdown.cancelled() => return Ok(false),
            result = self.router.run_startup(context.clone()) => result.map_err(|source| DispatcherError::Startup { bot_id: bot.id(), source })?,
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use std::future::ready;

    use paperplane_test::MockTransport;

    use super::*;
    use crate::Router;

    #[tokio::test(start_paused = true)]
    async fn signal_failure_is_returned_without_starting_any_source() {
        let transport = MockTransport::new([]);
        let journal = transport.journal();
        let bot = Bot::with_transport("42:signal-secret".parse().unwrap(), transport).build();
        let dispatcher = Dispatcher::new(Router::new());
        let error = dispatcher
            .run_with_shutdown(vec![bot], ready(Err(io::Error::other("signal failed"))))
            .await
            .unwrap_err();
        let DispatcherError::Signal { source } = error else {
            panic!("expected signal failure")
        };
        assert_eq!(source.to_string(), "signal failed");
        assert_eq!(journal.snapshot().unwrap(), []);
        dispatcher.shutdown_requested().await;
    }
}
