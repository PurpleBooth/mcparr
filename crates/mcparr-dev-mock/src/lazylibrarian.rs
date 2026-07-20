//! `LazyLibrarian` `API` route handlers.
//!
//! `LazyLibrarian` authenticates via the `apikey` query parameter and dispatches
//! commands through `GET /api?apikey=<key>&cmd=<COMMAND>`. Most commands return
//! `JSON`; mutating commands reply with the literal text `"OK"`.
//!
//! The handlers emit realistic non-empty payloads so value-asserting integration
//! tests can distinguish a real round-trip from a mutant that returns
//! `Ok(Default::default())` / `Ok(String::new())`.

use axum::Router;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde::Deserialize;
use serde_json::json;

use crate::state::SharedState;

/// Query parameters accepted by the `LazyLibrarian` `/api` endpoint.
#[derive(Debug, Deserialize)]
pub struct CommandQuery {
    /// `API` key presented by the caller.
    apikey: Option<String>,
    /// Command name, e.g. `getIndex`, `addAuthor`.
    cmd: Option<String>,
}

/// Build the `LazyLibrarian` sub-router.
///
/// `LazyLibrarian` and `SABnzbd` both serve `GET /api`, so the
/// `LazyLibrarian` handler is mounted under `/lazylibrarian/api`. Integration
/// tests point the client at `<base_url>/lazylibrarian` so that requests land
/// on this handler.
pub fn router() -> Router<SharedState> {
    Router::new().route("/lazylibrarian/api", get(api))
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
        Some("getIndex") => json!([{ "AuthorName": "Test Author", "AuthorID": "1" }])
            .to_string()
            .into_response(),
        Some("getVersion") => json!({ "version": "1.0.0" }).to_string().into_response(),
        Some("getAllBooks") => json!([{ "BookName": "Test Book", "BookID": "1" }])
            .to_string()
            .into_response(),
        Some("getWanted") => json!([{ "BookName": "Wanted Book", "BookID": "2" }])
            .to_string()
            .into_response(),
        Some("getHistory") => json!([{ "Title": "Done", "Status": "Done" }])
            .to_string()
            .into_response(),
        Some("getMagazines") => json!([{ "Title": "Test Mag" }]).to_string().into_response(),
        Some("getSnatched") => json!([{ "Title": "Snatched Book" }])
            .to_string()
            .into_response(),
        Some("showStats") => json!({ "total_books": 10 }).to_string().into_response(),
        Some("searchItem") => json!([{ "Title": "Search Result" }])
            .to_string()
            .into_response(),
        // Mutating commands reply with the literal text "OK".
        Some(_) => "OK".to_string().into_response(),
        None => (StatusCode::BAD_REQUEST, "missing cmd").into_response(),
    }
}
