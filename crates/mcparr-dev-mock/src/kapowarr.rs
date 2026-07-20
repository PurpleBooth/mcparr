//! `Kapowarr` `API` route handlers.
//!
//! `Kapowarr` authenticates via the `api_key` query parameter (not an `HTTP`
//! header). All endpoints live under `/api` and follow a `REST` style with
//! distinct `HTTP` verbs per resource.
//!
//! Every `Kapowarr` response is wrapped in an envelope
//! `{"error": null, "result": <data>}`. The handlers below emit realistic
//! non-empty `result` payloads so value-asserting integration tests can
//! distinguish a real round-trip from a mutant that returns
//! `Ok(Default::default())`.

use axum::Json;
use axum::Router;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::state::SharedState;

/// Query parameters carrying the `Kapowarr` `api_key` and optional filters.
#[derive(Debug, Deserialize)]
pub struct KapowarrQuery {
    /// The `API` key presented by the caller.
    api_key: Option<String>,
}

/// Build the `Kapowarr` sub-router covering the `/api` prefix.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/api/volumes", get(list_volumes).post(add_volume))
        .route("/api/volumes/{id}", get(get_volume).delete(delete_volume))
        .route("/api/volumes/stats", get(volume_stats))
        .route("/api/volumes/search", get(search_cv))
        .route("/api/issues/{id}", get(get_issue))
        .route("/api/auth/check", post(auth_check_endpoint))
        .route("/api/credentials", get(list_credentials))
        .route(
            "/api/system/tasks",
            get(list_tasks).post(refresh_or_search_volume),
        )
        .route("/api/system/tasks/history", get(task_history))
        .route("/api/system/tasks/planning", get(task_planning))
        .route("/api/system/about", get(about))
        .route("/api/rootfolder", get(root_folders))
        .route("/api/activity/queue", get(activity_queue))
        .route("/api/activity/history", get(activity_history))
        .route("/api/blocklist", get(blocklist))
        .route("/api/settings/api_key", post(regenerate_api_key))
}

/// Check that the request's `api_key` query parameter matches the configured
/// key. Returns `401` on mismatch.
fn check_auth(state: &SharedState, query: &KapowarrQuery) -> Result<(), StatusCode> {
    let valid = query
        .api_key
        .as_deref()
        .is_some_and(|key| key == state.api_key());
    if valid {
        Ok(())
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

/// Wrap a `result` value in the `Kapowarr` envelope.
fn envelope(result: &Value) -> Response {
    Json(json!({ "error": null, "result": result })).into_response()
}

/// Return the standard `401` response for an unauthorised request.
fn unauthorized() -> Response {
    Json(json!({ "error": "unauthorized", "result": null })).into_response()
}

/// `GET /api/volumes` — return a non-empty volume list.
async fn list_volumes(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!([
            { "id": 1, "title": "Test Volume", "comicvine_id": 1234 }
        ])),
        Err(_) => unauthorized(),
    }
}

/// `GET /api/volumes/{id}` — return a single volume.
async fn get_volume(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
    Path(_id): Path<i64>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!({ "id": 1, "title": "Test Volume" })),
        Err(_) => unauthorized(),
    }
}

/// `POST /api/volumes` — add a volume.
async fn add_volume(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
    Json(_body): Json<Value>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!({ "id": 1, "title": "Added Volume" })),
        Err(_) => unauthorized(),
    }
}

/// `DELETE /api/volumes/{id}` — delete a volume.
async fn delete_volume(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
    Path(_id): Path<i64>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!({ "deleted": true })),
        Err(_) => unauthorized(),
    }
}

/// `GET /api/volumes/stats` — volume statistics.
async fn volume_stats(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!({ "volumes": 1, "issues": 10 })),
        Err(_) => unauthorized(),
    }
}

/// `GET /api/volumes/search` — search `Comic Vine`.
async fn search_cv(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!([{ "comicvine_id": 1234, "name": "Result" }])),
        Err(_) => unauthorized(),
    }
}

/// `GET /api/issues/{id}` — single issue details.
async fn get_issue(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
    Path(_id): Path<i64>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!({ "id": 1, "volume_id": 1, "number": 1 })),
        Err(_) => unauthorized(),
    }
}

/// `POST /api/auth/check` — auth check.
async fn auth_check_endpoint(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!({ "authenticated": true })),
        Err(_) => unauthorized(),
    }
}

/// `GET /api/credentials` — list credentials.
async fn list_credentials(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!([{ "id": 1, "source": "comicvine" }])),
        Err(_) => unauthorized(),
    }
}

/// `GET /api/system/tasks` — list tasks.
async fn list_tasks(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!([{ "id": 1, "name": "library_scan" }])),
        Err(_) => unauthorized(),
    }
}

/// `POST /api/system/tasks` — trigger a refresh/search task.
async fn refresh_or_search_volume(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
    Json(_body): Json<Value>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!({ "task_id": 1, "status": "queued" })),
        Err(_) => unauthorized(),
    }
}

/// `GET /api/system/tasks/history` — task history.
async fn task_history(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!([{ "id": 1, "task": "library_scan" }])),
        Err(_) => unauthorized(),
    }
}

/// `GET /api/system/tasks/planning` — task planning.
async fn task_planning(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!([{ "id": 1, "next_run": "2024-01-01" }])),
        Err(_) => unauthorized(),
    }
}

/// `GET /api/system/about` — about info.
async fn about(State(state): State<SharedState>, Query(query): Query<KapowarrQuery>) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!({ "version": "1.0.0", "os": "linux" })),
        Err(_) => unauthorized(),
    }
}

/// `GET /api/rootfolder` — root folders.
async fn root_folders(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!([{ "id": 1, "folder": "/comics" }])),
        Err(_) => unauthorized(),
    }
}

/// `GET /api/activity/queue` — activity queue.
async fn activity_queue(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!([{ "id": 1, "status": "running" }])),
        Err(_) => unauthorized(),
    }
}

/// `GET /api/activity/history` — activity history.
async fn activity_history(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!([{ "id": 1, "status": "completed" }])),
        Err(_) => unauthorized(),
    }
}

/// `GET /api/blocklist` — blocklist.
async fn blocklist(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!([{ "id": 1, "reason": "corrupt" }])),
        Err(_) => unauthorized(),
    }
}

/// `POST /api/settings/api_key` — regenerate the API key.
async fn regenerate_api_key(
    State(state): State<SharedState>,
    Query(query): Query<KapowarrQuery>,
) -> Response {
    match check_auth(&state, &query) {
        Ok(()) => envelope(&json!({ "api_key": "new-key-value" })),
        Err(_) => unauthorized(),
    }
}
