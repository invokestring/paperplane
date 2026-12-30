use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot};

mod class;
mod scheduler;
mod window;

pub(crate) use class::Class;
use scheduler::{Scheduler, Ticket};

const LONGEST_WINDOW: Duration = Duration::from_hours(24);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a rate needs at least one request and a window between zero and one day")]
pub struct InvalidRate;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rate {
    count: u32,
    window: Duration,
}

impl Rate {
    pub fn new(count: u32, window: Duration) -> Result<Self, InvalidRate> {
        if count == 0 || window.is_zero() || window > LONGEST_WINDOW {
            return Err(InvalidRate);
        }
        Ok(Self { count, window })
    }

    pub fn per_second(count: u32) -> Result<Self, InvalidRate> {
        Self::new(count, Duration::from_secs(1))
    }

    pub fn per_minute(count: u32) -> Result<Self, InvalidRate> {
        Self::new(count, Duration::from_secs(60))
    }

    pub fn count(&self) -> u32 {
        self.count
    }

    pub fn window(&self) -> Duration {
        self.window
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Throttle {
    global: Rate,
    chat: Rate,
    group: Rate,
    paid_broadcast: Rate,
}

impl Default for Throttle {
    fn default() -> Self {
        let second = Duration::from_secs(1);
        Self {
            global: Rate {
                count: 30,
                window: second,
            },
            chat: Rate {
                count: 1,
                window: second,
            },
            group: Rate {
                count: 20,
                window: Duration::from_secs(60),
            },
            paid_broadcast: Rate {
                count: 1000,
                window: second,
            },
        }
    }
}

impl Throttle {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn global(mut self, rate: impl Into<Rate>) -> Self {
        self.global = rate.into();
        self
    }

    #[must_use]
    pub fn chat(mut self, rate: impl Into<Rate>) -> Self {
        self.chat = rate.into();
        self
    }

    #[must_use]
    pub fn group(mut self, rate: impl Into<Rate>) -> Self {
        self.group = rate.into();
        self
    }

    #[must_use]
    pub fn paid_broadcast(mut self, rate: impl Into<Rate>) -> Self {
        self.paid_broadcast = rate.into();
        self
    }
}

#[derive(Debug)]
pub(crate) struct Throttler {
    limits: Throttle,
    tickets: Mutex<Option<mpsc::UnboundedSender<Ticket>>>,
}

impl Throttler {
    pub(crate) fn new(limits: Throttle) -> Self {
        Self {
            limits,
            tickets: Mutex::new(None),
        }
    }

    pub(crate) fn limits(&self) -> Throttle {
        self.limits
    }

    pub(crate) async fn admit(&self, class: &Class) {
        let Some(demand) = class.demand() else {
            return;
        };
        let (go, granted) = oneshot::channel();
        if self.submit(Ticket { demand, go }) && granted.await.is_err() {
            tracing::debug!(
                target: "paperplane::throttle",
                "throttle scheduler stopped, the request is sent without waiting"
            );
        }
    }

    fn submit(&self, ticket: Ticket) -> bool {
        let Ok(runtime) = Handle::try_current() else {
            return false;
        };
        let mut tickets = self.tickets.lock().unwrap_or_else(PoisonError::into_inner);
        let ticket = match &*tickets {
            Some(scheduler) => match scheduler.send(ticket) {
                Ok(()) => return true,
                Err(mpsc::error::SendError(ticket)) => ticket,
            },
            None => ticket,
        };
        let (scheduler, received) = mpsc::unbounded_channel();
        runtime.spawn(Scheduler::new(self.limits).run(received));
        let accepted = scheduler.send(ticket).is_ok();
        *tickets = Some(scheduler);
        accepted
    }
}
