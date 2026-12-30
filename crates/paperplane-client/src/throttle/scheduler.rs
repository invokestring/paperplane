use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::future::pending;

use tokio::sync::{mpsc, oneshot};
use tokio::time::{Instant, sleep_until};

use super::Throttle;
use super::class::{ChatKey, Demand};
use super::window::Window;

const SWEEP_THRESHOLD: usize = 1024;

pub(super) struct Ticket {
    pub(super) demand: Demand,
    pub(super) go: oneshot::Sender<()>,
}

struct Waiting {
    order: u64,
    weight: usize,
    go: oneshot::Sender<()>,
}

struct Chat {
    windows: Vec<Window>,
    queue: VecDeque<Waiting>,
}

impl Chat {
    fn new(key: &ChatKey, limits: Throttle) -> Self {
        let mut windows = vec![Window::new(limits.chat)];
        if key.is_group() {
            windows.push(Window::new(limits.group));
        }
        Self {
            windows,
            queue: VecDeque::new(),
        }
    }

    fn free_at(&mut self, now: Instant, weight: usize) -> Instant {
        self.windows
            .iter_mut()
            .map(|window| window.free_at(now, weight))
            .max()
            .unwrap_or(now)
    }

    fn record(&mut self, now: Instant, weight: usize) {
        for window in &mut self.windows {
            window.record(now, weight);
        }
    }

    fn is_idle(&mut self, now: Instant) -> bool {
        self.queue.is_empty() && self.windows.iter_mut().all(|window| window.is_idle(now))
    }

    fn next_turn(&mut self, key: ChatKey, now: Instant) -> Option<Turn> {
        while self
            .queue
            .front()
            .is_some_and(|waiting| waiting.go.is_closed())
        {
            self.queue.pop_front();
        }
        let (order, weight) = self.queue.front().map(|head| (head.order, head.weight))?;
        Some(Turn {
            at: self.free_at(now, weight),
            order,
            weight,
            chat: key,
        })
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Turn {
    at: Instant,
    order: u64,
    weight: usize,
    chat: ChatKey,
}

pub(super) struct Scheduler {
    limits: Throttle,
    global: Window,
    paid: Window,
    chats: HashMap<ChatKey, Chat>,
    priority: VecDeque<oneshot::Sender<()>>,
    paid_queue: VecDeque<Waiting>,
    turns: BinaryHeap<Reverse<Turn>>,
    arrivals: u64,
    swept_at: Option<Instant>,
}

impl Scheduler {
    pub(super) fn new(limits: Throttle) -> Self {
        Self {
            limits,
            global: Window::new(limits.global),
            paid: Window::new(limits.paid_broadcast),
            chats: HashMap::new(),
            priority: VecDeque::new(),
            paid_queue: VecDeque::new(),
            turns: BinaryHeap::new(),
            arrivals: 0,
            swept_at: None,
        }
    }

    pub(super) async fn run(mut self, mut tickets: mpsc::UnboundedReceiver<Ticket>) {
        loop {
            let wake = self.dispatch(Instant::now());
            let woken = async {
                match wake {
                    Some(at) => sleep_until(at).await,
                    None => pending().await,
                }
            };
            tokio::select! {
                ticket = tickets.recv() => match ticket {
                    Some(ticket) => self.enqueue(ticket, Instant::now()),
                    None => return,
                },
                () = woken => {}
            }
        }
    }

    fn enqueue(&mut self, ticket: Ticket, now: Instant) {
        let order = self.arrivals;
        self.arrivals += 1;
        let Ticket { demand, go } = ticket;
        match demand {
            Demand::Priority => self.priority.push_back(go),
            Demand::Paid { weight } => self.paid_queue.push_back(Waiting { order, weight, go }),
            Demand::Chat { chat, weight } => {
                self.enqueue_chat(chat, Waiting { order, weight, go }, now);
            }
        }
    }

    fn enqueue_chat(&mut self, key: ChatKey, waiting: Waiting, now: Instant) {
        let limits = self.limits;
        let chat = self
            .chats
            .entry(key.clone())
            .or_insert_with(|| Chat::new(&key, limits));
        let heads = chat.queue.is_empty();
        chat.queue.push_back(waiting);
        if heads {
            self.turns.extend(chat.next_turn(key, now).map(Reverse));
        }
    }

    fn dispatch(&mut self, now: Instant) -> Option<Instant> {
        self.grant_priority(now);
        self.grant_paid(now);
        self.grant_chats(now);
        self.sweep(now);
        self.next_wake(now)
    }

    fn grant_priority(&mut self, now: Instant) {
        while let Some(go) = self.priority.pop_front() {
            if go.is_closed() {
                continue;
            }
            if self.global.free_at(now, 1) > now {
                self.priority.push_front(go);
                return;
            }
            self.global.record(now, 1);
            let _ = go.send(());
        }
    }

    fn grant_paid(&mut self, now: Instant) {
        while let Some(waiting) = self.paid_queue.pop_front() {
            if waiting.go.is_closed() {
                continue;
            }
            if self.paid.free_at(now, waiting.weight) > now {
                self.paid_queue.push_front(waiting);
                return;
            }
            self.paid.record(now, waiting.weight);
            let _ = waiting.go.send(());
        }
    }

    fn grant_chats(&mut self, now: Instant) {
        while let Some(Reverse(turn)) = self.turns.pop() {
            if turn.at > now {
                self.turns.push(Reverse(turn));
                return;
            }
            let Some(chat) = self.chats.get_mut(&turn.chat) else {
                continue;
            };
            let Some(head) = chat.next_turn(turn.chat, now) else {
                continue;
            };
            if head.at > now {
                self.turns.push(Reverse(head));
                continue;
            }
            if self.global.free_at(now, head.weight) > now {
                self.turns.push(Reverse(Turn {
                    at: turn.at,
                    ..head
                }));
                return;
            }
            self.global.record(now, head.weight);
            chat.record(now, head.weight);
            if let Some(granted) = chat.queue.pop_front() {
                let _ = granted.go.send(());
            }
            self.turns
                .extend(chat.next_turn(head.chat, now).map(Reverse));
        }
    }

    fn sweep(&mut self, now: Instant) {
        let period = self.limits.chat.window.max(self.limits.group.window);
        let due = self.swept_at.is_none_or(|swept| now >= swept + period);
        if self.chats.len() < SWEEP_THRESHOLD || !due {
            return;
        }
        self.chats.retain(|_, chat| !chat.is_idle(now));
        self.swept_at = Some(now);
    }

    fn next_wake(&mut self, now: Instant) -> Option<Instant> {
        let priority = (!self.priority.is_empty()).then(|| self.global.free_at(now, 1));
        let paid = self
            .paid_queue
            .front()
            .map(|waiting| waiting.weight)
            .map(|weight| self.paid.free_at(now, weight));
        let head = self
            .turns
            .peek()
            .map(|Reverse(turn)| (turn.at, turn.weight));
        let chats = head.map(|(at, weight)| at.max(self.global.free_at(now, weight)));
        [priority, paid, chats].into_iter().flatten().min()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::Rate;

    fn limits(global: u32) -> Throttle {
        Throttle::new()
            .global(Rate::per_second(global).unwrap())
            .chat(Rate::per_second(100).unwrap())
    }

    fn ticket(chat: i64, weight: usize) -> (Ticket, oneshot::Receiver<()>) {
        let (go, granted) = oneshot::channel();
        let demand = Demand::Chat {
            chat: ChatKey::Id(chat),
            weight,
        };
        (Ticket { demand, go }, granted)
    }

    fn granted(waiting: &mut [oneshot::Receiver<()>]) -> Vec<bool> {
        waiting
            .iter_mut()
            .map(|granted| granted.try_recv().is_ok())
            .collect()
    }

    #[tokio::test(start_paused = true)]
    async fn an_album_waits_for_room_and_later_messages_do_not_overtake_it() {
        let (tickets, received) = mpsc::unbounded_channel();
        tokio::spawn(Scheduler::new(limits(4)).run(received));
        let mut waiting = Vec::new();
        for (chat, weight) in [(1, 1), (2, 1), (3, 3), (4, 1)] {
            let (ticket, granted) = ticket(chat, weight);
            assert!(tickets.send(ticket).is_ok());
            waiting.push(granted);
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
        assert_eq!(granted(&mut waiting), [true, true, false, false]);
        tokio::time::sleep(Duration::from_millis(600)).await;
        assert_eq!(granted(&mut waiting[2..]), [true, true]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_busy_chat_does_not_hold_back_other_chats() {
        let (tickets, received) = mpsc::unbounded_channel();
        let throttle = Throttle::new().global(Rate::per_second(10).unwrap());
        tokio::spawn(Scheduler::new(throttle).run(received));
        let mut waiting = Vec::new();
        for chat in [1, 1, 1, 2, 3] {
            let (ticket, granted) = ticket(chat, 1);
            assert!(tickets.send(ticket).is_ok());
            waiting.push(granted);
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
        assert_eq!(granted(&mut waiting), [true, false, false, true, true]);
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert_eq!(granted(&mut waiting[1..3]), [true, false]);
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert_eq!(granted(&mut waiting[2..3]), [true]);
    }

    #[tokio::test(start_paused = true)]
    async fn idle_chats_are_forgotten_once_their_windows_have_passed() {
        let mut scheduler = Scheduler::new(Throttle::new());
        let start = Instant::now();
        let mut waiting = Vec::new();
        for chat in 0..2000 {
            let (ticket, granted) = ticket(chat, 1);
            scheduler.enqueue(ticket, start);
            waiting.push(granted);
        }
        let mut now = start;
        while let Some(wake) = scheduler.dispatch(now) {
            now = wake;
        }
        assert!(granted(&mut waiting).into_iter().all(|granted| granted));
        assert!(now >= start + Duration::from_secs(66));
        assert!(scheduler.chats.len() < SWEEP_THRESHOLD);
    }
}
