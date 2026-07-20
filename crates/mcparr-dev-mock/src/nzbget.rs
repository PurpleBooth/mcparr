//! `NZBGet` `JSON-RPC` route handlers.
//!
//! `NZBGet` authenticates via `HTTP` basic auth and accepts `JSON-RPC` 1.0
//! `POST` requests at `/jsonrpc`. The handler inspects the `method` field of
//! the request envelope and returns a `JSON-RPC` response whose `result` is a
//! non-empty value matching the method's contract, so value-asserting tests can
//! distinguish a real round-trip from a mutant that returns `Ok(Default::default())`.

use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use base64::Engine;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::state::SharedState;

/// `JSON-RPC` 1.0 request envelope sent by the client.
#[derive(Debug, Deserialize)]
struct RpcRequest {
    method: String,
    params: Vec<Value>,
    #[allow(dead_code)]
    id: i64,
}

/// Build the `NZBGet` sub-router.
pub fn router() -> Router<SharedState> {
    Router::new().route("/jsonrpc", post(jsonrpc))
}

/// Decode the `HTTP` basic-auth header and check the password against the
/// configured `API` key (the mock treats the configured key as the password).
fn is_authorized(state: &SharedState, headers: &HeaderMap) -> bool {
    let Some(auth) = headers.get(axum::http::header::AUTHORIZATION) else {
        return false;
    };
    let Ok(value) = auth.to_str() else {
        return false;
    };
    let Some(encoded) = value.strip_prefix("Basic ") else {
        return false;
    };
    let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(encoded.as_bytes()) else {
        return false;
    };
    let Ok(creds) = String::from_utf8(decoded) else {
        return false;
    };
    // `creds` is `username:password`; the mock validates only the password.
    creds
        .rsplit(':')
        .next()
        .is_some_and(|password| password == state.api_key())
}

/// `POST /jsonrpc` — dispatch on the `JSON-RPC` `method` field.
///
/// `params` is the `JSON-RPC` 1.0 positional-params array. For `append` the
/// second element is the base64-encoded `NZB` body; when it decodes to an
/// empty file the mock returns `0` so the client's `nzb_id > 0` success
/// branch and `<= 0` error branch can both be exercised.
async fn jsonrpc(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Json(req): Json<RpcRequest>,
) -> Response {
    if !is_authorized(&state, &headers) {
        return (axum::http::StatusCode::UNAUTHORIZED, "Unauthorized").into_response();
    }
    let result: Value = match req.method.as_str() {
        "status" => json!({ "RemainingSizeLo": 1000, "DownloadRate": 500 }),
        "listgroups" => json!([{ "NZBID": 1, "NZBName": "test.nzb" }]),
        "history" => json!([{ "NZBID": 1, "Name": "completed.nzb", "Status": "SUCCESS" }]),
        "loadlog" => json!([{ "ID": 1, "Kind": "INFO", "Text": "line" }]),
        "config" => json!([{ "Name": "MainDir", "Value": "/downloads" }]),
        "append" => append_result(&req.params),
        "editqueue" => json!(true),
        "pausedownload" => json!("paused"),
        "resumedownload" => json!("resumed"),
        "scan" => json!("ok"),
        _ => json!(null),
    };
    Json(json!({ "result": result, "error": null, "id": 1 })).into_response()
}

/// Return the `NZBID` for an `append` call.
///
/// The mock mirrors `NZBGet`'s contract: a positive `NZBID` on success and
/// `0` (or a negative code) when the `NZB` could not be added. Decoding the
/// base64 payload and returning `0` for an empty body lets integration tests
/// exercise the client's `nzb_id > 0` success branch and its `<= 0` error
/// branch without a live server.
fn append_result(params: &[Value]) -> Value {
    let empty = params
        .get(1)
        .and_then(Value::as_str)
        .and_then(|encoded| {
            base64::engine::general_purpose::STANDARD
                .decode(encoded)
                .ok()
        })
        .is_some_and(|decoded| decoded.is_empty());
    if empty { json!(0) } else { json!(42) }
}
