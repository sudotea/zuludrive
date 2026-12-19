use std::convert::Infallible;

use axum::extract::State;
use axum::http::HeaderName;
use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::Stream;
use tokio::sync::broadcast::error::RecvError;

use crate::auth::current_session::CurrentSession;
use crate::events::{ClientEvent, LiveEvent};
use crate::models::user::User;
use crate::services::files::access::{self, Access};
use crate::state::AppState;

const ROOT_FOLDER: &str = "root";

async fn visible_to(state: &AppState, user: &User, event: LiveEvent) -> Option<ClientEvent> {
    match event {
        LiveEvent::NotificationsChanged { user_id } => (user_id == user.id).then_some(ClientEvent::NotificationsChanged),
        LiveEvent::FolderChanged { folder_id: None, owner_user_id } => (owner_user_id.as_deref() == Some(user.id.as_str()))
            .then(|| ClientEvent::FolderChanged {
                folder_id: ROOT_FOLDER.to_string(),
            }),
        LiveEvent::FolderChanged {
            folder_id: Some(folder_id),
            ..
        } => access::load_node(&state.database, user, &folder_id, Access::View)
            .await
            .ok()
            .map(|_| ClientEvent::FolderChanged { folder_id }),
    }
}

fn to_sse(event: &ClientEvent) -> Event {
    Event::default().data(serde_json::to_string(event).unwrap_or_default())
}

const PROXY_BUFFERING_HEADER: HeaderName = HeaderName::from_static("x-accel-buffering");

#[utoipa::path(
    get,
    path = "/api/v1/events",
    operation_id = "events_stream",
    tag = "events",
    responses((status = 200, description = "Server-sent events", content_type = "text/event-stream"))
)]
pub async fn stream(
    State(state): State<AppState>,
    current_session: CurrentSession,
) -> ([(HeaderName, &'static str); 1], Sse<impl Stream<Item = Result<Event, Infallible>>>) {
    let receiver = state.events.subscribe();
    let user = current_session.user;

    let events = futures_util::stream::unfold((receiver, state, user), |(mut receiver, state, user)| async move {
        loop {
            match receiver.recv().await {
                Ok(event) => {
                    if let Some(client_event) = visible_to(&state, &user, event).await {
                        return Some((Ok(to_sse(&client_event)), (receiver, state, user)));
                    }
                }
                Err(RecvError::Lagged(_)) => {
                    return Some((Ok(to_sse(&ClientEvent::Resync)), (receiver, state, user)));
                }
                Err(RecvError::Closed) => return None,
            }
        }
    });

    ([(PROXY_BUFFERING_HEADER, "no")], Sse::new(events).keep_alive(KeepAlive::default()))
}
