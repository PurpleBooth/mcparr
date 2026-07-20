//! Value-asserting integration tests for [`OverseerrClient`].
//!
//! `Overseerr` / `Seerr` / `Jellyseerr` all expose the same `/api/v1` `REST`
//! surface and authenticate with an `X-Api-Key` header.
//!
//! Each test asserts on a distinctive field of the returned `JSON` so that an
//! `Ok(Value::Null)` / `Ok(())` mutation would fail.

use mcparr_client::ClientError;
use mcparr_client::OverseerrClient;
use mcparr_dev_mock::MockServer;

const API_KEY: &str = "test-api-key";

async fn setup() -> (MockServer, OverseerrClient) {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = OverseerrClient::new(server.base_url(), API_KEY);
    (server, client)
}

// ---- Query endpoints (cover get_json / get_authenticated + each method) ----

#[tokio::test]
async fn status_returns_version() {
    let (_server, client) = setup().await;
    let value = client
        .status()
        .await
        .expect("status should succeed against the mock");
    assert_eq!(
        value["version"], "1.0.0",
        "status should return the fixture version, got {value}",
    );
}

#[tokio::test]
async fn requests_returns_results() {
    let (_server, client) = setup().await;
    let value = client
        .requests()
        .await
        .expect("requests should succeed against the mock");
    assert_eq!(
        value["results"][0]["type"], "movie",
        "requests should return the fixture type, got {value}",
    );
}

#[tokio::test]
async fn request_count_returns_total() {
    let (_server, client) = setup().await;
    let value = client
        .request_count()
        .await
        .expect("request_count should succeed against the mock");
    assert_eq!(
        value["total"], 5,
        "request_count should return the fixture total, got {value}",
    );
}

#[tokio::test]
async fn search_returns_results() {
    let (_server, client) = setup().await;
    let value = client
        .search("test")
        .await
        .expect("search should succeed against the mock");
    assert_eq!(
        value["results"][0]["title"], "Result",
        "search should return the fixture title, got {value}",
    );
}

#[tokio::test]
async fn discover_movies_returns_results() {
    let (_server, client) = setup().await;
    let value = client
        .discover_movies()
        .await
        .expect("discover_movies should succeed against the mock");
    assert_eq!(
        value["results"][0]["title"], "Movie",
        "discover_movies should return the fixture title, got {value}",
    );
}

#[tokio::test]
async fn discover_tv_returns_results() {
    let (_server, client) = setup().await;
    let value = client
        .discover_tv()
        .await
        .expect("discover_tv should succeed against the mock");
    assert_eq!(
        value["results"][0]["name"], "Show",
        "discover_tv should return the fixture name, got {value}",
    );
}

#[tokio::test]
async fn discover_trending_returns_results() {
    let (_server, client) = setup().await;
    let value = client
        .discover_trending()
        .await
        .expect("discover_trending should succeed against the mock");
    assert_eq!(
        value["results"][0]["title"], "Trending",
        "discover_trending should return the fixture title, got {value}",
    );
}

#[tokio::test]
async fn get_movie_returns_movie_details() {
    let (_server, client) = setup().await;
    let value = client
        .get_movie(1)
        .await
        .expect("get_movie should succeed against the mock");
    assert_eq!(
        value["title"], "Test Movie",
        "get_movie should return the fixture title, got {value}",
    );
}

#[tokio::test]
async fn get_tv_returns_tv_details() {
    let (_server, client) = setup().await;
    let value = client
        .get_tv(1)
        .await
        .expect("get_tv should succeed against the mock");
    assert_eq!(
        value["name"], "Test Show",
        "get_tv should return the fixture name, got {value}",
    );
}

#[tokio::test]
async fn get_person_returns_person_details() {
    let (_server, client) = setup().await;
    let value = client
        .get_person(1)
        .await
        .expect("get_person should succeed against the mock");
    assert_eq!(
        value["name"], "Test Person",
        "get_person should return the fixture name, got {value}",
    );
}

#[tokio::test]
async fn media_returns_media_list() {
    let (_server, client) = setup().await;
    let value = client
        .media()
        .await
        .expect("media should succeed against the mock");
    assert_eq!(
        value["results"][0]["mediaType"], "movie",
        "media should return the fixture mediaType, got {value}",
    );
}

#[tokio::test]
async fn users_returns_user_list() {
    let (_server, client) = setup().await;
    let value = client
        .users()
        .await
        .expect("users should succeed against the mock");
    assert_eq!(
        value["results"][0]["username"], "user",
        "users should return the fixture username, got {value}",
    );
}

#[tokio::test]
async fn main_settings_returns_application_url() {
    let (_server, client) = setup().await;
    let value = client
        .main_settings()
        .await
        .expect("main_settings should succeed against the mock");
    assert_eq!(
        value["applicationUrl"], "https://example.com",
        "main_settings should return the fixture applicationUrl, got {value}",
    );
}

// ---- Mutating endpoints (cover post_json / delete helpers + each method) ----

#[tokio::test]
async fn submit_request_returns_pending_status() {
    let (_server, client) = setup().await;
    let value = client
        .submit_request("movie", 1)
        .await
        .expect("submit_request should succeed against the mock");
    assert_eq!(
        value["status"], "pending",
        "submit_request should return the fixture status, got {value}",
    );
}

#[tokio::test]
async fn retry_request_returns_retrying_status() {
    let (_server, client) = setup().await;
    let value = client
        .retry_request(1)
        .await
        .expect("retry_request should succeed against the mock");
    assert_eq!(
        value["status"], "retrying",
        "retry_request should return the fixture status, got {value}",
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
        value["apiKey"], "new-key-value",
        "regenerate_api_key should return the fixture apiKey, got {value}",
    );
}

// ---- delete_request: returns () — needs a rejection test to prove contact ----

#[tokio::test]
async fn delete_request_rejects_a_wrong_api_key() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = OverseerrClient::new(server.base_url(), "wrong-key");

    let error = client
        .delete_request(1)
        .await
        .expect_err("a wrong API key should be rejected on delete_request");
    assert!(
        matches!(error, ClientError::BadStatus { .. }),
        "expected BadStatus for an unauthorised delete_request, got {error:?}",
    );
}

#[tokio::test]
async fn delete_request_succeeds_with_valid_key() {
    let (_server, client) = setup().await;
    client
        .delete_request(1)
        .await
        .expect("delete_request should succeed with a valid key");
}

// ---- Auth rejection (proves read/post methods actually contact the server) ----

#[tokio::test]
async fn rejects_a_wrong_api_key_on_get() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = OverseerrClient::new(server.base_url(), "wrong-key");

    let error = client
        .status()
        .await
        .expect_err("a wrong API key should be rejected by the mock");
    assert!(
        matches!(error, ClientError::BadStatus { .. }),
        "expected BadStatus for an unauthorised GET, got {error:?}",
    );
}

#[tokio::test]
async fn rejects_a_wrong_api_key_on_post() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = OverseerrClient::new(server.base_url(), "wrong-key");

    let error = client
        .submit_request("movie", 1)
        .await
        .expect_err("a wrong API key should be rejected on POST");
    assert!(
        matches!(error, ClientError::BadStatus { .. }),
        "expected BadStatus for an unauthorised POST, got {error:?}",
    );
}
