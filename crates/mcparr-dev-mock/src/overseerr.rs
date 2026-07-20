//! `Overseerr` / `Seerr` `API` route handlers.
//!
//! All three services (`Overseerr`, `Jellyseerr`, `Seerr`) expose the same
//! `/api/v1` `REST` surface and authenticate with a single `X-Api-Key` header.
//!
//! The handlers emit realistic non-empty `JSON` payloads so value-asserting
//! tests can distinguish a real round-trip from a mutant that returns
//! `Ok(Default::default())`.

use axum::Json;
use axum::Router;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::state::SharedState;

/// The expected `HTTP` header carrying the `Overseerr` `API` key.
pub const API_KEY_HEADER: &str = "x-api-key";

/// Query parameters accepted by the search endpoint.
#[derive(Debug, Deserialize)]
struct SearchQuery {
    #[serde(skip)]
    _query: Option<String>,
}

/// Build the `Overseerr` sub-router.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/api/v1/status", get(status))
        .route("/api/v1/request", get(requests).post(submit_request))
        .route("/api/v1/request/count", get(request_count))
        .route("/api/v1/request/{id}", delete(delete_request))
        .route("/api/v1/request/{id}/retry", post(retry_request))
        .route("/api/v1/search", get(search))
        .route("/api/v1/discover/movies", get(discover_movies))
        .route("/api/v1/discover/tv", get(discover_tv))
        .route("/api/v1/discover/trending", get(discover_trending))
        .route("/api/v1/movie/{id}", get(get_movie))
        .route("/api/v1/tv/{id}", get(get_tv))
        .route("/api/v1/person/{id}", get(get_person))
        .route("/api/v1/media", get(media))
        .route("/api/v1/user", get(users))
        .route("/api/v1/settings/main", get(main_settings))
        .route("/api/v1/settings/main/regenerate", post(regenerate_api_key))
}

/// Check the `X-Api-Key` header against the configured key.
fn check_auth(state: &SharedState, headers: &HeaderMap) -> Result<(), StatusCode> {
    let valid = headers
        .get(API_KEY_HEADER)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|key| key == state.api_key());
    if valid {
        Ok(())
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

/// Return the standard `401` response.
fn unauthorized() -> Response {
    (StatusCode::UNAUTHORIZED, "Unauthorized").into_response()
}

/// `GET /api/v1/status` — server status.
async fn status(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "version": "1.0.0", "appVersion": "v1.33" })).into_response()
}

/// `GET /api/v1/request` — media requests.
async fn requests(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "results": [{ "id": 1, "type": "movie" }] })).into_response()
}

/// `GET /api/v1/request/count` — request counts.
async fn request_count(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "total": 5, "pending": 2 })).into_response()
}

/// `GET /api/v1/search` — search media.
async fn search(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Query(_q): Query<SearchQuery>,
) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "results": [{ "id": 1, "title": "Result" }] })).into_response()
}

/// `GET /api/v1/discover/movies` — discover movies.
async fn discover_movies(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "results": [{ "id": 1, "title": "Movie" }] })).into_response()
}

/// `GET /api/v1/discover/tv` — discover TV.
async fn discover_tv(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "results": [{ "id": 1, "name": "Show" }] })).into_response()
}

/// `GET /api/v1/discover/trending` — discover trending.
async fn discover_trending(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "results": [{ "id": 1, "title": "Trending" }] })).into_response()
}

/// `GET /api/v1/movie/{id}` — movie details.
async fn get_movie(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(_id): Path<i64>,
) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "id": 1, "title": "Test Movie" })).into_response()
}

/// `GET /api/v1/tv/{id}` — TV details.
async fn get_tv(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(_id): Path<i64>,
) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "id": 1, "name": "Test Show" })).into_response()
}

/// `GET /api/v1/person/{id}` — person details.
async fn get_person(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(_id): Path<i64>,
) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "id": 1, "name": "Test Person" })).into_response()
}

/// `GET /api/v1/media` — media list.
async fn media(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "results": [{ "id": 1, "mediaType": "movie" }] })).into_response()
}

/// `GET /api/v1/user` — users list.
async fn users(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "results": [{ "id": 1, "username": "user" }] })).into_response()
}

/// `POST /api/v1/request` — submit a request.
async fn submit_request(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Json(_body): Json<Value>,
) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "id": 1, "status": "pending" })).into_response()
}

/// `DELETE /api/v1/request/{id}` — delete a request.
async fn delete_request(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(_id): Path<i64>,
) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    StatusCode::NO_CONTENT.into_response()
}

/// `POST /api/v1/request/{id}/retry` — retry a request.
///
/// `axum` matches `/api/v1/request/{id}` for both `DELETE` and `POST`, so the
/// retry path is collapsed onto the same route and dispatched via method.
async fn retry_request(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(_id): Path<i64>,
) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "id": 1, "status": "retrying" })).into_response()
}

/// `GET /api/v1/settings/main` — main settings.
async fn main_settings(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "applicationUrl": "https://example.com" })).into_response()
}

/// `POST /api/v1/settings/main/regenerate` — regenerate API key.
async fn regenerate_api_key(State(state): State<SharedState>, headers: HeaderMap) -> Response {
    if check_auth(&state, &headers).is_err() {
        return unauthorized();
    }
    Json(json!({ "apiKey": "new-key-value" })).into_response()
}
