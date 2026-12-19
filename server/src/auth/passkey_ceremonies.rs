use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use webauthn_rs::prelude::{DiscoverableAuthentication, PasskeyAuthentication, PasskeyRegistration};

use crate::auth::tokens::{generate_token, hash_token};

const CEREMONY_LIFETIME: Duration = Duration::from_secs(5 * 60);
const MAX_PENDING: usize = 10_000;

pub struct PendingRegistration {
    pub user_id: String,
    pub registration: PasskeyRegistration,
}

pub enum PendingSignIn {
    Passwordless(DiscoverableAuthentication),
    SecondFactor {
        user_id: String,
        authentication: PasskeyAuthentication,
    },
}

struct Entry<T> {
    value: T,
    started_at: Instant,
}

pub struct CeremonyStore<T> {
    pending: Mutex<HashMap<String, Entry<T>>>,
}

impl<T> Default for CeremonyStore<T> {
    fn default() -> Self {
        Self {
            pending: Mutex::new(HashMap::new()),
        }
    }
}

impl<T> CeremonyStore<T> {
    pub fn start(&self, value: T) -> String {
        let token = generate_token();
        let mut pending = self.pending.lock().expect("passkey ceremony lock poisoned");
        if pending.len() >= MAX_PENDING {
            pending.retain(|_, entry| entry.started_at.elapsed() < CEREMONY_LIFETIME);
        }
        pending.insert(
            hash_token(&token),
            Entry {
                value,
                started_at: Instant::now(),
            },
        );
        token
    }

    pub fn take(&self, token: &str) -> Option<T> {
        let entry = self
            .pending
            .lock()
            .expect("passkey ceremony lock poisoned")
            .remove(&hash_token(token))?;
        (entry.started_at.elapsed() < CEREMONY_LIFETIME).then_some(entry.value)
    }
}

#[derive(Default)]
pub struct PasskeyCeremonies {
    pub registrations: CeremonyStore<PendingRegistration>,
    pub sign_ins: CeremonyStore<PendingSignIn>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ceremonies_can_only_be_taken_once() {
        let store = CeremonyStore::<u32>::default();
        let token = store.start(7);

        assert_eq!(store.take(&token), Some(7));
        assert_eq!(store.take(&token), None);
        assert_eq!(store.take("unknown"), None);
    }
}
