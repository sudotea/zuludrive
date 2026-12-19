use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;
use tokio::sync::broadcast;

const ROOM_CAPACITY: usize = 256;

#[derive(Debug, Clone, Serialize)]
pub struct Member {
    pub connection_id: u64,
    pub user_id: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub can_edit: bool,
}

#[derive(Debug, Clone)]
pub struct RoomEvent {
    pub from: u64,
    pub text: Arc<str>,
}

struct Room {
    sender: broadcast::Sender<RoomEvent>,
    members: HashMap<u64, Member>,
}

#[derive(Default)]
pub struct LiveRooms {
    rooms: Mutex<HashMap<String, Room>>,
    next_connection_id: AtomicU64,
}

pub struct Joined {
    pub receiver: broadcast::Receiver<RoomEvent>,
    pub others: Vec<Member>,
}

impl LiveRooms {
    pub fn next_connection_id(&self) -> u64 {
        self.next_connection_id.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub fn join(&self, room_id: &str, member: Member) -> Joined {
        let mut rooms = self.rooms.lock().expect("live rooms lock poisoned");
        let room = rooms.entry(room_id.to_string()).or_insert_with(|| Room {
            sender: broadcast::channel(ROOM_CAPACITY).0,
            members: HashMap::new(),
        });
        let others = room.members.values().cloned().collect();
        room.members.insert(member.connection_id, member);
        Joined {
            receiver: room.sender.subscribe(),
            others,
        }
    }

    pub fn leave(&self, room_id: &str, connection_id: u64) {
        let mut rooms = self.rooms.lock().expect("live rooms lock poisoned");
        if let Some(room) = rooms.get_mut(room_id) {
            room.members.remove(&connection_id);
            if room.members.is_empty() {
                rooms.remove(room_id);
            }
        }
    }

    pub fn publish(&self, room_id: &str, event: RoomEvent) {
        let rooms = self.rooms.lock().expect("live rooms lock poisoned");
        if let Some(room) = rooms.get(room_id) {
            let _ = room.sender.send(event);
        }
    }

    #[cfg(test)]
    pub fn member_count(&self, room_id: &str) -> usize {
        let rooms = self.rooms.lock().expect("live rooms lock poisoned");
        rooms.get(room_id).map_or(0, |room| room.members.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(connection_id: u64) -> Member {
        Member {
            connection_id,
            user_id: format!("user-{connection_id}"),
            name: format!("Person {connection_id}"),
            avatar_url: None,
            can_edit: true,
        }
    }

    #[test]
    fn rooms_track_members_and_close_when_empty() {
        let rooms = LiveRooms::default();
        let first = rooms.join("drawing", member(1));
        assert!(first.others.is_empty());
        let second = rooms.join("drawing", member(2));
        assert_eq!(second.others.len(), 1);
        assert_eq!(rooms.member_count("drawing"), 2);

        rooms.leave("drawing", 1);
        rooms.leave("drawing", 2);
        assert_eq!(rooms.member_count("drawing"), 0);
    }

    #[test]
    fn published_events_reach_every_member() {
        let rooms = LiveRooms::default();
        let mut first = rooms.join("drawing", member(1)).receiver;
        rooms.publish("drawing", RoomEvent { from: 2, text: Arc::from("hello") });
        assert_eq!(&*first.try_recv().unwrap().text, "hello");
    }
}
