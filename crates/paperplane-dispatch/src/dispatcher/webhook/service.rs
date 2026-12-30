use std::collections::HashSet;
use std::future::Future;
use std::io;
use std::sync::Arc;

use futures_util::FutureExt;
use futures_util::future::FusedFuture;
use futures_util::stream::{FuturesUnordered, StreamExt};
use paperplane_client::{Bot, Request, SetWebhook};
use paperplane_types::UserId;
use tokio::sync::mpsc;

use super::{Receiver, Target, Webhook, WebhookError, confirmed, dispatcher_error};
use crate::dispatcher::bots::{Answer, Bots, BotsError, Command, Join};
use crate::{Dispatcher, DispatcherError, LifecycleContext};

pub(super) struct Service<'a> {
    pub(super) dispatcher: &'a Dispatcher,
    pub(super) receiver: Arc<Receiver>,
    pub(super) webhook: &'a Webhook,
    pub(super) bots: Bots,
}

struct Joined {
    bot_id: UserId,
    context: Option<LifecycleContext>,
}

struct Roster {
    members: HashSet<UserId>,
    contexts: Vec<LifecycleContext>,
}

impl Roster {
    fn new(initial: &[LifecycleContext]) -> Self {
        Self {
            members: initial.iter().map(|context| context.bot().id()).collect(),
            contexts: Vec::new(),
        }
    }

    fn admit(&mut self, join: Join) -> Option<Join> {
        let bot_id = join.bot.id();
        if self.members.insert(bot_id) {
            return Some(join);
        }
        let _ = join.done.send(Err(BotsError::Dispatcher {
            source: DispatcherError::DuplicateBot { bot_id },
        }));
        None
    }

    fn settle(&mut self, joined: Joined) {
        match joined.context {
            Some(context) => self.contexts.push(context),
            None => {
                self.members.remove(&joined.bot_id);
            }
        }
    }

    fn release(&mut self, bot_id: UserId) -> Option<LifecycleContext> {
        self.members.remove(&bot_id);
        let position = self
            .contexts
            .iter()
            .position(|context| context.bot().id() == bot_id)?;
        Some(self.contexts.remove(position))
    }
}

fn refused(source: WebhookError) -> BotsError {
    BotsError::Webhook { source }
}

impl Service<'_> {
    pub(super) async fn run(
        &self,
        initial: Vec<LifecycleContext>,
        server: impl Future<Output = io::Result<()>> + Send,
        shutdown: impl Future<Output = io::Result<()>> + Send,
        mut commands: mpsc::UnboundedReceiver<Command>,
    ) -> (Vec<LifecycleContext>, Result<(), WebhookError>) {
        let mut roster = Roster::new(&initial);
        let mut joins = FuturesUnordered::new();
        let mut leaves = FuturesUnordered::new();
        let starting = self.start(initial).fuse();
        let server = server.fuse();
        tokio::pin!(starting, server, shutdown);
        let mut started = false;
        let ended = loop {
            tokio::select! {
                biased;
                signal = &mut shutdown => {
                    break signal.map_err(|source| dispatcher_error(DispatcherError::Signal { source }));
                }
                (contexts, entered) = &mut starting => {
                    roster.contexts.extend(contexts);
                    match entered {
                        Ok(true) => started = true,
                        Ok(false) => break Ok(()),
                        Err(error) => break Err(error),
                    }
                }
                outcome = &mut server, if started => {
                    break outcome.map_err(|source| WebhookError::Serve { source });
                }
                Some(command) = commands.recv() => match command {
                    Command::Add(join) => {
                        joins.extend(roster.admit(join).map(|join| self.join(join)));
                    }
                    Command::Remove { bot_id, done } => {
                        let released = self.release(&mut roster, bot_id, done);
                        leaves.extend(released.map(|context| self.dispatcher.detach(context, Ok(()))));
                    }
                },
                Some(joined) = joins.next() => roster.settle(joined),
                Some(()) = leaves.next() => {}
            }
        };
        drop(commands);
        self.dispatcher.shutdown();
        let (late, closed, joined, ()) = tokio::join!(
            async {
                if starting.is_terminated() {
                    (Vec::new(), Ok(false))
                } else {
                    starting.await
                }
            },
            async {
                if started && !server.is_terminated() {
                    server.await
                } else {
                    Ok(())
                }
            },
            joins.collect::<Vec<Joined>>(),
            leaves.collect::<()>(),
        );
        let (contexts, entered) = late;
        roster.contexts.extend(contexts);
        for joined in joined {
            roster.settle(joined);
        }
        let ended = ended
            .and(entered.map(|_| ()))
            .and(closed.map_err(|source| WebhookError::Serve { source }));
        (roster.contexts, ended)
    }

    async fn start(
        &self,
        mut contexts: Vec<LifecycleContext>,
    ) -> (Vec<LifecycleContext>, Result<bool, WebhookError>) {
        let entered = self.enter_all(&mut contexts).await;
        (contexts, entered)
    }

    async fn enter_all(&self, contexts: &mut [LifecycleContext]) -> Result<bool, WebhookError> {
        if !self.dispatcher.prepare_bots(contexts).await? {
            return Ok(false);
        }
        for context in contexts.iter() {
            confirmed(self.registration(context.bot())).await?;
        }
        for context in contexts.iter() {
            self.receiver.targets.serve(Target::of(context))?;
        }
        Ok(true)
    }

    fn registration(&self, bot: &Bot) -> Request<SetWebhook> {
        self.webhook.registration(
            bot,
            self.dispatcher.router().allowed_updates(),
            self.receiver.targets.routes_by_bot_id(),
        )
    }

    async fn join(&self, join: Join) -> Joined {
        let Join { bot, done } = join;
        let bot_id = bot.id();
        let mut context = self.dispatcher.lifecycle_context(bot, &self.bots);
        match self.enter(&mut context).await {
            Ok(entered) => {
                if entered {
                    let _ = done.send(Ok(()));
                }
                Joined {
                    bot_id,
                    context: Some(context),
                }
            }
            Err(error) => {
                let _ = done.send(Err(error));
                self.dispatcher.detach(context, Ok(())).await;
                Joined {
                    bot_id,
                    context: None,
                }
            }
        }
    }

    async fn enter(&self, context: &mut LifecycleContext) -> Result<bool, BotsError> {
        let dispatcher = self.dispatcher;
        self.receiver.targets.by_bot_id().map_err(refused)?;
        let bot = context.bot().clone();
        let prepared = dispatcher
            .prepare_bot(&bot, context, &dispatcher.shutdown)
            .await
            .map_err(|source| BotsError::Dispatcher { source })?;
        if !prepared {
            return Ok(false);
        }
        confirmed(self.registration(&bot)).await.map_err(refused)?;
        self.receiver
            .targets
            .serve(Target::of(context))
            .map_err(refused)?;
        Ok(true)
    }

    fn release(
        &self,
        roster: &mut Roster,
        bot_id: UserId,
        done: Answer<bool>,
    ) -> Option<LifecycleContext> {
        let removed = self.receiver.targets.remove(bot_id).map_err(refused);
        let context = if matches!(removed, Ok(true)) {
            roster.release(bot_id)
        } else {
            None
        };
        let _ = done.send(removed);
        context
    }
}
