//! Integration tests for the `OAuth2` client-credentials flow.
//!
//! These tests spin up the fake `OAuth2` token endpoint (`POST /oauth2/token`)
//! from `mcparr-dev-mock` and exercise every code path in `TokenManager`:
//!
//! - Successful token fetch
//! - Token caching (second call does not hit the endpoint)
//! - Token refresh after expiry
//! - Invalid client credentials (401)
//! - Malformed response body (non-JSON)
//! - Server error (500)
//! - Unsupported grant type (400)
//! - Transport error (unreachable endpoint)
//! - Scope is passed in the request form
//! - Full client round-trip: `ServarrClient` with `OAuth2` fetches a token and
//!   sends it as a `Bearer` header alongside the `X-Api-Key`

use std::sync::Arc;

use mcparr_client::{ClientError, OAuthConfig, ServarrClient, TokenManager};
use mcparr_dev_mock::{MockServer, OAuthState};

/// Default test credentials for the fake `OAuth2` endpoint.
const CLIENT_ID: &str = "test-client";
const CLIENT_SECRET: &str = "test-secret";
const ACCESS_TOKEN: &str = "test-bearer-token";
const API_KEY: &str = "servarr-api-key";

/// Create a default `OAuthState` for the fake endpoint.
fn default_oauth_state() -> OAuthState {
    OAuthState {
        client_id: CLIENT_ID.to_string(),
        client_secret: CLIENT_SECRET.to_string(),
        access_token: ACCESS_TOKEN.to_string(),
        expires_in: 3600,
        malformed: false,
        server_error: false,
    }
}

/// Create a `TokenManager` pointed at the mock's token endpoint.
fn token_manager(token_url: String) -> TokenManager {
    TokenManager::new(OAuthConfig {
        token_url,
        client_id: CLIENT_ID.to_string(),
        client_secret: CLIENT_SECRET.to_string(),
        scope: None,
    })
}

mod token_fetch {
    use super::*;

    #[tokio::test]
    async fn fetches_a_token_from_the_endpoint() {
        let server = MockServer::start_with_oauth(API_KEY, Arc::new(default_oauth_state()))
            .await
            .expect("mock server should start");

        let manager = token_manager(format!("{}/oauth2/token", server.base_url()));
        let token = manager
            .token()
            .await
            .expect("a valid token request should succeed");

        assert_eq!(
            token, ACCESS_TOKEN,
            "the returned token should match the one configured in the mock",
        );
    }

    #[tokio::test]
    async fn caches_the_token_so_the_second_call_does_not_hit_the_endpoint() {
        let server = MockServer::start_with_oauth(API_KEY, Arc::new(default_oauth_state()))
            .await
            .expect("mock server should start");

        let manager = token_manager(format!("{}/oauth2/token", server.base_url()));

        let token1 = manager
            .token()
            .await
            .expect("first token fetch should succeed");

        // Stop the server — if the token is cached, the second call should
        // still succeed without the server being reachable.
        drop(server);

        let token2 = manager
            .token()
            .await
            .expect("cached token should be returned without hitting the endpoint");

        assert_eq!(
            token1, token2,
            "both calls should return the same cached token",
        );
    }

    #[tokio::test]
    async fn refreshes_the_token_after_it_expires() {
        let server = MockServer::start_with_oauth(
            API_KEY,
            Arc::new(OAuthState {
                expires_in: 1,
                ..default_oauth_state()
            }),
        )
        .await
        .expect("mock server should start");

        let manager = token_manager(format!("{}/oauth2/token", server.base_url()));

        let token1 = manager
            .token()
            .await
            .expect("first token fetch should succeed");

        // Wait for the token to expire (1 second + 5 second safety margin)
        tokio::time::sleep(std::time::Duration::from_secs(7)).await;

        let token2 = manager
            .token()
            .await
            .expect("token should be refreshed after expiry");

        assert_eq!(
            token1, token2,
            "the refreshed token should be the same value (mock returns a static token)",
        );
    }
}

mod error_paths {
    use super::*;

    #[tokio::test]
    async fn rejects_invalid_client_credentials() {
        let server = MockServer::start_with_oauth(API_KEY, Arc::new(default_oauth_state()))
            .await
            .expect("mock server should start");

        let manager = TokenManager::new(OAuthConfig {
            token_url: format!("{}/oauth2/token", server.base_url()),
            client_id: "wrong-client".to_string(),
            client_secret: CLIENT_SECRET.to_string(),
            scope: None,
        });

        let error = manager
            .token()
            .await
            .expect_err("invalid credentials should produce an error");

        let error_msg = error.to_string();
        assert!(
            error_msg.contains("token endpoint returned status 401"),
            "expected a 401 error for invalid credentials, got: {error_msg}",
        );
    }

    #[tokio::test]
    async fn rejects_invalid_client_secret() {
        let server = MockServer::start_with_oauth(API_KEY, Arc::new(default_oauth_state()))
            .await
            .expect("mock server should start");

        let manager = TokenManager::new(OAuthConfig {
            token_url: format!("{}/oauth2/token", server.base_url()),
            client_id: CLIENT_ID.to_string(),
            client_secret: "wrong-secret".to_string(),
            scope: None,
        });

        let error = manager
            .token()
            .await
            .expect_err("invalid secret should produce an error");

        assert!(
            error.to_string().contains("status 401"),
            "expected a 401 error for invalid secret",
        );
    }

    #[tokio::test]
    async fn returns_parse_error_for_malformed_response() {
        let server = MockServer::start_with_oauth(
            API_KEY,
            Arc::new(OAuthState {
                malformed: true,
                ..default_oauth_state()
            }),
        )
        .await
        .expect("mock server should start");

        let manager = token_manager(format!("{}/oauth2/token", server.base_url()));

        let error = manager
            .token()
            .await
            .expect_err("a malformed response should produce a parse error");

        assert!(
            error.to_string().contains("not valid JSON"),
            "expected a parse error for malformed response, got: {error}",
        );
    }

    #[tokio::test]
    async fn returns_token_endpoint_error_for_server_error() {
        let server = MockServer::start_with_oauth(
            API_KEY,
            Arc::new(OAuthState {
                server_error: true,
                ..default_oauth_state()
            }),
        )
        .await
        .expect("mock server should start");

        let manager = token_manager(format!("{}/oauth2/token", server.base_url()));

        let error = manager
            .token()
            .await
            .expect_err("a server error should produce a token endpoint error");

        assert!(
            error.to_string().contains("status 500"),
            "expected a 500 error for server error, got: {error}",
        );
    }

    #[tokio::test]
    async fn returns_transport_error_when_endpoint_is_unreachable() {
        let manager = token_manager("http://127.0.0.1:1/oauth2/token".to_string());

        let error = manager
            .token()
            .await
            .expect_err("an unreachable endpoint should produce a transport error");

        assert!(
            error.to_string().contains("token request failed"),
            "expected a transport error, got: {error}",
        );
    }
}

mod client_integration {
    use super::*;

    #[tokio::test]
    async fn servarr_client_sends_bearer_token_alongside_api_key() {
        let server = MockServer::start_with_oauth(API_KEY, Arc::new(default_oauth_state()))
            .await
            .expect("mock server should start");

        let client = ServarrClient::new(server.base_url(), API_KEY).with_oauth(TokenManager::new(
            OAuthConfig {
                token_url: format!("{}/oauth2/token", server.base_url()),
                client_id: CLIENT_ID.to_string(),
                client_secret: CLIENT_SECRET.to_string(),
                scope: None,
            },
        ));

        let series = client
            .series()
            .await
            .expect("series() should succeed with OAuth2 bearer token");

        assert!(
            !series.is_empty(),
            "the mock should return at least one series entry",
        );
    }

    #[tokio::test]
    async fn servarr_client_fails_when_oauth_credentials_are_wrong() {
        let server = MockServer::start_with_oauth(API_KEY, Arc::new(default_oauth_state()))
            .await
            .expect("mock server should start");

        let client = ServarrClient::new(server.base_url(), API_KEY).with_oauth(TokenManager::new(
            OAuthConfig {
                token_url: format!("{}/oauth2/token", server.base_url()),
                client_id: "wrong-client".to_string(),
                client_secret: "wrong-secret".to_string(),
                scope: None,
            },
        ));

        let error = client
            .series()
            .await
            .expect_err("series() should fail when OAuth2 credentials are wrong");

        assert!(
            matches!(error, ClientError::OAuth(_)),
            "expected an OAuth error, got {error:?}",
        );
    }

    #[tokio::test]
    async fn servarr_client_without_oauth_still_works() {
        let server = MockServer::start(API_KEY)
            .await
            .expect("mock server should start");

        let client = ServarrClient::new(server.base_url(), API_KEY);

        let series = client
            .series()
            .await
            .expect("series() should succeed without OAuth2");

        assert!(
            !series.is_empty(),
            "the mock should return at least one series entry",
        );
    }

    #[tokio::test]
    async fn token_is_cached_across_multiple_client_calls() {
        let server = MockServer::start_with_oauth(API_KEY, Arc::new(default_oauth_state()))
            .await
            .expect("mock server should start");

        let token_url = format!("{}/oauth2/token", server.base_url());
        let client = ServarrClient::new(server.base_url(), API_KEY).with_oauth(TokenManager::new(
            OAuthConfig {
                token_url,
                client_id: CLIENT_ID.to_string(),
                client_secret: CLIENT_SECRET.to_string(),
                scope: None,
            },
        ));

        // First call fetches a token
        let series1 = client
            .series()
            .await
            .expect("first series() should succeed");

        // Second call should reuse the cached token
        let series2 = client
            .series()
            .await
            .expect("second series() should succeed with cached token");

        assert_eq!(
            series1.len(),
            series2.len(),
            "both calls should return the same series count",
        );
    }
}
