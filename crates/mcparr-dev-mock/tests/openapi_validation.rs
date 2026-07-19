//! `OpenAPI` request-validation tests for the `Servarr` mock endpoints.
//!
//! These tests validate that the requests sent by `ServarrClient` conform to
//! the published `Servarr` `OpenAPI` specification, using the `oasert` crate.
//! The spec is a minimal subset covering exactly the endpoints the mock serves.

use std::fs;

use http::{HeaderMap, Method};
use oasert::types::HttpLike;
use oasert::validator::OpenApiPayloadValidator;
use serde_json::Value;

/// Load the test `OpenAPI` spec from `tests/schemas/servarr-openapi.json`.
fn load_spec() -> Value {
    let path = "tests/schemas/servarr-openapi.json";
    let contents =
        fs::read_to_string(path).unwrap_or_else(|err| panic!("failed to read {path}: {err}"));
    serde_json::from_str(&contents)
        .unwrap_or_else(|err| panic!("failed to parse {path} as JSON: {err}"))
}

/// A simple wrapper that implements `HttpLike` for validation.
struct ValidationRequest {
    method: Method,
    path: String,
    headers: HeaderMap,
    body: Option<Value>,
}

impl HttpLike<Value> for ValidationRequest {
    fn method(&self) -> &Method {
        &self.method
    }

    fn path(&self) -> &str {
        &self.path
    }

    fn headers(&self) -> &HeaderMap {
        &self.headers
    }

    fn body(&self) -> Option<Value> {
        self.body.clone()
    }

    fn query(&self) -> Option<&str> {
        None
    }
}

/// Create a `ValidationRequest` for a `GET` to the mock at `path`.
fn get_request(path: &str) -> ValidationRequest {
    ValidationRequest {
        method: Method::GET,
        path: path.to_string(),
        headers: HeaderMap::new(),
        body: None,
    }
}

/// Create a `ValidationRequest` for a `POST` with a `JSON` body.
fn post_request(path: &str, body: Value) -> ValidationRequest {
    let mut headers = HeaderMap::new();
    headers.insert(
        "content-type",
        "application/json"
            .parse()
            .expect("content-type header is valid"),
    );
    ValidationRequest {
        method: Method::POST,
        path: path.to_string(),
        headers,
        body: Some(body),
    }
}

/// Create a `ValidationRequest` for a `DELETE` to the mock at `path`.
fn delete_request(path: &str) -> ValidationRequest {
    ValidationRequest {
        method: Method::DELETE,
        path: path.to_string(),
        headers: HeaderMap::new(),
        body: None,
    }
}

mod valid_requests {
    use super::*;

    #[test]
    fn get_series_list_is_valid() {
        let spec = load_spec();
        let validator = OpenApiPayloadValidator::new(spec)
            .expect("the test spec should compile into a validator");

        let request = get_request("/api/v3/series");
        validator
            .validate_request(&request, None)
            .expect("GET /api/v3/series should be a valid request");
    }

    #[test]
    fn get_system_status_is_valid() {
        let spec = load_spec();
        let validator = OpenApiPayloadValidator::new(spec)
            .expect("the test spec should compile into a validator");

        let request = get_request("/api/v3/system/status");
        validator
            .validate_request(&request, None)
            .expect("GET /api/v3/system/status should be a valid request");
    }

    #[test]
    fn post_series_with_title_and_tvdb_id_is_valid() {
        let spec = load_spec();
        let validator = OpenApiPayloadValidator::new(spec)
            .expect("the test spec should compile into a validator");

        let body = serde_json::json!({
            "title": "Test Show",
            "tvdbId": 12345
        });
        let request = post_request("/api/v3/series", body);
        validator
            .validate_request(&request, None)
            .expect("POST /api/v3/series with title and tvdbId should be valid");
    }

    #[test]
    fn delete_series_by_id_is_valid() {
        let spec = load_spec();
        let validator = OpenApiPayloadValidator::new(spec)
            .expect("the test spec should compile into a validator");

        let request = delete_request("/api/v3/series/1");
        validator
            .validate_request(&request, None)
            .expect("DELETE /api/v3/series/1 should be a valid request");
    }

    #[test]
    fn post_command_with_name_and_series_id_is_valid() {
        let spec = load_spec();
        let validator = OpenApiPayloadValidator::new(spec)
            .expect("the test spec should compile into a validator");

        let body = serde_json::json!({
            "name": "RefreshSeries",
            "seriesId": 1
        });
        let request = post_request("/api/v3/command", body);
        validator
            .validate_request(&request, None)
            .expect("POST /api/v3/command with name and seriesId should be valid");
    }
}

mod invalid_requests {
    use super::*;

    #[test]
    fn post_series_missing_title_is_rejected() {
        let spec = load_spec();
        let validator = OpenApiPayloadValidator::new(spec)
            .expect("the test spec should compile into a validator");

        let body = serde_json::json!({
            "tvdbId": 12345
        });
        let request = post_request("/api/v3/series", body);
        let result = validator.validate_request(&request, None);
        assert!(
            result.is_err(),
            "POST /api/v3/series without the required 'title' field should be rejected",
        );
    }

    #[test]
    fn post_series_missing_tvdb_id_is_rejected() {
        let spec = load_spec();
        let validator = OpenApiPayloadValidator::new(spec)
            .expect("the test spec should compile into a validator");

        let body = serde_json::json!({
            "title": "Test Show"
        });
        let request = post_request("/api/v3/series", body);
        let result = validator.validate_request(&request, None);
        assert!(
            result.is_err(),
            "POST /api/v3/series without the required 'tvdbId' field should be rejected",
        );
    }

    #[test]
    fn post_series_with_wrong_type_for_tvdb_id_is_rejected() {
        let spec = load_spec();
        let validator = OpenApiPayloadValidator::new(spec)
            .expect("the test spec should compile into a validator");

        let body = serde_json::json!({
            "title": "Test Show",
            "tvdbId": "not-a-number"
        });
        let request = post_request("/api/v3/series", body);
        let result = validator.validate_request(&request, None);
        assert!(
            result.is_err(),
            "POST /api/v3/series with a string tvdbId should be rejected",
        );
    }

    #[test]
    fn post_command_missing_name_is_rejected() {
        let spec = load_spec();
        let validator = OpenApiPayloadValidator::new(spec)
            .expect("the test spec should compile into a validator");

        let body = serde_json::json!({
            "seriesId": 1
        });
        let request = post_request("/api/v3/command", body);
        let result = validator.validate_request(&request, None);
        assert!(
            result.is_err(),
            "POST /api/v3/command without the required 'name' field should be rejected",
        );
    }

    #[test]
    fn post_command_with_extra_fields_is_accepted() {
        let spec = load_spec();
        let validator = OpenApiPayloadValidator::new(spec)
            .expect("the test spec should compile into a validator");

        let body = serde_json::json!({
            "name": "RefreshSeries",
            "seriesId": 1,
            "extraField": "should be allowed in OpenAPI by default"
        });
        let request = post_request("/api/v3/command", body);
        let result = validator.validate_request(&request, None);
        assert!(
            result.is_ok(),
            "POST with extra undocumented fields should be accepted (OpenAPI allows additionalProperties by default)",
        );
    }
}
