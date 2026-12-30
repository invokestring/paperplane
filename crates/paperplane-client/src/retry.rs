use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Retry {
    pub(crate) max_attempts: i64,
    initial_backoff: Duration,
    max_backoff: Duration,
    jitter: bool,
}

impl Default for Retry {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            initial_backoff: Duration::from_millis(500),
            max_backoff: Duration::from_secs(30),
            jitter: true,
        }
    }
}

impl Retry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn disabled() -> Self {
        Self::default().max_attempts(1)
    }

    #[must_use]
    pub fn max_attempts(mut self, value: impl Into<i64>) -> Self {
        self.max_attempts = value.into().max(1);
        self
    }

    #[must_use]
    pub fn initial_backoff(mut self, value: impl Into<Duration>) -> Self {
        self.initial_backoff = value.into();
        self
    }

    #[must_use]
    pub fn max_backoff(mut self, value: impl Into<Duration>) -> Self {
        self.max_backoff = value.into();
        self
    }

    #[must_use]
    pub fn jitter(mut self, value: impl Into<bool>) -> Self {
        self.jitter = value.into();
        self
    }

    pub(crate) fn backoff(&self, attempt: i64, random: &mut fastrand::Rng) -> Duration {
        let mut delay = self.initial_backoff.min(self.max_backoff);
        if delay.is_zero() {
            return delay;
        }
        for _ in 1..attempt {
            if delay == self.max_backoff {
                break;
            }
            delay = delay.saturating_mul(2).min(self.max_backoff);
        }
        if !self.jitter {
            return delay;
        }
        let nanos = random.u128(..=delay.as_nanos());
        Duration::new(
            u64::try_from(nanos / 1_000_000_000)
                .expect("jitter seconds are bounded by the configured Duration"),
            u32::try_from(nanos % 1_000_000_000)
                .expect("fractional nanoseconds are below one billion"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_policy_starts_from_the_defaults_and_stays_configurable() {
        assert_eq!(Retry::new(), Retry::default());
        assert_eq!(Retry::new().max_attempts(1), Retry::disabled());
        assert_eq!(Retry::new().max_attempts(5).max_attempts, 5);
    }

    #[test]
    fn full_jitter_varies_within_the_exponential_and_capped_delay() {
        let retry = Retry::default()
            .initial_backoff(Duration::from_secs(2))
            .max_backoff(Duration::from_secs(5));
        let mut random = fastrand::Rng::with_seed(42);
        for (attempt, cap) in [(1, 2), (2, 4), (3, 5), (i64::MAX, 5)] {
            let delays: Vec<_> = (0..64)
                .map(|_| retry.backoff(attempt, &mut random))
                .collect();
            assert!(
                delays
                    .iter()
                    .all(|delay| *delay <= Duration::from_secs(cap))
            );
            assert!(delays.windows(2).any(|pair| pair[0] != pair[1]));
        }
    }

    #[test]
    fn zero_and_maximum_backoffs_do_not_overflow_or_loop() {
        let mut random = fastrand::Rng::with_seed(42);
        let zero = Retry::default().initial_backoff(Duration::ZERO);
        assert_eq!(zero.backoff(i64::MAX, &mut random), Duration::ZERO);
        let capped = Retry::default().max_backoff(Duration::ZERO);
        assert_eq!(capped.backoff(i64::MAX, &mut random), Duration::ZERO);
        let maximum = Retry::default()
            .initial_backoff(Duration::MAX)
            .max_backoff(Duration::MAX);
        assert_eq!(
            maximum.clone().jitter(false).backoff(i64::MAX, &mut random),
            Duration::MAX
        );
        assert!(maximum.backoff(i64::MAX, &mut random) <= Duration::MAX);
    }
}
