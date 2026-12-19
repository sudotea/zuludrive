use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::auth::tokens::{generate_token, hash_token};

const CHALLENGE_LIFETIME: Duration = Duration::from_secs(5 * 60);
const MAX_ATTEMPTS: u32 = 5;
const MAX_PENDING: usize = 10_000;

struct PendingLogin {
    user_id: String,
    started_at: Instant,
    failed_attempts: u32,
}

impl PendingLogin {
    fn is_usable(&self) -> bool {
        self.started_at.elapsed() < CHALLENGE_LIFETIME && self.failed_attempts < MAX_ATTEMPTS
    }
}

#[derive(Default)]
pub struct LoginChallenges {
    pending: Mutex<HashMap<String, PendingLogin>>,
}

impl LoginChallenges {
    pub fn start(&self, user_id: &str) -> String {
        let token = generate_token();
        let mut pending = self.pending.lock().expect("login challenge lock poisoned");
        if pending.len() >= MAX_PENDING {
            pending.retain(|_, login| login.is_usable());
        }
        pending.insert(
            hash_token(&token),
            PendingLogin {
                user_id: user_id.to_string(),
                started_at: Instant::now(),
                failed_attempts: 0,
            },
        );
        token
    }

    pub fn user_for(&self, token: &str) -> Option<String> {
        let key = hash_token(token);
        let mut pending = self.pending.lock().expect("login challenge lock poisoned");
        match pending.get(&key) {
            Some(login) if login.is_usable() => Some(login.user_id.clone()),
            Some(_) => {
                pending.remove(&key);
                None
            }
            None => None,
        }
    }

    pub fn record_failure(&self, token: &str) {
        let mut pending = self.pending.lock().expect("login challenge lock poisoned");
        if let Some(login) = pending.get_mut(&hash_token(token)) {
            login.failed_attempts += 1;
        }
    }

    pub fn finish(&self, token: &str) {
        self.pending
            .lock()
            .expect("login challenge lock poisoned")
            .remove(&hash_token(token));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn challenge_resolves_until_finished() {
        let challenges = LoginChallenges::default();
        let token = challenges.start("user-1");

        assert_eq!(challenges.user_for(&token).as_deref(), Some("user-1"));
        challenges.finish(&token);
        assert_eq!(challenges.user_for(&token), None);
    }

    #[test]
    fn too_many_failures_end_the_challenge() {
        let challenges = LoginChallenges::default();
        let token = challenges.start("user-1");
        for _ in 0..MAX_ATTEMPTS {
            challenges.record_failure(&token);
        }
        assert_eq!(challenges.user_for(&token), None);
    }
}
