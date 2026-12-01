//! Calcine's own management API under `/calcine/v1` (keys with `manage`).

use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Extension, Json, Router};
use calcine_core::models::{ModelKey, ModelReference, PullRequest};
use serde::Deserialize;
use serde_json::json;

use crate::caller::Caller;
use crate::error::api_error;
use crate::state::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/calcine/v1/status", get(status))
        .route("/calcine/v1/models", get(models))
        .route("/calcine/v1/models/pull", post(pull))
        .route("/calcine/v1/models/{*key}", delete(remove))
        .route("/calcine/v1/jobs", get(jobs))
        .route("/calcine/v1/catalog", get(catalog))
        .route("/calcine/v1/search", get(search))
        .route("/calcine/v1/lookup", get(lookup))
}

fn forbidden() -> Response {
    api_error(
        StatusCode::FORBIDDEN,
        "permission_error",
        "this API key can't manage models",
    )
}

async fn status(
    State(app): State<Arc<AppState>>,
    Extension(caller): Extension<Caller>,
) -> Response {
    if !caller.can_manage() {
        return forbidden();
    }
    let server = app.services.server.state().borrow().clone();
    Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "backend": app.services.backend,
        "server": server,
    }))
    .into_response()
}

async fn models(
    State(app): State<Arc<AppState>>,
    Extension(caller): Extension<Caller>,
) -> Response {
    if !caller.can_manage() {
        return forbidden();
    }
    match app.services.models.list().await {
        Ok(models) => Json(models).into_response(),
        Err(err) => api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "server_error",
            &err.to_string(),
        ),
    }
}

#[derive(Deserialize)]
struct PullBody {
    /// A name or link, as accepted by Calcine's Discover page.
    model: String,
}

async fn pull(
    State(app): State<Arc<AppState>>,
    Extension(caller): Extension<Caller>,
    Json(body): Json<PullBody>,
) -> Response {
    if !caller.can_manage() {
        return forbidden();
    }
    match ModelReference::parse(&body.model) {
        Ok(reference) => {
            let id = app.services.start_pull(PullRequest::download(reference));
            (StatusCode::ACCEPTED, Json(json!({ "jobId": id }))).into_response()
        }
        Err(err) => api_error(
            StatusCode::BAD_REQUEST,
            "invalid_request_error",
            &err.to_string(),
        ),
    }
}

async fn remove(
    State(app): State<Arc<AppState>>,
    Extension(caller): Extension<Caller>,
    Path(key): Path<String>,
) -> Response {
    if !caller.can_manage() {
        return forbidden();
    }
    let reference = match ModelReference::parse(&key) {
        Ok(reference) => reference,
        Err(err) => {
            return api_error(
                StatusCode::BAD_REQUEST,
                "invalid_request_error",
                &err.to_string(),
            );
        }
    };
    let key = ModelKey {
        name: reference.name,
        precision: reference.precision,
    };
    match app.services.remove_models(&[key]).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => api_error(
            StatusCode::BAD_REQUEST,
            "invalid_request_error",
            &err.to_string(),
        ),
    }
}

async fn jobs(State(app): State<Arc<AppState>>, Extension(caller): Extension<Caller>) -> Response {
    if !caller.can_manage() {
        return forbidden();
    }
    Json(app.services.jobs.list()).into_response()
}

/// A service failure, in the OpenAI error format.
fn failed(err: &calcine_core::Error) -> Response {
    use calcine_core::ErrorKind;
    let status = match err.kind() {
        ErrorKind::InvalidInput => StatusCode::BAD_REQUEST,
        ErrorKind::RuntimeNotFound => StatusCode::SERVICE_UNAVAILABLE,
        _ => StatusCode::BAD_GATEWAY,
    };
    let kind = if status == StatusCode::BAD_REQUEST {
        "invalid_request_error"
    } else {
        "server_error"
    };
    api_error(status, kind, &err.to_string())
}

#[derive(Deserialize)]
struct CatalogQuery {
    /// Every chipset's models, not only this one's.
    #[serde(default)]
    all: bool,
}

/// Qualcomm AI Hub models that run on this chipset's NPU (all of them with
/// `?all=true`).
async fn catalog(
    State(app): State<Arc<AppState>>,
    Extension(caller): Extension<Caller>,
    Query(query): Query<CatalogQuery>,
) -> Response {
    if !caller.can_manage() {
        return forbidden();
    }
    match app.services.catalog.aihub(query.all).await {
        Ok(catalog) => Json(catalog).into_response(),
        Err(err) => failed(&err),
    }
}

#[derive(Deserialize)]
struct SearchQuery {
    #[serde(default)]
    q: String,
    #[serde(default = "default_limit")]
    limit: u32,
}

const fn default_limit() -> u32 {
    20
}

/// Downloadable models matching `q`, on AI Hub (this chipset) and Hugging Face.
async fn search(
    State(app): State<Arc<AppState>>,
    Extension(caller): Extension<Caller>,
    Query(query): Query<SearchQuery>,
) -> Response {
    if !caller.can_manage() {
        return forbidden();
    }
    match app
        .services
        .search_models(&query.q, query.limit.clamp(1, 100))
        .await
    {
        Ok(found) => Json(found).into_response(),
        Err(err) => failed(&err),
    }
}

#[derive(Deserialize)]
struct LookupQuery {
    /// A name (`qualcomm/Qwen3-4B`, `owner/repo:Q4_0`) or a link.
    model: String,
}

/// Whether a model can be downloaded here, and what it offers.
async fn lookup(
    State(app): State<Arc<AppState>>,
    Extension(caller): Extension<Caller>,
    Query(query): Query<LookupQuery>,
) -> Response {
    if !caller.can_manage() {
        return forbidden();
    }
    match app.services.lookup_model(&query.model).await {
        Ok(found) => Json(found).into_response(),
        Err(err) => failed(&err),
    }
}
