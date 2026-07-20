//! Value-asserting integration tests for the `Servarr` client.
//!
//! Covers the one surviving mutant in `servarr.rs`: `delete_series -> Ok(())`.
//! The existing `integration.rs::servarr_operational::deletes_a_series` only
//! asserts `is_ok()`, so the `Ok(())` mutation survives. A wrong-key rejection
//! test confirms `delete_series` actually contacts the server: the real code
//! returns `BadStatus`, the `Ok(())` mutant would return `Ok(())`.

use mcparr_client::ServarrClient;
use mcparr_dev_mock::MockServer;

/// The single `API` key accepted by the mock.
const API_KEY: &str = "test-api-key";

#[tokio::test]
async fn delete_series_rejects_a_wrong_api_key() {
    // The `replace delete_series -> Ok(())` mutant returns Ok(()) for any
    // input. The real code sends a DELETE that the mock rejects with 401 when
    // the API key is wrong — producing BadStatus, not Ok(()).
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = ServarrClient::new(server.base_url(), "wrong-key");

    let error = client
        .delete_series(1)
        .await
        .expect_err("delete_series with a wrong key should be rejected");
    assert!(
        matches!(error, mcparr_client::ClientError::BadStatus { .. }),
        "expected BadStatus for an unauthorised delete_series, got {error:?}",
    );
}

#[tokio::test]
async fn delete_series_succeeds_with_a_valid_key() {
    // Positive counterpart: with the correct key, the real code returns Ok(()).
    // Together with the rejection test, this pins both branches so the mutant
    // (which returns Ok(()) for the wrong key too) is caught.
    let server = MockServer::start(API_KEY)
        .await
        .expect("mock server should start");
    let client = ServarrClient::new(server.base_url(), API_KEY);

    client
        .delete_series(1)
        .await
        .expect("delete_series should succeed with a valid key");
}
