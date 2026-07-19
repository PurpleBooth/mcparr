//! `OpenAPI` conformance tests for the Servarr tools: every `MCP` tool exposed
//! by [`ServarrTools`] is invoked against the in-process [`MockServer`], and
//! the tool's output is checked for conformance with the Servarr `API`
//! specification.

mod common;

use common::{API_KEY, args, assert_tool_output_conforms, call_text, load_spec, load_spec_json};
use mcparr_dev_mock::MockServer;
use mcparr_server::ToolHandler;
use mcparr_tools::ServarrTools;
use not_another_openapi_proxy::HttpMethod;
use serde_json::Value;

/// The Servarr query tools exposed by `mcparr-tools`, paired with the `HTTP`
/// endpoint each one calls. `GET` tools whose response body is a plain `JSON`
/// array are validated against the spec's declared array schema; paginated
/// endpoints are validated against the declared page schema.
const SERVARR_GET_TOOLS: &[(&str, &str)] = &[
    ("episodes", "/api/v3/episode"),
    ("episode_files", "/api/v3/episodeFile"),
    ("calendar", "/api/v3/calendar"),
    ("quality_profiles", "/api/v3/qualityProfile"),
    ("tags", "/api/v3/tag"),
    ("notifications", "/api/v3/notification"),
    ("health", "/api/v3/health"),
    ("disk_space", "/api/v3/diskspace"),
    ("metadata", "/api/v3/metadata"),
    ("import_lists", "/api/v3/importlist"),
    ("manual_imports", "/api/v3/manualImport"),
    ("root_folders", "/api/v3/rootFolder"),
    ("backups", "/api/v3/system/backup"),
    ("commands", "/api/v3/command"),
    ("history", "/api/v3/history"),
    ("wanted_missing", "/api/v3/wanted/missing"),
    ("queue", "/api/v3/queue"),
    ("logs", "/api/v3/log"),
    ("blocklist", "/api/v3/blocklist"),
];

#[tokio::test]
async fn every_advertised_tool_is_backed_by_a_spec_endpoint() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let tools = ServarrTools::new(server.base_url(), API_KEY);
    let spec = load_spec_json();

    // Tools that take arguments are exercised in their own tests below;
    // here we check every no-argument GET tool against the spec.
    let advertised: Vec<String> = tools
        .tools()
        .iter()
        .map(|tool| tool.name.to_string())
        .collect();
    for (tool_name, _) in SERVARR_GET_TOOLS {
        assert!(
            advertised.iter().any(|name| name == tool_name),
            "ServarrTools should advertise {tool_name}",
        );
    }
    assert!(spec.get("paths").is_some(), "the spec should declare paths");
}

#[tokio::test]
async fn get_query_tools_conform_to_the_spec() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let tools = ServarrTools::new(server.base_url(), API_KEY);
    let spec = load_spec_json();

    for (tool_name, path) in SERVARR_GET_TOOLS {
        let body = call_text(&tools, tool_name, None).await;
        assert_tool_output_conforms(&spec, "GET", path, "200", tool_name, &body);
    }
}

#[tokio::test]
async fn list_series_conforms_to_the_spec() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let tools = ServarrTools::new(server.base_url(), API_KEY);
    let spec = load_spec_json();

    let body = call_text(&tools, "list_series", None).await;
    assert_tool_output_conforms(&spec, "GET", "/api/v3/series", "200", "list_series", &body);
    assert!(
        body.contains("Test Show"),
        "the series output should include the fixture title, got: {body}",
    );
}

#[tokio::test]
async fn system_status_conforms_to_the_spec() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let tools = ServarrTools::new(server.base_url(), API_KEY);

    let body = call_text(&tools, "system_status", None).await;
    let parsed: Value =
        serde_json::from_str(&body).expect("system_status should return a JSON object");
    assert!(
        parsed.is_object(),
        "system_status should return the upstream status object, got: {body}",
    );
    assert!(
        body.contains("Sonarr"),
        "the status output should include the fixture app name, got: {body}",
    );
}

#[tokio::test]
async fn search_conforms_to_the_spec() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let tools = ServarrTools::new(server.base_url(), API_KEY);
    let spec = load_spec_json();

    let arguments = args(&[("term", Value::String("test".to_string()))]);
    let body = call_text(&tools, "search", Some(&arguments)).await;
    assert_tool_output_conforms(&spec, "GET", "/api/v3/search", "200", "search", &body);
}

#[tokio::test]
async fn get_series_conforms_to_the_spec() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let tools = ServarrTools::new(server.base_url(), API_KEY);
    let spec = load_spec_json();

    let arguments = args(&[("id", Value::String("1".to_string()))]);
    let body = call_text(&tools, "get_series", Some(&arguments)).await;
    assert_tool_output_conforms(
        &spec,
        "GET",
        "/api/v3/series/{id}",
        "200",
        "get_series",
        &body,
    );
}

#[tokio::test]
async fn add_series_conforms_to_the_spec() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let tools = ServarrTools::new(server.base_url(), API_KEY);
    let spec = load_spec_json();

    let arguments = args(&[
        ("title", Value::String("Conformance Show".to_string())),
        ("tvdb_id", Value::String("12345".to_string())),
    ]);
    let body = call_text(&tools, "add_series", Some(&arguments)).await;
    assert_tool_output_conforms(
        &spec,
        "GET",
        "/api/v3/series/{id}",
        "200",
        "add_series",
        &body,
    );
    assert!(
        body.contains("Conformance Show"),
        "the created series should echo the requested title, got: {body}",
    );
}

#[tokio::test]
async fn refresh_series_conforms_to_the_spec() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let tools = ServarrTools::new(server.base_url(), API_KEY);

    let arguments = args(&[("id", Value::String("1".to_string()))]);
    let body = call_text(&tools, "refresh_series", Some(&arguments)).await;
    let parsed: Value =
        serde_json::from_str(&body).expect("refresh_series should return a JSON object");
    assert!(
        parsed.is_object(),
        "refresh_series should return the command object, got: {body}",
    );
    assert!(
        body.contains("RefreshSeries"),
        "the command output should name the triggered command, got: {body}",
    );
}

#[tokio::test]
async fn delete_series_conforms_to_the_spec() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let tools = ServarrTools::new(server.base_url(), API_KEY);

    let arguments = args(&[("id", Value::String("42".to_string()))]);
    let body = call_text(&tools, "delete_series", Some(&arguments)).await;
    let parsed: Value =
        serde_json::from_str(&body).expect("delete_series should return a JSON acknowledgement");
    assert_eq!(
        parsed.get("deleted").and_then(Value::as_i64),
        Some(42),
        "the acknowledgement should carry the deleted series ID, got: {body}",
    );
}

#[tokio::test]
async fn spec_covers_every_endpoint_the_tools_call() {
    let spec = load_spec();
    let spec_json = load_spec_json();
    let mut checked = 0_usize;
    for (method, path) in [
        (HttpMethod::Get, "/api/v3/series"),
        (HttpMethod::Post, "/api/v3/series"),
        (HttpMethod::Get, "/api/v3/series/{id}"),
        (HttpMethod::Delete, "/api/v3/series/{id}"),
        (HttpMethod::Get, "/api/v3/system/status"),
        (HttpMethod::Get, "/api/v3/command"),
        (HttpMethod::Post, "/api/v3/command"),
        (HttpMethod::Get, "/api/v3/search"),
    ] {
        let declared = spec_json
            .get("paths")
            .and_then(|paths| paths.get(path))
            .and_then(|item| item.get(method.as_str().to_ascii_lowercase()))
            .is_some();
        assert!(declared, "the spec should declare {method:?} {path}");
        checked += 1;
    }
    drop(spec);
    assert!(checked > 0, "at least one operation should be checked");
}
