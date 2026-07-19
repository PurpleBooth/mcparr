//! Shared helpers for the `OpenAPI` conformance test targets.
//!
//! Every target in this directory invokes `MCP` tools from `mcparr-tools`
//! against the in-process [`MockServer`] and checks the tool's output for
//! conformance with the published `API` specification of that family.

// Each test target compiles this module independently and uses a different
// subset of the helpers, so unused-function warnings per target are noise.
#![allow(dead_code)]

use std::fs;

use mcparr_server::ToolHandler;
use not_another_openapi_proxy::Specification;
use serde_json::{Map, Value};

/// The single `API` key accepted by the mock across all three families.
pub const API_KEY: &str = "test-api-key";

/// Path to the comprehensive `OpenAPI` spec covering all mock endpoints.
/// It lives in the `mcparr-dev-mock` crate's test schemas and is shared with the
/// drift-detection suite.
const SPEC_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../mcparr-dev-mock/tests/schemas/mcparr-mock-openapi.json"
);

/// Load the comprehensive `OpenAPI` spec covering all mock endpoints.
pub fn load_spec() -> Specification {
    let contents = fs::read_to_string(SPEC_PATH)
        .unwrap_or_else(|err| panic!("failed to read {SPEC_PATH}: {err}"));
    Specification::parse(&contents)
        .unwrap_or_else(|err| panic!("failed to parse {SPEC_PATH} as OpenAPI: {err}"))
}

/// Load the spec as raw `JSON` so we can inspect response schemas directly.
pub fn load_spec_json() -> Value {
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
pub fn spec_response_schema(spec: &Value, method: &str, path: &str, status: &str) -> Option<Value> {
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
pub fn compile(schema: &Value) -> jsonschema::Validator {
    jsonschema::validator_for(schema)
        .unwrap_or_else(|err| panic!("failed to compile response schema: {err}"))
}

/// Assert that the spec declares `method path` and, when a response schema is
/// declared for the success status, that `body` validates against it.
pub fn assert_tool_output_conforms(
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
pub fn args(pairs: &[(&str, Value)]) -> Map<String, Value> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_string(), value.clone()))
        .collect()
}

/// Invoke `tool` on `handler` and return the text of the first content block.
pub async fn call_text<H: ToolHandler>(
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
