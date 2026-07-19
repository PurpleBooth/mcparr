//! `qBittorrent` Web `API` route handlers.
//!
//! The login endpoint (`POST /api/v2/auth/login`) accepts a form body with
//! `username` and `password` fields and, on success, replies with the body
//! `Ok.` and sets a `SID` cookie whose value equals the configured `API` key.
//! The torrents endpoint (`GET /api/v2/torrents/info`) requires that same
//! `SID` cookie.

use axum::Form;
use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::http::header::SET_COOKIE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};

use crate::fixtures::qbittorrent;
use crate::state::SharedState;

/// The `HTTP` cookie name carrying the `qBittorrent` session identifier.
pub const SID_COOKIE: &str = "SID";

/// Build the `qBittorrent` sub-router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/api/v2/auth/login", post(login))
        .route("/api/v2/torrents/info", get(torrents_info))
        .route("/api/v2/torrents/add", post(torrents_add))
        .route("/api/v2/torrents/pause", post(torrents_pause))
        .route("/api/v2/torrents/resume", post(torrents_resume))
        .route("/api/v2/torrents/delete", post(torrents_delete))
        .route("/api/v2/torrents/properties", get(torrents_properties))
        .route("/api/v2/torrents/files", get(torrents_files))
        .route("/api/v2/torrents/trackers", get(torrents_trackers))
        .route("/api/v2/torrents/peers", get(torrents_peers))
        .route("/api/v2/torrents/categories", get(torrents_categories))
        .route("/api/v2/torrents/recheck", post(torrents_action_ok))
        .route("/api/v2/torrents/reannounce", post(torrents_action_ok))
        .route("/api/v2/torrents/setCategory", post(torrents_action_ok))
        .route("/api/v2/torrents/createCategory", post(torrents_action_ok))
        .route("/api/v2/torrents/pauseAll", post(torrents_action_ok))
        .route("/api/v2/torrents/resumeAll", post(torrents_action_ok))
        .route("/api/v2/transfer/info", get(transfer_info))
        .route("/api/v2/transfer/speedLimitsMode", get(speed_limits_mode))
        .route(
            "/api/v2/transfer/toggleSpeedLimitsMode",
            post(torrents_action_ok),
        )
        .route("/api/v2/app/preferences", get(preferences))
        .route("/api/v2/app/version", get(app_version))
        .route("/api/v2/app/webapiVersion", get(webapi_version))
        .route("/api/v2/app/buildInfo", get(build_info))
        .route("/api/v2/rss/items", get(rss_items))
        .route("/api/v2/search/start", post(search_start))
}

/// Form body expected by `POST /api/v2/auth/login`.
#[derive(Debug, serde::Deserialize)]
pub struct LoginForm {
    /// Submitted user name.
    username: String,
    /// Submitted password.
    password: String,
}

/// `POST /api/v2/auth/login` — authenticates and sets a `SID` cookie.
///
/// When `username` is `admin` and `password` equals the configured `API` key,
/// the server replies with the body `Ok.` and a `SID` cookie whose value is the
/// `API` key. Any other credentials yield `Fails.` with `403 Forbidden`.
async fn login(State(state): State<SharedState>, Form(form): Form<LoginForm>) -> Response {
    if form.username == "admin" && form.password == state.api_key() {
        let cookie = format!("{SID_COOKIE}={}; Path=/", state.api_key());
        let mut headers = HeaderMap::new();
        headers.insert(
            SET_COOKIE,
            cookie.parse().unwrap_or_else(|_| {
                unreachable!("SID cookie header is constructed from valid ASCII")
            }),
        );
        (StatusCode::OK, headers, "Ok.").into_response()
    } else {
        (StatusCode::FORBIDDEN, "Fails.").into_response()
    }
}

/// `GET /api/v2/torrents/info` — returns the torrent fixture array.
///
/// Returns `403 Forbidden` when the `SID` cookie is absent or does not match the
/// configured key.
async fn torrents_info(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    if !has_valid_sid(&state, &headers) {
        return (StatusCode::FORBIDDEN, "Forbidden").into_response();
    }
    Json(qbittorrent::torrent_fixtures()).into_response()
}

/// Form body expected by `POST /api/v2/torrents/add`.
#[derive(Debug, serde::Deserialize)]
pub struct AddTorrentForm {
    /// `Magnet` link or `HTTP(S)` `URL` pointing at a `.torrent` file.
    #[serde(rename = "urls")]
    _urls: String,
}

/// `POST /api/v2/torrents/add` — acknowledges a new torrent.
///
/// Returns `403 Forbidden` when the `SID` cookie is absent or does not match the
/// configured key. On success the server replies with `200 OK` and an empty
/// body, matching the `qBittorrent` `Web API` contract.
async fn torrents_add(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Form(_form): Form<AddTorrentForm>,
) -> Response {
    if !has_valid_sid(&state, &headers) {
        return (StatusCode::FORBIDDEN, "Forbidden").into_response();
    }
    (StatusCode::OK, "").into_response()
}

/// Form body expected by the `pause`, `resume`, and `delete` endpoints.
#[derive(Debug, serde::Deserialize)]
pub struct HashesForm {
    /// One or more `BitTorrent` info-hashes separated by `|`.
    #[serde(rename = "hashes")]
    _hashes: String,
}

/// `POST /api/v2/torrents/pause` — pauses the torrent identified by `hashes`.
///
/// Returns `403 Forbidden` when the `SID` cookie is absent or does not match the
/// configured key.
async fn torrents_pause(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Form(_form): Form<HashesForm>,
) -> Response {
    if !has_valid_sid(&state, &headers) {
        return (StatusCode::FORBIDDEN, "Forbidden").into_response();
    }
    (StatusCode::OK, "").into_response()
}

/// `POST /api/v2/torrents/resume` — resumes the torrent identified by `hashes`.
///
/// Returns `403 Forbidden` when the `SID` cookie is absent or does not match the
/// configured key.
async fn torrents_resume(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Form(_form): Form<HashesForm>,
) -> Response {
    if !has_valid_sid(&state, &headers) {
        return (StatusCode::FORBIDDEN, "Forbidden").into_response();
    }
    (StatusCode::OK, "").into_response()
}

/// `POST /api/v2/torrents/delete` — deletes the torrent identified by `hashes`.
///
/// Returns `403 Forbidden` when the `SID` cookie is absent or does not match the
/// configured key.
async fn torrents_delete(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Form(_form): Form<HashesForm>,
) -> Response {
    if !has_valid_sid(&state, &headers) {
        return (StatusCode::FORBIDDEN, "Forbidden").into_response();
    }
    (StatusCode::OK, "").into_response()
}

/// Check whether the request carries a `SID` cookie matching the configured key.
fn has_valid_sid(state: &SharedState, headers: &HeaderMap) -> bool {
    let cookie_header = headers
        .get_all(axum::http::header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .collect::<Vec<_>>()
        .join("; ");
    for part in cookie_header.split(';') {
        let part = part.trim();
        if let Some((name, value)) = part.split_once('=')
            && name.trim() == SID_COOKIE
            && value.trim() == state.api_key()
        {
            return true;
        }
    }
    false
}

// ---- Handlers for passthrough `GET` endpoints ----

/// Guard helper: return `403` if the `SID` cookie is missing or invalid.
fn guard_sid(state: &SharedState, headers: &HeaderMap) -> Result<(), std::boxed::Box<Response>> {
    if has_valid_sid(state, headers) {
        Ok(())
    } else {
        Err(std::boxed::Box::new(
            (StatusCode::FORBIDDEN, "Forbidden").into_response(),
        ))
    }
}

/// `GET /api/v2/torrents/properties` — returns torrent properties fixture.
async fn torrents_properties(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    match guard_sid(&state, &headers) {
        Ok(()) => Json(qbittorrent::torrent_properties_fixture()).into_response(),
        Err(resp) => *resp,
    }
}

/// `GET /api/v2/torrents/files` — returns torrent files fixture array.
async fn torrents_files(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    match guard_sid(&state, &headers) {
        Ok(()) => Json(qbittorrent::torrent_files_fixture()).into_response(),
        Err(resp) => *resp,
    }
}

/// `GET /api/v2/torrents/trackers` — returns torrent trackers fixture array.
async fn torrents_trackers(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    match guard_sid(&state, &headers) {
        Ok(()) => Json(qbittorrent::torrent_trackers_fixture()).into_response(),
        Err(resp) => *resp,
    }
}

/// `GET /api/v2/torrents/peers` — returns torrent peers fixture object.
async fn torrents_peers(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    match guard_sid(&state, &headers) {
        Ok(()) => Json(qbittorrent::torrent_peers_fixture()).into_response(),
        Err(resp) => *resp,
    }
}

/// `GET /api/v2/torrents/categories` — returns categories fixture object.
async fn torrents_categories(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    match guard_sid(&state, &headers) {
        Ok(()) => Json(qbittorrent::categories_fixture()).into_response(),
        Err(resp) => *resp,
    }
}

/// `GET /api/v2/transfer/info` — returns global transfer info fixture.
async fn transfer_info(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    match guard_sid(&state, &headers) {
        Ok(()) => Json(qbittorrent::transfer_info_fixture()).into_response(),
        Err(resp) => *resp,
    }
}

/// `GET /api/v2/transfer/speedLimitsMode` — returns speed-limits mode fixture.
async fn speed_limits_mode(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    match guard_sid(&state, &headers) {
        Ok(()) => Json(qbittorrent::speed_limits_mode_fixture()).into_response(),
        Err(resp) => *resp,
    }
}

/// `GET /api/v2/app/preferences` — returns preferences fixture.
async fn preferences(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    match guard_sid(&state, &headers) {
        Ok(()) => Json(qbittorrent::preferences_fixture()).into_response(),
        Err(resp) => *resp,
    }
}

/// `GET /api/v2/app/version` — returns app version fixture.
async fn app_version(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    match guard_sid(&state, &headers) {
        Ok(()) => Json(qbittorrent::app_version_fixture()).into_response(),
        Err(resp) => *resp,
    }
}

/// `GET /api/v2/app/webapiVersion` — returns `Web API` version fixture.
async fn webapi_version(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    match guard_sid(&state, &headers) {
        Ok(()) => Json(qbittorrent::webapi_version_fixture()).into_response(),
        Err(resp) => *resp,
    }
}

/// `GET /api/v2/app/buildInfo` — returns build info fixture.
async fn build_info(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    match guard_sid(&state, &headers) {
        Ok(()) => Json(qbittorrent::build_info_fixture()).into_response(),
        Err(resp) => *resp,
    }
}

/// `GET /api/v2/rss/items` — returns `RSS` items fixture.
async fn rss_items(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    match guard_sid(&state, &headers) {
        Ok(()) => Json(qbittorrent::rss_items_fixture()).into_response(),
        Err(resp) => *resp,
    }
}

// ---- Handlers for passthrough `POST` endpoints ----

/// `POST` handler for mutating endpoints that simply reply `200 OK` with an
/// empty body. Guards the `SID` cookie first.
async fn torrents_action_ok(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    match guard_sid(&state, &headers) {
        Ok(()) => (StatusCode::OK, "").into_response(),
        Err(resp) => *resp,
    }
}

/// `POST /api/v2/search/start` — returns a search job fixture with an `id`.
async fn search_start(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    match guard_sid(&state, &headers) {
        Ok(()) => Json(qbittorrent::search_start_fixture()).into_response(),
        Err(resp) => *resp,
    }
}
