//! Reachable by the ESP32 (and, later, through Funnel).
use crate::state::App;
use axum::{
    Router,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};

pub fn routes(app: Arc<App>) -> Router {
    Router::new().route("/api/display", get(display)).with_state(app)
}

async fn display(State(app): State<Arc<App>>, headers: HeaderMap) -> Response {
    if let Some(token) = &app.device_token {
        let expected = format!("Bearer {token}");
        if headers.get(header::AUTHORIZATION).is_none_or(|v| v.as_bytes() != expected.as_bytes()) {
            return StatusCode::UNAUTHORIZED.into_response();
        }
    }

    let buf = app.frame().await.buf;
    let mut hasher = DefaultHasher::new();
    buf.hash(&mut hasher);
    let etag = format!("\"{:x}\"", hasher.finish());

    if headers.get(header::IF_NONE_MATCH).is_some_and(|v| v.as_bytes() == etag.as_bytes()) {
        return (StatusCode::NOT_MODIFIED, [(header::ETAG, etag)]).into_response();
    }
    ([(header::ETAG, etag)], buf).into_response()
}
