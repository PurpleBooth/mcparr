//! `OpenAPI` conformance tests for the `SABnzbd` tools: every `MCP` tool exposed
//! by [`SabnzbdTools`] is invoked against the in-process [`MockServer`], and
//! the tool's output is checked for conformance with the `SABnzbd` `API`
//! specification.

mod common;

use common::{API_KEY, args, call_text, compile, load_spec_json, spec_response_schema};
use mcparr_dev_mock::MockServer;
use mcparr_tools::SabnzbdTools;
use serde_json::Value;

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
    let parsed: Value = serde_json::from_str(&body).expect("queue_status should return valid JSON");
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
