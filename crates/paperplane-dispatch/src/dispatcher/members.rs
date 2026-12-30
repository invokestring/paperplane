use std::collections::HashMap;

use paperplane_client::Bot;
use paperplane_types::UserId;
use tokio_util::sync::CancellationToken;

use super::DispatcherError;
use super::bots::{Answer, BotsError, Command, Join};

#[derive(Debug)]
pub(super) struct Entrance {
    pub(super) bot: Bot,
    pub(super) stop: CancellationToken,
    pub(super) joining: Option<Answer<()>>,
}

#[derive(Debug)]
enum Member {
    Serving(CancellationToken),
    Leaving(Option<Join>),
}

#[derive(Debug)]
pub(super) struct Members {
    shutdown: CancellationToken,
    members: HashMap<UserId, Member>,
}

impl Members {
    pub(super) fn new(shutdown: CancellationToken) -> Self {
        Self {
            shutdown,
            members: HashMap::new(),
        }
    }

    pub(super) fn admit(&mut self, bot: Bot, joining: Option<Answer<()>>) -> Entrance {
        let stop = self.shutdown.child_token();
        self.members.insert(bot.id(), Member::Serving(stop.clone()));
        Entrance { bot, stop, joining }
    }

    pub(super) fn apply(&mut self, command: Command) -> Option<Entrance> {
        match command {
            Command::Add(join) => self.join(join),
            Command::Remove { bot_id, done } => {
                let _ = done.send(Ok(self.leave(bot_id)));
                None
            }
        }
    }

    pub(super) fn finish(&mut self, bot_id: UserId) -> Option<Entrance> {
        match self.members.remove(&bot_id) {
            Some(Member::Leaving(Some(join))) => Some(self.admit(join.bot, Some(join.done))),
            _ => None,
        }
    }

    fn join(&mut self, join: Join) -> Option<Entrance> {
        let bot_id = join.bot.id();
        match self.members.get_mut(&bot_id) {
            None => Some(self.admit(join.bot, Some(join.done))),
            Some(Member::Leaving(successor @ None)) => {
                *successor = Some(join);
                None
            }
            Some(_) => {
                let _ = join.done.send(Err(BotsError::Dispatcher {
                    source: DispatcherError::DuplicateBot { bot_id },
                }));
                None
            }
        }
    }

    fn leave(&mut self, bot_id: UserId) -> bool {
        let Some(Member::Serving(stop)) = self.members.get(&bot_id) else {
            return false;
        };
        stop.cancel();
        self.members.insert(bot_id, Member::Leaving(None));
        true
    }
}

#[cfg(test)]
mod tests {
    use paperplane_test::MockTransport;
    use tokio::sync::oneshot;

    use super::*;

    fn bot(id: i64) -> Bot {
        Bot::with_transport(
            format!("{id}:member-secret").parse().unwrap(),
            MockTransport::new([]),
        )
        .build()
    }

    fn join(id: i64) -> (Join, oneshot::Receiver<Result<(), BotsError>>) {
        let (done, joined) = oneshot::channel();
        (Join { bot: bot(id), done }, joined)
    }

    #[test]
    fn a_leaving_bot_keeps_one_successor_waiting_until_it_has_finished() {
        let mut members = Members::new(CancellationToken::new());
        let serving = members.admit(bot(43), None);
        let (duplicate, mut refused) = join(43);
        assert!(members.apply(Command::Add(duplicate)).is_none());
        assert!(matches!(
            refused.try_recv().unwrap(),
            Err(BotsError::Dispatcher {
                source: DispatcherError::DuplicateBot { bot_id }
            }) if bot_id == UserId(43)
        ));
        assert!(members.leave(UserId(43)));
        assert!(serving.stop.is_cancelled());
        assert!(!members.leave(UserId(43)));
        let (successor, mut waiting) = join(43);
        assert!(members.apply(Command::Add(successor)).is_none());
        assert!(waiting.try_recv().is_err());
        let (second, mut refused) = join(43);
        assert!(members.apply(Command::Add(second)).is_none());
        assert!(refused.try_recv().unwrap().is_err());
        let entrance = members.finish(UserId(43)).unwrap();
        assert_eq!(entrance.bot.id(), UserId(43));
        assert!(!entrance.stop.is_cancelled());
        assert!(entrance.joining.is_some());
        assert!(members.finish(UserId(43)).is_none());
    }

    #[test]
    fn stopping_the_dispatcher_stops_every_member() {
        let shutdown = CancellationToken::new();
        let mut members = Members::new(shutdown.clone());
        let first = members.admit(bot(42), None);
        let (newcomer, _joined) = join(43);
        let second = members.apply(Command::Add(newcomer)).unwrap();
        shutdown.cancel();
        assert!(first.stop.is_cancelled());
        assert!(second.stop.is_cancelled());
    }
}
