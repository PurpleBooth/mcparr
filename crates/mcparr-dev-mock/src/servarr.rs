//! `Servarr` (`Sonarr`/`Radarr`/`Lidarr`/`Prowlarr`) route handlers.
//!
//! All `Servarr` endpoints require an `X-Api-Key` header matching the key
//! configured on [`MockServer`](crate::MockServer). The version segment of the
//! path (`v1` for `Lidarr`, `v3` for the rest) is accepted via a wildcard and
//! ignored — the fixtures are identical across versions.

use axum::Json;
use axum::Router;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::fixtures::servarr;
use crate::state::SharedState;

/// The expected `HTTP` header carrying the `Servarr` `API` key.
pub const API_KEY_HEADER: &str = "x-api-key";

/// Build the `Servarr` sub-router, mounted under the wildcard version prefix.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/api/v{version}/series", get(series).post(create_series))
        .route(
            "/api/v{version}/series/{id}",
            get(get_series).delete(delete_series).put(update_series),
        )
        .route("/api/v{version}/system/status", get(system_status))
        .route("/api/v{version}/system/backup", get(backups))
        .route("/api/v{version}/command", get(commands).post(command))
        .route("/api/v{version}/search", get(search))
        .route("/api/v{version}/episode", get(episodes))
        .route("/api/v{version}/episodeFile", get(episode_files))
        .route("/api/v{version}/history", get(history))
        .route("/api/v{version}/calendar", get(calendar))
        .route("/api/v{version}/wanted/missing", get(wanted_missing))
        .route("/api/v{version}/queue", get(queue))
        .route("/api/v{version}/log", get(logs))
        .route("/api/v{version}/qualityProfile", get(quality_profiles))
        .route("/api/v{version}/tag", get(tags))
        .route("/api/v{version}/notification", get(notifications))
        .route("/api/v{version}/health", get(health))
        .route("/api/v{version}/diskspace", get(disk_space))
        .route("/api/v{version}/metadata", get(metadata))
        .route("/api/v{version}/importlist", get(import_lists))
        .route("/api/v{version}/manualImport", get(manual_imports))
        .route("/api/v{version}/blocklist", get(blocklist))
        .route("/api/v{version}/rootFolder", get(root_folders))
}

/// Body for `POST /api/v3/series`.
#[derive(Debug, Deserialize)]
struct CreateSeriesBody {
    title: String,
    #[serde(rename = "tvdbId")]
    _tvdb_id: i64,
}

/// Query parameters for search.
#[derive(Debug, Deserialize)]
struct SearchQuery {
    #[serde(skip)]
    _q: Option<String>,
}

/// Check auth, returning `401` if the `API` key is wrong.
fn check_auth(state: &SharedState, headers: &axum::http::HeaderMap) -> Result<(), StatusCode> {
    if is_authorized(state, headers) {
        Ok(())
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

/// Return an empty `JSON` array fixture for list-style `GET` endpoints.
fn empty_array(state: &SharedState, headers: &axum::http::HeaderMap) -> Response {
    match check_auth(state, headers) {
        Ok(()) => Json(json!([])).into_response(),
        Err(status) => (status, "Unauthorized").into_response(),
    }
}

/// Return a `JSON` page-shaped response `{ "records": [] }` for paginated
/// `GET` endpoints.
fn json_page(state: &SharedState, headers: &axum::http::HeaderMap) -> Response {
    match check_auth(state, headers) {
        Ok(()) => Json(json!({ "records": [] })).into_response(),
        Err(status) => (status, "Unauthorized").into_response(),
    }
}

/// `GET /api/v{version}/series` — returns the series fixture array.
async fn series(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    match check_auth(&state, &headers) {
        Ok(()) => Json(servarr::series_fixtures()).into_response(),
        Err(status) => (status, "Unauthorized").into_response(),
    }
}

/// `GET /api/v{version}/series/{id}` — returns a single series fixture.
async fn get_series(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
    Path((_version, _id)): Path<(String, i64)>,
) -> Response {
    match check_auth(&state, &headers) {
        Ok(()) => {
            let series = servarr::series_fixtures()
                .into_iter()
                .next()
                .unwrap_or_else(|| panic!("series fixtures should not be empty"));
            Json(series).into_response()
        }
        Err(status) => (status, "Unauthorized").into_response(),
    }
}

/// `POST /api/v{version}/series` — creates a series from the given title and
/// `TVDb` ID.
async fn create_series(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
    Json(body): Json<CreateSeriesBody>,
) -> Response {
    if let Err(status) = check_auth(&state, &headers) {
        return (status, "Unauthorized").into_response();
    }
    let mut created = servarr::series_fixtures()
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("series fixtures should not be empty"));
    created.title = body.title;
    (StatusCode::CREATED, Json(created)).into_response()
}

/// `PUT /api/v{version}/series/{id}` — updates an existing series.
async fn update_series(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
    Path((_version, _id)): Path<(String, i64)>,
    Json(body): Json<Value>,
) -> Response {
    if let Err(status) = check_auth(&state, &headers) {
        return (status, "Unauthorized").into_response();
    }
    Json(body).into_response()
}

/// `DELETE /api/v{version}/series/{id}` — deletes a series by `ID`.
async fn delete_series(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
    Path((_version, _id)): Path<(String, i64)>,
) -> Response {
    match check_auth(&state, &headers) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(status) => (status, "Unauthorized").into_response(),
    }
}

/// `GET /api/v{version}/system/status` — returns the system-status fixture.
async fn system_status(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    match check_auth(&state, &headers) {
        Ok(()) => Json(servarr::system_status_fixture()).into_response(),
        Err(status) => (status, "Unauthorized").into_response(),
    }
}

/// `GET /api/v{version}/system/backup` — returns backup fixtures.
async fn backups(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    empty_array(&state, &headers)
}

/// `GET /api/v{version}/command` — returns running commands.
async fn commands(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    empty_array(&state, &headers)
}

/// Body for `POST /api/v3/command`.
#[derive(Debug, Deserialize)]
struct CommandBody {
    #[serde(skip)]
    _name: String,
    #[serde(rename = "seriesId", default)]
    _series_id: Option<i64>,
}

/// `POST /api/v{version}/command` — runs a command (e.g. `RefreshSeries`).
async fn command(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
    Json(_body): Json<CommandBody>,
) -> Response {
    match check_auth(&state, &headers) {
        Ok(()) => Json(servarr::command_fixture()).into_response(),
        Err(status) => (status, "Unauthorized").into_response(),
    }
}

/// `GET /api/v{version}/search` — search for series.
async fn search(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
    Query(_query): Query<SearchQuery>,
) -> Response {
    empty_array(&state, &headers)
}

/// `GET /api/v{version}/episode` — list episodes.
async fn episodes(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    empty_array(&state, &headers)
}

/// `GET /api/v{version}/episodeFile` — list episode files.
async fn episode_files(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    empty_array(&state, &headers)
}

/// `GET /api/v{version}/history` — fetch history.
async fn history(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    json_page(&state, &headers)
}

/// `GET /api/v{version}/calendar` — fetch calendar.
async fn calendar(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    empty_array(&state, &headers)
}

/// `GET /api/v{version}/wanted/missing` — fetch missing episodes.
async fn wanted_missing(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    json_page(&state, &headers)
}

/// `GET /api/v{version}/queue` — fetch the activity queue.
async fn queue(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    json_page(&state, &headers)
}

/// `GET /api/v{version}/log` — fetch logs.
async fn logs(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    json_page(&state, &headers)
}

/// `GET /api/v{version}/qualityProfile` — fetch quality profiles.
async fn quality_profiles(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    empty_array(&state, &headers)
}

/// `GET /api/v{version}/tag` — fetch tags.
async fn tags(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    empty_array(&state, &headers)
}

/// `GET /api/v{version}/notification` — fetch notifications.
async fn notifications(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    empty_array(&state, &headers)
}

/// `GET /api/v{version}/health` — fetch health checks.
async fn health(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    empty_array(&state, &headers)
}

/// `GET /api/v{version}/diskspace` — fetch disk space.
async fn disk_space(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    empty_array(&state, &headers)
}

/// `GET /api/v{version}/metadata` — fetch metadata settings.
async fn metadata(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    empty_array(&state, &headers)
}

/// `GET /api/v{version}/importlist` — fetch import lists.
async fn import_lists(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    empty_array(&state, &headers)
}

/// `GET /api/v{version}/manualImport` — fetch manual imports.
async fn manual_imports(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    empty_array(&state, &headers)
}

/// `GET /api/v{version}/blocklist` — fetch blocklist.
async fn blocklist(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    json_page(&state, &headers)
}

/// `GET /api/v{version}/rootFolder` — fetch root folders.
async fn root_folders(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    empty_array(&state, &headers)
}

/// Check whether the request's `X-Api-Key` header matches the configured key.
fn is_authorized(state: &SharedState, headers: &axum::http::HeaderMap) -> bool {
    headers
        .get(API_KEY_HEADER)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|key| key == state.api_key())
}
