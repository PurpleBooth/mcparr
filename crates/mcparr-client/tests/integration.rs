//! Integration tests: typed clients against the in-process mock server.
//!
//! Each test family spins up a [`MockServer`], points a client at it, and
//! exercises the round-trip from the mock's realistic `JSON` response through
//! `HTTP` transport into the strongly-typed client models — validating that
//! our structs agree with the published upstream `API` contracts.

use mcparr_client::{BazarrClient, QbittorrentClient, SabnzbdClient, ServarrClient};
use mcparr_dev_mock::MockServer;

/// The single `API` key accepted by the mock across all three families.
const API_KEY: &str = "test-api-key";

mod servarr {
    use super::{API_KEY, MockServer, ServarrClient};

    #[tokio::test]
    async fn fetches_the_series_list() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = ServarrClient::new(server.base_url(), API_KEY);

        let series = client
            .series()
            .await
            .expect("the client should deserialise the series list from the mock");

        let first = series
            .first()
            .expect("the mock should return at least one series");
        assert_eq!(
            first.title, "Test Show",
            "the fixture title should round-trip"
        );
        assert!(first.monitored, "the fixture series should be monitored");
        assert!(
            first.tvdb_id.is_some(),
            "tvdbId should survive the HTTP round-trip as Some",
        );
    }

    #[tokio::test]
    async fn fetches_system_status() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = ServarrClient::new(server.base_url(), API_KEY);

        let status = client
            .system_status()
            .await
            .expect("the client should deserialise system status from the mock");

        assert!(
            status.version.starts_with('4'),
            "the fixture version should round-trip, got {}",
            status.version,
        );
        assert_eq!(
            status.app_name, "Sonarr",
            "appName should round-trip through camelCase mapping",
        );
    }

    #[tokio::test]
    async fn rejects_a_missing_api_key() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = ServarrClient::new(server.base_url(), "wrong-key");

        let error = client
            .series()
            .await
            .expect_err("a wrong API key should be rejected by the mock");
        assert!(
            matches!(error, mcparr_client::ClientError::BadStatus { .. }),
            "expected BadStatus for an unauthorised request, got {error:?}",
        );
    }
}

mod qbittorrent {
    use super::{API_KEY, MockServer, QbittorrentClient};

    #[tokio::test]
    async fn fetches_torrents_after_login() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let mut client = QbittorrentClient::new(server.base_url());

        client
            .login("admin", API_KEY)
            .await
            .expect("login with correct credentials should succeed");

        let torrents = client
            .torrents()
            .await
            .expect("the client should deserialise the torrent list after login");

        let first = torrents
            .first()
            .expect("the mock should return at least one torrent");
        assert_eq!(
            first.name, "test.torrent",
            "the fixture name should round-trip"
        );
        assert_eq!(
            first.state, "downloading",
            "the fixture state should round-trip"
        );
        assert!(
            (first.progress - 0.5).abs() < f64::EPSILON,
            "progress should round-trip as 0.5",
        );
    }

    #[tokio::test]
    async fn rejects_torrents_before_login() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = QbittorrentClient::new(server.base_url());

        let error = client
            .torrents()
            .await
            .expect_err("torrents() before login should return NotAuthenticated");
        assert!(
            matches!(error, mcparr_client::ClientError::NotAuthenticated),
            "expected NotAuthenticated before login, got {error:?}",
        );
    }

    #[tokio::test]
    async fn rejects_login_with_wrong_credentials() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let mut client = QbittorrentClient::new(server.base_url());

        let error = client
            .login("admin", "wrong-password")
            .await
            .expect_err("login with the wrong password should fail");
        assert!(
            matches!(error, mcparr_client::ClientError::BadStatus { .. }),
            "expected BadStatus for bad credentials, got {error:?}",
        );
    }
}

mod sabnzbd {
    use super::{API_KEY, MockServer, SabnzbdClient};

    #[tokio::test]
    async fn fetches_the_download_queue() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = SabnzbdClient::new(server.base_url(), API_KEY);

        let queue = client
            .queue()
            .await
            .expect("the client should deserialise the queue from the mock");

        let slot = queue
            .slots
            .first()
            .expect("the mock should return at least one queue slot");
        assert_eq!(
            slot.filename, "test.zip",
            "the fixture filename should round-trip",
        );
        assert_eq!(
            slot.status, "Downloading",
            "the fixture slot status should round-trip",
        );
    }

    #[tokio::test]
    async fn rejects_a_wrong_api_key() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = SabnzbdClient::new(server.base_url(), "wrong-key");

        let result = client.queue().await;
        assert!(
            result.is_err(),
            "a wrong API key should not yield a valid queue, got {result:?}",
        );
    }
}

mod servarr_operational {
    use super::{API_KEY, MockServer, ServarrClient};

    #[tokio::test]
    async fn adds_a_series() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = ServarrClient::new(server.base_url(), API_KEY);

        let series = client
            .add_series("New Show", 99_999)
            .await
            .expect("add_series should succeed against the mock");

        assert_eq!(
            series.title, "New Show",
            "the created series should have the requested title",
        );
    }

    #[tokio::test]
    async fn deletes_a_series() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = ServarrClient::new(server.base_url(), API_KEY);

        client
            .delete_series(1)
            .await
            .expect("delete_series should succeed against the mock");
    }

    #[tokio::test]
    async fn refreshes_a_series() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = ServarrClient::new(server.base_url(), API_KEY);

        let status = client
            .refresh_series(1)
            .await
            .expect("refresh_series should succeed against the mock");

        assert!(
            !status.name.is_empty(),
            "the command status should include a command name",
        );
    }
}

mod qbittorrent_operational {
    use super::{API_KEY, MockServer, QbittorrentClient};

    #[tokio::test]
    async fn adds_a_torrent_after_login() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let mut client = QbittorrentClient::new(server.base_url());
        client
            .login("admin", API_KEY)
            .await
            .expect("login should succeed");

        client
            .add_torrent("magnet:?xt=urn:btih:test")
            .await
            .expect("add_torrent should succeed after login");
    }

    #[tokio::test]
    async fn pauses_a_torrent_after_login() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let mut client = QbittorrentClient::new(server.base_url());
        client
            .login("admin", API_KEY)
            .await
            .expect("login should succeed");

        client
            .pause_torrent("abc123")
            .await
            .expect("pause_torrent should succeed after login");
    }

    #[tokio::test]
    async fn resumes_a_torrent_after_login() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let mut client = QbittorrentClient::new(server.base_url());
        client
            .login("admin", API_KEY)
            .await
            .expect("login should succeed");

        client
            .resume_torrent("abc123")
            .await
            .expect("resume_torrent should succeed after login");
    }

    #[tokio::test]
    async fn deletes_a_torrent_after_login() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let mut client = QbittorrentClient::new(server.base_url());
        client
            .login("admin", API_KEY)
            .await
            .expect("login should succeed");

        client
            .delete_torrent("abc123")
            .await
            .expect("delete_torrent should succeed after login");
    }

    #[tokio::test]
    async fn rejects_add_torrent_before_login() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = QbittorrentClient::new(server.base_url());

        let error = client
            .add_torrent("magnet:?xt=urn:btih:test")
            .await
            .expect_err("add_torrent before login should return NotAuthenticated");
        assert!(
            matches!(error, mcparr_client::ClientError::NotAuthenticated),
            "expected NotAuthenticated before login, got {error:?}",
        );
    }
}

mod sabnzbd_operational {
    use super::{API_KEY, MockServer, SabnzbdClient};

    #[tokio::test]
    async fn adds_an_nzb_by_url() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = SabnzbdClient::new(server.base_url(), API_KEY);

        let nzo_id = client
            .add_nzb("https://example.com/test.nzb")
            .await
            .expect("add_nzb should succeed against the mock");

        assert!(
            !nzo_id.is_empty(),
            "the mock should return a non-empty nzo_id",
        );
    }

    #[tokio::test]
    async fn pauses_the_queue() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = SabnzbdClient::new(server.base_url(), API_KEY);

        client
            .pause_queue()
            .await
            .expect("pause_queue should succeed against the mock");
    }

    #[tokio::test]
    async fn resumes_the_queue() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = SabnzbdClient::new(server.base_url(), API_KEY);

        client
            .resume_queue()
            .await
            .expect("resume_queue should succeed against the mock");
    }
}

// =============================================================================
// Servarr value-asserting tests — cover the raw-JSON passthrough methods.
// Each test calls a client method and asserts on a distinctive field of the
// returned JSON so that an `Ok(Value::Null)` mutation would fail the test.
// =============================================================================

mod servarr_json_endpoints {
    use super::{API_KEY, MockServer, ServarrClient};
    use serde_json::Value;

    /// Build a fresh authenticated client against a fresh mock server.
    ///
    /// Returns the server handle alongside the client — the server is dropped
    /// (and the listener closed) when the caller drops the returned handle.
    async fn setup() -> (MockServer, ServarrClient) {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = ServarrClient::new(server.base_url(), API_KEY);
        (server, client)
    }

    #[tokio::test]
    async fn search_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .search("query")
            .await
            .expect("search should succeed against the mock");
        assert!(
            value.is_array(),
            "search should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn get_series_returns_a_series_object() {
        let (_server, client) = setup().await;
        let value = client
            .get_series(1)
            .await
            .expect("get_series should succeed against the mock");
        assert_eq!(
            value["title"], "Test Show",
            "get_series should return the fixture series title, got {value}",
        );
    }

    #[tokio::test]
    async fn episodes_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .episodes()
            .await
            .expect("episodes should succeed against the mock");
        assert!(
            value.is_array(),
            "episodes should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn episode_files_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .episode_files()
            .await
            .expect("episode_files should succeed against the mock");
        assert!(
            value.is_array(),
            "episode_files should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn history_returns_records() {
        let (_server, client) = setup().await;
        let value = client
            .history()
            .await
            .expect("history should succeed against the mock");
        assert!(
            value["records"].is_array(),
            "history should include a records array, got {value}",
        );
    }

    #[tokio::test]
    async fn calendar_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .calendar()
            .await
            .expect("calendar should succeed against the mock");
        assert!(
            value.is_array(),
            "calendar should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn wanted_missing_returns_records() {
        let (_server, client) = setup().await;
        let value = client
            .wanted_missing()
            .await
            .expect("wanted_missing should succeed against the mock");
        assert!(
            value["records"].is_array(),
            "wanted_missing should include a records array, got {value}",
        );
    }

    #[tokio::test]
    async fn queue_returns_records() {
        let (_server, client) = setup().await;
        let value = client
            .queue()
            .await
            .expect("queue should succeed against the mock");
        assert!(
            value["records"].is_array(),
            "queue should include a records array, got {value}",
        );
    }

    #[tokio::test]
    async fn logs_returns_records() {
        let (_server, client) = setup().await;
        let value = client
            .logs()
            .await
            .expect("logs should succeed against the mock");
        assert!(
            value["records"].is_array(),
            "logs should include a records array, got {value}",
        );
    }

    #[tokio::test]
    async fn quality_profiles_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .quality_profiles()
            .await
            .expect("quality_profiles should succeed against the mock");
        assert!(
            value.is_array(),
            "quality_profiles should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn tags_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .tags()
            .await
            .expect("tags should succeed against the mock");
        assert!(
            value.is_array(),
            "tags should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn notifications_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .notifications()
            .await
            .expect("notifications should succeed against the mock");
        assert!(
            value.is_array(),
            "notifications should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn health_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .health()
            .await
            .expect("health should succeed against the mock");
        assert!(
            value.is_array(),
            "health should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn disk_space_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .disk_space()
            .await
            .expect("disk_space should succeed against the mock");
        assert!(
            value.is_array(),
            "disk_space should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn commands_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .commands()
            .await
            .expect("commands should succeed against the mock");
        assert!(
            value.is_array(),
            "commands should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn metadata_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .metadata()
            .await
            .expect("metadata should succeed against the mock");
        assert!(
            value.is_array(),
            "metadata should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn import_lists_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .import_lists()
            .await
            .expect("import_lists should succeed against the mock");
        assert!(
            value.is_array(),
            "import_lists should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn manual_imports_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .manual_imports()
            .await
            .expect("manual_imports should succeed against the mock");
        assert!(
            value.is_array(),
            "manual_imports should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn blocklist_returns_records() {
        let (_server, client) = setup().await;
        let value = client
            .blocklist()
            .await
            .expect("blocklist should succeed against the mock");
        assert!(
            value["records"].is_array(),
            "blocklist should include a records array, got {value}",
        );
    }

    #[tokio::test]
    async fn root_folders_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .root_folders()
            .await
            .expect("root_folders should succeed against the mock");
        assert!(
            value.is_array(),
            "root_folders should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn backups_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .backups()
            .await
            .expect("backups should succeed against the mock");
        assert!(
            value.is_array(),
            "backups should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn update_series_echoes_the_body() {
        let (_server, client) = setup().await;
        let body = serde_json::json!({"title": "Updated Show", "id": 1});
        let value = client
            .update_series(1, &body)
            .await
            .expect("update_series should succeed against the mock");
        assert_eq!(
            value["title"], "Updated Show",
            "update_series should echo the request body title, got {value}",
        );
    }

    #[tokio::test]
    async fn search_series_returns_a_command() {
        let (_server, client) = setup().await;
        let value = client
            .search_series(1)
            .await
            .expect("search_series should succeed against the mock");
        assert_eq!(
            value["name"], "RefreshSeries",
            "search_series should return the command fixture name, got {value}",
        );
    }

    #[tokio::test]
    async fn rename_series_returns_a_command() {
        let (_server, client) = setup().await;
        let value = client
            .rename_series(1)
            .await
            .expect("rename_series should succeed against the mock");
        assert_eq!(
            value["name"], "RefreshSeries",
            "rename_series should return the command fixture name, got {value}",
        );
    }

    #[tokio::test]
    async fn backup_returns_a_command() {
        let (_server, client) = setup().await;
        let value = client
            .backup()
            .await
            .expect("backup should succeed against the mock");
        assert_eq!(
            value["status"], "queued",
            "backup should return the command fixture status, got {value}",
        );
    }

    #[tokio::test]
    async fn get_json_returns_parsed_json() {
        let (_server, client) = setup().await;
        let value: Value = client
            .get_json("/api/v3/health")
            .await
            .expect("get_json should succeed against the mock");
        assert!(
            value.is_array(),
            "get_json on /health should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn post_json_returns_parsed_json() {
        let (_server, client) = setup().await;
        let body = serde_json::json!({"name": "RefreshSeries"});
        let value: Value = client
            .post_json("/api/v3/command", &body)
            .await
            .expect("post_json should succeed against the mock");
        assert_eq!(
            value["status"], "queued",
            "post_json on /command should return the command fixture status, got {value}",
        );
    }
}

// =============================================================================
// Servarr delete test with a value-bearing assertion — the existing
// `deletes_a_series` test only checks Ok(()), so an `Ok(())` mutation survives.
// This test exercises the generic `delete` helper directly and asserts that a
// wrong key is rejected (proving the method actually contacts the server).
// =============================================================================

mod servarr_delete {
    use super::{API_KEY, MockServer, ServarrClient};

    #[tokio::test]
    async fn delete_returns_ok_on_success() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = ServarrClient::new(server.base_url(), API_KEY);

        client
            .delete("/api/v3/series/1")
            .await
            .expect("delete should succeed with a valid key");
    }

    #[tokio::test]
    async fn delete_rejects_a_wrong_api_key() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = ServarrClient::new(server.base_url(), "wrong-key");

        let error = client
            .delete("/api/v3/series/1")
            .await
            .expect_err("delete should fail with a wrong key");
        assert!(
            matches!(error, mcparr_client::ClientError::BadStatus { .. }),
            "expected BadStatus for an unauthorised delete, got {error:?}",
        );
    }
}

// =============================================================================
// Bazarr value-asserting tests — cover every public method that returns
// Result<Value, _>. Each test asserts on a distinctive field of the returned
// JSON so that an `Ok(Value::Null)` mutation would fail.
// =============================================================================

mod bazarr {
    use super::{API_KEY, BazarrClient, MockServer};

    async fn setup() -> (MockServer, BazarrClient) {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = BazarrClient::new(server.base_url(), API_KEY);
        (server, client)
    }

    // ---- Episodes ----

    #[tokio::test]
    async fn list_episodes_returns_episode_data() {
        let (_server, client) = setup().await;
        let value = client
            .list_episodes(&[42])
            .await
            .expect("list_episodes should succeed against the mock");
        assert_eq!(
            value[0]["seriesId"], 42,
            "list_episodes should return episode with seriesId, got {value}",
        );
    }

    #[tokio::test]
    async fn get_episodes_returns_episode_data() {
        let (_server, client) = setup().await;
        let value = client
            .get_episodes(&[1])
            .await
            .expect("get_episodes should succeed against the mock");
        assert!(
            value.is_array(),
            "get_episodes should return a JSON array, got {value}",
        );
        assert!(
            !value.as_array().unwrap_or(&Vec::new()).is_empty(),
            "get_episodes should return a non-empty array, got {value}",
        );
    }

    #[tokio::test]
    async fn wanted_episodes_returns_data_envelope() {
        let (_server, client) = setup().await;
        let value = client
            .wanted_episodes(Some(0), Some(10))
            .await
            .expect("wanted_episodes should succeed against the mock");
        assert!(
            value["data"].is_array(),
            "wanted_episodes should include a data array, got {value}",
        );
    }

    #[tokio::test]
    async fn episode_history_returns_data_envelope() {
        let (_server, client) = setup().await;
        let value = client
            .episode_history(Some(1), None, None)
            .await
            .expect("episode_history should succeed against the mock");
        assert!(
            value["data"].is_array(),
            "episode_history should include a data array, got {value}",
        );
    }

    // ---- Movies ----

    #[tokio::test]
    async fn list_movies_returns_movie_data() {
        let (_server, client) = setup().await;
        let value = client
            .list_movies(&[], None, None)
            .await
            .expect("list_movies should succeed against the mock");
        assert_eq!(
            value[0]["title"], "Test Movie",
            "list_movies should return the fixture movie title, got {value}",
        );
    }

    #[tokio::test]
    async fn wanted_movies_returns_data_envelope() {
        let (_server, client) = setup().await;
        let value = client
            .wanted_movies(None, None)
            .await
            .expect("wanted_movies should succeed against the mock");
        assert!(
            value["data"].is_array(),
            "wanted_movies should include a data array, got {value}",
        );
    }

    #[tokio::test]
    async fn movie_history_returns_data_envelope() {
        let (_server, client) = setup().await;
        let value = client
            .movie_history(Some(1), None, None)
            .await
            .expect("movie_history should succeed against the mock");
        assert!(
            value["data"].is_array(),
            "movie_history should include a data array, got {value}",
        );
    }

    // ---- Series ----

    #[tokio::test]
    async fn list_series_returns_series_data() {
        let (_server, client) = setup().await;
        let value = client
            .list_series(&[], None, None)
            .await
            .expect("list_series should succeed against the mock");
        assert_eq!(
            value[0]["title"], "Test Show",
            "list_series should return the fixture series title, got {value}",
        );
    }

    // ---- System ----

    #[tokio::test]
    async fn system_status_returns_version() {
        let (_server, client) = setup().await;
        let value = client
            .system_status()
            .await
            .expect("system_status should succeed against the mock");
        assert_eq!(
            value["version"], "1.4.0",
            "system_status should return the fixture version, got {value}",
        );
    }

    #[tokio::test]
    async fn languages_returns_language_list() {
        let (_server, client) = setup().await;
        let value = client
            .languages()
            .await
            .expect("languages should succeed against the mock");
        assert_eq!(
            value[0]["code2"], "en",
            "languages should return the fixture code2, got {value}",
        );
    }

    #[tokio::test]
    async fn language_profiles_returns_profile_list() {
        let (_server, client) = setup().await;
        let value = client
            .language_profiles()
            .await
            .expect("language_profiles should succeed against the mock");
        assert_eq!(
            value[0]["profileId"], 1,
            "language_profiles should return the fixture profileId, got {value}",
        );
    }

    #[tokio::test]
    async fn system_health_returns_an_array() {
        let (_server, client) = setup().await;
        let value = client
            .system_health()
            .await
            .expect("system_health should succeed against the mock");
        assert!(
            value.is_array(),
            "system_health should return a JSON array, got {value}",
        );
    }

    #[tokio::test]
    async fn system_jobs_returns_job_list() {
        let (_server, client) = setup().await;
        let value = client
            .system_jobs(None, None)
            .await
            .expect("system_jobs should succeed against the mock");
        assert_eq!(
            value[0]["jobId"], 1,
            "system_jobs should return the fixture jobId, got {value}",
        );
    }

    #[tokio::test]
    async fn system_releases_returns_release_list() {
        let (_server, client) = setup().await;
        let value = client
            .system_releases()
            .await
            .expect("system_releases should succeed against the mock");
        assert_eq!(
            value[0]["current"], "1.4.0",
            "system_releases should return the fixture current version, got {value}",
        );
    }

    #[tokio::test]
    async fn search_returns_results() {
        let (_server, client) = setup().await;
        let value = client
            .search("Test")
            .await
            .expect("search should succeed against the mock");
        assert_eq!(
            value[0]["title"], "Test",
            "search should return the fixture title, got {value}",
        );
    }

    // ---- Misc ----

    #[tokio::test]
    async fn badges_returns_badge_counts() {
        let (_server, client) = setup().await;
        let value = client
            .badges()
            .await
            .expect("badges should succeed against the mock");
        assert!(
            value["episodes"].is_number(),
            "badges should include an episodes count, got {value}",
        );
    }

    #[tokio::test]
    async fn providers_returns_provider_list() {
        let (_server, client) = setup().await;
        let value = client
            .providers()
            .await
            .expect("providers should succeed against the mock");
        assert_eq!(
            value[0]["name"], "opensubtitles",
            "providers should return the fixture provider name, got {value}",
        );
    }

    #[tokio::test]
    async fn history_stats_returns_stats_list() {
        let (_server, client) = setup().await;
        let value = client
            .history_stats(None)
            .await
            .expect("history_stats should succeed against the mock");
        assert_eq!(
            value[0]["action"], "download",
            "history_stats should return the fixture action, got {value}",
        );
    }

    // ---- Mutating endpoints (exercise send_json) ----

    #[tokio::test]
    async fn download_episode_subtitle_returns_success_message() {
        let (_server, client) = setup().await;
        let value = client
            .download_episode_subtitle(42, 1, "en", false, false)
            .await
            .expect("download_episode_subtitle should succeed against the mock");
        assert_eq!(
            value["type"], "success",
            "download_episode_subtitle should return a success type, got {value}",
        );
    }

    #[tokio::test]
    async fn download_movie_subtitle_returns_success_message() {
        let (_server, client) = setup().await;
        let value = client
            .download_movie_subtitle(1, "en", false, false)
            .await
            .expect("download_movie_subtitle should succeed against the mock");
        assert_eq!(
            value["type"], "success",
            "download_movie_subtitle should return a success type, got {value}",
        );
    }

    #[tokio::test]
    async fn delete_episode_subtitle_returns_message() {
        let (_server, client) = setup().await;
        let value = client
            .delete_episode_subtitle(42, 1, "en", false, false, "/tv/show/sub.srt")
            .await
            .expect("delete_episode_subtitle should succeed against the mock");
        assert_eq!(
            value["message"], "deleted",
            "delete_episode_subtitle should return a deletion message, got {value}",
        );
    }

    #[tokio::test]
    async fn delete_movie_subtitle_returns_message() {
        let (_server, client) = setup().await;
        let value = client
            .delete_movie_subtitle(1, "en", false, false, "/movies/movie/sub.srt")
            .await
            .expect("delete_movie_subtitle should succeed against the mock");
        assert_eq!(
            value["message"], "deleted",
            "delete_movie_subtitle should return a deletion message, got {value}",
        );
    }

    #[tokio::test]
    async fn series_action_returns_action_response() {
        let (_server, client) = setup().await;
        let value = client
            .series_action(1, "scan-disk")
            .await
            .expect("series_action should succeed against the mock");
        assert_eq!(
            value["action"], "ok",
            "series_action should return an action response, got {value}",
        );
    }

    #[tokio::test]
    async fn movie_action_returns_action_response() {
        let (_server, client) = setup().await;
        let value = client
            .movie_action(1, "scan-disk")
            .await
            .expect("movie_action should succeed against the mock");
        assert_eq!(
            value["action"], "ok",
            "movie_action should return an action response, got {value}",
        );
    }

    #[tokio::test]
    async fn reset_providers_returns_reset_response() {
        let (_server, client) = setup().await;
        let value = client
            .reset_providers()
            .await
            .expect("reset_providers should succeed against the mock");
        assert_eq!(
            value["action"], "reset",
            "reset_providers should return a reset action, got {value}",
        );
    }

    // ---- Auth rejection (proves methods actually contact the server) ----

    #[tokio::test]
    async fn rejects_a_wrong_api_key() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = BazarrClient::new(server.base_url(), "wrong-key");

        let error = client
            .system_status()
            .await
            .expect_err("a wrong API key should be rejected by the mock");
        assert!(
            matches!(error, mcparr_client::ClientError::BadStatus { .. }),
            "expected BadStatus for an unauthorised request, got {error:?}",
        );
    }
}
