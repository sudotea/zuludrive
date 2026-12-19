use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::http::header::{HOST, ORIGIN};
use axum::response::Response;
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::sync::broadcast::error::RecvError;

use crate::auth::csrf::origin_is_allowed;
use crate::auth::current_session::CurrentSession;
use crate::error::{AppError, AppResult};
use crate::models::user::avatar_url;
use crate::services::files::access::{self, Access};
use crate::services::live_rooms::{Member, RoomEvent};
use crate::state::AppState;

const MAX_MESSAGE_BYTES: usize = 8 * 1024 * 1024;
const EDITING_MESSAGES: &[&str] = &["scene", "saved", "text-update", "text-sync", "text-saved"];
const VIEWING_MESSAGES: &[&str] = &["pointer", "text-sync-request", "text-awareness"];

fn origin_matches(state: &AppState, headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(ORIGIN).and_then(|value| value.to_str().ok()) else {
        return true;
    };
    let host = headers.get(HOST).and_then(|value| value.to_str().ok());
    origin_is_allowed(origin, host, state.config.public_url.as_deref())
}

#[utoipa::path(
    get,
    path = "/api/v1/files/{id}/live",
    operation_id = "live_connect",
    tag = "live",
    params(("id" = String, Path)),
    responses((status = 101, description = "Switching to a WebSocket"))
)]
pub async fn connect(
    State(state): State<AppState>,
    current_session: CurrentSession,
    Path(file_id): Path<String>,
    headers: HeaderMap,
    upgrade: WebSocketUpgrade,
) -> AppResult<Response> {
    if !origin_matches(&state, &headers) {
        return Err(AppError::Forbidden("Request origin is not allowed".to_string()));
    }
    let user = current_session.user;
    let node = access::load_node(&state.database, &user, &file_id, Access::View).await?;
    if !node.is_file() {
        return Err(AppError::NotFound);
    }
    let can_edit = access::has_access(&state.database, &user, &node, Access::Edit).await?;
    let member = Member {
        connection_id: state.live_rooms.next_connection_id(),
        name: if user.display_name.trim().is_empty() { user.email.clone() } else { user.display_name.clone() },
        avatar_url: avatar_url(&user.id, user.avatar_blob_id.as_deref()),
        user_id: user.id,
        can_edit,
    };
    Ok(upgrade
        .max_message_size(MAX_MESSAGE_BYTES)
        .on_upgrade(move |socket| run_connection(state, socket, node.id, member)))
}

fn allows(member: &Member, kind: &str) -> bool {
    VIEWING_MESSAGES.contains(&kind) || (member.can_edit && EDITING_MESSAGES.contains(&kind))
}

fn relayed_text(member: &Member, incoming: &str) -> Option<String> {
    let parsed: Value = serde_json::from_str(incoming).ok()?;
    let kind = parsed.get("type")?.as_str()?;
    if !allows(member, kind) {
        return None;
    }
    Some(json!({ "type": kind, "from": member.connection_id, "data": parsed.get("data").cloned().unwrap_or(Value::Null) }).to_string())
}

async fn run_connection(state: AppState, socket: WebSocket, room_id: String, member: Member) {
    let rooms = Arc::clone(&state.live_rooms);
    let connection_id = member.connection_id;
    let joined = rooms.join(&room_id, member.clone());
    let mut receiver = joined.receiver;
    let (mut outgoing, mut incoming) = socket.split();

    let welcome = json!({ "type": "welcome", "you": member, "peers": joined.others }).to_string();
    if outgoing.send(Message::Text(welcome.into())).await.is_err() {
        rooms.leave(&room_id, connection_id);
        return;
    }
    rooms.publish(
        &room_id,
        RoomEvent {
            from: connection_id,
            text: Arc::from(json!({ "type": "joined", "member": member }).to_string()),
        },
    );

    loop {
        tokio::select! {
            event = receiver.recv() => match event {
                Ok(event) if event.from == connection_id => {}
                Ok(event) => {
                    if outgoing.send(Message::Text(event.text.to_string().into())).await.is_err() {
                        break;
                    }
                }
                Err(RecvError::Lagged(_)) => {
                    let resync = json!({ "type": "resync" }).to_string();
                    if outgoing.send(Message::Text(resync.into())).await.is_err() {
                        break;
                    }
                }
                Err(RecvError::Closed) => break,
            },
            message = incoming.next() => match message {
                Some(Ok(Message::Text(text))) => {
                    if let Some(relayed) = relayed_text(&member, text.as_str()) {
                        rooms.publish(&room_id, RoomEvent { from: connection_id, text: Arc::from(relayed) });
                    }
                }
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                Some(Ok(_)) => {}
            },
        }
    }

    rooms.leave(&room_id, connection_id);
    rooms.publish(
        &room_id,
        RoomEvent {
            from: connection_id,
            text: Arc::from(json!({ "type": "left", "from": connection_id }).to_string()),
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(can_edit: bool) -> Member {
        Member {
            connection_id: 7,
            user_id: "user".to_string(),
            name: "Ann".to_string(),
            avatar_url: None,
            can_edit,
        }
    }

    #[test]
    fn viewers_only_share_their_pointer() {
        let viewer = member(false);
        assert!(relayed_text(&viewer, r#"{"type":"pointer","data":{"x":1,"y":2}}"#).is_some());
        assert!(relayed_text(&viewer, r#"{"type":"scene","data":{"elements":[]}}"#).is_none());
        assert!(relayed_text(&member(true), r#"{"type":"scene","data":{"elements":[]}}"#).is_some());
        assert!(relayed_text(&viewer, r#"{"type":"text-update","data":{"update":"AA=="}}"#).is_none());
        assert!(relayed_text(&viewer, r#"{"type":"text-awareness","data":{"update":"AA=="}}"#).is_some());
    }

    #[test]
    fn senders_are_stamped_by_the_server() {
        let relayed = relayed_text(&member(true), r#"{"type":"scene","from":999,"data":{"elements":[]}}"#).unwrap();
        let parsed: Value = serde_json::from_str(&relayed).unwrap();
        assert_eq!(parsed["from"], 7);
        assert!(relayed_text(&member(true), "not json").is_none());
        assert!(relayed_text(&member(true), r#"{"type":"unknown"}"#).is_none());
    }
}
