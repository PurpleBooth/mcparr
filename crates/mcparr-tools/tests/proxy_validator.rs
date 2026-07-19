//! Direct use of the `not-another-openapi-proxy` crate: validate that the
//! mock's raw `HTTP` responses conform to the spec for the endpoints the
//! tools call, independent of the client/tool layers.

mod common;

use std::collections::HashMap;

use common::{API_KEY, load_spec};
use mcparr_dev_mock::MockServer;
use not_another_openapi_proxy::{HttpMethod, RequestMessage, ResponseMessage, Validator};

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
