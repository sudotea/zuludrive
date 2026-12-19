use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::error::AppError;

const MAX_TRACKED_KEYS: usize = 10_000;
const LOGIN_WINDOW: Duration = Duration::from_secs(15 * 60);
const LOGIN_FAILURES_PER_IP: u32 = 20;
const LOGIN_FAILURES_PER_ACCOUNT: u32 = 10;
const SECOND_FACTOR_FAILURES_PER_ACCOUNT: u32 = 10;
const PASSWORD_RESET_REQUESTS_PER_KEY: u32 = 5;
const PASSWORD_RESET_WINDOW: Duration = Duration::from_secs(60 * 60);

const SHARE_LOOKUP_FAILURES_PER_IP: u32 = 30;
const SHARE_PASSWORD_FAILURES_PER_KEY: u32 = 10;
const SHARE_DOWNLOAD_WINDOW: Duration = Duration::from_secs(60 * 60);

pub struct ShareLimits {
    pub lookups_by_ip: RateLimiter,
    pub passwords: RateLimiter,
    pub downloads_by_ip: RateLimiter,
}

impl Default for ShareLimits {
    fn default() -> Self {
        Self {
            lookups_by_ip: RateLimiter::new(SHARE_LOOKUP_FAILURES_PER_IP, LOGIN_WINDOW),
            passwords: RateLimiter::new(SHARE_PASSWORD_FAILURES_PER_KEY, LOGIN_WINDOW),
            downloads_by_ip: RateLimiter::new(u32::MAX, SHARE_DOWNLOAD_WINDOW),
        }
    }
}

pub struct LoginLimits {
    pub by_ip: RateLimiter,
    pub by_account: RateLimiter,
    pub second_factor: RateLimiter,
    pub password_reset: RateLimiter,
    pub signups: RateLimiter,
}

impl Default for LoginLimits {
    fn default() -> Self {
        Self {
            by_ip: RateLimiter::new(LOGIN_FAILURES_PER_IP, LOGIN_WINDOW),
            by_account: RateLimiter::new(LOGIN_FAILURES_PER_ACCOUNT, LOGIN_WINDOW),
            second_factor: RateLimiter::new(SECOND_FACTOR_FAILURES_PER_ACCOUNT, LOGIN_WINDOW),
            password_reset: RateLimiter::new(PASSWORD_RESET_REQUESTS_PER_KEY, PASSWORD_RESET_WINDOW),
            signups: RateLimiter::new(PASSWORD_RESET_REQUESTS_PER_KEY, PASSWORD_RESET_WINDOW),
        }
    }
}

struct FailureWindow {
    started_at: Instant,
    count: u32,
}

pub struct RateLimiter {
    max_failures: u32,
    window: Duration,
    failures: Mutex<HashMap<String, FailureWindow>>,
}

impl RateLimiter {
    pub fn new(max_failures: u32, window: Duration) -> Self {
        Self {
            max_failures,
            window,
            failures: Mutex::new(HashMap::new()),
        }
    }

    pub fn check(&self, key: &str) -> Result<(), AppError> {
        self.check_limit(key, self.max_failures)
    }

    pub fn check_limit(&self, key: &str, max_failures: u32) -> Result<(), AppError> {
        let failures = self.failures.lock().expect("rate limiter lock poisoned");
        let Some(entry) = failures.get(key) else {
            return Ok(());
        };

        let elapsed = entry.started_at.elapsed();
        if entry.count < max_failures || elapsed >= self.window {
            return Ok(());
        }

        let retry_after = self.window - elapsed;
        Err(AppError::RateLimited {
            retry_after_seconds: retry_after.as_secs().max(1),
        })
    }

    pub fn record_failure(&self, key: &str) {
        let mut failures = self.failures.lock().expect("rate limiter lock poisoned");
        let now = Instant::now();

        if failures.len() >= MAX_TRACKED_KEYS {
            let window = self.window;
            failures.retain(|_, entry| now.duration_since(entry.started_at) < window);
        }

        let entry = failures.entry(key.to_string()).or_insert(FailureWindow {
            started_at: now,
            count: 0,
        });

        if now.duration_since(entry.started_at) >= self.window {
            entry.started_at = now;
            entry.count = 0;
        }

        entry.count += 1;
    }

    pub fn clear(&self, key: &str) {
        self.failures
            .lock()
            .expect("rate limiter lock poisoned")
            .remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_after_max_failures() {
        let limiter = RateLimiter::new(3, Duration::from_secs(60));

        for _ in 0..3 {
            assert!(limiter.check("user").is_ok());
            limiter.record_failure("user");
        }

        assert!(limiter.check("user").is_err());
        assert!(limiter.check("someone-else").is_ok());
    }

    #[test]
    fn clear_resets_the_key() {
        let limiter = RateLimiter::new(1, Duration::from_secs(60));
        limiter.record_failure("user");
        assert!(limiter.check("user").is_err());

        limiter.clear("user");
        assert!(limiter.check("user").is_ok());
    }

    #[test]
    fn check_limit_uses_the_given_maximum() {
        let limiter = RateLimiter::new(u32::MAX, Duration::from_secs(60));
        limiter.record_failure("visitor");
        limiter.record_failure("visitor");
        assert!(limiter.check_limit("visitor", 3).is_ok());
        assert!(limiter.check_limit("visitor", 2).is_err());
        assert!(limiter.check("visitor").is_ok());
    }

    #[test]
    fn window_expiry_allows_again() {
        let limiter = RateLimiter::new(1, Duration::from_millis(10));
        limiter.record_failure("user");
        std::thread::sleep(Duration::from_millis(20));
        assert!(limiter.check("user").is_ok());
    }
}
