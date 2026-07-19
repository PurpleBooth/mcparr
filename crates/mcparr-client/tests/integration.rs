//! Integration tests: typed clients against the in-process mock server.
//!
//! Each test family spins up a [`MockServer`], points a client at it, and
//! exercises the round-trip from the mock's realistic `JSON` response through
//! `HTTP` transport into the strongly-typed client models — validating that
//! our structs agree with the published upstream `API` contracts.

use mcparr_client::{QbittorrentClient, SabnzbdClient, ServarrClient};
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
