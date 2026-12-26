//! Tailnet only: never expose this listener through Funnel.
use crate::{render::layout, state::App};
use axum::{
    Router,
    extract::State,
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use std::sync::Arc;

const MAX_CHARS: usize = 1000;

pub fn routes(app: Arc<App>) -> Router {
    Router::new()
        .route("/", get(|| async { Html(include_str!("admin.html")) }))
        .route("/api/message", get(get_message).put(set_message))
        .route("/api/preview", post(preview_draft))
        .route("/preview.png", get(preview))
        .with_state(app)
}

async fn get_message(State(app): State<Arc<App>>) -> String {
    app.message.read().await.clone()
}

/// Renders a message without saving it.
async fn preview_draft(State(app): State<Arc<App>>, body: String) -> Response {
    if body.chars().count() > MAX_CHARS {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    }
    let data = app.data(body).await;
    let fits = if layout::fits(&app.slots, &data) { "true" } else { "false" };
    match layout::render(&app.slots, &data).png() {
        Ok(png) => {
            let headers = [("content-type", "image/png"), ("x-message-fits", fits)];
            (headers, png).into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn set_message(State(app): State<Arc<App>>, body: String) -> StatusCode {
    if body.chars().count() > MAX_CHARS {
        return StatusCode::PAYLOAD_TOO_LARGE;
    }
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
