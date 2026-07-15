//! Contract-validation tests: the mock server's `JSON` output is validated
//! against `JSON Schema` documents that mirror the published upstream `API`
//! contracts.
//!
//! The Servarr schemas (`servarr-series.json`, `servarr-system-status.json`)
//! are extracted from the real Sonarr `OpenAPI` 3.0 spec and shared across the
//! Servarr family. The `qBittorrent` and `SABnzbd` schemas are hand-authored
//! from the published wiki `API` docs (neither project ships a
//! machine-readable spec).
//!
//! Each test fetches the raw `JSON` from the mock server and feeds it through
//! a `jsonschema` validator compiled from the corresponding schema file.

use std::fs;

use jsonschema::Validator;
use mcparr_client::{
    QbittorrentClient, QueueDto, SabnzbdClient, SeriesDto, ServarrClient, SystemStatusDto,
    TorrentDto,
};
use mcparr_mock::MockServer;
use serde_json::Value;

/// The single `API` key accepted by the mock across all three families.
const API_KEY: &str = "test-api-key";

/// Load and compile a `JSON Schema` from `tests/schemas/<name>.json`.
fn load_schema(name: &str) -> (&'static str, Validator) {
    let path = format!("tests/schemas/{name}.json");
    let contents =
        fs::read_to_string(&path).unwrap_or_else(|err| panic!("failed to read {path}: {err}"));
    let schema: Value = serde_json::from_str(&contents)
        .unwrap_or_else(|err| panic!("failed to parse {path} as JSON: {err}"));
    let validator = jsonschema::validator_for(&schema)
        .unwrap_or_else(|err| panic!("failed to compile schema {path}: {err}"));
    let contents_ref: &'static str = Box::leak(contents.into_boxed_str());
    (contents_ref, validator)
}

/// Assert that `instance` validates against the compiled `schema`.
fn assert_valid(schema_text: &str, validator: &Validator, instance: &Value) {
    if let Err(err) = validator.validate(instance) {
        panic!(
            "mock output does not conform to the published API contract:\n  schema: {schema_text}\n  error: {err}\n  instance: {instance}",
        );
    }
}

mod servarr {
    use super::{
        API_KEY, MockServer, SeriesDto, ServarrClient, SystemStatusDto, assert_valid, load_schema,
    };

    #[tokio::test]
    async fn mock_series_output_matches_openapi_contract() {
        let (schema_text, validator) = load_schema("servarr-series");
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = ServarrClient::new(server.base_url(), API_KEY);

        let series = client
            .series()
            .await
            .expect("the client should fetch the series list");
        let dtos: Vec<SeriesDto> = series.into_iter().map(SeriesDto::from).collect();
        let json = serde_json::to_value(&dtos)
            .expect("series should serialise back to JSON for schema validation");

        // The endpoint returns an array — validate each element.
        let array = json
            .as_array()
            .expect("series should serialise to a JSON array");
        assert!(
            !array.is_empty(),
            "the mock should return at least one series",
        );
        for entry in array {
            assert_valid(schema_text, &validator, entry);
        }
    }

    #[tokio::test]
    async fn mock_system_status_matches_openapi_contract() {
        let (schema_text, validator) = load_schema("servarr-system-status");
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = ServarrClient::new(server.base_url(), API_KEY);

        let status = client
            .system_status()
            .await
            .expect("the client should fetch system status");
        let dto = SystemStatusDto::from(status);
        let json = serde_json::to_value(&dto)
            .expect("system status should serialise back to JSON for schema validation");
        assert_valid(schema_text, &validator, &json);
    }
}

mod qbittorrent {
    use super::{API_KEY, MockServer, QbittorrentClient, TorrentDto, assert_valid, load_schema};

    #[tokio::test]
    async fn mock_torrent_output_matches_api_contract() {
        let (schema_text, validator) = load_schema("qbittorrent-torrent");
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let mut client = QbittorrentClient::new(server.base_url());

        client
            .login("admin", API_KEY)
            .await
            .expect("login should succeed");

        let torrents = client
            .torrents()
            .await
            .expect("the client should fetch the torrent list");
        let dtos: Vec<TorrentDto> = torrents.into_iter().map(TorrentDto::from).collect();
        let json = serde_json::to_value(&dtos)
            .expect("torrents should serialise back to JSON for schema validation");

        let array = json
            .as_array()
            .expect("torrents should serialise to a JSON array");
        assert!(
            !array.is_empty(),
            "the mock should return at least one torrent",
        );
        for entry in array {
            assert_valid(schema_text, &validator, entry);
        }
    }
}

mod sabnzbd {
    use super::{API_KEY, MockServer, QueueDto, SabnzbdClient, assert_valid, load_schema};

    #[tokio::test]
    async fn mock_queue_output_matches_api_contract() {
        let (schema_text, validator) = load_schema("sabnzbd-queue");
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");
        let client = SabnzbdClient::new(server.base_url(), API_KEY);

        let queue = client
            .queue()
            .await
            .expect("the client should fetch the queue");

        // Re-wrap in the top-level { "queue": ... } shape the real API returns.
        let queue_dto = QueueDto::from(queue);
        let queue_json = serde_json::to_value(&queue_dto)
            .expect("queue should serialise back to JSON for schema validation");
        let wrapper = serde_json::json!({ "queue": queue_json });
        assert_valid(schema_text, &validator, &wrapper);
    }
}
