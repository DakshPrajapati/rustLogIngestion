use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::post,
};
use tokio::sync::mpsc;

use crate::models::IngestRequest;

#[derive(Clone)]
struct AppState {
    sender: mpsc::Sender<IngestRequest>,
}

pub fn router(sender: mpsc::Sender<IngestRequest>) -> Router {
    Router::new()
        .route("/ingest", post(ingest))
        .with_state(AppState { sender })
}

async fn ingest(
    State(state): State<AppState>,
    Json(payload): Json<IngestRequest>,
) -> StatusCode {
    if payload.validate().is_err() {
        return StatusCode::BAD_REQUEST;
    }

    match state.sender.try_send(payload) {
        Ok(()) => StatusCode::ACCEPTED,
        Err(mpsc::error::TrySendError::Full(_)) => StatusCode::TOO_MANY_REQUESTS,
        Err(mpsc::error::TrySendError::Closed(_)) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}
