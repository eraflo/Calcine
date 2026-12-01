//! The documentation, without a key: `/llms.txt`, `/llms-full.txt` and
//! `/docs/<page>.md`, written for the address they're asked on.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Extension, Router};

use crate::docs;
use crate::error::api_error;
use crate::security::Listener;
use crate::state::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/llms.txt", get(index))
        .route("/llms-full.txt", get(full))
        .route("/docs/{page}", get(page))
}

/// Whether `path` is the documentation (public).
pub fn is_docs(path: &str) -> bool {
    path == "/llms.txt" || path == "/llms-full.txt" || path.starts_with("/docs/")
}

async fn index(
    State(app): State<Arc<AppState>>,
    Extension(listener): Extension<Listener>,
    headers: HeaderMap,
) -> Response {
    markdown(docs::llms_txt(&base(&app, listener, &headers)))
}

async fn full(
    State(app): State<Arc<AppState>>,
    Extension(listener): Extension<Listener>,
    headers: HeaderMap,
) -> Response {
    markdown(docs::llms_full(&base(&app, listener, &headers)))
}

async fn page(
    State(app): State<Arc<AppState>>,
    Extension(listener): Extension<Listener>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> Response {
    match docs::page(&name) {
        Some(page) => markdown(docs::at(page.markdown, &base(&app, listener, &headers))),
        None => api_error(
            StatusCode::NOT_FOUND,
            "invalid_request_error",
            "no such page: see /llms.txt",
        ),
    }
}

/// The API's address as the caller reached it: the `Host` it sent (the
/// guard already checked it), over HTTPS on the network port.
fn base(app: &AppState, listener: Listener, headers: &HeaderMap) -> String {
    let scheme = if matches!(listener, Listener::Network { .. }) {
        "https"
    } else {
        "http"
    };
    let host = headers
        .get(header::HOST)
        .and_then(|host| host.to_str().ok())
        .map_or_else(|| format!("127.0.0.1:{}", app.port), str::to_owned);
    format!("{scheme}://{host}")
}

fn markdown(text: String) -> Response {
    (
        [(header::CONTENT_TYPE, "text/markdown; charset=utf-8")],
        text,
    )
        .into_response()
}
