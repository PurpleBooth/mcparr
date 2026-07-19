//! `SABnzbd` `API` route handlers.
//!
//! `SABnzbd` authenticates via the `apikey` query parameter rather than an
//! `HTTP` header. The mock serves both `/api` and `/sabnzbd/api` prefixes.
//!
//! A single `GET /api` handler dispatches on the `mode` query parameter:
//!
//! - `mode=queue` (no `name`) — returns the queue fixture.
//! - `mode=queue` with `name=pause` (no `value`) — pauses the entire queue.
//! - `mode=queue` with `name=resume` — resumes the queue.
//! - `mode=queue` with `name=pause&value=<id>` — pauses a single job.
//! - `mode=queue` with `name=delete&value=<id>` — deletes a job.
//! - `mode=queue` with `name=change_complete_action&value=<action>` — sets
//!   post-complete action.
//! - `mode=queue` with `name=purge` — purges the entire queue.
//! - `mode=addurl` with `name=<url>` — adds an `NZB` by `URL`.
//! - `mode=history` — returns download history.
//! - `mode=server_stats` — returns server statistics.
//! - `mode=fullstatus` — returns the full status object.
//! - `mode=version` — returns the `SABnzbd` version.
//! - `mode=get_config` — returns the configuration.
//! - `mode=retry&value=<id>` — retries a failed job.
//! - `mode=config&name=speedlimit&value=<limit>` — sets the speed limit.
//! - `mode=restart_repair` — restarts and repairs.
//! - `mode=shutdown&name=restart` — restarts `SABnzbd`.

use axum::Json;
use axum::Router;
use axum::extract::{Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde::Deserialize;

use crate::fixtures::sabnzbd;
use crate::state::SharedState;

/// Query parameters accepted by the `SABnzbd` `/api` endpoint.
#[derive(Debug, Deserialize)]
pub struct QueueQuery {
    /// `SABnzbd` mode; expected to be `queue`, `addurl`, `history`, etc.
    mode: String,
    /// Output format; expected to be `json`.
    output: String,
    /// `API` key presented by the caller.
    apikey: Option<String>,
    /// Optional action name for `mode=queue` (`pause`, `resume`, `delete`,
    /// `purge`, `change_complete_action`) or the `NZB` `URL` for `mode=addurl`.
    name: Option<String>,
    /// Optional value parameter for actions that take an argument (e.g.
    /// `nzo_id`, speed limit, action name).
    value: Option<String>,
}

/// Build the `SABnzbd` sub-router covering both path prefixes.
pub fn router() -> Router<SharedState> {
    Router::new()
        .route("/api", get(api))
        .route("/sabnzbd/api", get(api))
}

/// `GET /api` (or `/sabnzbd/api`) — dispatches on the `mode` query parameter.
///
/// When `apikey` matches the configured key, the appropriate fixture is
/// returned as `JSON`. When it does not match, the server replies with
/// `{ "error": "API Key Incorrect" }`.
async fn api(State(state): State<SharedState>, Query(query): Query<QueueQuery>) -> Response {
    let key_valid = query
        .apikey
        .as_deref()
        .is_some_and(|key| key == state.api_key());
    if !key_valid {
        return Json(sabnzbd::ErrorResponse {
            error: sabnzbd::API_KEY_INCORRECT.to_string(),
        })
        .into_response();
    }

    match (
        query.mode.as_str(),
        query.name.as_deref(),
        query.value.as_deref(),
    ) {
        ("queue", None, None) if query.output == "json" => {
            Json(sabnzbd::queue_fixture()).into_response()
        }
        ("queue", Some("pause"), None) if query.output == "json" => {
            Json(sabnzbd::pause_fixture()).into_response()
        }
        ("queue", Some("resume"), None) if query.output == "json" => {
            Json(sabnzbd::resume_fixture()).into_response()
        }
        ("queue", Some("pause"), Some(_)) if query.output == "json" => {
            Json(sabnzbd::toggle_pause_fixture()).into_response()
        }
        ("queue", Some("delete"), Some(_)) if query.output == "json" => {
            Json(sabnzbd::delete_job_fixture()).into_response()
        }
        ("queue", Some("change_complete_action"), Some(_)) if query.output == "json" => {
            Json(sabnzbd::change_complete_action_fixture()).into_response()
        }
        ("queue", Some("purge"), None) if query.output == "json" => {
            Json(sabnzbd::purge_queue_fixture()).into_response()
        }
        ("addurl", Some(_), _) if query.output == "json" => {
            Json(sabnzbd::add_url_fixture()).into_response()
        }
        ("history", _, _) if query.output == "json" => {
            Json(sabnzbd::history_fixture()).into_response()
        }
        ("server_stats", _, _) if query.output == "json" => {
            Json(sabnzbd::server_stats_fixture()).into_response()
        }
        ("fullstatus", _, _) if query.output == "json" => {
            Json(sabnzbd::full_status_fixture()).into_response()
        }
        ("version", _, _) if query.output == "json" => {
            Json(sabnzbd::version_fixture()).into_response()
        }
        ("get_config", _, _) if query.output == "json" => {
            Json(sabnzbd::config_fixture()).into_response()
        }
        ("retry", _, Some(_)) if query.output == "json" => {
            Json(sabnzbd::retry_job_fixture()).into_response()
        }
        ("config", Some("speedlimit"), Some(_)) if query.output == "json" => {
            Json(sabnzbd::speed_limit_fixture()).into_response()
        }
        ("restart_repair", _, _) if query.output == "json" => {
            Json(sabnzbd::restart_repair_fixture()).into_response()
        }
        ("shutdown", Some("restart"), _) if query.output == "json" => {
            Json(sabnzbd::shutdown_restart_fixture()).into_response()
        }
        _ => Json(sabnzbd::ErrorResponse {
            error: sabnzbd::API_KEY_INCORRECT.to_string(),
        })
        .into_response(),
    }
}
