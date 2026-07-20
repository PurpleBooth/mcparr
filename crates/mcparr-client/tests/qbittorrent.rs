//! Value-asserting integration tests for the `qBittorrent` client.
//!
//! The existing `integration.rs::qbittorrent` tests cover the happy path but
//! only assert `is_ok()` on most methods, so `Ok(Value::Null)` / `Ok(())`
//! mutations survive. These tests assert on distinctive fixture fields so a
//! default-return mutation fails.

use mcparr_client::QbittorrentClient;
use mcparr_dev_mock::MockServer;

/// The single `API` key accepted by the mock (used as the login password).
const API_KEY: &str = "test-api-key";

/// Build a logged-in client against a fresh mock server.
async fn setup() -> (MockServer, QbittorrentClient) {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let mut client = QbittorrentClient::new(server.base_url());
    client
        .login("admin", API_KEY)
        .await
        .expect("login should succeed");
    (server, client)
}

// ---------------------------------------------------------------------------
// JSON-returning endpoints — assert on a distinctive fixture field so an
// `Ok(Value::Null)` (Default::default()) mutation fails.
// ---------------------------------------------------------------------------

#[tokio::test]
async fn get_torrent_properties_returns_save_path() {
    let (_server, client) = setup().await;
    let value = client
        .get_torrent_properties("a1b2c3d4e5f6")
        .await
        .expect("get_torrent_properties should succeed after login");
    assert_eq!(
        value["save_path"], "/downloads/tv",
        "get_torrent_properties should return the fixture save_path, got {value}",
    );
}

#[tokio::test]
async fn get_torrent_files_returns_an_array() {
    let (_server, client) = setup().await;
    let value = client
        .get_torrent_files("a1b2c3d4e5f6")
        .await
        .expect("get_torrent_files should succeed after login");
    assert!(
        value.is_array(),
        "get_torrent_files should return a JSON array, got {value}",
    );
    assert_eq!(
        value[0]["name"], "episode1.mkv",
        "the fixture file name should round-trip, got {value}",
    );
}

#[tokio::test]
async fn get_torrent_trackers_returns_tracker_url() {
    let (_server, client) = setup().await;
    let value = client
        .get_torrent_trackers("a1b2c3d4e5f6")
        .await
        .expect("get_torrent_trackers should succeed after login");
    assert_eq!(
        value[0]["url"], "https://tracker.example.com/announce",
        "get_torrent_trackers should return the fixture tracker url, got {value}",
    );
}

#[tokio::test]
async fn get_torrent_peers_returns_peers_object() {
    let (_server, client) = setup().await;
    let value = client
        .get_torrent_peers("a1b2c3d4e5f6")
        .await
        .expect("get_torrent_peers should succeed after login");
    assert!(
        value["peers"].is_object(),
        "get_torrent_peers should include a peers object, got {value}",
    );
}

#[tokio::test]
async fn get_categories_returns_category_map() {
    let (_server, client) = setup().await;
    let value = client
        .get_categories()
        .await
        .expect("get_categories should succeed after login");
    assert_eq!(
        value["tv"]["savePath"], "/downloads/tv",
        "get_categories should return the fixture category savePath, got {value}",
    );
}

#[tokio::test]
async fn get_transfer_info_returns_connection_status() {
    let (_server, client) = setup().await;
    let value = client
        .get_transfer_info()
        .await
        .expect("get_transfer_info should succeed after login");
    assert_eq!(
        value["connection_status"], "connected",
        "get_transfer_info should return the fixture connection_status, got {value}",
    );
}

#[tokio::test]
async fn get_speed_limits_mode_returns_a_number() {
    let (_server, client) = setup().await;
    let value = client
        .get_speed_limits_mode()
        .await
        .expect("get_speed_limits_mode should succeed after login");
    assert_eq!(
        value, 0,
        "get_speed_limits_mode should return the fixture value 0, got {value}",
    );
}

#[tokio::test]
async fn get_preferences_returns_web_ui_port() {
    let (_server, client) = setup().await;
    let value = client
        .get_preferences()
        .await
        .expect("get_preferences should succeed after login");
    assert_eq!(
        value["web_ui_port"], 8080,
        "get_preferences should return the fixture web_ui_port, got {value}",
    );
}

#[tokio::test]
async fn get_app_version_returns_version_string() {
    let (_server, client) = setup().await;
    let value = client
        .get_app_version()
        .await
        .expect("get_app_version should succeed after login");
    assert_eq!(
        value, "v4.6.2",
        "get_app_version should return the fixture version string, got {value}",
    );
}

#[tokio::test]
async fn get_app_webapi_version_returns_version_string() {
    let (_server, client) = setup().await;
    let value = client
        .get_app_webapi_version()
        .await
        .expect("get_app_webapi_version should succeed after login");
    assert_eq!(
        value, "2.10.0",
        "get_app_webapi_version should return the fixture webapi version, got {value}",
    );
}

#[tokio::test]
async fn get_build_info_returns_libtorrent_version() {
    let (_server, client) = setup().await;
    let value = client
        .get_build_info()
        .await
        .expect("get_build_info should succeed after login");
    assert_eq!(
        value["libtorrent"], "2.0.9.0",
        "get_build_info should return the fixture libtorrent version, got {value}",
    );
}

#[tokio::test]
async fn get_rss_items_returns_feed_title() {
    let (_server, client) = setup().await;
    let value = client
        .get_rss_items()
        .await
        .expect("get_rss_items should succeed after login");
    assert_eq!(
        value["tv-feeds"]["title"], "TV RSS Feed",
        "get_rss_items should return the fixture feed title, got {value}",
    );
}

#[tokio::test]
async fn search_returns_search_id() {
    let (_server, client) = setup().await;
    let value = client
        .search("test query", "all")
        .await
        .expect("search should succeed after login");
    assert_eq!(
        value["id"], 42,
        "search should return the fixture search id, got {value}",
    );
}

// ---------------------------------------------------------------------------
// Mutating endpoints returning Ok(()) — the Ok(()) mutation is only killable
// via a rejection test (no login → NotAuthenticated). Each test confirms the
// method actually contacts the server by asserting the NotAuthenticated error
// when unauthenticated.
// ---------------------------------------------------------------------------

#[tokio::test]
async fn pause_torrent_contacts_the_server() {
    let (_server, client) = setup().await;
    client
        .pause_torrent("a1b2c3d4e5f6")
        .await
        .expect("pause_torrent should succeed after login");
    // The positive case is Ok(()); the kill is the rejection below.
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = QbittorrentClient::new(server.base_url());
    let error = client
        .pause_torrent("a1b2c3d4e5f6")
        .await
        .expect_err("pause_torrent before login should return NotAuthenticated");
    assert!(
        matches!(error, mcparr_client::ClientError::NotAuthenticated),
        "expected NotAuthenticated for pause_torrent before login, got {error:?}",
    );
}

#[tokio::test]
async fn resume_torrent_contacts_the_server() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = QbittorrentClient::new(server.base_url());
    let error = client
        .resume_torrent("a1b2c3d4e5f6")
        .await
        .expect_err("resume_torrent before login should return NotAuthenticated");
    assert!(
        matches!(error, mcparr_client::ClientError::NotAuthenticated),
        "expected NotAuthenticated for resume_torrent before login, got {error:?}",
    );
}

#[tokio::test]
async fn delete_torrent_contacts_the_server() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = QbittorrentClient::new(server.base_url());
    let error = client
        .delete_torrent("a1b2c3d4e5f6")
        .await
        .expect_err("delete_torrent before login should return NotAuthenticated");
    assert!(
        matches!(error, mcparr_client::ClientError::NotAuthenticated),
        "expected NotAuthenticated for delete_torrent before login, got {error:?}",
    );
}

#[tokio::test]
async fn pause_all_contacts_the_server() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = QbittorrentClient::new(server.base_url());
    let error = client
        .pause_all_torrents()
        .await
        .expect_err("pause_all_torrents before login should return NotAuthenticated");
    assert!(
        matches!(error, mcparr_client::ClientError::NotAuthenticated),
        "expected NotAuthenticated for pause_all_torrents before login, got {error:?}",
    );
}

#[tokio::test]
async fn resume_all_contacts_the_server() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = QbittorrentClient::new(server.base_url());
    let error = client
        .resume_all_torrents()
        .await
        .expect_err("resume_all_torrents before login should return NotAuthenticated");
    assert!(
        matches!(error, mcparr_client::ClientError::NotAuthenticated),
        "expected NotAuthenticated for resume_all_torrents before login, got {error:?}",
    );
}

#[tokio::test]
async fn recheck_torrent_contacts_the_server() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = QbittorrentClient::new(server.base_url());
    let error = client
        .recheck_torrent("a1b2c3d4e5f6")
        .await
        .expect_err("recheck_torrent before login should return NotAuthenticated");
    assert!(
        matches!(error, mcparr_client::ClientError::NotAuthenticated),
        "expected NotAuthenticated for recheck_torrent before login, got {error:?}",
    );
}

#[tokio::test]
async fn reannounce_torrent_contacts_the_server() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = QbittorrentClient::new(server.base_url());
    let error = client
        .reannounce_torrent("a1b2c3d4e5f6")
        .await
        .expect_err("reannounce_torrent before login should return NotAuthenticated");
    assert!(
        matches!(error, mcparr_client::ClientError::NotAuthenticated),
        "expected NotAuthenticated for reannounce_torrent before login, got {error:?}",
    );
}

#[tokio::test]
async fn set_category_contacts_the_server() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = QbittorrentClient::new(server.base_url());
    let error = client
        .set_category("a1b2c3d4e5f6", "tv")
        .await
        .expect_err("set_category before login should return NotAuthenticated");
    assert!(
        matches!(error, mcparr_client::ClientError::NotAuthenticated),
        "expected NotAuthenticated for set_category before login, got {error:?}",
    );
}

#[tokio::test]
async fn add_category_contacts_the_server() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = QbittorrentClient::new(server.base_url());
    let error = client
        .add_category("tv", "/downloads/tv")
        .await
        .expect_err("add_category before login should return NotAuthenticated");
    assert!(
        matches!(error, mcparr_client::ClientError::NotAuthenticated),
        "expected NotAuthenticated for add_category before login, got {error:?}",
    );
}

#[tokio::test]
async fn toggle_speed_limits_contacts_the_server() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = QbittorrentClient::new(server.base_url());
    let error = client
        .toggle_speed_limits()
        .await
        .expect_err("toggle_speed_limits before login should return NotAuthenticated");
    assert!(
        matches!(error, mcparr_client::ClientError::NotAuthenticated),
        "expected NotAuthenticated for toggle_speed_limits before login, got {error:?}",
    );
}

#[tokio::test]
async fn torrent_action_contacts_the_server() {
    // `torrent_action` is the shared helper behind pause/resume/etc. Confirm
    // it surfaces NotAuthenticated before login.
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = QbittorrentClient::new(server.base_url());
    let error = client
        .pause_torrent("a1b2c3d4e5f6")
        .await
        .expect_err("torrent_action before login should return NotAuthenticated");
    assert!(
        matches!(error, mcparr_client::ClientError::NotAuthenticated),
        "expected NotAuthenticated for torrent_action before login, got {error:?}",
    );
}

// ---------------------------------------------------------------------------
// get_json / post_form — the shared transport helpers. Assert they actually
// return server data, not Value::Null.
// ---------------------------------------------------------------------------

#[tokio::test]
async fn get_json_returns_server_data() {
    let (_server, client) = setup().await;
    let value = client
        .get_json("/api/v2/app/version")
        .await
        .expect("get_json should succeed after login");
    assert_eq!(
        value, "v4.6.2",
        "get_json should return the fixture version, got {value}",
    );
}

#[tokio::test]
async fn post_form_returns_server_data() {
    let (_server, client) = setup().await;
    let value = client
        .post_form(
            "/api/v2/search/start",
            &[("pattern", "test"), ("category", "all")],
        )
        .await
        .expect("post_form should succeed after login");
    assert_eq!(
        value["id"], 42,
        "post_form should return the fixture search id, got {value}",
    );
}
