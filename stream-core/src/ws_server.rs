use crate::models::EnrichedEvent;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;
use tokio::sync::broadcast;
use tower_http::cors::CorsLayer;
use tracing::{info, warn};

#[derive(Clone)]
pub struct AppState {
    pub tx: broadcast::Sender<EnrichedEvent>,
}

pub fn build_router(tx: broadcast::Sender<EnrichedEvent>) -> Router {
    let state = AppState { tx };
    Router::new()
        .route("/health", get(health_handler))
        .route("/ws/events", get(ws_handler))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn health_handler() -> impl IntoResponse {
    Json(json!({ "status": "ok", "service": "stream-core" }))
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state.tx.subscribe()))
}

async fn handle_socket(mut socket: WebSocket, mut rx: broadcast::Receiver<EnrichedEvent>) {
    info!("Cliente WebSocket conectado al stream de eventos");

    while let Ok(event) = rx.recv().await {
        match serde_json::to_string(&event) {
            Ok(payload) => {
                if socket.send(Message::Text(payload)).await.is_err() {
                    info!("Cliente WebSocket desconectado");
                    break;
                }
            }
            Err(err) => warn!("Error serializando evento para WebSocket: {err}"),
        }
    }
}
