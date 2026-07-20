//! Value-asserting integration tests for [`NzbgetClient`].
//!
//! `NZBGet` authenticates via `HTTP` basic auth and speaks `JSON-RPC` at
//! `/jsonrpc`. Each test asserts on a distinctive field of the returned value
//! so that a `Ok(Value::Null)` / `Ok(0)` mutation would fail.

use mcparr_client::ClientError;
use mcparr_client::NzbgetClient;
use mcparr_dev_mock::MockServer;

const API_KEY: &str = "test-api-key";
const USERNAME: &str = "nzbget";

async fn setup() -> (MockServer, NzbgetClient) {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let endpoint = format!("{}/jsonrpc", server.base_url());
    let client = NzbgetClient::new(endpoint, USERNAME, API_KEY);
    (server, client)
}

// ---- Query endpoints (cover rpc helper + each public method) ----

#[tokio::test]
async fn status_returns_status_object() {
    let (_server, client) = setup().await;
    let value = client
        .status()
        .await
        .expect("status should succeed against the mock");
    assert_eq!(
        value["RemainingSizeLo"], 1000,
        "status should return the fixture remaining size, got {value}",
    );
}

#[tokio::test]
async fn list_groups_returns_group_array() {
    let (_server, client) = setup().await;
    let value = client
        .list_groups()
        .await
        .expect("list_groups should succeed against the mock");
    assert_eq!(
        value[0]["NZBName"], "test.nzb",
        "list_groups should return the fixture group name, got {value}",
    );
}

#[tokio::test]
async fn get_history_returns_history_array() {
    let (_server, client) = setup().await;
    let value = client
        .get_history()
        .await
        .expect("get_history should succeed against the mock");
    assert_eq!(
        value[0]["Status"], "SUCCESS",
        "get_history should return the fixture status, got {value}",
    );
}

#[tokio::test]
async fn load_log_returns_log_array() {
    let (_server, client) = setup().await;
    let value = client
        .load_log()
        .await
        .expect("load_log should succeed against the mock");
    assert_eq!(
        value[0]["Kind"], "INFO",
        "load_log should return the fixture kind, got {value}",
    );
}

#[tokio::test]
async fn get_config_returns_config_array() {
    let (_server, client) = setup().await;
    let value = client
        .get_config()
        .await
        .expect("get_config should succeed against the mock");
    assert_eq!(
        value[0]["Name"], "MainDir",
        "get_config should return the fixture config name, got {value}",
    );
}

// ---- append_nzb: returns the NZBID and validates the > 0 branch ----

#[tokio::test]
async fn append_nzb_returns_the_assigned_nzbid() {
    let (_server, client) = setup().await;
    let nzb_id = client
        .append_nzb("test.nzb", "<nzb></nzb>")
        .await
        .expect("append_nzb should succeed against the mock");
    assert_eq!(
        nzb_id, 42,
        "append_nzb should return the fixture NZBID (42), got {nzb_id}",
    );
}

#[tokio::test]
async fn append_nzb_with_empty_content_returns_an_error() {
    // The mock returns NZBID 0 for an empty NZB body. The client must treat
    // `nzb_id <= 0` as failure (Err), which is what distinguishes `> 0` from
    // the `>= 0` mutant — the mutant would return `Ok(0)` here.
    let (_server, client) = setup().await;
    let error = client
        .append_nzb("empty.nzb", "")
        .await
        .expect_err("append_nzb with an empty body should fail with BadStatus");
    assert!(
        matches!(error, ClientError::BadStatus { .. }),
        "expected BadStatus for a zero NZBID, got {error:?}",
    );
}

// ---- Queue control endpoints (cover edit_queue + derived helpers) ----

#[tokio::test]
async fn edit_queue_returns_true() {
    let (_server, client) = setup().await;
    let value = client
        .edit_queue("GroupPause", 0, "", &[1])
        .await
        .expect("edit_queue should succeed against the mock");
    assert_eq!(
        value, true,
        "edit_queue should return the fixture true value, got {value}",
    );
}

#[tokio::test]
async fn pause_group_returns_true() {
    let (_server, client) = setup().await;
    let value = client
        .pause_group(1)
        .await
        .expect("pause_group should succeed against the mock");
    assert_eq!(
        value, true,
        "pause_group should return the fixture true value, got {value}",
    );
}

#[tokio::test]
async fn resume_group_returns_true() {
    let (_server, client) = setup().await;
    let value = client
        .resume_group(1)
        .await
        .expect("resume_group should succeed against the mock");
    assert_eq!(
        value, true,
        "resume_group should return the fixture true value, got {value}",
    );
}

#[tokio::test]
async fn delete_group_returns_true() {
    let (_server, client) = setup().await;
    let value = client
        .delete_group(1)
        .await
        .expect("delete_group should succeed against the mock");
    assert_eq!(
        value, true,
        "delete_group should return the fixture true value, got {value}",
    );
}

// ---- Global download control (cover rpc helper for single-word methods) ----

#[tokio::test]
async fn pause_download_returns_paused_string() {
    let (_server, client) = setup().await;
    let value = client
        .pause_download()
        .await
        .expect("pause_download should succeed against the mock");
    assert_eq!(
        value, "paused",
        "pause_download should return the fixture string, got {value}",
    );
}

#[tokio::test]
async fn resume_download_returns_resumed_string() {
    let (_server, client) = setup().await;
    let value = client
        .resume_download()
        .await
        .expect("resume_download should succeed against the mock");
    assert_eq!(
        value, "resumed",
        "resume_download should return the fixture string, got {value}",
    );
}

#[tokio::test]
async fn scan_returns_ok_string() {
    let (_server, client) = setup().await;
    let value = client
        .scan()
        .await
        .expect("scan should succeed against the mock");
    assert_eq!(
        value, "ok",
        "scan should return the fixture string, got {value}",
    );
}

// ---- Auth rejection (proves methods actually contact the server) ----

#[tokio::test]
async fn rejects_wrong_password() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let endpoint = format!("{}/jsonrpc", server.base_url());
    let client = NzbgetClient::new(endpoint, USERNAME, "wrong-password");

    let error = client
        .status()
        .await
        .expect_err("a wrong password should be rejected by the mock");
    assert!(
        matches!(error, ClientError::BadStatus { .. }),
        "expected BadStatus for an unauthorised request, got {error:?}",
    );
}

#[tokio::test]
async fn rejects_wrong_password_on_append() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let endpoint = format!("{}/jsonrpc", server.base_url());
    let client = NzbgetClient::new(endpoint, USERNAME, "wrong-password");

    let error = client
        .append_nzb("test.nzb", "<nzb></nzb>")
        .await
        .expect_err("a wrong password should be rejected on append");
    assert!(
        matches!(error, ClientError::BadStatus { .. }),
        "expected BadStatus for an unauthorised append, got {error:?}",
    );
}
