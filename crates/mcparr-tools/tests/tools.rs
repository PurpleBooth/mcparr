//! Integration tests: `mcparr-tools` tool handlers against the in-process mock
//! server.
//!
//! Each test spins up a [`MockServer`], constructs the relevant tool handler
//! pointed at it, invokes a tool via [`ToolHandler::call`], and asserts on the
//! returned content. Category tests verify that each tool is classified
//! correctly for access-mode enforcement.

use mcparr_dev_mock::MockServer;
use mcparr_server::{ToolCategory, ToolHandler};
use mcparr_tools::{QbittorrentTools, SabnzbdTools, ServarrTools};

/// The single `API` key accepted by the mock across all three families.
const API_KEY: &str = "test-api-key";

/// Extract the text payload from a [`ContentBlock`] block, panicking with a clear
/// message if the content is not text.
fn text_of(content: &rmcp::model::ContentBlock) -> &str {
    content
        .as_text()
        .expect("expected text content")
        .text
        .as_str()
}

mod servarr_tools {
    use super::*;

    #[tokio::test]
    async fn list_series_returns_the_series_data_as_json() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = ServarrTools::new(server.base_url(), API_KEY);

        let result = tools.call("list_series", None).await;
        let contents = result.expect("list_series should succeed against the mock");
        let body = text_of(
            contents
                .first()
                .expect("list_series should return at least one content block"),
        );
        assert!(
            body.contains("Test Show"),
            "the series JSON should contain the fixture title, got: {body}",
        );
        assert!(
            body.contains("monitored"),
            "the series JSON should contain the monitored field",
        );
    }

    #[tokio::test]
    async fn system_status_returns_version_info_as_json() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = ServarrTools::new(server.base_url(), API_KEY);

        let result = tools.call("system_status", None).await;
        let contents = result.expect("system_status should succeed against the mock");
        let body = text_of(
            contents
                .first()
                .expect("system_status should return at least one content block"),
        );
        assert!(
            body.contains("version"),
            "the status JSON should contain a version field, got: {body}",
        );
        assert!(
            body.contains("Sonarr"),
            "the status JSON should contain the app name, got: {body}",
        );
    }

    #[tokio::test]
    async fn tools_advertises_list_series_and_system_status() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = ServarrTools::new(server.base_url(), API_KEY);

        let definitions = tools.tools();
        let names: Vec<&str> = definitions
            .iter()
            .map(|t| t.name.as_ref())
            .collect::<Vec<_>>();
        assert!(
            names.contains(&"list_series"),
            "ServarrTools should advertise list_series, got: {names:?}",
        );
        assert!(
            names.contains(&"system_status"),
            "ServarrTools should advertise system_status, got: {names:?}",
        );
    }

    #[tokio::test]
    async fn calling_an_unknown_tool_returns_an_error() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = ServarrTools::new(server.base_url(), API_KEY);

        let result = tools.call("does_not_exist", None).await;
        let err_contents = result.expect_err("an unknown tool name should produce an error");
        let body = text_of(
            err_contents
                .first()
                .expect("the error should carry at least one content block"),
        );
        assert!(
            body.contains("unknown tool"),
            "the error message should mention the unknown tool, got: {body}",
        );
    }
}

mod qbittorrent_tools {
    use super::*;

    #[tokio::test]
    async fn list_torrents_returns_torrent_data_after_login() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = QbittorrentTools::new(server.base_url(), "admin", API_KEY);

        let result = tools.call("list_torrents", None).await;
        let contents = result.expect("list_torrents should succeed after login");
        let body = text_of(
            contents
                .first()
                .expect("list_torrents should return at least one content block"),
        );
        assert!(
            body.contains("test.torrent"),
            "the torrent JSON should contain the fixture name, got: {body}",
        );
        assert!(
            body.contains("downloading"),
            "the torrent JSON should contain the fixture state, got: {body}",
        );
    }

    #[tokio::test]
    async fn tools_advertises_list_torrents() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = QbittorrentTools::new(server.base_url(), "admin", API_KEY);

        let definitions = tools.tools();
        let names: Vec<&str> = definitions
            .iter()
            .map(|t| t.name.as_ref())
            .collect::<Vec<_>>();
        assert!(
            names.contains(&"list_torrents"),
            "QbittorrentTools should advertise list_torrents, got: {names:?}",
        );
    }
}

mod sabnzbd_tools {
    use super::*;

    #[tokio::test]
    async fn queue_status_returns_queue_data_as_json() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = SabnzbdTools::new(server.base_url(), API_KEY);

        let result = tools.call("queue_status", None).await;
        let contents = result.expect("queue_status should succeed against the mock");
        let body = text_of(
            contents
                .first()
                .expect("queue_status should return at least one content block"),
        );
        assert!(
            body.contains("test.zip"),
            "the queue JSON should contain the fixture filename, got: {body}",
        );
        assert!(
            body.contains("Downloading"),
            "the queue JSON should contain the fixture slot status, got: {body}",
        );
    }

    #[tokio::test]
    async fn tools_advertises_queue_status() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = SabnzbdTools::new(server.base_url(), API_KEY);

        let definitions = tools.tools();
        let names: Vec<&str> = definitions
            .iter()
            .map(|t| t.name.as_ref())
            .collect::<Vec<_>>();
        assert!(
            names.contains(&"queue_status"),
            "SabnzbdTools should advertise queue_status, got: {names:?}",
        );
    }
}

mod servarr_categories {
    use super::*;

    #[tokio::test]
    async fn query_tools_are_categorized_as_query() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = ServarrTools::new(server.base_url(), API_KEY);

        assert_eq!(
            tools.category("list_series"),
            ToolCategory::Query,
            "list_series should be Query category",
        );
        assert_eq!(
            tools.category("system_status"),
            ToolCategory::Query,
            "system_status should be Query category",
        );
    }

    #[tokio::test]
    async fn operational_tools_are_categorized_as_media_management() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = ServarrTools::new(server.base_url(), API_KEY);

        assert_eq!(
            tools.category("add_series"),
            ToolCategory::MediaManagement,
            "add_series should be MediaManagement category",
        );
        assert_eq!(
            tools.category("delete_series"),
            ToolCategory::MediaManagement,
            "delete_series should be MediaManagement category",
        );
        assert_eq!(
            tools.category("refresh_series"),
            ToolCategory::MediaManagement,
            "refresh_series should be MediaManagement category",
        );
    }
}

mod qbittorrent_categories {
    use super::*;

    #[tokio::test]
    async fn query_tools_are_categorized_as_query() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = QbittorrentTools::new(server.base_url(), "admin", API_KEY);

        assert_eq!(
            tools.category("list_torrents"),
            ToolCategory::Query,
            "list_torrents should be Query category",
        );
    }

    #[tokio::test]
    async fn operational_tools_are_categorized_as_media_management() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = QbittorrentTools::new(server.base_url(), "admin", API_KEY);

        for tool_name in [
            "add_torrent",
            "pause_torrent",
            "resume_torrent",
            "delete_torrent",
        ] {
            assert_eq!(
                tools.category(tool_name),
                ToolCategory::MediaManagement,
                "{tool_name} should be MediaManagement category",
            );
        }
    }
}

mod sabnzbd_categories {
    use super::*;

    #[tokio::test]
    async fn query_tools_are_categorized_as_query() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = SabnzbdTools::new(server.base_url(), API_KEY);

        assert_eq!(
            tools.category("queue_status"),
            ToolCategory::Query,
            "queue_status should be Query category",
        );
    }

    #[tokio::test]
    async fn operational_tools_are_categorized_as_media_management() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = SabnzbdTools::new(server.base_url(), API_KEY);

        for tool_name in ["add_nzb", "pause_queue", "resume_queue"] {
            assert_eq!(
                tools.category(tool_name),
                ToolCategory::MediaManagement,
                "{tool_name} should be MediaManagement category",
            );
        }
    }
}

mod servarr_full_coverage {
    use super::*;

    #[tokio::test]
    async fn episodes_returns_json_array() {
        let server = MockServer::start(API_KEY).await.expect("mock should start");
        let tools = ServarrTools::new(server.base_url(), API_KEY);
        let result = tools.call("episodes", None).await;
        assert!(
            result.is_ok(),
            "episodes tool should succeed against the mock",
        );
        let content = result.expect("tool should succeed");
        let text = &content[0].as_text().expect("content should be text").text;
        assert!(
            text.starts_with('['),
            "episodes tool should return a JSON array, got: {text}",
        );
    }

    #[tokio::test]
    async fn delete_series_passes_id_to_client() {
        let server = MockServer::start(API_KEY).await.expect("mock should start");
        let tools = ServarrTools::new(server.base_url(), API_KEY);
        let mut args = serde_json::Map::new();
        args.insert("id".to_string(), serde_json::json!("42"));
        let result = tools.call("delete_series", Some(&args)).await;
        assert!(
            result.is_ok(),
            "delete_series should succeed with a valid numeric ID",
        );
        let content = result.expect("tool should succeed");
        let text = &content[0].as_text().expect("content should be text").text;
        assert!(
            text.contains("42"),
            "the response should contain the ID we passed, got: {text}",
        );
    }

    #[tokio::test]
    async fn refresh_series_uses_passed_id() {
        let server = MockServer::start(API_KEY).await.expect("mock should start");
        let tools = ServarrTools::new(server.base_url(), API_KEY);
        let mut args = serde_json::Map::new();
        args.insert("id".to_string(), serde_json::json!("7"));
        let result = tools.call("refresh_series", Some(&args)).await;
        assert!(
            result.is_ok(),
            "refresh_series should succeed with a valid numeric ID",
        );
    }

    #[tokio::test]
    async fn search_series_returns_command_status() {
        let server = MockServer::start(API_KEY).await.expect("mock should start");
        let tools = ServarrTools::new(server.base_url(), API_KEY);
        let mut args = serde_json::Map::new();
        args.insert("id".to_string(), serde_json::json!("3"));
        let result = tools.call("search_series", Some(&args)).await;
        assert!(
            result.is_ok(),
            "search_series should succeed with a valid numeric ID",
        );
        let content = result.expect("tool should succeed");
        assert!(
            !content.is_empty(),
            "search_series should return non-empty content",
        );
    }

    #[tokio::test]
    async fn rename_series_returns_command_status() {
        let server = MockServer::start(API_KEY).await.expect("mock should start");
        let tools = ServarrTools::new(server.base_url(), API_KEY);
        let mut args = serde_json::Map::new();
        args.insert("id".to_string(), serde_json::json!("5"));
        let result = tools.call("rename_series", Some(&args)).await;
        assert!(
            result.is_ok(),
            "rename_series should succeed with a valid numeric ID",
        );
        let content = result.expect("tool should succeed");
        assert!(
            !content.is_empty(),
            "rename_series should return non-empty content",
        );
    }

    #[tokio::test]
    async fn require_id_rejects_non_numeric_id() {
        let server = MockServer::start(API_KEY).await.expect("mock should start");
        let tools = ServarrTools::new(server.base_url(), API_KEY);
        let mut args = serde_json::Map::new();
        args.insert("id".to_string(), serde_json::json!("not-a-number"));
        let result = tools.call("delete_series", Some(&args)).await;
        assert!(
            result.is_err(),
            "delete_series with a non-numeric ID should produce an error",
        );
    }
}

mod sabnzbd_full_coverage {
    use super::*;

    #[tokio::test]
    async fn get_history_returns_json_content() {
        let server = MockServer::start(API_KEY).await.expect("mock should start");
        let tools = SabnzbdTools::new(server.base_url(), API_KEY);
        let result = tools.call("get_history", None).await;
        assert!(
            result.is_ok(),
            "get_history should succeed against the mock",
        );
        let content = result.expect("tool should succeed");
        assert!(
            !content.is_empty(),
            "get_history should return non-empty content",
        );
    }

    #[tokio::test]
    async fn get_version_returns_json_content() {
        let server = MockServer::start(API_KEY).await.expect("mock should start");
        let tools = SabnzbdTools::new(server.base_url(), API_KEY);
        let result = tools.call("get_version", None).await;
        assert!(
            result.is_ok(),
            "get_version should succeed against the mock",
        );
        let content = result.expect("tool should succeed");
        assert!(
            !content.is_empty(),
            "get_version should return non-empty content",
        );
    }
}
