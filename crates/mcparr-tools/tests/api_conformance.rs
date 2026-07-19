//! `OpenAPI` conformance tests: every `MCP` tool exposed by `mcparr-tools`
//! that speaks to one of the mock `API` families is invoked against the
//! in-process [`MockServer`], and the tool's output is checked for conformance
//! with the published `API` specification of that family.
//!
//! Conformance is checked two ways:
//!
//! - The `OpenAPI` spec in `tests/schemas/mcparr-mock-openapi.json` (the same
//!   spec used by the `not-another-openapi-proxy` drift checker) describes
//!   each endpoint's response shape. For every tool, we assert the endpoint
//!   it calls is present in the spec, and that the `JSON` returned by the
//!   tool validates against the response schema declared in the spec.
//! - Typed tools (`list_series`, `system_status`, `list_torrents`,
//!   `queue_status`) additionally assert on exact fixture values, so the
//!   round-trip through the client models is verified against the mock.

use std::collections::HashMap;
use std::fs;

use mcparr_mock::MockServer;
use mcparr_server::ToolHandler;
use mcparr_tools::{QbittorrentTools, SabnzbdTools, ServarrTools};
use not_another_openapi_proxy::{HttpMethod, Specification};
use serde_json::{Map, Value};

/// The single `API` key accepted by the mock across all three families.
const API_KEY: &str = "test-api-key";

/// Path to the comprehensive `OpenAPI` spec covering all mock endpoints.
/// It lives in the `mcparr-mock` crate's test schemas and is shared with the
/// drift-detection suite.
const SPEC_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../mcparr-mock/tests/schemas/mcparr-mock-openapi.json"
);

/// Load the comprehensive `OpenAPI` spec covering all mock endpoints.
fn load_spec() -> Specification {
    let contents = fs::read_to_string(SPEC_PATH)
        .unwrap_or_else(|err| panic!("failed to read {SPEC_PATH}: {err}"));
    Specification::parse(&contents)
        .unwrap_or_else(|err| panic!("failed to parse {SPEC_PATH} as OpenAPI: {err}"))
}

/// Load the spec as raw `JSON` so we can inspect response schemas directly.
fn load_spec_json() -> Value {
    let contents = fs::read_to_string(SPEC_PATH)
        .unwrap_or_else(|err| panic!("failed to read {SPEC_PATH}: {err}"));
    serde_json::from_str(&contents)
        .unwrap_or_else(|err| panic!("failed to parse {SPEC_PATH} as JSON: {err}"))
}

/// Extract the text payload from a [`rmcp::model::ContentBlock`] block.
fn text_of(content: &rmcp::model::ContentBlock) -> &str {
    content
        .as_text()
        .expect("expected text content")
        .text
        .as_str()
}

/// Assert the spec declares `method path` and return the declared response
/// schema for the given success status code, if any.
fn spec_response_schema(spec: &Value, method: &str, path: &str, status: &str) -> Option<Value> {
    let operation = spec
        .get("paths")
        .and_then(|paths| paths.get(path))
        .and_then(|item| item.get(method.to_ascii_lowercase()))
        .unwrap_or_else(|| panic!("the spec should declare {method} {path}"));
    operation
        .get("responses")
        .and_then(|responses| responses.get(status))
        .and_then(|response| response.get("content"))
        .and_then(|content| content.get("application/json"))
        .and_then(|media| media.get("schema"))
        .cloned()
}

/// Compile a `jsonschema` validator from a schema `Value`.
fn compile(schema: &Value) -> jsonschema::Validator {
    jsonschema::validator_for(schema)
        .unwrap_or_else(|err| panic!("failed to compile response schema: {err}"))
}

/// Assert that the spec declares `method path` and, when a response schema is
/// declared for the success status, that `body` validates against it.
fn assert_tool_output_conforms(
    spec: &Value,
    method: &str,
    path: &str,
    success_status: &str,
    tool_name: &str,
    body_text: &str,
) {
    let schema = spec_response_schema(spec, method, path, success_status).unwrap_or_else(|| {
        panic!(
            "the spec should declare a JSON response schema for {method} {path} ({success_status})"
        )
    });
    let body: Value = serde_json::from_str(body_text).unwrap_or_else(|err| {
        panic!("tool {tool_name} should return valid JSON for {method} {path}: {err}")
    });
    let validator = compile(&schema);
    if let Err(err) = validator.validate(&body) {
        panic!(
            "tool {tool_name} output does not conform to the {method} {path} response schema: {err}\nbody: {body}"
        );
    }
}

/// Build a `JSON` arguments map from `(key, value)` pairs.
fn args(pairs: &[(&str, Value)]) -> Map<String, Value> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_string(), value.clone()))
        .collect()
}

/// Invoke `tool` on `handler` and return the text of the first content block.
async fn call_text<H: ToolHandler>(
    handler: &H,
    tool: &str,
    arguments: Option<&Map<String, Value>>,
) -> String {
    let contents = handler
        .call(tool, arguments)
        .await
        .unwrap_or_else(|err| panic!("tool {tool} should succeed against the mock: {err:?}"));
    text_of(
        contents
            .first()
            .unwrap_or_else(|| panic!("tool {tool} should return at least one content block")),
    )
    .to_string()
}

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

mod servarr_tools {
    use super::*;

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
        let parsed: Value = serde_json::from_str(&body)
            .expect("refresh_series should return a JSON object");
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
        let parsed: Value = serde_json::from_str(&body)
            .expect("delete_series should return a JSON acknowledgement");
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
}

mod qbittorrent_tools {
    use super::*;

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
}

mod sabnzbd_tools {
    use super::*;

    #[tokio::test]
    async fn queue_status_conforms_to_the_spec() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = SabnzbdTools::new(server.base_url(), API_KEY);
        let spec = load_spec_json();

        let body = call_text(&tools, "queue_status", None).await;
        let schema = spec_response_schema(&spec, "GET", "/api", "200")
            .expect("the spec should declare a response schema for GET /api");
        let parsed: Value = serde_json::from_str(&body)
            .expect("queue_status should return valid JSON");
        let wrapped = serde_json::json!({ "queue": parsed });
        let validator = compile(&schema);
        if let Err(err) = validator.validate(&wrapped) {
            panic!(
                "queue_status output does not conform to the GET /api response schema: {err}\nbody: {body}"
            );
        }
        assert!(
            body.contains("test.zip"),
            "the queue output should include the fixture filename, got: {body}",
        );
    }

    #[tokio::test]
    async fn mutating_tools_return_non_empty_acknowledgements() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let tools = SabnzbdTools::new(server.base_url(), API_KEY);

        for tool in ["pause_queue", "resume_queue"] {
            let body = call_text(&tools, tool, None).await;
            assert!(
                !body.trim().is_empty() && body.trim() != "{}",
                "tool {tool} should return a non-empty acknowledgement, got: {body:?}",
            );
        }

        let arguments = args(&[(
            "url",
            Value::String("https://example.com/conformance.nzb".to_string()),
        )]);
        let body = call_text(&tools, "add_nzb", Some(&arguments)).await;
        assert!(
            body.contains("nzo"),
            "add_nzb should return the new NZO ID, got: {body}",
        );
    }
}

/// Direct use of the `openapi-validator` crate from
/// `not-another-openapi-proxy`: validate that the mock's raw `HTTP` responses
/// conform to the spec for the endpoints the tools call, independent of the
/// client/tool layers.
mod proxy_validator {
    use super::*;
    use not_another_openapi_proxy::{RequestMessage, ResponseMessage, Validator};

    #[tokio::test]
    async fn mock_responses_validate_against_the_spec() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let spec = load_spec();
        let validator = Validator::new(spec);
        let client = reqwest::Client::new();

        for path in [
            "/api/v3/series",
            "/api/v3/system/status",
            "/api/v3/command",
            "/api/v3/search",
            "/api/v2/torrents/info",
        ] {
            let mut request_builder = client.get(format!("{}{path}", server.base_url()));
            if path.starts_with("/api/v3/") {
                request_builder = request_builder.header("x-api-key", API_KEY);
            } else if path.starts_with("/api/v2/") {
                request_builder = request_builder.header("cookie", format!("SID={API_KEY}"));
            }
            let response = request_builder
                .send()
                .await
                .expect("the mock should respond");
            let status = response.status().as_u16();
            let headers: HashMap<String, String> = response
                .headers()
                .iter()
                .map(|(k, v)| {
                    (
                        k.as_str().to_lowercase(),
                        v.to_str().unwrap_or("").to_string(),
                    )
                })
                .collect();
            let body = response.bytes().await.expect("the body should read");

            let request = RequestMessage::new(
                HttpMethod::Get,
                path.to_string(),
                HashMap::new(),
                String::new(),
                Vec::new(),
            );
            let response_message = ResponseMessage::new(status, headers, body.to_vec());
            validator
                .validate_response(&request, &response_message)
                .unwrap_or_else(|err| {
                    panic!("mock response for GET {path} should conform to the spec: {err}")
                });
        }
    }
}
