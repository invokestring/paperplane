use std::collections::VecDeque;

use tokio::time::Instant;

use super::Rate;

#[derive(Debug)]
pub(super) struct Window {
    rate: Rate,
    capacity: usize,
    sent: VecDeque<Instant>,
}

impl Window {
    pub(super) fn new(rate: Rate) -> Self {
        Self {
            rate,
            capacity: usize::try_from(rate.count).unwrap_or(usize::MAX),
            sent: VecDeque::new(),
        }
    }

    pub(super) fn free_at(&mut self, now: Instant, weight: usize) -> Instant {
        self.expire(now);
        let blocking = (self.sent.len() + weight.min(self.capacity))
            .checked_sub(self.capacity + 1)
            .and_then(|index| self.sent.get(index));
        blocking.map_or(now, |sent| *sent + self.rate.window)
    }

    pub(super) fn record(&mut self, now: Instant, weight: usize) {
        self.sent
            .extend(std::iter::repeat_n(now, weight.min(self.capacity)));
    }

    pub(super) fn is_idle(&mut self, now: Instant) -> bool {
        self.expire(now);
        self.sent.is_empty()
    }

    fn expire(&mut self, now: Instant) {
        while self
            .sent
            .front()
            .is_some_and(|sent| *sent + self.rate.window <= now)
        {
            self.sent.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn window(count: u32, seconds: u64) -> Window {
        Window::new(Rate::new(count, Duration::from_secs(seconds)).unwrap())
    }

    #[tokio::test(start_paused = true)]
    async fn a_full_window_frees_a_place_when_its_oldest_entry_expires() {
        let start = Instant::now();
        let second = Duration::from_secs(1);
        let mut window = window(2, 10);
        assert_eq!(window.free_at(start, 1), start);
        window.record(start, 1);
        window.record(start + second, 1);
        assert_eq!(window.free_at(start + second, 1), start + 10 * second);
        assert_eq!(window.free_at(start + second, 2), start + 11 * second);
        assert_eq!(window.free_at(start + 10 * second, 1), start + 10 * second);
        assert!(!window.is_idle(start + 10 * second));
        assert!(window.is_idle(start + 11 * second));
    }

    #[tokio::test(start_paused = true)]
    async fn a_weight_above_the_limit_takes_the_whole_window() {
        let start = Instant::now();
        let mut window = window(3, 1);
        assert_eq!(window.free_at(start, 10), start);
        window.record(start, 10);
        assert_eq!(window.free_at(start, 1), start + Duration::from_secs(1));
        assert_eq!(
            window.free_at(start + Duration::from_secs(1), 10),
            start + Duration::from_secs(1)
        );
    }
}
