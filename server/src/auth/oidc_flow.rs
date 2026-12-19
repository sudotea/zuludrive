use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum_extra::extract::cookie::{Cookie, SameSite};

use crate::auth::tokens::{hash_token, tokens_match};

pub const OIDC_COOKIE_NAME: &str = "zuludrive_oidc";
const FLOW_LIFETIME: Duration = Duration::from_secs(10 * 60);
const MAX_PENDING_FLOWS: usize = 10_000;

#[derive(Debug, Clone)]
pub enum FlowPurpose {
    SignIn,
    Link { user_id: String },
}

pub struct PendingFlow {
    pub provider_id: String,
    pub pkce_verifier: String,
    pub nonce: String,
    pub purpose: FlowPurpose,
    browser_binding_hash: String,
    started_at: Instant,
}

#[derive(Default)]
pub struct PendingFlows {
    flows: Mutex<HashMap<String, PendingFlow>>,
}

pub struct NewFlow {
    pub state: String,
    pub provider_id: String,
    pub pkce_verifier: String,
    pub nonce: String,
    pub purpose: FlowPurpose,
    pub browser_binding: String,
}

impl PendingFlows {
    pub fn insert(&self, flow: NewFlow) {
        let mut flows = self.flows.lock().expect("oidc flow lock poisoned");
        if flows.len() >= MAX_PENDING_FLOWS {
            flows.retain(|_, pending| pending.started_at.elapsed() < FLOW_LIFETIME);
        }
        flows.insert(
            hash_token(&flow.state),
            PendingFlow {
                provider_id: flow.provider_id,
                pkce_verifier: flow.pkce_verifier,
                nonce: flow.nonce,
                purpose: flow.purpose,
                browser_binding_hash: hash_token(&flow.browser_binding),
                started_at: Instant::now(),
            },
        );
    }

    pub fn take(&self, state: &str, browser_binding: Option<&str>) -> Option<PendingFlow> {
        let pending = self
            .flows
            .lock()
            .expect("oidc flow lock poisoned")
            .remove(&hash_token(state))?;

        let binding_matches = browser_binding
            .is_some_and(|binding| tokens_match(&hash_token(binding), &pending.browser_binding_hash));
        let is_fresh = pending.started_at.elapsed() < FLOW_LIFETIME;
        (binding_matches && is_fresh).then_some(pending)
    }
}

pub fn binding_cookie(value: String, secure: bool) -> Cookie<'static> {
    Cookie::build((OIDC_COOKIE_NAME, value))
        .path("/api/v1/auth/oidc")
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Lax)
        .max_age(time::Duration::seconds(FLOW_LIFETIME.as_secs() as i64))
        .build()
}

pub fn binding_removal_cookie(secure: bool) -> Cookie<'static> {
    Cookie::build((OIDC_COOKIE_NAME, ""))
        .path("/api/v1/auth/oidc")
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Lax)
        .max_age(time::Duration::ZERO)
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_flow(state: &str, binding: &str) -> NewFlow {
        NewFlow {
            state: state.to_string(),
            provider_id: "example".to_string(),
            pkce_verifier: "verifier".to_string(),
            nonce: "nonce".to_string(),
            purpose: FlowPurpose::SignIn,
            browser_binding: binding.to_string(),
        }
    }

    #[test]
    fn flow_needs_the_same_browser() {
        let flows = PendingFlows::default();
        flows.insert(new_flow("state-1", "browser-a"));
        assert!(flows.take("state-1", Some("browser-b")).is_none());

        flows.insert(new_flow("state-2", "browser-a"));
        assert!(flows.take("state-2", None).is_none());
    }

    #[test]
    fn flow_can_only_be_used_once() {
        let flows = PendingFlows::default();
        flows.insert(new_flow("state-1", "browser-a"));
        assert!(flows.take("state-1", Some("browser-a")).is_some());
        assert!(flows.take("state-1", Some("browser-a")).is_none());
    }
}
