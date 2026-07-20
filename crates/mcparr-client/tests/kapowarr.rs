//! Value-asserting integration tests for [`KapowarrClient`].
//!
//! Each test calls a public method against the in-process mock server and
//! asserts on a distinctive field of the returned `JSON` so that an
//! `Ok(Value::Null)` mutation would fail the test.

use mcparr_client::ClientError;
use mcparr_client::KapowarrClient;
use mcparr_dev_mock::MockServer;

const API_KEY: &str = "test-api-key";

async fn setup() -> (MockServer, KapowarrClient) {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = KapowarrClient::new(server.base_url(), API_KEY);
    (server, client)
}

// ---- Read-only endpoints (cover get_result helper + each public method) ----

#[tokio::test]
async fn list_volumes_returns_a_non_empty_array() {
    let (_server, client) = setup().await;
    let value = client
        .list_volumes()
        .await
        .expect("list_volumes should succeed against the mock");
    assert_eq!(
        value[0]["title"], "Test Volume",
        "list_volumes should return the fixture volume title, got {value}",
    );
}

#[tokio::test]
async fn search_volumes_returns_matching_results() {
    let (_server, client) = setup().await;
    let value = client
        .search_volumes("batman")
        .await
        .expect("search_volumes should succeed against the mock");
    assert_eq!(
        value[0]["comicvine_id"], 1234,
        "search_volumes should return the fixture comicvine_id, got {value}",
    );
}

#[tokio::test]
async fn get_volume_returns_volume_details() {
    let (_server, client) = setup().await;
    let value = client
        .get_volume(1)
        .await
        .expect("get_volume should succeed against the mock");
    assert_eq!(
        value["title"], "Test Volume",
        "get_volume should return the fixture title, got {value}",
    );
}

#[tokio::test]
async fn volume_stats_returns_counts() {
    let (_server, client) = setup().await;
    let value = client
        .volume_stats()
        .await
        .expect("volume_stats should succeed against the mock");
    assert_eq!(
        value["volumes"], 1,
        "volume_stats should return the fixture volume count, got {value}",
    );
}

#[tokio::test]
async fn get_issue_returns_issue_details() {
    let (_server, client) = setup().await;
    let value = client
        .get_issue(1)
        .await
        .expect("get_issue should succeed against the mock");
    assert_eq!(
        value["number"], 1,
        "get_issue should return the fixture issue number, got {value}",
    );
}

#[tokio::test]
async fn search_cv_returns_comicvine_results() {
    let (_server, client) = setup().await;
    let value = client
        .search_cv("batman")
        .await
        .expect("search_cv should succeed against the mock");
    assert_eq!(
        value[0]["comicvine_id"], 1234,
        "search_cv should return the fixture comicvine_id, got {value}",
    );
}

#[tokio::test]
async fn list_credentials_returns_credentials_list() {
    let (_server, client) = setup().await;
    let value = client
        .list_credentials()
        .await
        .expect("list_credentials should succeed against the mock");
    assert_eq!(
        value[0]["source"], "comicvine",
        "list_credentials should return the fixture source, got {value}",
    );
}

#[tokio::test]
async fn list_tasks_returns_task_list() {
    let (_server, client) = setup().await;
    let value = client
        .list_tasks()
        .await
        .expect("list_tasks should succeed against the mock");
    assert_eq!(
        value[0]["name"], "library_scan",
        "list_tasks should return the fixture task name, got {value}",
    );
}

#[tokio::test]
async fn task_history_returns_history_entries() {
    let (_server, client) = setup().await;
    let value = client
        .task_history()
        .await
        .expect("task_history should succeed against the mock");
    assert_eq!(
        value[0]["task"], "library_scan",
        "task_history should return the fixture task name, got {value}",
    );
}

#[tokio::test]
async fn task_planning_returns_planning_entries() {
    let (_server, client) = setup().await;
    let value = client
        .task_planning()
        .await
        .expect("task_planning should succeed against the mock");
    assert_eq!(
        value[0]["next_run"], "2024-01-01",
        "task_planning should return the fixture next_run, got {value}",
    );
}

#[tokio::test]
async fn about_returns_version_info() {
    let (_server, client) = setup().await;
    let value = client
        .about()
        .await
        .expect("about should succeed against the mock");
    assert_eq!(
        value["version"], "1.0.0",
        "about should return the fixture version, got {value}",
    );
}

#[tokio::test]
async fn root_folders_returns_folder_list() {
    let (_server, client) = setup().await;
    let value = client
        .root_folders()
        .await
        .expect("root_folders should succeed against the mock");
    assert_eq!(
        value[0]["folder"], "/comics",
        "root_folders should return the fixture folder, got {value}",
    );
}

#[tokio::test]
async fn activity_queue_returns_queue_entries() {
    let (_server, client) = setup().await;
    let value = client
        .activity_queue()
        .await
        .expect("activity_queue should succeed against the mock");
    assert_eq!(
        value[0]["status"], "running",
        "activity_queue should return the fixture status, got {value}",
    );
}

#[tokio::test]
async fn activity_history_returns_history_entries() {
    let (_server, client) = setup().await;
    let value = client
        .activity_history()
        .await
        .expect("activity_history should succeed against the mock");
    assert_eq!(
        value[0]["status"], "completed",
        "activity_history should return the fixture status, got {value}",
    );
}

#[tokio::test]
async fn blocklist_returns_blocklist_entries() {
    let (_server, client) = setup().await;
    let value = client
        .blocklist()
        .await
        .expect("blocklist should succeed against the mock");
    assert_eq!(
        value[0]["reason"], "corrupt",
        "blocklist should return the fixture reason, got {value}",
    );
}

// ---- Mutating endpoints (cover send_result helper + each public method) ----

#[tokio::test]
async fn check_auth_returns_authenticated_true() {
    let (_server, client) = setup().await;
    let value = client
        .check_auth()
        .await
        .expect("check_auth should succeed against the mock");
    assert_eq!(
        value["authenticated"], true,
        "check_auth should return authenticated=true, got {value}",
    );
}

#[tokio::test]
async fn add_volume_returns_added_volume() {
    let (_server, client) = setup().await;
    let value = client
        .add_volume(1234, 1)
        .await
        .expect("add_volume should succeed against the mock");
    assert_eq!(
        value["title"], "Added Volume",
        "add_volume should return the fixture added title, got {value}",
    );
}

#[tokio::test]
async fn delete_volume_returns_deleted_true() {
    let (_server, client) = setup().await;
    let value = client
        .delete_volume(1, false)
        .await
        .expect("delete_volume should succeed against the mock");
    assert_eq!(
        value["deleted"], true,
        "delete_volume should return deleted=true, got {value}",
    );
}

#[tokio::test]
async fn refresh_volume_returns_queued_status() {
    let (_server, client) = setup().await;
    let value = client
        .refresh_volume(1)
        .await
        .expect("refresh_volume should succeed against the mock");
    assert_eq!(
        value["status"], "queued",
        "refresh_volume should return status=queued, got {value}",
    );
}

#[tokio::test]
async fn search_volume_returns_queued_status() {
    let (_server, client) = setup().await;
    let value = client
        .search_volume(1)
        .await
        .expect("search_volume should succeed against the mock");
    assert_eq!(
        value["status"], "queued",
        "search_volume should return status=queued, got {value}",
    );
}

#[tokio::test]
async fn regenerate_api_key_returns_new_key() {
    let (_server, client) = setup().await;
    let value = client
        .regenerate_api_key()
        .await
        .expect("regenerate_api_key should succeed against the mock");
    assert_eq!(
        value["api_key"], "new-key-value",
        "regenerate_api_key should return the fixture key, got {value}",
    );
}

// ---- Auth rejection (proves methods actually contact the server) ----

#[tokio::test]
async fn rejects_a_wrong_api_key() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = KapowarrClient::new(server.base_url(), "wrong-key");

    let error = client
        .list_volumes()
        .await
        .expect_err("a wrong API key should be rejected by the mock");
    assert!(
        matches!(error, ClientError::BadStatus { .. }),
        "expected BadStatus for an unauthorised request, got {error:?}",
    );
}

#[tokio::test]
async fn rejects_a_wrong_api_key_on_post() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = KapowarrClient::new(server.base_url(), "wrong-key");

    let error = client
        .check_auth()
        .await
        .expect_err("a wrong API key should be rejected on POST too");
    assert!(
        matches!(error, ClientError::BadStatus { .. }),
        "expected BadStatus for an unauthorised POST, got {error:?}",
    );
}
