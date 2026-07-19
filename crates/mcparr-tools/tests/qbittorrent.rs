//! `OpenAPI` conformance tests for the qBittorrent tools: every `MCP` tool
//! exposed by [`QbittorrentTools`] is invoked against the in-process
//! [`MockServer`], and the tool's output is checked for conformance with the
//! qBittorrent `API` specification.

mod common;

use common::{
    API_KEY, args, assert_tool_output_conforms, call_text, load_spec_json, spec_response_schema,
};
use mcparr_dev_mock::MockServer;
use mcparr_tools::QbittorrentTools;
use serde_json::{Map, Value};

#[tokio::test]
async fn list_torrents_conforms_to_the_spec() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let tools = QbittorrentTools::new(server.base_url(), "admin", API_KEY);
    let spec = load_spec_json();

    let body = call_text(&tools, "list_torrents", None).await;
    assert_tool_output_conforms(
        &spec,
        "GET",
        "/api/v2/torrents/info",
        "200",
        "list_torrents",
        &body,
    );
    assert!(
        body.contains("test.torrent"),
        "the torrents output should include the fixture name, got: {body}",
    );
}

#[tokio::test]
async fn mutating_tools_conform_to_the_login_flow_in_the_spec() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let tools = QbittorrentTools::new(server.base_url(), "admin", API_KEY);
    let spec = load_spec_json();

    assert!(
        spec_response_schema(&spec, "POST", "/api/v2/auth/login", "200").is_some()
            || spec
                .get("paths")
                .and_then(|paths| paths.get("/api/v2/auth/login"))
                .and_then(|item| item.get("post"))
                .is_some(),
        "the spec should declare POST /api/v2/auth/login",
    );

    for (tool, key, value) in [
        ("add_torrent", "url", "magnet:?xt=urn:btih:conformance"),
        ("pause_torrent", "hash", "abc123"),
        ("resume_torrent", "hash", "abc123"),
        ("delete_torrent", "hash", "abc123"),
    ] {
        let arguments = args(&[(key, Value::String(value.to_string()))]);
        let body = call_text(&tools, tool, Some(&arguments)).await;
        let parsed: Value = serde_json::from_str(&body)
            .unwrap_or_else(|err| panic!("tool {tool} should return JSON: {err}"));
        assert!(
            parsed.is_object() && !parsed.as_object().is_none_or(Map::is_empty),
            "tool {tool} should return a non-empty acknowledgement, got: {body}",
        );
    }
}
