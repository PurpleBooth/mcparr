//! Drift-detection tests: the mock server's responses are validated against an
//! `OpenAPI` specification using `not-another-openapi-proxy`'s
//! `openapi-validator` crate.
//!
//! The `DriftChecker` enumerates every operation in the spec, sends a request
//! to the mock server via an `HTTP` client, and validates the response.
//! Any drift — wrong status code, missing fields, wrong types — fails the
//! test.

use std::collections::HashMap;
use std::fs;

use mcparr_mock::MockServer;
use not_another_openapi_proxy::{
    DriftChecker, HttpMethod, MockClient, RequestMessage, ResponseMessage, Specification,
};
use tokio::runtime::Handle;

/// The single `API` key accepted by the mock across all three families.
const API_KEY: &str = "test-api-key";

/// Load the comprehensive `OpenAPI` spec covering all mock endpoints.
fn load_spec() -> Specification {
    let path = "tests/schemas/mcparr-mock-openapi.json";
    let contents =
        fs::read_to_string(path).unwrap_or_else(|err| panic!("failed to read {path}: {err}"));
    Specification::parse(&contents)
        .unwrap_or_else(|err| panic!("failed to parse {path} as OpenAPI: {err}"))
}

/// Build a valid request body for `POST`/`PUT` endpoints, based on the path
/// and method. The `DriftChecker` sends bare requests without bodies; the mock
/// server expects properly-typed `JSON` payloads.
fn build_body(path: &str, method: HttpMethod) -> Option<(String, Vec<u8>)> {
    if method == HttpMethod::Post || method == HttpMethod::Put {
        if path == "/api/v3/series" && method == HttpMethod::Post {
            let body = serde_json::json!({"title": "Test Show", "tvdbId": 12345});
            return Some((
                "application/json".to_string(),
                body.to_string().into_bytes(),
            ));
        }
        if path == "/api/v3/command" && method == HttpMethod::Post {
            let body = serde_json::json!({"name": "RefreshSeries", "seriesId": 1});
            return Some((
                "application/json".to_string(),
                body.to_string().into_bytes(),
            ));
        }
        if path == "/api/v3/series/{id}" || path.starts_with("/api/v3/series/") {
            let body = serde_json::json!({"id": 1, "title": "Test Show"});
            return Some((
                "application/json".to_string(),
                body.to_string().into_bytes(),
            ));
        }
        if path == "/api/v2/auth/login" {
            let body = format!("username=admin&password={API_KEY}");
            return Some((
                "application/x-www-form-urlencoded".to_string(),
                body.into_bytes(),
            ));
        }
    }
    None
}

/// An adapter that implements `MockClient` by making real `HTTP` requests to
/// the running mock server using async `reqwest`.
///
/// The `openapi-validator` crate's `MockClient` trait is synchronous, so we
/// bridge from async using `tokio::task::block_in_place` to drive the async
/// `reqwest` call from within the Tokio runtime.
struct AsyncReqwestMockClient {
    base_url: String,
    client: reqwest::Client,
}

impl AsyncReqwestMockClient {
    fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            client: reqwest::Client::new(),
        }
    }
}

impl MockClient for AsyncReqwestMockClient {
    fn fetch(&self, request: &RequestMessage) -> Result<ResponseMessage, String> {
        let path = request.path().to_string();
        let method = *request.method();
        let http_method = match method {
            HttpMethod::Get => reqwest::Method::GET,
            HttpMethod::Post => reqwest::Method::POST,
            HttpMethod::Put => reqwest::Method::PUT,
            HttpMethod::Delete => reqwest::Method::DELETE,
            HttpMethod::Patch => reqwest::Method::PATCH,
            HttpMethod::Head => reqwest::Method::HEAD,
            HttpMethod::Options => reqwest::Method::OPTIONS,
            HttpMethod::Trace => reqwest::Method::TRACE,
        };

        // The `DriftChecker` sends requests without auth headers or query
        // parameters. The mock server requires auth, so we inject the
        // appropriate credentials based on the endpoint family.
        let url = if path == "/api" || path == "/sabnzbd/api" {
            format!(
                "{}{}?mode=queue&output=json&apikey={}",
                self.base_url, path, API_KEY,
            )
        } else {
            format!("{}{}", self.base_url, path)
        };

        let client = self.client.clone();
        let body_info = build_body(&path, method);

        tokio::task::block_in_place(|| {
            let handle = Handle::current();
            handle.block_on(async move {
                let mut req_builder = client.request(http_method, &url);

                // Add auth based on endpoint family.
                if path.starts_with("/api/v3/") {
                    req_builder = req_builder.header("x-api-key", API_KEY);
                } else if path.starts_with("/api/v2/") {
                    req_builder = req_builder.header("cookie", format!("SID={API_KEY}"));
                }

                // Inject request body for POST/PUT endpoints.
                if let Some((content_type, body_bytes)) = &body_info {
                    req_builder = req_builder
                        .header("content-type", content_type)
                        .body(body_bytes.clone());
                }

                let response = req_builder
                    .send()
                    .await
                    .map_err(|e| format!("HTTP request failed: {e}"))?;

                let status = response.status().as_u16();
                let response_headers = response
                    .headers()
                    .iter()
                    .map(|(k, v)| {
                        (
                            k.as_str().to_lowercase(),
                            v.to_str().unwrap_or("").to_string(),
                        )
                    })
                    .collect::<HashMap<_, _>>();
                let body = response
                    .bytes()
                    .await
                    .map_err(|e| format!("failed to read body: {e}"))?;

                Ok(ResponseMessage::new(
                    status,
                    response_headers,
                    body.to_vec(),
                ))
            })
        })
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn mock_server_has_no_drift_against_openapi_spec() {
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");

    let spec = load_spec();
    let checker = DriftChecker::new(spec);

    let mock_client = AsyncReqwestMockClient::new(&server.base_url());
    let report = checker.check(&mock_client);

    assert!(
        report.total_operations() > 0,
        "the spec should contain at least one operation",
    );

    if !report.is_clean() {
        let failures: Vec<String> = report
            .drifts()
            .iter()
            .map(|d| {
                format!(
                    "  {} {} ({}): {}",
                    d.method().as_str(),
                    d.pattern(),
                    d.operation_id(),
                    d.message(),
                )
            })
            .collect();
        panic!(
            "drift detected in {}/{} operations:\n{}",
            report.drifted(),
            report.total_operations(),
            failures.join("\n"),
        );
    }

    println!(
        "No drift detected \u{2014} all {} mock responses match the spec.",
        report.total_operations(),
    );
}
