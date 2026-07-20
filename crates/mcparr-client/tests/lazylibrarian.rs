//! Value-asserting integration tests for [`LazyLibrarianClient`].
//!
//! `LazyLibrarian` is served by the mock under the `/lazylibrarian/api` path,
//! so the client's `base_url` must include the `/lazylibrarian` suffix so that
//! requests land on the right handler.
//!
//! Each test asserts on a distinctive field of the returned value so that a
//! `Ok(Value::Null)` / `Ok(String::new())` mutation would fail.

use mcparr_client::ClientError;
use mcparr_client::LazyLibrarianClient;
use mcparr_dev_mock::MockServer;

const API_KEY: &str = "test-api-key";

/// Build a client pointed at the mock's `LazyLibrarian` handler. The mock
/// mounts `LazyLibrarian` under `/lazylibrarian/api`. The client appends a
/// relative `api` path to the base URL, so the base URL must include the
/// `/lazylibrarian/` suffix (with trailing slash) so that the join resolves
/// to `/lazylibrarian/api` rather than replacing the last segment.
async fn setup() -> (MockServer, LazyLibrarianClient) {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let base = format!("{}/lazylibrarian/", server.base_url());
    let client = LazyLibrarianClient::new(base, API_KEY);
    (server, client)
}

// ---- Read-only commands (cover get_json helper + each public method) ----

#[tokio::test]
async fn get_index_returns_authors() {
    let (_server, client) = setup().await;
    let value = client
        .get_index()
        .await
        .expect("get_index should succeed against the mock");
    assert_eq!(
        value[0]["AuthorName"], "Test Author",
        "get_index should return the fixture author name, got {value}",
    );
}

#[tokio::test]
async fn get_version_returns_version() {
    let (_server, client) = setup().await;
    let value = client
        .get_version()
        .await
        .expect("get_version should succeed against the mock");
    assert_eq!(
        value["version"], "1.0.0",
        "get_version should return the fixture version, got {value}",
    );
}

#[tokio::test]
async fn get_all_books_returns_books() {
    let (_server, client) = setup().await;
    let value = client
        .get_all_books()
        .await
        .expect("get_all_books should succeed against the mock");
    assert_eq!(
        value[0]["BookName"], "Test Book",
        "get_all_books should return the fixture book name, got {value}",
    );
}

#[tokio::test]
async fn get_wanted_returns_wanted_books() {
    let (_server, client) = setup().await;
    let value = client
        .get_wanted()
        .await
        .expect("get_wanted should succeed against the mock");
    assert_eq!(
        value[0]["BookName"], "Wanted Book",
        "get_wanted should return the fixture wanted book name, got {value}",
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
        value[0]["Status"], "Done",
        "get_history should return the fixture status, got {value}",
    );
}

#[tokio::test]
async fn get_magazines_returns_magazines() {
    let (_server, client) = setup().await;
    let value = client
        .get_magazines()
        .await
        .expect("get_magazines should succeed against the mock");
    assert_eq!(
        value[0]["Title"], "Test Mag",
        "get_magazines should return the fixture magazine title, got {value}",
    );
}

#[tokio::test]
async fn get_snatched_returns_snatched_books() {
    let (_server, client) = setup().await;
    let value = client
        .get_snatched()
        .await
        .expect("get_snatched should succeed against the mock");
    assert_eq!(
        value[0]["Title"], "Snatched Book",
        "get_snatched should return the fixture title, got {value}",
    );
}

#[tokio::test]
async fn show_stats_returns_stats() {
    let (_server, client) = setup().await;
    let value = client
        .show_stats()
        .await
        .expect("show_stats should succeed against the mock");
    assert_eq!(
        value["total_books"], 10,
        "show_stats should return the fixture total_books, got {value}",
    );
}

#[tokio::test]
async fn search_item_returns_results() {
    let (_server, client) = setup().await;
    let value = client
        .search_item("test")
        .await
        .expect("search_item should succeed against the mock");
    assert_eq!(
        value[0]["Title"], "Search Result",
        "search_item should return the fixture title, got {value}",
    );
}

// ---- Mutating commands (text — cover get_text helper + each public method) ----

#[tokio::test]
async fn add_author_returns_ok_text() {
    let (_server, client) = setup().await;
    let text = client
        .add_author("Neil Gaiman")
        .await
        .expect("add_author should succeed against the mock");
    assert_eq!(
        text, "OK",
        "add_author should return the fixture OK text, got {text}",
    );
}

#[tokio::test]
async fn queue_book_returns_ok_text() {
    let (_server, client) = setup().await;
    let text = client
        .queue_book("1")
        .await
        .expect("queue_book should succeed against the mock");
    assert_eq!(
        text, "OK",
        "queue_book should return the fixture OK text, got {text}",
    );
}

#[tokio::test]
async fn force_book_search_returns_ok_text() {
    let (_server, client) = setup().await;
    let text = client
        .force_book_search()
        .await
        .expect("force_book_search should succeed against the mock");
    assert_eq!(
        text, "OK",
        "force_book_search should return the fixture OK text, got {text}",
    );
}

#[tokio::test]
async fn refresh_author_returns_ok_text() {
    let (_server, client) = setup().await;
    let text = client
        .refresh_author("Neil Gaiman")
        .await
        .expect("refresh_author should succeed against the mock");
    assert_eq!(
        text, "OK",
        "refresh_author should return the fixture OK text, got {text}",
    );
}

#[tokio::test]
async fn restart_returns_ok_text() {
    let (_server, client) = setup().await;
    let text = client
        .restart()
        .await
        .expect("restart should succeed against the mock");
    assert_eq!(
        text, "OK",
        "restart should return the fixture OK text, got {text}",
    );
}

// ---- Auth rejection (proves methods actually contact the server) ----

#[tokio::test]
async fn rejects_a_wrong_api_key() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let base = format!("{}/lazylibrarian/", server.base_url());
    let client = LazyLibrarianClient::new(base, "wrong-key");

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
    let base = format!("{}/lazylibrarian/", server.base_url());
    let client = LazyLibrarianClient::new(base, "wrong-key");

    let error = client
        .restart()
        .await
        .expect_err("a wrong API key should be rejected on a text command");
    assert!(
        matches!(error, ClientError::BadStatus { .. }),
        "expected BadStatus for an unauthorised text command, got {error:?}",
    );
}
