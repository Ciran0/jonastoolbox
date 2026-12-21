//! Login throttling: slows down password guessing.
//!
//! Failures are counted per key (the username, and separately the client address) inside
//! a sliding time window. When a key reaches its limit, further attempts are refused until
//! old failures leave the window. Time is passed in explicitly so tests are deterministic.

use std::collections::HashMap;

/// Limits for one kind of key.
#[derive(Debug, Clone, Copy)]
pub struct Limit {
    /// Failures allowed inside the window.
    pub max_failures: usize,
    /// Window length in seconds.
    pub window_secs: i64,
}

/// In-memory failure counter. One instance lives in the server state.
#[derive(Debug)]
pub struct LoginThrottle {
    limit: Limit,
    failures: HashMap<String, Vec<i64>>,
}

impl LoginThrottle {
    /// Creates a throttle with the given limit.
    pub fn new(limit: Limit) -> Self {
        Self {
            limit,
            failures: HashMap::new(),
        }
    }

    /// Is `key` currently blocked at time `now` (unix seconds)?
    pub fn is_blocked(&mut self, key: &str, now: i64) -> bool {
        self.prune(key, now);
        self.failures
            .get(key)
            .is_some_and(|f| f.len() >= self.limit.max_failures)
    }

    /// Records a failed attempt for `key` at `now`.
    pub fn record_failure(&mut self, key: &str, now: i64) {
        self.prune(key, now);
        self.failures.entry(key.to_string()).or_default().push(now);
    }

    /// Forgets the failures of `key` (after a successful login).
    pub fn reset(&mut self, key: &str) {
        self.failures.remove(key);
    }

    fn prune(&mut self, key: &str, now: i64) {
        let window = self.limit.window_secs;
        if let Some(times) = self.failures.get_mut(key) {
            times.retain(|&t| now - t < window);
            if times.is_empty() {
                self.failures.remove(key);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMIT: Limit = Limit {
        max_failures: 3,
        window_secs: 60,
    };

    #[test]
    fn blocks_after_too_many_failures() {
        let mut t = LoginThrottle::new(LIMIT);
        for i in 0..3 {
            assert!(!t.is_blocked("lea", i));
            t.record_failure("lea", i);
        }
        assert!(t.is_blocked("lea", 10));
        assert!(!t.is_blocked("tom", 10), "other keys are independent");
    }

    #[test]
    fn unblocks_when_failures_leave_the_window() {
        let mut t = LoginThrottle::new(LIMIT);
        for i in 0..3 {
            t.record_failure("lea", i);
        }
        assert!(t.is_blocked("lea", 59));
        assert!(!t.is_blocked("lea", 61));
    }

    #[test]
    fn reset_clears_failures() {
        let mut t = LoginThrottle::new(LIMIT);
        for i in 0..3 {
            t.record_failure("lea", i);
        }
        t.reset("lea");
        assert!(!t.is_blocked("lea", 5));
    }
}
