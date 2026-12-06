use crate::state::AppState;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::IntoResponse;
use digitalterrakey_domain::StreamTickMessage;
use std::sync::Arc;

#[utoipa::path(
    get,
    path = "/v1/stream",
    responses((status = 101, description = "WebSocket upgrade streaming 1Hz StreamTickMessage JSON frames", body = StreamTickMessage))
)]
pub async fn ws_stream(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: Arc<AppState>) {
    let mut rx = state.stream_tx.subscribe();
    while let Ok(msg) = rx.recv().await {
        let Ok(payload) = serde_json::to_string(&msg) else {
            continue;
        };
        if socket.send(Message::Text(payload.into())).await.is_err() {
            break;
        }
    }
}
