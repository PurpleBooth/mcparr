//! `OAuth2` client-credentials token manager.
//!
//! Fetches and caches bearer tokens from an authorization server's token
//! endpoint using the `client_credentials` grant. Tokens are refreshed
//! automatically when they expire.
//!
//! This is used when an upstream media service sits behind an `OAuth2` auth
//! proxy (e.g. `OAuth2 Proxy`, `Authentik`, `Keycloak`). The `MCP` server
//! authenticates as a machine-to-machine client and presents the resulting
//! bearer token alongside (or instead of) the upstream service's native
//! `API` key.

use std::sync::Arc;
use std::time::{Duration, Instant};

use miette::Diagnostic;
use serde::Deserialize;
use thiserror::Error;
use tokio::sync::Mutex;

/// Errors raised while obtaining or refreshing an `OAuth2` token.
#[derive(Debug, Error, Diagnostic)]
pub enum OAuthError {
    /// The token endpoint returned a non-success `HTTP` status.
    #[error("OAuth2 token endpoint returned status {status}: {body}")]
    #[diagnostic(
        code(mcparr::oauth::token_endpoint),
        help("verify the issuer URL, client ID, and client secret are correct")
    )]
    TokenEndpoint {
        /// `HTTP` status code from the token endpoint.
        status: u16,
        /// Response body from the token endpoint.
        body: String,
    },

    /// A transport-level failure contacting the token endpoint.
    #[error("OAuth2 token request failed: {0}")]
    #[diagnostic(
        code(mcparr::oauth::transport),
        help("check that the issuer URL is reachable and the auth service is running")
    )]
    Transport(String),

    /// The token response could not be parsed.
    #[error("OAuth2 token response was not valid JSON: {0}")]
    #[diagnostic(
        code(mcparr::oauth::parse),
        help("the auth server may return an unexpected content type or error format")
    )]
    Parse(String),
}

/// Configuration for the `OAuth2` client-credentials flow.
#[derive(Debug, Clone)]
pub struct OAuthConfig {
    /// Full `URL` of the token endpoint (e.g.
    /// `https://auth.example.com/oauth2/token`).
    pub token_url: String,
    /// The `OAuth2` client identifier.
    pub client_id: String,
    /// The `OAuth2` client secret.
    pub client_secret: String,
    /// Optional space-delimited scope string (e.g. `"openid profile"`).
    pub scope: Option<String>,
}

/// A cached bearer token with its expiry time.
#[derive(Debug, Clone)]
struct CachedToken {
    /// The bearer token value.
    access_token: String,
    /// When this token should be considered expired.
    expires_at: Instant,
}

impl CachedToken {
    /// Returns `true` if the token is still valid (with a 5-second safety
    /// margin to avoid using a token that is about to expire).
    fn is_valid(&self) -> bool {
        Instant::now() + Duration::from_secs(5) < self.expires_at
    }
}

/// The response body from a `client_credentials` token request.
#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    /// Lifetime in seconds.
    expires_in: Option<u64>,
}

/// An `OAuth2` token manager that fetches and caches bearer tokens using the
/// `client_credentials` grant type.
///
/// Construct with [`TokenManager::new`], then call [`TokenManager::token`] to
/// get a valid bearer token (cached or freshly fetched).
///
/// # Example
///
/// ```no_run
/// use mcparr_client::{OAuthConfig, TokenManager};
///
/// let manager = TokenManager::new(OAuthConfig {
///     token_url: "https://auth.example.com/oauth2/token".into(),
///     client_id: "my-client".into(),
///     client_secret: "my-secret".into(),
///     scope: Some("openid profile".into()),
/// });
/// // token() is async; call it from an async runtime.
/// # async {
/// let token: String = manager.token().await?;
/// println!("got bearer token of length {}", token.len());
/// # Ok::<(), mcparr_client::OAuthError>(())
/// # };
/// ```
#[derive(Debug, Clone)]
pub struct TokenManager {
    /// The `OAuth2` configuration.
    config: OAuthConfig,
    /// The cached token, if one has been fetched and is still valid.
    cached: Arc<Mutex<Option<CachedToken>>>,
    /// The async `HTTP` client used to call the token endpoint.
    http: reqwest::Client,
}

impl TokenManager {
    /// Construct a new [`TokenManager`] with the given configuration.
    #[must_use]
    pub fn new(config: OAuthConfig) -> Self {
        Self {
            config,
            cached: Arc::new(Mutex::new(None)),
            http: reqwest::Client::new(),
        }
    }

    /// Return a valid bearer token, fetching a new one if the cache is empty
    /// or expired.
    ///
    /// # Errors
    ///
    /// Returns [`OAuthError`] if the token endpoint is unreachable, returns an
    /// error status, or produces an unparseable response.
    pub async fn token(&self) -> Result<String, OAuthError> {
        let cached = self.cached.lock().await;
        if let Some(token) = cached.as_ref()
            && token.is_valid()
        {
            return Ok(token.access_token.clone());
        }
        drop(cached);

        self.refresh().await
    }

    /// Force-fetch a new token from the endpoint and cache it.
    async fn refresh(&self) -> Result<String, OAuthError> {
        let mut form = vec![
            ("grant_type".to_string(), "client_credentials".to_string()),
            ("client_id".to_string(), self.config.client_id.clone()),
            (
                "client_secret".to_string(),
                self.config.client_secret.clone(),
            ),
        ];
        if let Some(scope) = &self.config.scope {
            form.push(("scope".to_string(), scope.clone()));
        }

        let response = self
            .http
            .post(&self.config.token_url)
            .form(&form)
            .send()
            .await
            .map_err(|err| OAuthError::Transport(err.to_string()))?;

        let status = response.status().as_u16();
        let body = response
            .text()
            .await
            .map_err(|err| OAuthError::Transport(err.to_string()))?;

        if status != 200 {
            return Err(OAuthError::TokenEndpoint { status, body });
        }

        let parsed: TokenResponse =
            serde_json::from_str(&body).map_err(|err| OAuthError::Parse(err.to_string()))?;

        let expires_in = parsed.expires_in.unwrap_or(3600);
        let cached = CachedToken {
            access_token: parsed.access_token.clone(),
            expires_at: Instant::now() + Duration::from_secs(expires_in),
        };

        let mut guard = self.cached.lock().await;
        *guard = Some(cached);

        Ok(parsed.access_token)
    }
}

#[cfg(test)]
mod tests {
    use super::{OAuthConfig, TokenManager};

    /// Construct a token manager pointed at an unreachable endpoint.
    fn test_manager(url: &str) -> TokenManager {
        TokenManager::new(OAuthConfig {
            token_url: url.to_string(),
            client_id: "test-client".to_string(),
            client_secret: "test-secret".to_string(),
            scope: None,
        })
    }

    #[tokio::test]
    async fn returns_transport_error_when_endpoint_is_unreachable() {
        let manager = test_manager("http://127.0.0.1:1/token");
        let error = manager
            .token()
            .await
            .expect_err("an unreachable endpoint should produce a transport error");
        assert!(
            error.to_string().contains("token request failed"),
            "the error should mention the transport failure, got: {error}",
        );
    }

    #[tokio::test]
    async fn returns_token_endpoint_error_for_bad_status() {
        let server = mcparr_dev_mock::MockServer::start("unused")
            .await
            .expect("mock server should start");
        let manager = test_manager(&format!("{}/nonexistent-token-endpoint", server.base_url()));
        let error = manager
            .token()
            .await
            .expect_err("a non-token endpoint should produce a token endpoint error");
        assert!(
            error.to_string().contains("token endpoint returned status"),
            "the error should mention the token endpoint status, got: {error}",
        );
    }
}
