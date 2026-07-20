//! Value-asserting integration tests for the `SABnzbd` client.
//!
//! The existing `integration.rs::sabnzbd` tests cover the happy path but only
//! assert `is_ok()` on most methods, so `Ok(Value::Null)` / `Ok(())` /
//! `Ok("xyzzy")` mutations survive. These tests assert on distinctive fixture
//! fields so a default-return mutation fails.

use mcparr_client::SabnzbdClient;
use mcparr_dev_mock::MockServer;

/// The single `API` key accepted by the mock.
const API_KEY: &str = "test-api-key";

/// Build an authenticated client against a fresh mock server.
async fn setup() -> (MockServer, SabnzbdClient) {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = SabnzbdClient::new(server.base_url(), API_KEY);
    (server, client)
}

// ---------------------------------------------------------------------------
// JSON-returning endpoints — assert on a distinctive fixture field so an
// `Ok(Value::Null)` (Default::default()) mutation fails.
// ---------------------------------------------------------------------------

#[tokio::test]
async fn get_history_returns_completed_slot() {
    let (_server, client) = setup().await;
    let value = client
        .get_history()
        .await
        .expect("get_history should succeed against the mock");
    assert_eq!(
        value["history"]["slots"][0]["status"], "Completed",
        "get_history should return the fixture slot status, got {value}",
    );
}

#[tokio::test]
async fn get_server_stats_returns_total() {
    let (_server, client) = setup().await;
    let value = client
        .get_server_stats()
        .await
        .expect("get_server_stats should succeed against the mock");
    assert_eq!(
        value["total"], 10_737_418_240_u64,
        "get_server_stats should return the fixture total, got {value}",
    );
}

#[tokio::test]
async fn get_full_status_returns_speed() {
    let (_server, client) = setup().await;
    let value = client
        .get_full_status()
        .await
        .expect("get_full_status should succeed against the mock");
    assert_eq!(
        value["status"]["speed"], "2.4 MB/s",
        "get_full_status should return the fixture speed, got {value}",
    );
}

#[tokio::test]
async fn get_version_returns_version_string() {
    let (_server, client) = setup().await;
    let value = client
        .get_version()
        .await
        .expect("get_version should succeed against the mock");
    assert_eq!(
        value["version"], "4.2.3",
        "get_version should return the fixture version, got {value}",
    );
}

#[tokio::test]
async fn get_config_returns_misc_section() {
    let (_server, client) = setup().await;
    let value = client
        .get_config()
        .await
        .expect("get_config should succeed against the mock");
    assert!(
        value["config"]["misc"].is_object(),
        "get_config should include a config.misc object, got {value}",
    );
}

#[tokio::test]
async fn delete_job_returns_status_true() {
    let (_server, client) = setup().await;
    let value = client
        .delete_job("SABnzbd_nzo_abc123")
        .await
        .expect("delete_job should succeed against the mock");
    assert_eq!(
        value["status"], true,
        "delete_job should return status true, got {value}",
    );
}

#[tokio::test]
async fn retry_job_returns_status_true() {
    let (_server, client) = setup().await;
    let value = client
        .retry_job("SABnzbd_nzo_abc123")
        .await
        .expect("retry_job should succeed against the mock");
    assert_eq!(
        value["status"], true,
        "retry_job should return status true, got {value}",
    );
}

#[tokio::test]
async fn set_speed_limit_returns_status_true() {
    let (_server, client) = setup().await;
    let value = client
        .set_speed_limit("100")
        .await
        .expect("set_speed_limit should succeed against the mock");
    assert_eq!(
        value["status"], true,
        "set_speed_limit should return status true, got {value}",
    );
}

#[tokio::test]
async fn toggle_pause_returns_nzo_id() {
    let (_server, client) = setup().await;
    let value = client
        .toggle_pause("SABnzbd_nzo_abc123")
        .await
        .expect("toggle_pause should succeed against the mock");
    assert_eq!(
        value["status"], true,
        "toggle_pause should return status true, got {value}",
    );
    assert_eq!(
        value["nzo_id"], "SABnzbd_nzo_abc123",
        "toggle_pause should return the fixture nzo_id, got {value}",
    );
}

#[tokio::test]
async fn change_complete_action_returns_status_true() {
    let (_server, client) = setup().await;
    let value = client
        .change_complete_action("0")
        .await
        .expect("change_complete_action should succeed against the mock");
    assert_eq!(
        value["status"], true,
        "change_complete_action should return status true, got {value}",
    );
}

#[tokio::test]
async fn purge_queue_returns_status_true() {
    let (_server, client) = setup().await;
    let value = client
        .purge_queue()
        .await
        .expect("purge_queue should succeed against the mock");
    assert_eq!(
        value["status"], true,
        "purge_queue should return status true, got {value}",
    );
}

#[tokio::test]
async fn restart_repair_returns_status_true() {
    let (_server, client) = setup().await;
    let value = client
        .restart_repair()
        .await
        .expect("restart_repair should succeed against the mock");
    assert_eq!(
        value["status"], true,
        "restart_repair should return status true, got {value}",
    );
}

#[tokio::test]
async fn shutdown_restart_returns_status_true() {
    let (_server, client) = setup().await;
    let value = client
        .shutdown_restart()
        .await
        .expect("shutdown_restart should succeed against the mock");
    assert_eq!(
        value["status"], true,
        "shutdown_restart should return status true, got {value}",
    );
}

// ---------------------------------------------------------------------------
// String-returning endpoint — assert non-empty AND not the mutant sentinel.
// ---------------------------------------------------------------------------

#[tokio::test]
async fn add_nzb_returns_a_real_nzo_id() {
    let (_server, client) = setup().await;
    let nzo_id = client
        .add_nzb("https://example.com/test.nzb")
        .await
        .expect("add_nzb should succeed against the mock");
    assert!(
        !nzo_id.is_empty(),
        "add_nzb should return a non-empty nzo_id, got empty string",
    );
    assert_ne!(
        nzo_id, "xyzzy",
        "add_nzb should return the real fixture nzo_id, not the mutant sentinel 'xyzzy', got: {nzo_id}",
    );
    assert_eq!(
        nzo_id, "SABnzbd_nzo_newjob",
        "add_nzb should return the exact fixture nzo_id, got: {nzo_id}",
    );
}

// ---------------------------------------------------------------------------
// Ok(())-returning endpoints — the Ok(()) mutation is only killable by
// confirming the method actually contacts the server. The mock returns 200
// (with an error body) for wrong keys, so a wrong-key test doesn't trigger
// BadStatus. Instead, point the client at a closed port: the real code
// returns a transport error, the Ok(()) mutant returns Ok(()).
// ---------------------------------------------------------------------------

#[tokio::test]
async fn pause_queue_contacts_the_server() {
    // Positive case passes Ok(()); the kill is the unreachable-upstream case.
    let (_server, client) = setup().await;
    client
        .pause_queue()
        .await
        .expect("pause_queue should succeed against the mock");

    let client = SabnzbdClient::new("http://127.0.0.1:1", API_KEY);
    let error = client
        .pause_queue()
        .await
        .expect_err("pause_queue against a closed port should fail");
    assert!(
        matches!(error, mcparr_client::ClientError::Http(_)),
        "pause_queue against an unreachable upstream must return a transport error, got: {error:?}",
    );
}

#[tokio::test]
async fn resume_queue_contacts_the_server() {
    let client = SabnzbdClient::new("http://127.0.0.1:1", API_KEY);
    let error = client
        .resume_queue()
        .await
        .expect_err("resume_queue against a closed port should fail");
    assert!(
        matches!(error, mcparr_client::ClientError::Http(_)),
        "resume_queue against an unreachable upstream must return a transport error, got: {error:?}",
    );
}
