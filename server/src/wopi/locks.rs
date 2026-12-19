use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

const LOCK_LIFETIME: Duration = Duration::from_secs(30 * 60);

struct HeldLock {
    lock_id: String,
    expires_at: Instant,
}

static LOCKS: LazyLock<Mutex<HashMap<String, HeldLock>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

#[derive(Debug, PartialEq, Eq)]
pub enum LockResult {
    Done,
    Conflict(String),
}

fn with_locks<T>(work: impl FnOnce(&mut HashMap<String, HeldLock>) -> T) -> T {
    let mut locks = LOCKS.lock().expect("wopi lock table poisoned");
    locks.retain(|_, held| held.expires_at > Instant::now());
    work(&mut locks)
}

fn hold(locks: &mut HashMap<String, HeldLock>, file_id: &str, lock_id: &str) {
    locks.insert(
        file_id.to_string(),
        HeldLock {
            lock_id: lock_id.to_string(),
            expires_at: Instant::now() + LOCK_LIFETIME,
        },
    );
}

pub fn current(file_id: &str) -> Option<String> {
    with_locks(|locks| locks.get(file_id).map(|held| held.lock_id.clone()))
}

pub fn lock(file_id: &str, lock_id: &str) -> LockResult {
    with_locks(|locks| match locks.get(file_id) {
        Some(held) if held.lock_id != lock_id => LockResult::Conflict(held.lock_id.clone()),
        _ => {
            hold(locks, file_id, lock_id);
            LockResult::Done
        }
    })
}

pub fn relock(file_id: &str, old_lock_id: &str, new_lock_id: &str) -> LockResult {
    with_locks(|locks| match locks.get(file_id) {
        Some(held) if held.lock_id == old_lock_id => {
            hold(locks, file_id, new_lock_id);
            LockResult::Done
        }
        Some(held) => LockResult::Conflict(held.lock_id.clone()),
        None => LockResult::Conflict(String::new()),
    })
}

pub fn refresh(file_id: &str, lock_id: &str) -> LockResult {
    with_locks(|locks| match locks.get(file_id) {
        Some(held) if held.lock_id == lock_id => {
            hold(locks, file_id, lock_id);
            LockResult::Done
        }
        Some(held) => LockResult::Conflict(held.lock_id.clone()),
        None => LockResult::Conflict(String::new()),
    })
}

pub fn unlock(file_id: &str, lock_id: &str) -> LockResult {
    with_locks(|locks| match locks.get(file_id) {
        Some(held) if held.lock_id == lock_id => {
            locks.remove(file_id);
            LockResult::Done
        }
        Some(held) => LockResult::Conflict(held.lock_id.clone()),
        None => LockResult::Conflict(String::new()),
    })
}

pub fn may_write(file_id: &str, lock_id: Option<&str>) -> LockResult {
    with_locks(|locks| match (locks.get(file_id), lock_id) {
        (Some(held), Some(given)) if held.lock_id == given => LockResult::Done,
        (Some(held), _) => LockResult::Conflict(held.lock_id.clone()),
        (None, _) => LockResult::Done,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locks_follow_the_wopi_rules() {
        let file = "lock-test-file";
        assert_eq!(lock(file, "a"), LockResult::Done);
        assert_eq!(lock(file, "a"), LockResult::Done);
        assert_eq!(lock(file, "b"), LockResult::Conflict("a".to_string()));
        assert_eq!(may_write(file, Some("b")), LockResult::Conflict("a".to_string()));
        assert_eq!(may_write(file, Some("a")), LockResult::Done);
        assert_eq!(relock(file, "a", "c"), LockResult::Done);
        assert_eq!(current(file).as_deref(), Some("c"));
        assert_eq!(unlock(file, "a"), LockResult::Conflict("c".to_string()));
        assert_eq!(unlock(file, "c"), LockResult::Done);
        assert_eq!(current(file), None);
        assert_eq!(refresh(file, "c"), LockResult::Conflict(String::new()));
    }
}
