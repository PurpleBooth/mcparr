//! Response-content tests for the in-process mock server.
//!
//! These tests hit the running [`MockServer`] with real `HTTP` requests and
//! assert on the *content* of each response — not just the status code — so
//! that mutants replacing handler/fixture bodies with `Default::default()` or
//! flipping auth/dispatch guards are caught.

use std::sync::Arc;

use mcparr_dev_mock::{MockServer, OAuthState};
use reqwest::StatusCode;
use serde_json::Value;

/// The single `API` key accepted by the mock across all families.
const API_KEY: &str = "test-api-key";

/// Start a mock server and return it together with an async `reqwest` client.
async fn server_and_client() -> (MockServer, reqwest::Client) {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    (server, reqwest::Client::new())
}

/// `GET` a `URL` with the `Servarr`-family `X-Api-Key` header and parse the
/// body as `JSON`.
async fn get_json_with_key(client: &reqwest::Client, url: &str) -> Value {
    let response = client
        .get(url)
        .header("x-api-key", API_KEY)
        .send()
        .await
        .unwrap_or_else(|err| panic!("GET {url} should succeed: {err}"));
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "GET {url} should return 200 OK, got: {}",
        response.status(),
    );
    response
        .json()
        .await
        .unwrap_or_else(|err| panic!("GET {url} should return a JSON body: {err}"))
}

/// `GET` a `URL` with the `qBittorrent` `SID` cookie and parse as `JSON`.
async fn get_json_with_sid(client: &reqwest::Client, url: &str) -> Value {
    let response = client
        .get(url)
        .header("cookie", format!("SID={API_KEY}"))
        .send()
        .await
        .unwrap_or_else(|err| panic!("GET {url} should succeed: {err}"));
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "GET {url} should return 200 OK, got: {}",
        response.status(),
    );
    response
        .json()
        .await
        .unwrap_or_else(|err| panic!("GET {url} should return a JSON body: {err}"))
}

/// Assert that `value` is neither null, an empty array, nor an empty object.
fn assert_non_empty(value: &Value, context: &str) {
    let empty = match value {
        Value::Null => true,
        Value::Array(items) => items.is_empty(),
        Value::Object(map) => map.is_empty(),
        _ => false,
    };
    assert!(!empty, "expected {context} to be non-empty, got: {value}");
}

/// Assert that `value` carries the given string field.
fn assert_string_field(value: &Value, field: &str, context: &str) {
    assert!(
        value.get(field).and_then(Value::as_str).is_some(),
        "expected {context} to contain string field `{field}`, got: {value}",
    );
}

/// Assert that `value` is an array with a `title` string in its first element.
fn assert_titled_array(value: &Value, context: &str) {
    let first = value
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| panic!("expected {context} to be a non-empty array, got: {value}"));
    assert_string_field(first, "title", context);
}

/// Assert that `value` is an object whose `results` field is a non-empty
/// array.
fn assert_results_envelope(value: &Value, context: &str) {
    let results = value
        .get("results")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("expected {context} to contain a `results` array, got: {value}"));
    assert!(
        !results.is_empty(),
        "expected {context} `results` to be non-empty, got: {value}",
    );
}

/// Build an [`OAuthState`] with the canonical test credentials.
fn test_oauth_state() -> Arc<OAuthState> {
    Arc::new(OAuthState {
        client_id: "test-client".to_string(),
        client_secret: "test-secret".to_string(),
        access_token: "test-access-token".to_string(),
        expires_in: 3600,
        malformed: false,
        server_error: false,
    })
}

// ---------------------------------------------------------------------------
// Servarr family
// ---------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn servarr_series_returns_non_empty_fixture_array() {
    let (server, client) = server_and_client().await;
    let body = get_json_with_key(&client, &format!("{}/api/v3/series", server.base_url())).await;
    let series = body
        .as_array()
        .unwrap_or_else(|| panic!("expected series response to be an array, got: {body}"));
    assert!(
        !series.is_empty(),
        "expected series fixture array to be non-empty, got: {body}",
    );
    let first = &series[0];
    assert_string_field(first, "title", "first series");
    assert!(
        first.get("id").is_some(),
        "expected first series to carry an `id` field, got: {first}",
    );
    let seasons = first
        .get("seasons")
        .and_then(Value::as_array)
        .unwrap_or_else(|| {
            panic!("expected first series to carry a `seasons` array, got: {first}")
        });
    assert!(
        !seasons.is_empty(),
        "expected first series seasons to be non-empty, got: {first}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn servarr_get_series_by_id_returns_single_series() {
    let (server, client) = server_and_client().await;
    let body = get_json_with_key(&client, &format!("{}/api/v3/series/1", server.base_url())).await;
    assert_string_field(&body, "title", "series detail");
    assert!(
        body.get("tvdbId").is_some(),
        "expected series detail to carry `tvdbId`, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn servarr_system_status_returns_version_and_app_name() {
    let (server, client) = server_and_client().await;
    let body = get_json_with_key(
        &client,
        &format!("{}/api/v3/system/status", server.base_url()),
    )
    .await;
    assert_string_field(&body, "version", "system status");
    assert_string_field(&body, "appName", "system status");
}

#[tokio::test(flavor = "multi_thread")]
async fn servarr_post_series_returns_created_series_with_submitted_title() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v3/series", server.base_url());
    let response = client
        .post(&url)
        .header("x-api-key", API_KEY)
        .json(&serde_json::json!({"title": "Created Show", "tvdbId": 999}))
        .send()
        .await
        .expect("POST /api/v3/series should succeed");
    assert_eq!(
        response.status(),
        StatusCode::CREATED,
        "POST /api/v3/series should return 201 Created, got: {}",
        response.status(),
    );
    let body: Value = response
        .json()
        .await
        .expect("POST /api/v3/series should return a JSON body");
    assert_eq!(
        body.get("title").and_then(Value::as_str),
        Some("Created Show"),
        "expected created series to echo the submitted title, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn servarr_put_series_echoes_the_request_body() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v3/series/1", server.base_url());
    let payload = serde_json::json!({"id": 1, "title": "Updated Show", "monitored": false});
    let response = client
        .put(&url)
        .header("x-api-key", API_KEY)
        .json(&payload)
        .send()
        .await
        .expect("PUT /api/v3/series/1 should succeed");
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "PUT /api/v3/series/1 should return 200 OK, got: {}",
        response.status(),
    );
    let body: Value = response
        .json()
        .await
        .expect("PUT /api/v3/series/1 should return a JSON body");
    assert_eq!(
        body, payload,
        "expected PUT to echo the request body, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn servarr_post_command_returns_command_status() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v3/command", server.base_url());
    let response = client
        .post(&url)
        .header("x-api-key", API_KEY)
        .json(&serde_json::json!({"name": "RefreshSeries", "seriesId": 1}))
        .send()
        .await
        .expect("POST /api/v3/command should succeed");
    let body: Value = response
        .json()
        .await
        .expect("POST /api/v3/command should return a JSON body");
    assert_string_field(&body, "name", "command response");
    assert!(
        body.get("id").is_some(),
        "expected command response to carry an `id`, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn servarr_list_endpoints_return_json_arrays() {
    let (server, client) = server_and_client().await;
    for path in [
        "system/backup",
        "command",
        "episode",
        "episodeFile",
        "calendar",
        "qualityProfile",
        "tag",
        "notification",
        "health",
        "diskspace",
        "metadata",
        "importlist",
        "manualImport",
        "rootFolder",
    ] {
        let url = format!("{}/api/v3/{path}", server.base_url());
        let body = get_json_with_key(&client, &url).await;
        assert!(
            body.is_array(),
            "expected GET /api/v3/{path} to return a JSON array, got: {body}",
        );
    }
    let url = format!("{}/api/v3/search?term=anything", server.base_url());
    let body = get_json_with_key(&client, &url).await;
    assert!(
        body.is_array(),
        "expected GET /api/v3/search to return a JSON array, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn servarr_paginated_endpoints_return_records_envelope() {
    let (server, client) = server_and_client().await;
    for path in ["history", "wanted/missing", "queue", "log", "blocklist"] {
        let url = format!("{}/api/v3/{path}", server.base_url());
        let body = get_json_with_key(&client, &url).await;
        assert!(
            body.get("records").is_some(),
            "expected GET /api/v3/{path} to return a `records` envelope, got: {body}",
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn servarr_delete_series_returns_no_content() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v3/series/1", server.base_url());
    let response = client
        .delete(&url)
        .header("x-api-key", API_KEY)
        .send()
        .await
        .expect("DELETE /api/v3/series/1 should succeed");
    assert_eq!(
        response.status(),
        StatusCode::NO_CONTENT,
        "DELETE /api/v3/series/1 should return 204 No Content, got: {}",
        response.status(),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn servarr_rejects_missing_api_key_with_unauthorized() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v3/series", server.base_url());
    let response = client
        .get(&url)
        .send()
        .await
        .expect("GET /api/v3/series without key should still receive a response");
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "expected 401 without an API key, got: {}",
        response.status(),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn servarr_rejects_wrong_api_key_with_unauthorized() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v3/series", server.base_url());
    let response = client
        .get(&url)
        .header("x-api-key", "definitely-wrong")
        .send()
        .await
        .expect("GET /api/v3/series with wrong key should still receive a response");
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "expected 401 with a wrong API key, got: {}",
        response.status(),
    );
}

// ---------------------------------------------------------------------------
// qBittorrent family
// ---------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn qbittorrent_login_accepts_valid_credentials_and_sets_sid_cookie() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v2/auth/login", server.base_url());
    let response = client
        .post(&url)
        .header("content-type", "application/x-www-form-urlencoded")
        .body(format!("username=admin&password={API_KEY}"))
        .send()
        .await
        .expect("POST /api/v2/auth/login should succeed");
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "login with valid credentials should return 200 OK, got: {}",
        response.status(),
    );
    let cookie = response
        .headers()
        .get("set-cookie")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_else(|| panic!("expected a Set-Cookie header on successful login"));
    assert!(
        cookie.contains(&format!("SID={API_KEY}")),
        "expected Set-Cookie to carry SID={API_KEY}, got: {cookie}",
    );
    let body = response
        .text()
        .await
        .expect("login body should be readable");
    assert_eq!(body, "Ok.", "expected login body to be `Ok.`, got: {body}");
}

#[tokio::test(flavor = "multi_thread")]
async fn qbittorrent_login_rejects_wrong_password() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v2/auth/login", server.base_url());
    let response = client
        .post(&url)
        .header("content-type", "application/x-www-form-urlencoded")
        .body("username=admin&password=wrong")
        .send()
        .await
        .expect("POST /api/v2/auth/login should succeed");
    assert_eq!(
        response.status(),
        StatusCode::FORBIDDEN,
        "login with a wrong password should return 403, got: {}",
        response.status(),
    );
    let body = response
        .text()
        .await
        .expect("login body should be readable");
    assert_eq!(
        body, "Fails.",
        "expected failed login body to be `Fails.`, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn qbittorrent_login_rejects_wrong_username() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v2/auth/login", server.base_url());
    let response = client
        .post(&url)
        .header("content-type", "application/x-www-form-urlencoded")
        .body(format!("username=root&password={API_KEY}"))
        .send()
        .await
        .expect("POST /api/v2/auth/login should succeed");
    assert_eq!(
        response.status(),
        StatusCode::FORBIDDEN,
        "login with a wrong username should return 403, got: {}",
        response.status(),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn qbittorrent_torrents_info_returns_non_empty_torrent_array() {
    let (server, client) = server_and_client().await;
    let body = get_json_with_sid(
        &client,
        &format!("{}/api/v2/torrents/info", server.base_url()),
    )
    .await;
    let torrents = body
        .as_array()
        .unwrap_or_else(|| panic!("expected torrents info to be an array, got: {body}"));
    assert!(
        !torrents.is_empty(),
        "expected torrent fixtures to be non-empty, got: {body}",
    );
    let first = &torrents[0];
    for field in ["hash", "name", "state", "category"] {
        assert_string_field(first, field, "first torrent");
    }
    assert!(
        first.get("progress").is_some(),
        "expected first torrent to carry `progress`, got: {first}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn qbittorrent_torrents_info_rejects_missing_sid_cookie() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v2/torrents/info", server.base_url());
    let response = client
        .get(&url)
        .send()
        .await
        .expect("GET /api/v2/torrents/info should receive a response");
    assert_eq!(
        response.status(),
        StatusCode::FORBIDDEN,
        "expected 403 without a SID cookie, got: {}",
        response.status(),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn qbittorrent_torrents_info_rejects_wrong_sid_cookie() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v2/torrents/info", server.base_url());
    let response = client
        .get(&url)
        .header("cookie", "SID=wrong-value")
        .send()
        .await
        .expect("GET /api/v2/torrents/info should receive a response");
    assert_eq!(
        response.status(),
        StatusCode::FORBIDDEN,
        "expected 403 with a wrong SID cookie, got: {}",
        response.status(),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn qbittorrent_torrents_add_accepts_valid_sid() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v2/torrents/add", server.base_url());
    let response = client
        .post(&url)
        .header("cookie", format!("SID={API_KEY}"))
        .header("content-type", "application/x-www-form-urlencoded")
        .body("urls=magnet%3A%3Fxt%3Durn%3Abtih%3Aabc")
        .send()
        .await
        .expect("POST /api/v2/torrents/add should succeed");
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "torrents/add with a valid SID should return 200 OK, got: {}",
        response.status(),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn qbittorrent_torrents_add_rejects_missing_sid() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v2/torrents/add", server.base_url());
    let response = client
        .post(&url)
        .header("content-type", "application/x-www-form-urlencoded")
        .body("urls=magnet%3A%3Fxt%3Durn%3Abtih%3Aabc")
        .send()
        .await
        .expect("POST /api/v2/torrents/add should receive a response");
    assert_eq!(
        response.status(),
        StatusCode::FORBIDDEN,
        "torrents/add without a SID should return 403, got: {}",
        response.status(),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn qbittorrent_pause_resume_delete_require_valid_sid() {
    let (server, client) = server_and_client().await;
    for action in ["pause", "resume", "delete"] {
        let url = format!("{}/api/v2/torrents/{action}", server.base_url());
        let forbidden = client
            .post(&url)
            .header("content-type", "application/x-www-form-urlencoded")
            .body("hashes=abc123")
            .send()
            .await
            .unwrap_or_else(|err| panic!("POST /api/v2/torrents/{action} should respond: {err}"));
        assert_eq!(
            forbidden.status(),
            StatusCode::FORBIDDEN,
            "torrents/{action} without a SID should return 403, got: {}",
            forbidden.status(),
        );

        let ok = client
            .post(&url)
            .header("cookie", format!("SID={API_KEY}"))
            .header("content-type", "application/x-www-form-urlencoded")
            .body("hashes=abc123")
            .send()
            .await
            .unwrap_or_else(|err| panic!("POST /api/v2/torrents/{action} should respond: {err}"));
        assert_eq!(
            ok.status(),
            StatusCode::OK,
            "torrents/{action} with a valid SID should return 200 OK, got: {}",
            ok.status(),
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn qbittorrent_passthrough_get_endpoints_return_non_empty_json() {
    let (server, client) = server_and_client().await;
    let base = server.base_url();
    for path in [
        "torrents/properties",
        "torrents/files",
        "torrents/trackers",
        "torrents/peers",
        "torrents/categories",
        "transfer/info",
        "app/preferences",
        "app/version",
        "app/webapiVersion",
        "app/buildInfo",
        "rss/items",
    ] {
        let url = format!("{base}/api/v2/{path}");
        let body = get_json_with_sid(&client, &url).await;
        assert_non_empty(&body, &format!("GET /api/v2/{path}"));
    }
    let url = format!("{base}/api/v2/transfer/speedLimitsMode");
    let body = get_json_with_sid(&client, &url).await;
    assert_eq!(
        body,
        Value::from(0),
        "expected speedLimitsMode to be 0, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn qbittorrent_app_version_returns_version_string() {
    let (server, client) = server_and_client().await;
    let body = get_json_with_sid(
        &client,
        &format!("{}/api/v2/app/version", server.base_url()),
    )
    .await;
    let version = body
        .as_str()
        .unwrap_or_else(|| panic!("expected app/version to be a string, got: {body}"));
    assert!(
        !version.is_empty(),
        "expected app/version to be a non-empty string, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn qbittorrent_post_action_endpoints_return_ok() {
    let (server, client) = server_and_client().await;
    let base = server.base_url();
    for path in [
        "torrents/recheck",
        "torrents/reannounce",
        "torrents/setCategory",
        "torrents/createCategory",
        "torrents/pauseAll",
        "torrents/resumeAll",
        "transfer/toggleSpeedLimitsMode",
    ] {
        let url = format!("{base}/api/v2/{path}");
        let response = client
            .post(&url)
            .header("cookie", format!("SID={API_KEY}"))
            .send()
            .await
            .unwrap_or_else(|err| panic!("POST /api/v2/{path} should respond: {err}"));
        assert_eq!(
            response.status(),
            StatusCode::OK,
            "POST /api/v2/{path} with a valid SID should return 200 OK, got: {}",
            response.status(),
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn qbittorrent_search_start_returns_job_id() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v2/search/start", server.base_url());
    let response = client
        .post(&url)
        .header("cookie", format!("SID={API_KEY}"))
        .send()
        .await
        .expect("POST /api/v2/search/start should succeed");
    let body: Value = response
        .json()
        .await
        .expect("POST /api/v2/search/start should return JSON");
    assert!(
        body.get("id").is_some(),
        "expected search/start to carry a job `id`, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn qbittorrent_passthrough_endpoints_reject_missing_sid() {
    let (server, client) = server_and_client().await;
    let base = server.base_url();
    for path in ["torrents/properties", "app/preferences", "rss/items"] {
        let url = format!("{base}/api/v2/{path}");
        let response = client
            .get(&url)
            .send()
            .await
            .unwrap_or_else(|err| panic!("GET /api/v2/{path} should respond: {err}"));
        assert_eq!(
            response.status(),
            StatusCode::FORBIDDEN,
            "GET /api/v2/{path} without a SID should return 403, got: {}",
            response.status(),
        );
    }
}

// ---------------------------------------------------------------------------
// SABnzbd family
// ---------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn sabnzbd_queue_returns_non_empty_queue_fixture() {
    let (server, client) = server_and_client().await;
    let url = format!(
        "{}/api?mode=queue&output=json&apikey={API_KEY}",
        server.base_url(),
    );
    let response = client
        .get(&url)
        .send()
        .await
        .expect("GET /api?mode=queue should succeed");
    let body: Value = response
        .json()
        .await
        .expect("queue response should be JSON");
    let queue = body
        .get("queue")
        .unwrap_or_else(|| panic!("expected a `queue` object, got: {body}"));
    let slots = queue
        .get("slots")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("expected `queue.slots` to be an array, got: {queue}"));
    assert!(
        !slots.is_empty(),
        "expected queue slots to be non-empty, got: {queue}",
    );
    assert_string_field(&slots[0], "nzo_id", "first queue slot");
    assert_string_field(queue, "status", "queue");
}

#[tokio::test(flavor = "multi_thread")]
async fn sabnzbd_rejects_wrong_api_key_with_error_body() {
    let (server, client) = server_and_client().await;
    let url = format!(
        "{}/api?mode=queue&output=json&apikey=wrong-key",
        server.base_url(),
    );
    let response = client
        .get(&url)
        .send()
        .await
        .expect("GET /api with a wrong key should still respond");
    let body: Value = response
        .json()
        .await
        .expect("error response should be JSON");
    assert_eq!(
        body.get("error").and_then(Value::as_str),
        Some("API Key Incorrect"),
        "expected an `API Key Incorrect` error body, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn sabnzbd_rejects_missing_api_key_with_error_body() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api?mode=queue&output=json", server.base_url());
    let response = client
        .get(&url)
        .send()
        .await
        .expect("GET /api without a key should still respond");
    let body: Value = response
        .json()
        .await
        .expect("error response should be JSON");
    assert!(
        body.get("error").is_some(),
        "expected an `error` field when the apikey is missing, got: {body}",
    );
}

/// Build a `SABnzbd` `API` `URL` with the given query parameters.
fn sabnzbd_url(server: &MockServer, params: &str) -> String {
    format!("{}/api?{params}&apikey={API_KEY}", server.base_url())
}

/// `GET` a `SABnzbd` `URL` and parse the body as `JSON`.
async fn sabnzbd_get_json(client: &reqwest::Client, url: &str) -> Value {
    let response = client
        .get(url)
        .send()
        .await
        .unwrap_or_else(|err| panic!("GET {url} should succeed: {err}"));
    response
        .json()
        .await
        .unwrap_or_else(|err| panic!("GET {url} should return JSON: {err}"))
}

#[tokio::test(flavor = "multi_thread")]
async fn sabnzbd_json_modes_return_expected_fixtures() {
    let (server, client) = server_and_client().await;

    let body = sabnzbd_get_json(&client, &sabnzbd_url(&server, "mode=history&output=json")).await;
    assert!(
        body.get("history")
            .and_then(|history| history.get("slots"))
            .and_then(Value::as_array)
            .is_some_and(|slots| !slots.is_empty()),
        "expected history.slots to be a non-empty array, got: {body}",
    );

    let body = sabnzbd_get_json(
        &client,
        &sabnzbd_url(&server, "mode=server_stats&output=json"),
    )
    .await;
    assert!(
        body.get("total").is_some() && body.get("servers").is_some(),
        "expected server_stats to carry `total` and `servers`, got: {body}",
    );

    let body = sabnzbd_get_json(
        &client,
        &sabnzbd_url(&server, "mode=fullstatus&output=json"),
    )
    .await;
    assert!(
        body.get("status")
            .and_then(|status| status.get("speed"))
            .is_some(),
        "expected fullstatus.status.speed to be present, got: {body}",
    );

    let body = sabnzbd_get_json(&client, &sabnzbd_url(&server, "mode=version&output=json")).await;
    assert_string_field(&body, "version", "version response");

    let body = sabnzbd_get_json(
        &client,
        &sabnzbd_url(&server, "mode=get_config&output=json"),
    )
    .await;
    assert!(
        body.get("config")
            .and_then(|config| config.get("misc"))
            .is_some(),
        "expected get_config to carry `config.misc`, got: {body}",
    );

    let body = sabnzbd_get_json(
        &client,
        &sabnzbd_url(
            &server,
            "mode=addurl&name=https%3A%2F%2Fexample.com%2Ffile.nzb&output=json",
        ),
    )
    .await;
    assert!(
        body.get("nzo_ids")
            .and_then(Value::as_array)
            .is_some_and(|ids| !ids.is_empty()),
        "expected addurl to return non-empty `nzo_ids`, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn sabnzbd_queue_actions_return_status_fixtures() {
    let (server, client) = server_and_client().await;
    for (params, context) in [
        ("mode=queue&name=pause&output=json", "pause queue"),
        ("mode=queue&name=resume&output=json", "resume queue"),
        (
            "mode=queue&name=pause&value=SABnzbd_nzo_abc123&output=json",
            "pause single job",
        ),
        (
            "mode=queue&name=delete&value=SABnzbd_nzo_abc123&output=json",
            "delete job",
        ),
        (
            "mode=queue&name=change_complete_action&value=0&output=json",
            "change complete action",
        ),
        ("mode=queue&name=purge&output=json", "purge queue"),
        (
            "mode=retry&value=SABnzbd_nzo_abc123&output=json",
            "retry job",
        ),
        (
            "mode=config&name=speedlimit&value=50&output=json",
            "speed limit",
        ),
        ("mode=restart_repair&output=json", "restart repair"),
        ("mode=shutdown&name=restart&output=json", "shutdown restart"),
    ] {
        let url = sabnzbd_url(&server, params);
        let body = sabnzbd_get_json(&client, &url).await;
        assert!(
            body.get("error").is_none(),
            "expected {context} to succeed, got an error body: {body}",
        );
        assert!(
            body.get("status").is_some() || body.get("paused").is_some(),
            "expected {context} to carry a `status` or `paused` field, got: {body}",
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn sabnzbd_pause_and_resume_toggle_paused_flag() {
    let (server, client) = server_and_client().await;
    let body = sabnzbd_get_json(
        &client,
        &sabnzbd_url(&server, "mode=queue&name=pause&output=json"),
    )
    .await;
    assert_eq!(
        body.get("paused"),
        Some(&Value::from(true)),
        "expected pause response to have paused=true, got: {body}",
    );
    let body = sabnzbd_get_json(
        &client,
        &sabnzbd_url(&server, "mode=queue&name=resume&output=json"),
    )
    .await;
    assert_eq!(
        body.get("paused"),
        Some(&Value::from(false)),
        "expected resume response to have paused=false, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn sabnzbd_xml_output_falls_through_to_error_response() {
    let (server, client) = server_and_client().await;
    let url = sabnzbd_url(&server, "mode=queue&output=xml");
    let body = sabnzbd_get_json(&client, &url).await;
    assert_eq!(
        body.get("error").and_then(Value::as_str),
        Some("API Key Incorrect"),
        "expected output=xml to fall through to the error response, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn sabnzbd_json_output_does_not_fall_through_to_error_response() {
    let (server, client) = server_and_client().await;
    let url = sabnzbd_url(&server, "mode=queue&output=json");
    let body = sabnzbd_get_json(&client, &url).await;
    assert!(
        body.get("error").is_none(),
        "expected output=json to dispatch to the queue fixture, got: {body}",
    );
    assert!(
        body.get("queue").is_some(),
        "expected output=json to return a `queue` object, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn sabnzbd_unknown_mode_falls_through_to_error_response() {
    let (server, client) = server_and_client().await;
    let url = sabnzbd_url(&server, "mode=bogus&output=json");
    let body = sabnzbd_get_json(&client, &url).await;
    assert!(
        body.get("error").is_some(),
        "expected an unknown mode to fall through to the error response, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn sabnzbd_serves_under_sabnzbd_prefix_as_well() {
    let (server, client) = server_and_client().await;
    let url = format!(
        "{}/sabnzbd/api?mode=version&output=json&apikey={API_KEY}",
        server.base_url(),
    );
    let body = sabnzbd_get_json(&client, &url).await;
    assert_string_field(&body, "version", "/sabnzbd/api version response");
}

// ---------------------------------------------------------------------------
// Bazarr family
// ---------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn bazarr_system_status_returns_version() {
    let (server, client) = server_and_client().await;
    let body =
        get_json_with_key(&client, &format!("{}/api/system/status", server.base_url())).await;
    assert_string_field(&body, "version", "bazarr system status");
}

#[tokio::test(flavor = "multi_thread")]
async fn bazarr_episodes_list_returns_non_empty_array() {
    let (server, client) = server_and_client().await;
    let body = get_json_with_key(&client, &format!("{}/api/episodes", server.base_url())).await;
    assert_non_empty(&body, "bazarr episodes list");
}

#[tokio::test(flavor = "multi_thread")]
async fn bazarr_movies_list_returns_titled_movie() {
    let (server, client) = server_and_client().await;
    let body = get_json_with_key(&client, &format!("{}/api/movies", server.base_url())).await;
    assert_titled_array(&body, "bazarr movies list");
}

#[tokio::test(flavor = "multi_thread")]
async fn bazarr_series_list_returns_titled_series() {
    let (server, client) = server_and_client().await;
    let body = get_json_with_key(&client, &format!("{}/api/series", server.base_url())).await;
    assert_titled_array(&body, "bazarr series list");
}

#[tokio::test(flavor = "multi_thread")]
async fn bazarr_rejects_wrong_api_key_with_unauthorized() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/system/status", server.base_url());
    let response = client
        .get(&url)
        .header("x-api-key", "wrong")
        .send()
        .await
        .expect("GET /api/system/status should respond");
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "expected 401 with a wrong API key, got: {}",
        response.status(),
    );
}

// ---------------------------------------------------------------------------
// Kapowarr family
// ---------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn kapowarr_list_volumes_returns_envelope_with_non_empty_result() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/volumes?api_key={API_KEY}", server.base_url());
    let response = client
        .get(&url)
        .send()
        .await
        .expect("GET /api/volumes should succeed");
    let body: Value = response
        .json()
        .await
        .expect("GET /api/volumes should return JSON");
    assert_eq!(
        body.get("error"),
        Some(&Value::Null),
        "expected the kapowarr envelope error to be null, got: {body}",
    );
    let result = body
        .get("result")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("expected `result` to be an array, got: {body}"));
    assert!(
        !result.is_empty(),
        "expected kapowarr volumes to be non-empty, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn kapowarr_rejects_wrong_api_key_with_error_envelope() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/volumes?api_key=wrong", server.base_url());
    let response = client
        .get(&url)
        .send()
        .await
        .expect("GET /api/volumes should respond");
    let body: Value = response
        .json()
        .await
        .expect("unauthorized response should be JSON");
    assert_eq!(
        body.get("error").and_then(Value::as_str),
        Some("unauthorized"),
        "expected an `unauthorized` error envelope, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn kapowarr_about_returns_version() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/system/about?api_key={API_KEY}", server.base_url());
    let response = client
        .get(&url)
        .send()
        .await
        .expect("GET /api/system/about should succeed");
    let body: Value = response
        .json()
        .await
        .expect("GET /api/system/about should return JSON");
    let result = body
        .get("result")
        .unwrap_or_else(|| panic!("expected a `result` field, got: {body}"));
    assert_string_field(result, "version", "kapowarr about");
}

#[tokio::test(flavor = "multi_thread")]
async fn kapowarr_delete_volume_returns_deleted_envelope() {
    // Asserting on the DELETE response body (not just the status) catches a
    // mutant that replaces `delete_volume`'s body with `Default::default()`,
    // which would yield an empty/non-JSON response.
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/volumes/1?api_key={API_KEY}", server.base_url());
    let response = client
        .delete(&url)
        .send()
        .await
        .expect("DELETE /api/volumes/1 should succeed");
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "DELETE /api/volumes/1 should return 200 OK, got: {}",
        response.status(),
    );
    let body: Value = response
        .json()
        .await
        .expect("DELETE /api/volumes/1 should return the Kapowarr envelope JSON");
    assert_eq!(
        body.get("error"),
        Some(&Value::Null),
        "expected the kapowarr envelope error to be null, got: {body}",
    );
    let result = body
        .get("result")
        .unwrap_or_else(|| panic!("expected a `result` field, got: {body}"));
    assert_eq!(
        result.get("deleted").and_then(Value::as_bool),
        Some(true),
        "expected delete_volume result to carry deleted=true, got: {result}",
    );
}

// ---------------------------------------------------------------------------
// LazyLibrarian family
// ---------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn lazylibrarian_get_index_returns_non_empty_author_list() {
    let (server, client) = server_and_client().await;
    let url = format!(
        "{}/lazylibrarian/api?apikey={API_KEY}&cmd=getIndex",
        server.base_url(),
    );
    let response = client
        .get(&url)
        .send()
        .await
        .expect("GET /lazylibrarian/api?cmd=getIndex should succeed");
    let body: Value = response.json().await.expect("getIndex should return JSON");
    assert_non_empty(&body, "lazylibrarian getIndex");
}

#[tokio::test(flavor = "multi_thread")]
async fn lazylibrarian_get_version_returns_version_string() {
    let (server, client) = server_and_client().await;
    let url = format!(
        "{}/lazylibrarian/api?apikey={API_KEY}&cmd=getVersion",
        server.base_url(),
    );
    let response = client
        .get(&url)
        .send()
        .await
        .expect("GET /lazylibrarian/api?cmd=getVersion should succeed");
    let body: Value = response
        .json()
        .await
        .expect("getVersion should return JSON");
    assert_string_field(&body, "version", "lazylibrarian getVersion");
}

#[tokio::test(flavor = "multi_thread")]
async fn lazylibrarian_mutating_command_returns_literal_ok() {
    let (server, client) = server_and_client().await;
    let url = format!(
        "{}/lazylibrarian/api?apikey={API_KEY}&cmd=addAuthor&name=Someone",
        server.base_url(),
    );
    let response = client
        .get(&url)
        .send()
        .await
        .expect("GET /lazylibrarian/api?cmd=addAuthor should succeed");
    let body = response.text().await.expect("body should be readable");
    assert_eq!(
        body, "OK",
        "expected a mutating command to return the literal `OK`, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn lazylibrarian_rejects_wrong_api_key_with_unauthorized() {
    let (server, client) = server_and_client().await;
    let url = format!(
        "{}/lazylibrarian/api?apikey=wrong&cmd=getIndex",
        server.base_url(),
    );
    let response = client
        .get(&url)
        .send()
        .await
        .expect("GET /lazylibrarian/api should respond");
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "expected 401 with a wrong apikey, got: {}",
        response.status(),
    );
}

// ---------------------------------------------------------------------------
// Mylar family
// ---------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn mylar_get_index_returns_non_empty_comic_list() {
    let (server, client) = server_and_client().await;
    let url = format!(
        "{}/mylar/api?apikey={API_KEY}&cmd=getIndex",
        server.base_url(),
    );
    let response = client
        .get(&url)
        .send()
        .await
        .expect("GET /mylar/api?cmd=getIndex should succeed");
    let body: Value = response.json().await.expect("getIndex should return JSON");
    assert_non_empty(&body, "mylar getIndex");
}

#[tokio::test(flavor = "multi_thread")]
async fn mylar_mutating_command_returns_literal_ok() {
    let (server, client) = server_and_client().await;
    let url = format!(
        "{}/mylar/api?apikey={API_KEY}&cmd=addComic&id=4050-1234",
        server.base_url(),
    );
    let response = client
        .get(&url)
        .send()
        .await
        .expect("GET /mylar/api?cmd=addComic should succeed");
    let body = response.text().await.expect("body should be readable");
    assert_eq!(
        body, "OK",
        "expected a mutating command to return the literal `OK`, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn mylar_rejects_wrong_api_key_with_unauthorized() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/mylar/api?apikey=wrong&cmd=getIndex", server.base_url());
    let response = client
        .get(&url)
        .send()
        .await
        .expect("GET /mylar/api should respond");
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "expected 401 with a wrong apikey, got: {}",
        response.status(),
    );
}

// ---------------------------------------------------------------------------
// NZBGet family
// ---------------------------------------------------------------------------

/// POST a `JSON-RPC` request to the `NZBGet` mock and return the parsed body.
async fn nzbget_rpc(client: &reqwest::Client, base_url: &str, method: &str) -> Value {
    let url = format!("{base_url}/jsonrpc");
    let response = client
        .post(&url)
        .basic_auth("nzbget", Some(API_KEY))
        .json(&serde_json::json!({
            "method": method,
            "params": [],
            "id": 1,
        }))
        .send()
        .await
        .unwrap_or_else(|err| panic!("POST /jsonrpc ({method}) should succeed: {err}"));
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "POST /jsonrpc ({method}) should return 200 OK, got: {}",
        response.status(),
    );
    response
        .json()
        .await
        .unwrap_or_else(|err| panic!("POST /jsonrpc ({method}) should return JSON: {err}"))
}

#[tokio::test(flavor = "multi_thread")]
async fn nzbget_status_returns_non_empty_result() {
    let (server, client) = server_and_client().await;
    let body = nzbget_rpc(&client, &server.base_url(), "status").await;
    let result = body
        .get("result")
        .unwrap_or_else(|| panic!("expected a `result` field, got: {body}"));
    assert!(
        result.get("DownloadRate").is_some(),
        "expected status result to carry `DownloadRate`, got: {result}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn nzbget_listgroups_returns_non_empty_result() {
    let (server, client) = server_and_client().await;
    let body = nzbget_rpc(&client, &server.base_url(), "listgroups").await;
    let result = body
        .get("result")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("expected `result` to be an array, got: {body}"));
    assert!(
        !result.is_empty(),
        "expected listgroups result to be non-empty, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn nzbget_append_returns_numeric_id() {
    let (server, client) = server_and_client().await;
    let body = nzbget_rpc(&client, &server.base_url(), "append").await;
    assert!(
        body.get("result").and_then(Value::as_i64).is_some(),
        "expected append result to be a numeric ID, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn nzbget_rejects_wrong_password_with_unauthorized() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/jsonrpc", server.base_url());
    let response = client
        .post(&url)
        .basic_auth("nzbget", Some("wrong-password"))
        .json(&serde_json::json!({"method": "status", "params": [], "id": 1}))
        .send()
        .await
        .expect("POST /jsonrpc should respond");
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "expected 401 with a wrong basic-auth password, got: {}",
        response.status(),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn nzbget_rejects_missing_auth_with_unauthorized() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/jsonrpc", server.base_url());
    let response = client
        .post(&url)
        .json(&serde_json::json!({"method": "status", "params": [], "id": 1}))
        .send()
        .await
        .expect("POST /jsonrpc should respond");
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "expected 401 without an Authorization header, got: {}",
        response.status(),
    );
}

// ---------------------------------------------------------------------------
// Overseerr family
// ---------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn overseerr_status_returns_version_fields() {
    let (server, client) = server_and_client().await;
    let body = get_json_with_key(&client, &format!("{}/api/v1/status", server.base_url())).await;
    assert_string_field(&body, "version", "overseerr status");
    assert_string_field(&body, "appVersion", "overseerr status");
}

#[tokio::test(flavor = "multi_thread")]
async fn overseerr_requests_returns_results_envelope() {
    let (server, client) = server_and_client().await;
    let body = get_json_with_key(&client, &format!("{}/api/v1/request", server.base_url())).await;
    assert_results_envelope(&body, "overseerr requests");
}

#[tokio::test(flavor = "multi_thread")]
async fn overseerr_search_returns_results_envelope() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v1/search?query=dune", server.base_url());
    let body = get_json_with_key(&client, &url).await;
    assert_results_envelope(&body, "overseerr search");
}

#[tokio::test(flavor = "multi_thread")]
async fn overseerr_movie_details_return_titled_movie() {
    let (server, client) = server_and_client().await;
    let body = get_json_with_key(&client, &format!("{}/api/v1/movie/1", server.base_url())).await;
    assert_string_field(&body, "title", "overseerr movie detail");
}

#[tokio::test(flavor = "multi_thread")]
async fn overseerr_rejects_wrong_api_key_with_unauthorized() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v1/status", server.base_url());
    let response = client
        .get(&url)
        .header("x-api-key", "wrong")
        .send()
        .await
        .expect("GET /api/v1/status should respond");
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "expected 401 with a wrong API key, got: {}",
        response.status(),
    );
}

// ---------------------------------------------------------------------------
// MockServer handle behaviour
// ---------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn mock_server_handle_exposes_base_url_and_api_key() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    assert_eq!(
        server.api_key(),
        API_KEY,
        "expected api_key() to echo the configured key, got: {}",
        server.api_key(),
    );
    assert!(
        server.base_url().starts_with("http://127.0.0.1:"),
        "expected base_url() to be a loopback URL, got: {}",
        server.base_url(),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn mock_server_drop_aborts_the_server() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let url = format!("{}/api/v3/system/status", server.base_url());
    let client = reqwest::Client::new();
    let live = client
        .get(&url)
        .header("x-api-key", API_KEY)
        .send()
        .await
        .expect("the server should respond while alive");
    assert_eq!(
        live.status(),
        StatusCode::OK,
        "expected 200 while the server is alive, got: {}",
        live.status(),
    );
    let address = server.base_url();
    drop(server);
    let after = client
        .get(format!("{address}/api/v3/system/status"))
        .header("x-api-key", API_KEY)
        .send()
        .await;
    assert!(
        after.is_err(),
        "expected requests to fail after the server is dropped, got: {after:?}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn mock_server_with_jwks_serves_the_jwks_document() {
    let jwks = serde_json::json!({
        "keys": [
            {
                "kty": "RSA",
                "kid": "test-key",
                "n": "0vx7agoebGcQSuuPiLJXZptN9nndrQmbXEps2aiAFbA",
                "e": "AQAB"
            }
        ]
    });
    let server = MockServer::start_with_jwks(API_KEY, &jwks)
        .await
        .expect("mock server with JWKS should start");
    let url = format!("{}/jwks", server.base_url());
    let response = reqwest::get(&url).await.expect("GET /jwks should succeed");
    let body: Value = response.json().await.expect("GET /jwks should return JSON");
    assert_eq!(
        body, jwks,
        "expected /jwks to serve the configured JWKS document, got: {body}",
    );
}

// ---------------------------------------------------------------------------
// OAuth2 token endpoint
// ---------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn oauth_token_endpoint_accepts_valid_client_credentials() {
    let state = test_oauth_state();
    let server = MockServer::start_with_oauth(API_KEY, state)
        .await
        .expect("mock server with OAuth should start");
    let url = format!("{}/oauth2/token", server.base_url());
    let client = reqwest::Client::new();
    let response = client
        .post(&url)
        .header("content-type", "application/x-www-form-urlencoded")
        .body("grant_type=client_credentials&client_id=test-client&client_secret=test-secret")
        .send()
        .await
        .expect("POST /oauth2/token should succeed");
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "expected 200 OK for valid client credentials, got: {}",
        response.status(),
    );
    let body: Value = response
        .json()
        .await
        .expect("token response should be JSON");
    assert_eq!(
        body.get("access_token").and_then(Value::as_str),
        Some("test-access-token"),
        "expected the configured access token, got: {body}",
    );
    assert_eq!(
        body.get("expires_in").and_then(Value::as_u64),
        Some(3600),
        "expected the configured expires_in, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn oauth_token_endpoint_rejects_wrong_client_secret() {
    let state = test_oauth_state();
    let server = MockServer::start_with_oauth(API_KEY, state)
        .await
        .expect("mock server with OAuth should start");
    let url = format!("{}/oauth2/token", server.base_url());
    let client = reqwest::Client::new();
    let response = client
        .post(&url)
        .header("content-type", "application/x-www-form-urlencoded")
        .body("grant_type=client_credentials&client_id=test-client&client_secret=wrong")
        .send()
        .await
        .expect("POST /oauth2/token should respond");
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "expected 401 for a wrong client secret, got: {}",
        response.status(),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn oauth_token_endpoint_rejects_wrong_client_id() {
    let state = test_oauth_state();
    let server = MockServer::start_with_oauth(API_KEY, state)
        .await
        .expect("mock server with OAuth should start");
    let url = format!("{}/oauth2/token", server.base_url());
    let client = reqwest::Client::new();
    let response = client
        .post(&url)
        .header("content-type", "application/x-www-form-urlencoded")
        .body("grant_type=client_credentials&client_id=wrong&client_secret=test-secret")
        .send()
        .await
        .expect("POST /oauth2/token should respond");
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "expected 401 for a wrong client ID, got: {}",
        response.status(),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn oauth_token_endpoint_rejects_unsupported_grant_type() {
    let state = test_oauth_state();
    let server = MockServer::start_with_oauth(API_KEY, state)
        .await
        .expect("mock server with OAuth should start");
    let url = format!("{}/oauth2/token", server.base_url());
    let client = reqwest::Client::new();
    let response = client
        .post(&url)
        .header("content-type", "application/x-www-form-urlencoded")
        .body("grant_type=password&client_id=test-client&client_secret=test-secret")
        .send()
        .await
        .expect("POST /oauth2/token should respond");
    assert_eq!(
        response.status(),
        StatusCode::BAD_REQUEST,
        "expected 400 for an unsupported grant type, got: {}",
        response.status(),
    );
    let body: Value = response
        .json()
        .await
        .expect("error response should be JSON");
    assert_eq!(
        body.get("error").and_then(Value::as_str),
        Some("unsupported_grant_type"),
        "expected an `unsupported_grant_type` error, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn oauth_token_endpoint_returns_server_error_when_configured() {
    let mut state = (*test_oauth_state()).clone();
    state.server_error = true;
    let server = MockServer::start_with_oauth(API_KEY, Arc::new(state))
        .await
        .expect("mock server with OAuth should start");
    let url = format!("{}/oauth2/token", server.base_url());
    let client = reqwest::Client::new();
    let response = client
        .post(&url)
        .header("content-type", "application/x-www-form-urlencoded")
        .body("grant_type=client_credentials&client_id=test-client&client_secret=test-secret")
        .send()
        .await
        .expect("POST /oauth2/token should respond");
    assert_eq!(
        response.status(),
        StatusCode::INTERNAL_SERVER_ERROR,
        "expected 500 when server_error is configured, got: {}",
        response.status(),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn oauth_token_endpoint_returns_malformed_body_when_configured() {
    let mut state = (*test_oauth_state()).clone();
    state.malformed = true;
    let server = MockServer::start_with_oauth(API_KEY, Arc::new(state))
        .await
        .expect("mock server with OAuth should start");
    let url = format!("{}/oauth2/token", server.base_url());
    let client = reqwest::Client::new();
    let response = client
        .post(&url)
        .header("content-type", "application/x-www-form-urlencoded")
        .body("grant_type=client_credentials&client_id=test-client&client_secret=test-secret")
        .send()
        .await
        .expect("POST /oauth2/token should respond");
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "expected 200 with a malformed body configured, got: {}",
        response.status(),
    );
    let body = response.text().await.expect("body should be readable");
    assert_eq!(
        body, "not valid json",
        "expected the configured malformed body, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn oauth_mock_still_serves_media_routes_alongside_token_endpoint() {
    let state = test_oauth_state();
    let server = MockServer::start_with_oauth(API_KEY, state)
        .await
        .expect("mock server with OAuth should start");
    let client = reqwest::Client::new();
    let body = get_json_with_key(&client, &format!("{}/api/v3/series", server.base_url())).await;
    assert!(
        body.as_array().is_some_and(|series| !series.is_empty()),
        "expected the OAuth mock to still serve servarr routes, got: {body}",
    );
}

// ---------------------------------------------------------------------------
// Body-content coverage for surviving cargo-mutants.
//
// The tests below hit every mock endpoint whose handler body was not previously
// asserted on, so that a mutant replacing the body with `Default::default()`,
// deleting a `match` arm, or flipping a dispatch guard is caught.
// ---------------------------------------------------------------------------

/// `PATCH`/`DELETE`/`POST` a Bazarr endpoint with the `API` key and parse the
/// body as `JSON`.
async fn bazarr_mutate_json(client: &reqwest::Client, url: &str, method: reqwest::Method) -> Value {
    let request = match method {
        reqwest::Method::PATCH => client.patch(url),
        reqwest::Method::DELETE => client.delete(url),
        reqwest::Method::POST => client.post(url),
        other => panic!("unsupported method {other} for bazarr_mutate_json"),
    };
    let response = request
        .header("x-api-key", API_KEY)
        .send()
        .await
        .unwrap_or_else(|err| panic!("{method} {url} should succeed: {err}"));
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "{method} {url} should return 200 OK, got: {}",
        response.status(),
    );
    response
        .json()
        .await
        .unwrap_or_else(|err| panic!("{method} {url} should return a JSON body: {err}"))
}

#[tokio::test(flavor = "multi_thread")]
async fn bazarr_wanted_and_history_endpoints_return_data_total_envelope() {
    let (server, client) = server_and_client().await;
    for path in [
        "episodes/wanted",
        "episodes/history",
        "movies/wanted",
        "movies/history",
    ] {
        let url = format!("{}/api/{path}", server.base_url());
        let body = get_json_with_key(&client, &url).await;
        assert!(
            body.get("data").and_then(Value::as_array).is_some(),
            "expected GET /api/{path} to carry a `data` array, got: {body}",
        );
        assert!(
            body.get("total").is_some(),
            "expected GET /api/{path} to carry a `total` field, got: {body}",
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bazarr_subtitle_endpoints_return_message_bodies() {
    let (server, client) = server_and_client().await;
    let base = server.base_url();

    // PATCH /api/episodes/subtitles -> {"message": "success", "type": "success"}
    let body = bazarr_mutate_json(
        &client,
        &format!("{base}/api/episodes/subtitles"),
        reqwest::Method::PATCH,
    )
    .await;
    assert_eq!(
        body.get("message").and_then(Value::as_str),
        Some("success"),
        "expected download episode subtitle to return message=success, got: {body}",
    );

    // DELETE /api/episodes/subtitles -> {"message": "deleted"}
    let body = bazarr_mutate_json(
        &client,
        &format!("{base}/api/episodes/subtitles"),
        reqwest::Method::DELETE,
    )
    .await;
    assert_eq!(
        body.get("message").and_then(Value::as_str),
        Some("deleted"),
        "expected delete episode subtitle to return message=deleted, got: {body}",
    );

    // PATCH /api/movies/subtitles -> {"message": "success", "type": "success"}
    let body = bazarr_mutate_json(
        &client,
        &format!("{base}/api/movies/subtitles"),
        reqwest::Method::PATCH,
    )
    .await;
    assert_eq!(
        body.get("message").and_then(Value::as_str),
        Some("success"),
        "expected download movie subtitle to return message=success, got: {body}",
    );

    // DELETE /api/movies/subtitles -> {"message": "deleted"}
    let body = bazarr_mutate_json(
        &client,
        &format!("{base}/api/movies/subtitles"),
        reqwest::Method::DELETE,
    )
    .await;
    assert_eq!(
        body.get("message").and_then(Value::as_str),
        Some("deleted"),
        "expected delete movie subtitle to return message=deleted, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn bazarr_action_endpoints_return_action_ok() {
    let (server, client) = server_and_client().await;
    let base = server.base_url();

    let body = bazarr_mutate_json(
        &client,
        &format!("{base}/api/movies"),
        reqwest::Method::PATCH,
    )
    .await;
    assert_eq!(
        body.get("action").and_then(Value::as_str),
        Some("ok"),
        "expected PATCH /api/movies to return action=ok, got: {body}",
    );

    let body = bazarr_mutate_json(
        &client,
        &format!("{base}/api/series"),
        reqwest::Method::PATCH,
    )
    .await;
    assert_eq!(
        body.get("action").and_then(Value::as_str),
        Some("ok"),
        "expected PATCH /api/series to return action=ok, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn bazarr_system_list_endpoints_return_typed_arrays() {
    let (server, client) = server_and_client().await;
    let base = server.base_url();

    // /api/system/languages -> [{ "code2": "en", "name": "English" }]
    let body = get_json_with_key(&client, &format!("{base}/api/system/languages")).await;
    let first = body
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| panic!("expected languages to be a non-empty array, got: {body}"));
    assert_string_field(first, "code2", "bazarr languages");

    // /api/system/languages/profiles -> [{ "profileId": 1, "name": "English" }]
    let body = get_json_with_key(&client, &format!("{base}/api/system/languages/profiles")).await;
    let first = body
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| {
            panic!("expected language profiles to be a non-empty array, got: {body}")
        });
    assert!(
        first.get("profileId").is_some(),
        "expected first language profile to carry `profileId`, got: {body}",
    );

    // /api/system/health -> [] (must be a JSON array, not an empty body)
    let body = get_json_with_key(&client, &format!("{base}/api/system/health")).await;
    assert!(
        body.is_array(),
        "expected system health to be a JSON array, got: {body}",
    );

    // /api/system/jobs -> [{ "jobId": 1 }]
    let body = get_json_with_key(&client, &format!("{base}/api/system/jobs")).await;
    let first = body
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| panic!("expected system jobs to be a non-empty array, got: {body}"));
    assert!(
        first.get("jobId").is_some(),
        "expected first system job to carry `jobId`, got: {body}",
    );

    // /api/system/releases -> [{ "current": "1.4.0" }]
    let body = get_json_with_key(&client, &format!("{base}/api/system/releases")).await;
    let first = body
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| panic!("expected system releases to be a non-empty array, got: {body}"));
    assert_string_field(first, "current", "bazarr system releases");

    // /api/system/searches -> [{ "title": "Test" }]
    let body = get_json_with_key(&client, &format!("{base}/api/system/searches")).await;
    let first = body
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| panic!("expected system searches to be a non-empty array, got: {body}"));
    assert_string_field(first, "title", "bazarr system searches");
}

#[tokio::test(flavor = "multi_thread")]
async fn bazarr_misc_endpoints_return_expected_bodies() {
    let (server, client) = server_and_client().await;
    let base = server.base_url();

    // /api/badges -> { "episodes": 0, "movies": 0 }
    let body = get_json_with_key(&client, &format!("{base}/api/badges")).await;
    assert!(
        body.get("episodes").is_some() && body.get("movies").is_some(),
        "expected badges to carry `episodes` and `movies`, got: {body}",
    );

    // /api/providers -> [{ "name": "opensubtitles" }]
    let body = get_json_with_key(&client, &format!("{base}/api/providers")).await;
    let first = body
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| panic!("expected providers to be a non-empty array, got: {body}"));
    assert_string_field(first, "name", "bazarr providers");

    // /api/history/stats -> [{ "action": "download", "count": 1 }]
    let body = get_json_with_key(&client, &format!("{base}/api/history/stats")).await;
    let first = body
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| panic!("expected history stats to be a non-empty array, got: {body}"));
    assert_string_field(first, "action", "bazarr history stats");

    // POST /api/providers -> { "action": "reset", "response": "ok" }
    let body = bazarr_mutate_json(
        &client,
        &format!("{base}/api/providers"),
        reqwest::Method::POST,
    )
    .await;
    assert_eq!(
        body.get("action").and_then(Value::as_str),
        Some("reset"),
        "expected reset providers to return action=reset, got: {body}",
    );
}

// ---------------------------------------------------------------------------
// Kapowarr body-content coverage
// ---------------------------------------------------------------------------

/// `GET` a Kapowarr endpoint (authenticating via the `api_key` query param) and
/// return the envelope's `result` field, asserting `error` is null.
async fn kapowarr_get_result(client: &reqwest::Client, url: &str) -> Value {
    let response = client
        .get(url)
        .send()
        .await
        .unwrap_or_else(|err| panic!("GET {url} should succeed: {err}"));
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "GET {url} should return 200 OK, got: {}",
        response.status(),
    );
    let body: Value = response
        .json()
        .await
        .unwrap_or_else(|err| panic!("GET {url} should return JSON: {err}"));
    assert_eq!(
        body.get("error"),
        Some(&Value::Null),
        "expected kapowarr envelope `error` to be null, got: {body}",
    );
    body.get("result")
        .cloned()
        .unwrap_or_else(|| panic!("expected kapowarr envelope to carry `result`, got: {body}"))
}

/// `POST` a Kapowarr endpoint with a `JSON` body and return the envelope's
/// `result` field.
async fn kapowarr_post_result(client: &reqwest::Client, url: &str, body: &Value) -> Value {
    let response = client
        .post(url)
        .json(body)
        .send()
        .await
        .unwrap_or_else(|err| panic!("POST {url} should succeed: {err}"));
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "POST {url} should return 200 OK, got: {}",
        response.status(),
    );
    let envelope: Value = response
        .json()
        .await
        .unwrap_or_else(|err| panic!("POST {url} should return JSON: {err}"));
    assert_eq!(
        envelope.get("error"),
        Some(&Value::Null),
        "expected kapowarr envelope `error` to be null, got: {envelope}",
    );
    envelope
        .get("result")
        .cloned()
        .unwrap_or_else(|| panic!("expected kapowarr envelope to carry `result`, got: {envelope}"))
}

#[tokio::test(flavor = "multi_thread")]
async fn kapowarr_volume_lookup_endpoints_return_enveloped_results() {
    let (server, client) = server_and_client().await;
    let base = server.base_url();

    // GET /api/volumes/{id} -> result { "id": 1, "title": "Test Volume" }
    let result =
        kapowarr_get_result(&client, &format!("{base}/api/volumes/1?api_key={API_KEY}")).await;
    assert_string_field(&result, "title", "kapowarr get_volume");
    assert!(
        result.get("id").is_some(),
        "expected get_volume result to carry `id`, got: {result}",
    );

    // GET /api/volumes/stats -> result { "volumes": 1, "issues": 10 }
    let result = kapowarr_get_result(
        &client,
        &format!("{base}/api/volumes/stats?api_key={API_KEY}"),
    )
    .await;
    assert!(
        result.get("volumes").is_some() && result.get("issues").is_some(),
        "expected volume_stats result to carry `volumes` and `issues`, got: {result}",
    );

    // GET /api/volumes/search -> result [{ "comicvine_id": 1234, "name": "Result" }]
    let result = kapowarr_get_result(
        &client,
        &format!("{base}/api/volumes/search?api_key={API_KEY}"),
    )
    .await;
    let first = result
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| {
            panic!("expected search_cv result to be a non-empty array, got: {result}")
        });
    assert!(
        first.get("comicvine_id").is_some(),
        "expected first search_cv result to carry `comicvine_id`, got: {result}",
    );

    // POST /api/volumes -> result { "id": 1, "title": "Added Volume" }
    let result = kapowarr_post_result(
        &client,
        &format!("{base}/api/volumes?api_key={API_KEY}"),
        &serde_json::json!({ "comicvine_id": 1234 }),
    )
    .await;
    assert_string_field(&result, "title", "kapowarr add_volume");
}

#[tokio::test(flavor = "multi_thread")]
async fn kapowarr_issue_and_auth_endpoints_return_enveloped_results() {
    let (server, client) = server_and_client().await;
    let base = server.base_url();

    // GET /api/issues/{id} -> result { "id": 1, "volume_id": 1, "number": 1 }
    let result =
        kapowarr_get_result(&client, &format!("{base}/api/issues/1?api_key={API_KEY}")).await;
    assert!(
        result.get("volume_id").is_some(),
        "expected get_issue result to carry `volume_id`, got: {result}",
    );

    // POST /api/auth/check -> result { "authenticated": true }
    let response = client
        .post(format!("{base}/api/auth/check?api_key={API_KEY}"))
        .send()
        .await
        .expect("POST /api/auth/check should succeed");
    let body: Value = response
        .json()
        .await
        .expect("POST /api/auth/check should return JSON");
    assert_eq!(
        body.get("result")
            .and_then(|r| r.get("authenticated"))
            .and_then(Value::as_bool),
        Some(true),
        "expected auth check result to carry authenticated=true, got: {body}",
    );

    // GET /api/credentials -> result [{ "id": 1, "source": "comicvine" }]
    let result = kapowarr_get_result(
        &client,
        &format!("{base}/api/credentials?api_key={API_KEY}"),
    )
    .await;
    let first = result
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| {
            panic!("expected list_credentials result to be a non-empty array, got: {result}")
        });
    assert_string_field(first, "source", "kapowarr list_credentials");
}

#[tokio::test(flavor = "multi_thread")]
async fn kapowarr_task_endpoints_return_enveloped_results() {
    let (server, client) = server_and_client().await;
    let base = server.base_url();

    // GET /api/system/tasks -> result [{ "id": 1, "name": "library_scan" }]
    let result = kapowarr_get_result(
        &client,
        &format!("{base}/api/system/tasks?api_key={API_KEY}"),
    )
    .await;
    let first = result
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| {
            panic!("expected list_tasks result to be a non-empty array, got: {result}")
        });
    assert_string_field(first, "name", "kapowarr list_tasks");

    // POST /api/system/tasks -> result { "task_id": 1, "status": "queued" }
    let result = kapowarr_post_result(
        &client,
        &format!("{base}/api/system/tasks?api_key={API_KEY}"),
        &serde_json::json!({ "cmd": "refresh" }),
    )
    .await;
    assert!(
        result.get("task_id").is_some(),
        "expected refresh_or_search_volume result to carry `task_id`, got: {result}",
    );
    assert_string_field(&result, "status", "kapowarr refresh_or_search_volume");

    // GET /api/system/tasks/history -> result [{ "id": 1, "task": "library_scan" }]
    let result = kapowarr_get_result(
        &client,
        &format!("{base}/api/system/tasks/history?api_key={API_KEY}"),
    )
    .await;
    let first = result
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| {
            panic!("expected task_history result to be a non-empty array, got: {result}")
        });
    assert_string_field(first, "task", "kapowarr task_history");

    // GET /api/system/tasks/planning -> result [{ "id": 1, "next_run": "2024-01-01" }]
    let result = kapowarr_get_result(
        &client,
        &format!("{base}/api/system/tasks/planning?api_key={API_KEY}"),
    )
    .await;
    let first = result
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| {
            panic!("expected task_planning result to be a non-empty array, got: {result}")
        });
    assert_string_field(first, "next_run", "kapowarr task_planning");
}

#[tokio::test(flavor = "multi_thread")]
async fn kapowarr_activity_and_settings_endpoints_return_enveloped_results() {
    let (server, client) = server_and_client().await;
    let base = server.base_url();

    // GET /api/rootfolder -> result [{ "id": 1, "folder": "/comics" }]
    let result =
        kapowarr_get_result(&client, &format!("{base}/api/rootfolder?api_key={API_KEY}")).await;
    let first = result
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| {
            panic!("expected root_folders result to be a non-empty array, got: {result}")
        });
    assert_string_field(first, "folder", "kapowarr root_folders");

    // GET /api/activity/queue -> result [{ "id": 1, "status": "running" }]
    let result = kapowarr_get_result(
        &client,
        &format!("{base}/api/activity/queue?api_key={API_KEY}"),
    )
    .await;
    let first = result
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| {
            panic!("expected activity_queue result to be a non-empty array, got: {result}")
        });
    assert_string_field(first, "status", "kapowarr activity_queue");

    // GET /api/activity/history -> result [{ "id": 1, "status": "completed" }]
    let result = kapowarr_get_result(
        &client,
        &format!("{base}/api/activity/history?api_key={API_KEY}"),
    )
    .await;
    let first = result
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| {
            panic!("expected activity_history result to be a non-empty array, got: {result}")
        });
    assert_string_field(first, "status", "kapowarr activity_history");

    // GET /api/blocklist -> result [{ "id": 1, "reason": "corrupt" }]
    let result =
        kapowarr_get_result(&client, &format!("{base}/api/blocklist?api_key={API_KEY}")).await;
    let first = result
        .as_array()
        .and_then(|items| items.first())
        .unwrap_or_else(|| {
            panic!("expected blocklist result to be a non-empty array, got: {result}")
        });
    assert_string_field(first, "reason", "kapowarr blocklist");

    // POST /api/settings/api_key -> result { "api_key": "new-key-value" }
    let response = client
        .post(format!("{base}/api/settings/api_key?api_key={API_KEY}"))
        .send()
        .await
        .expect("POST /api/settings/api_key should succeed");
    let body: Value = response
        .json()
        .await
        .expect("POST /api/settings/api_key should return JSON");
    assert_eq!(
        body.get("result")
            .and_then(|r| r.get("api_key"))
            .and_then(Value::as_str),
        Some("new-key-value"),
        "expected regenerate_api_key result to carry api_key=new-key-value, got: {body}",
    );
}

// ---------------------------------------------------------------------------
// NZBGet body-content coverage (deleted match arms)
// ---------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn nzbget_history_loadlog_config_return_non_empty_arrays() {
    let (server, client) = server_and_client().await;
    let base = server.base_url();

    // history -> [{ "NZBID": 1, "Name": "completed.nzb", "Status": "SUCCESS" }]
    let body = nzbget_rpc(&client, &base, "history").await;
    let result = body
        .get("result")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("expected history `result` to be an array, got: {body}"));
    assert!(
        !result.is_empty(),
        "expected history result to be a non-empty array, got: {body}",
    );
    assert!(
        result[0].get("NZBID").is_some(),
        "expected first history entry to carry `NZBID`, got: {body}",
    );

    // loadlog -> [{ "ID": 1, "Kind": "INFO", "Text": "line" }]
    let body = nzbget_rpc(&client, &base, "loadlog").await;
    let result = body
        .get("result")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("expected loadlog `result` to be an array, got: {body}"));
    assert!(
        !result.is_empty(),
        "expected loadlog result to be a non-empty array, got: {body}",
    );
    assert!(
        result[0].get("ID").is_some(),
        "expected first loadlog entry to carry `ID`, got: {body}",
    );

    // config -> [{ "Name": "MainDir", "Value": "/downloads" }]
    let body = nzbget_rpc(&client, &base, "config").await;
    let result = body
        .get("result")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("expected config `result` to be an array, got: {body}"));
    assert!(
        !result.is_empty(),
        "expected config result to be a non-empty array, got: {body}",
    );
    assert_string_field(&result[0], "Name", "nzbget config");
}

#[tokio::test(flavor = "multi_thread")]
async fn nzbget_queue_control_methods_return_typed_results() {
    let (server, client) = server_and_client().await;
    let base = server.base_url();

    // editqueue -> result true (boolean)
    let body = nzbget_rpc(&client, &base, "editqueue").await;
    assert_eq!(
        body.get("result"),
        Some(&Value::Bool(true)),
        "expected editqueue result to be boolean true, got: {body}",
    );

    // pausedownload -> result "paused" (string)
    let body = nzbget_rpc(&client, &base, "pausedownload").await;
    assert_eq!(
        body.get("result").and_then(Value::as_str),
        Some("paused"),
        "expected pausedownload result to be the string \"paused\", got: {body}",
    );

    // resumedownload -> result "resumed" (string)
    let body = nzbget_rpc(&client, &base, "resumedownload").await;
    assert_eq!(
        body.get("result").and_then(Value::as_str),
        Some("resumed"),
        "expected resumedownload result to be the string \"resumed\", got: {body}",
    );

    // scan -> result "ok" (string). Asserting this catches a mutant that
    // deletes the "scan" match arm, which would fall through to `json!(null)`.
    let body = nzbget_rpc(&client, &base, "scan").await;
    assert_eq!(
        body.get("result").and_then(Value::as_str),
        Some("ok"),
        "expected scan result to be the string \"ok\", got: {body}",
    );
}

// ---------------------------------------------------------------------------
// Overseerr body-content coverage
// ---------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn overseerr_request_count_returns_total_and_pending() {
    let (server, client) = server_and_client().await;
    let body = get_json_with_key(
        &client,
        &format!("{}/api/v1/request/count", server.base_url()),
    )
    .await;
    assert!(
        body.get("total").is_some() && body.get("pending").is_some(),
        "expected request_count to carry `total` and `pending`, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn overseerr_discover_endpoints_return_results_envelopes() {
    let (server, client) = server_and_client().await;
    let movies = get_json_with_key(
        &client,
        &format!("{}/api/v1/discover/movies", server.base_url()),
    )
    .await;
    assert_results_envelope(&movies, "overseerr discover movies");
    let tv = get_json_with_key(
        &client,
        &format!("{}/api/v1/discover/tv", server.base_url()),
    )
    .await;
    assert_results_envelope(&tv, "overseerr discover tv");
    let trending = get_json_with_key(
        &client,
        &format!("{}/api/v1/discover/trending", server.base_url()),
    )
    .await;
    assert_results_envelope(&trending, "overseerr discover trending");
    let media = get_json_with_key(&client, &format!("{}/api/v1/media", server.base_url())).await;
    assert_results_envelope(&media, "overseerr media");
    let users = get_json_with_key(&client, &format!("{}/api/v1/user", server.base_url())).await;
    assert_results_envelope(&users, "overseerr users");
}

#[tokio::test(flavor = "multi_thread")]
async fn overseerr_tv_and_person_details_return_named_objects() {
    let (server, client) = server_and_client().await;
    let tv = get_json_with_key(&client, &format!("{}/api/v1/tv/1", server.base_url())).await;
    assert_string_field(&tv, "name", "overseerr tv detail");
    let person =
        get_json_with_key(&client, &format!("{}/api/v1/person/1", server.base_url())).await;
    assert_string_field(&person, "name", "overseerr person detail");
}

#[tokio::test(flavor = "multi_thread")]
async fn overseerr_submit_and_retry_request_return_status_bodies() {
    let (server, client) = server_and_client().await;
    let base = server.base_url();

    // POST /api/v1/request -> { "id": 1, "status": "pending" }
    let response = client
        .post(format!("{base}/api/v1/request"))
        .header("x-api-key", API_KEY)
        .json(&serde_json::json!({ "mediaType": "movie", "mediaId": 1 }))
        .send()
        .await
        .expect("POST /api/v1/request should succeed");
    let body: Value = response
        .json()
        .await
        .expect("POST /api/v1/request should return JSON");
    assert!(
        body.get("id").is_some(),
        "expected submit_request to carry `id`, got: {body}",
    );
    assert_eq!(
        body.get("status").and_then(Value::as_str),
        Some("pending"),
        "expected submit_request status=pending, got: {body}",
    );

    // POST /api/v1/request/{id}/retry -> { "id": 1, "status": "retrying" }
    let response = client
        .post(format!("{base}/api/v1/request/1/retry"))
        .header("x-api-key", API_KEY)
        .send()
        .await
        .expect("POST /api/v1/request/1/retry should succeed");
    let body: Value = response
        .json()
        .await
        .expect("POST /api/v1/request/1/retry should return JSON");
    assert_eq!(
        body.get("status").and_then(Value::as_str),
        Some("retrying"),
        "expected retry_request status=retrying, got: {body}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn overseerr_delete_request_returns_no_content_status() {
    let (server, client) = server_and_client().await;
    let url = format!("{}/api/v1/request/1", server.base_url());
    let response = client
        .delete(&url)
        .header("x-api-key", API_KEY)
        .send()
        .await
        .expect("DELETE /api/v1/request/1 should succeed");
    assert_eq!(
        response.status(),
        StatusCode::NO_CONTENT,
        "expected DELETE /api/v1/request/1 to return 204 No Content, got: {}",
        response.status(),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn overseerr_settings_endpoints_return_expected_bodies() {
    let (server, client) = server_and_client().await;
    let base = server.base_url();

    // GET /api/v1/settings/main -> { "applicationUrl": "https://example.com" }
    let body = get_json_with_key(&client, &format!("{base}/api/v1/settings/main")).await;
    assert_string_field(&body, "applicationUrl", "overseerr main_settings");

    // POST /api/v1/settings/main/regenerate -> { "apiKey": "new-key-value" }
    let response = client
        .post(format!("{base}/api/v1/settings/main/regenerate"))
        .header("x-api-key", API_KEY)
        .send()
        .await
        .expect("POST /api/v1/settings/main/regenerate should succeed");
    let body: Value = response
        .json()
        .await
        .expect("POST /api/v1/settings/main/regenerate should return JSON");
    assert_eq!(
        body.get("apiKey").and_then(Value::as_str),
        Some("new-key-value"),
        "expected regenerate_api_key to carry apiKey=new-key-value, got: {body}",
    );
}

// ---------------------------------------------------------------------------
// qBittorrent body-content coverage
// ---------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn qbittorrent_post_action_endpoints_reject_missing_sid() {
    // These POST endpoints reply 200 OK with an empty body on success *after*
    // guarding the SID cookie. A mutant that replaces the handler body with
    // `Default::default()` skips the guard and returns 200 unconditionally, so
    // asserting a 403 without a SID cookie catches it.
    let (server, client) = server_and_client().await;
    let base = server.base_url();
    for path in [
        "torrents/recheck",
        "torrents/reannounce",
        "torrents/setCategory",
        "torrents/createCategory",
        "torrents/pauseAll",
        "torrents/resumeAll",
        "transfer/toggleSpeedLimitsMode",
    ] {
        let url = format!("{base}/api/v2/{path}");
        let response = client
            .post(&url)
            .send()
            .await
            .unwrap_or_else(|err| panic!("POST /api/v2/{path} should respond: {err}"));
        assert_eq!(
            response.status(),
            StatusCode::FORBIDDEN,
            "POST /api/v2/{path} without a SID should return 403 Forbidden, got: {}",
            response.status(),
        );
    }
}

// ---------------------------------------------------------------------------
// SABnzbd dispatch-guard coverage (output=xml must fall through to error)
// ---------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn sabnzbd_xml_output_falls_through_to_error_for_every_mode() {
    // Each match arm in the SABnzbd dispatcher is guarded by
    // `query.output == "json"`. A mutant that flips one guard to `true` would
    // serve the fixture even for `output=xml`; the real code falls through to
    // the error response. Asserting the error body for every mode/name/value
    // combination sent with `output=xml` catches each guard mutant.
    let (server, client) = server_and_client().await;
    let cases = [
        ("mode=queue&name=pause&output=xml", "queue pause"),
        ("mode=queue&name=resume&output=xml", "queue resume"),
        (
            "mode=queue&name=pause&value=SABnzbd_nzo_1&output=xml",
            "queue pause single",
        ),
        (
            "mode=queue&name=delete&value=SABnzbd_nzo_1&output=xml",
            "queue delete",
        ),
        (
            "mode=queue&name=change_complete_action&value=0&output=xml",
            "queue change_complete_action",
        ),
        ("mode=queue&name=purge&output=xml", "queue purge"),
        (
            "mode=addurl&name=https%3A%2F%2Fexample.com%2Ffile.nzb&output=xml",
            "addurl",
        ),
        ("mode=history&output=xml", "history"),
        ("mode=server_stats&output=xml", "server_stats"),
        ("mode=fullstatus&output=xml", "fullstatus"),
        ("mode=version&output=xml", "version"),
        ("mode=get_config&output=xml", "get_config"),
        ("mode=retry&value=SABnzbd_nzo_1&output=xml", "retry"),
        (
            "mode=config&name=speedlimit&value=50&output=xml",
            "config speedlimit",
        ),
        ("mode=restart_repair&output=xml", "restart_repair"),
        ("mode=shutdown&name=restart&output=xml", "shutdown restart"),
    ];
    for (params, context) in cases {
        let url = sabnzbd_url(&server, params);
        let body = sabnzbd_get_json(&client, &url).await;
        assert_eq!(
            body.get("error").and_then(Value::as_str),
            Some("API Key Incorrect"),
            "expected {context} with output=xml to fall through to the error response, got: {body}",
        );
    }
}
