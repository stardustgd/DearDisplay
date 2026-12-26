//! Tailnet only: never expose this listener through Funnel.
use crate::state::App;
use axum::{
    Router,
    extract::State,
    http::{StatusCode, header},
    response::IntoResponse,
    routing::{get, put},
};
use std::sync::Arc;

pub fn routes(app: Arc<App>) -> Router {
    Router::new()
        .route("/api/message", put(set_message))
        .route("/preview.png", get(preview))
        .with_state(app)
}

async fn set_message(State(app): State<Arc<App>>, body: String) -> StatusCode {
    let mut message = app.message.write().await;
    if let Err(e) = tokio::fs::write(&app.message_path, &body).await {
        tracing::error!("could not save message: {e}");
        return StatusCode::INTERNAL_SERVER_ERROR;
    }
    *message = body;
    StatusCode::NO_CONTENT
}

async fn preview(State(app): State<Arc<App>>) -> impl IntoResponse {
    match app.frame().await.png() {
        Ok(png) => ([(header::CONTENT_TYPE, "image/png")], png).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
