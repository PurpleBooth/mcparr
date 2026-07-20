//! Value-asserting integration tests for [`MylarClient`].
//!
//! `Mylar3` is served by the mock under the `/mylar/api` path. The client
//! appends a relative `api` path to its base URL, so the base URL must include
//! the `/mylar/` suffix (with trailing slash) for the join to resolve to
//! `/mylar/api`.
//!
//! Each test asserts on a distinctive field of the returned value so that a
//! `Ok(Value::Null)` / `Ok(String::new())` mutation would fail.

use mcparr_client::ClientError;
use mcparr_client::MylarClient;
use mcparr_dev_mock::MockServer;

const API_KEY: &str = "test-api-key";

async fn setup() -> (MockServer, MylarClient) {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let base = format!("{}/mylar/", server.base_url());
    let client = MylarClient::new(base, API_KEY);
    (server, client)
}

// ---- Read-only commands (cover get_json helper + each public method) ----

#[tokio::test]
async fn get_index_returns_comics() {
    let (_server, client) = setup().await;
    let value = client
        .get_index()
        .await
        .expect("get_index should succeed against the mock");
    assert_eq!(
        value[0]["ComicName"], "Test Comic",
        "get_index should return the fixture comic name, got {value}",
    );
}

#[tokio::test]
async fn get_comic_returns_comic_details() {
    let (_server, client) = setup().await;
    let value = client
        .get_comic("1")
        .await
        .expect("get_comic should succeed against the mock");
    assert_eq!(
        value["ComicName"], "Test Comic",
        "get_comic should return the fixture comic name, got {value}",
    );
}

#[tokio::test]
async fn get_issues_returns_issues_list() {
    let (_server, client) = setup().await;
    let value = client
        .get_issues("1")
        .await
        .expect("get_issues should succeed against the mock");
    assert_eq!(
        value[0]["Issue_Number"], "1",
        "get_issues should return the fixture issue number, got {value}",
    );
}

#[tokio::test]
async fn get_wanted_returns_wanted_comics() {
    let (_server, client) = setup().await;
    let value = client
        .get_wanted()
        .await
        .expect("get_wanted should succeed against the mock");
    assert_eq!(
        value[0]["ComicName"], "Wanted Comic",
        "get_wanted should return the fixture wanted comic name, got {value}",
    );
}

#[tokio::test]
async fn get_history_returns_history_entries() {
    let (_server, client) = setup().await;
    let value = client
        .get_history()
        .await
        .expect("get_history should succeed against the mock");
    assert_eq!(
        value[0]["Status"], "Downloaded",
        "get_history should return the fixture status, got {value}",
    );
}

#[tokio::test]
async fn get_logs_returns_log_entries() {
    let (_server, client) = setup().await;
    let value = client
        .get_logs()
        .await
        .expect("get_logs should succeed against the mock");
    assert_eq!(
        value[0]["level"], "INFO",
        "get_logs should return the fixture log level, got {value}",
    );
}

#[tokio::test]
async fn searchit_returns_search_results() {
    let (_server, client) = setup().await;
    let value = client
        .searchit("batman")
        .await
        .expect("searchit should succeed against the mock");
    assert_eq!(
        value[0]["ComicID"], "99",
        "searchit should return the fixture ComicID, got {value}",
    );
}

// ---- Mutating commands (text — cover get_text helper + each public method) ----

#[tokio::test]
async fn add_comic_returns_ok_text() {
    let (_server, client) = setup().await;
    let text = client
        .add_comic("1")
        .await
        .expect("add_comic should succeed against the mock");
    assert_eq!(
        text, "OK",
        "add_comic should return the fixture OK text, got {text}",
    );
}

#[tokio::test]
async fn queue_comic_returns_ok_text() {
    let (_server, client) = setup().await;
    let text = client
        .queue_comic("1")
        .await
        .expect("queue_comic should succeed against the mock");
    assert_eq!(
        text, "OK",
        "queue_comic should return the fixture OK text, got {text}",
    );
}

#[tokio::test]
async fn force_search_returns_ok_text() {
    let (_server, client) = setup().await;
    let text = client
        .force_search()
        .await
        .expect("force_search should succeed against the mock");
    assert_eq!(
        text, "OK",
        "force_search should return the fixture OK text, got {text}",
    );
}

#[tokio::test]
async fn refresh_comic_returns_ok_text() {
    let (_server, client) = setup().await;
    let text = client
        .refresh_comic("1")
        .await
        .expect("refresh_comic should succeed against the mock");
    assert_eq!(
        text, "OK",
        "refresh_comic should return the fixture OK text, got {text}",
    );
}

// ---- Auth rejection (proves methods actually contact the server) ----

#[tokio::test]
async fn rejects_a_wrong_api_key() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let base = format!("{}/mylar/", server.base_url());
    let client = MylarClient::new(base, "wrong-key");

    let error = client
        .get_index()
        .await
        .expect_err("a wrong API key should be rejected by the mock");
    assert!(
        matches!(error, ClientError::BadStatus { .. }),
        "expected BadStatus for an unauthorised request, got {error:?}",
    );
}

#[tokio::test]
async fn rejects_a_wrong_api_key_on_text_command() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let base = format!("{}/mylar/", server.base_url());
    let client = MylarClient::new(base, "wrong-key");

    let error = client
        .force_search()
        .await
        .expect_err("a wrong API key should be rejected on a text command");
    assert!(
        matches!(error, ClientError::BadStatus { .. }),
        "expected BadStatus for an unauthorised text command, got {error:?}",
    );
}
