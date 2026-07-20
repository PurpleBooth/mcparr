//! `Bazarr` route handlers.
//!
//! All `Bazarr` endpoints live under `/api` (no version segment, unlike the
//! `Servarr` family's `/api/v3`). Authentication is via the `X-API-KEY`
//! header; because `HTTP` header names are case-insensitive, checking
//! `x-api-key` matches the `X-API-KEY` value sent by [`BazarrClient`].
//!
//! [`BazarrClient`]: mcparr_client::BazarrClient

use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};

use crate::state::SharedState;

/// Build the `Bazarr` sub-router.
pub fn router() -> Router<SharedState> {
    Router::new()
        // Episodes
        .route("/api/episodes", axum::routing::get(episodes_list))
        .route("/api/episodes/wanted", axum::routing::get(episodes_wanted))
        .route(
            "/api/episodes/history",
            axum::routing::get(episodes_history),
        )
        .route(
            "/api/episodes/subtitles",
            axum::routing::patch(download_episode_subtitle).delete(delete_episode_subtitle),
        )
        // Movies
        .route(
            "/api/movies",
            axum::routing::get(movies_list).patch(movie_action),
        )
        .route("/api/movies/wanted", axum::routing::get(movies_wanted))
        .route("/api/movies/history", axum::routing::get(movies_history))
        .route(
            "/api/movies/subtitles",
            axum::routing::patch(download_movie_subtitle).delete(delete_movie_subtitle),
        )
        // Series
        .route(
            "/api/series",
            axum::routing::get(series_list).patch(series_action),
        )
        // System
        .route("/api/system/status", axum::routing::get(system_status))
        .route("/api/system/languages", axum::routing::get(languages))
        .route(
            "/api/system/languages/profiles",
            axum::routing::get(language_profiles),
        )
        .route("/api/system/health", axum::routing::get(system_health))
        .route("/api/system/jobs", axum::routing::get(system_jobs))
        .route("/api/system/releases", axum::routing::get(system_releases))
        .route("/api/system/searches", axum::routing::get(searches))
        // Misc
        .route("/api/badges", axum::routing::get(badges))
        .route(
            "/api/providers",
            axum::routing::get(providers).post(reset_providers),
        )
        .route("/api/history/stats", axum::routing::get(history_stats))
}

/// Check auth, returning `401` if the `API` key is wrong.
fn check_auth(state: &SharedState, headers: &axum::http::HeaderMap) -> Result<(), StatusCode> {
    if is_authorized(state, headers) {
        Ok(())
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

/// Return a `JSON` value if authenticated, `401` otherwise.
fn guard(state: &SharedState, headers: &axum::http::HeaderMap, value: Value) -> Response {
    match check_auth(state, headers) {
        Ok(()) => Json(value).into_response(),
        Err(status) => (status, "Unauthorized").into_response(),
    }
}

// ---- Episodes ----

async fn episodes_list(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(
        &state,
        &headers,
        json!([{"id": 1, "seriesId": 42, "episodeNumber": 1}]),
    )
}

async fn episodes_wanted(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(&state, &headers, json!({"data": [], "total": 0}))
}

async fn episodes_history(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(&state, &headers, json!({"data": [], "total": 0}))
}

async fn download_episode_subtitle(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(
        &state,
        &headers,
        json!({"message": "success", "type": "success"}),
    )
}

async fn delete_episode_subtitle(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(&state, &headers, json!({"message": "deleted"}))
}

// ---- Movies ----

async fn movies_list(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    guard(
        &state,
        &headers,
        json!([{"id": 1, "radarrId": 1, "title": "Test Movie"}]),
    )
}

async fn movies_wanted(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(&state, &headers, json!({"data": [], "total": 0}))
}

async fn movies_history(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(&state, &headers, json!({"data": [], "total": 0}))
}

async fn download_movie_subtitle(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(
        &state,
        &headers,
        json!({"message": "success", "type": "success"}),
    )
}

async fn delete_movie_subtitle(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(&state, &headers, json!({"message": "deleted"}))
}

async fn movie_action(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(&state, &headers, json!({"action": "ok"}))
}

// ---- Series ----

async fn series_list(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    guard(&state, &headers, json!([{"id": 1, "title": "Test Show"}]))
}

async fn series_action(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(&state, &headers, json!({"action": "ok"}))
}

// ---- System ----

async fn system_status(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(&state, &headers, json!({"version": "1.4.0"}))
}

async fn languages(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    guard(
        &state,
        &headers,
        json!([{"code2": "en", "name": "English"}]),
    )
}

async fn language_profiles(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(
        &state,
        &headers,
        json!([{"profileId": 1, "name": "English"}]),
    )
}

async fn system_health(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(&state, &headers, json!([]))
}

async fn system_jobs(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    guard(&state, &headers, json!([{"jobId": 1}]))
}

async fn system_releases(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(&state, &headers, json!([{"current": "1.4.0"}]))
}

async fn searches(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    guard(&state, &headers, json!([{"title": "Test"}]))
}

// ---- Misc ----

async fn badges(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    guard(&state, &headers, json!({"episodes": 0, "movies": 0}))
}

async fn providers(State(state): State<SharedState>, headers: axum::http::HeaderMap) -> Response {
    guard(&state, &headers, json!([{"name": "opensubtitles"}]))
}

async fn history_stats(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(
        &state,
        &headers,
        json!([{"action": "download", "count": 1}]),
    )
}

async fn reset_providers(
    State(state): State<SharedState>,
    headers: axum::http::HeaderMap,
) -> Response {
    guard(
        &state,
        &headers,
        json!({"action": "reset", "response": "ok"}),
    )
}

/// Check whether the request's `API` key header matches the configured key.
fn is_authorized(state: &SharedState, headers: &axum::http::HeaderMap) -> bool {
    headers
        .get("x-api-key")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|key| key == state.api_key())
}
