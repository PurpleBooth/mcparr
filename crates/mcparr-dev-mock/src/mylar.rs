//! `Mylar3` `API` route handlers.
//!
//! `Mylar3` authenticates via the `apikey` query parameter and dispatches
//! commands through `GET /api?apikey=<key>&cmd=<COMMAND>`. Read commands return
//! `JSON`; several mutating commands reply with the literal text `"OK"`.
//!
//! Mounted under `/mylar/api` (rather than `/api`) to avoid colliding with the
//! existing `SABnzbd` `/api` handler. Integration tests point the client at
//! `<base_url>/mylar`.

use axum::Router;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde::Deserialize;
use serde_json::json;

use crate::state::SharedState;

/// Query parameters accepted by the `Mylar3` `/api` endpoint.
#[derive(Debug, Deserialize)]
pub struct CommandQuery {
    /// `API` key presented by the caller.
    apikey: Option<String>,
    /// Command name, e.g. `getIndex`, `addComic`.
    cmd: Option<String>,
}

/// Build the `Mylar3` sub-router.
pub fn router() -> Router<SharedState> {
    Router::new().route("/mylar/api", get(api))
}

/// Check that the `apikey` query parameter matches the configured key.
fn check_auth(state: &SharedState, query: &CommandQuery) -> Result<(), StatusCode> {
    let valid = query
        .apikey
        .as_deref()
        .is_some_and(|key| key == state.api_key());
    if valid {
        Ok(())
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

/// `GET /api` — dispatch on the `cmd` query parameter.
async fn api(State(state): State<SharedState>, Query(query): Query<CommandQuery>) -> Response {
    if check_auth(&state, &query).is_err() {
        return (StatusCode::UNAUTHORIZED, "Unauthorized").into_response();
    }
    match query.cmd.as_deref() {
        Some("getIndex") => json!([{ "ComicName": "Test Comic", "ComicID": "1" }])
            .to_string()
            .into_response(),
        Some("getComic") => json!({ "ComicName": "Test Comic", "ComicID": "1" })
            .to_string()
            .into_response(),
        Some("getIssues") => json!([{ "Issue_Number": "1", "IssueID": "10" }])
            .to_string()
            .into_response(),
        Some("getWanted") => json!([{ "ComicName": "Wanted Comic" }])
            .to_string()
            .into_response(),
        Some("getHistory") => json!([{ "ComicName": "Done", "Status": "Downloaded" }])
            .to_string()
            .into_response(),
        Some("getLogs") => json!([{ "message": "log line", "level": "INFO" }])
            .to_string()
            .into_response(),
        Some("searchit") => json!([{ "ComicName": "Search Result", "ComicID": "99" }])
            .to_string()
            .into_response(),
        // Mutating commands reply with the literal text "OK".
        Some(_) => "OK".to_string().into_response(),
        None => (StatusCode::BAD_REQUEST, "missing cmd").into_response(),
    }
}
