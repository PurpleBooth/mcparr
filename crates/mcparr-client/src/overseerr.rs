//! Async client for the shared `Overseerr` / `Seerr` `REST` contract.
//!
//! `Seerr` is the unified successor of `Overseerr` and `Jellyseerr`; all three
//! expose the same `/api/v1` `REST` surface and authenticate with a single
//! `X-Api-Key` header, so one client covers them all.
//!
//! When the upstream is behind an `OAuth2` proxy, a [`TokenManager`] may be
//! attached via [`OverseerrClient::with_oauth`] to add a `Bearer` token to every
//! request.

use serde::Serialize;

use crate::error::ClientError;
use crate::oauth::TokenManager;
use crate::url_builder::{build_query_url, build_url};

/// Typed `HTTP` client for an `Overseerr` / `Seerr` upstream.
///
/// All three services expose the same `/api/v1` `REST` surface and authenticate
/// with a single `X-Api-Key` header, so one client covers them all. When the
/// upstream is behind an `OAuth2` proxy, a [`TokenManager`] may be attached via
/// [`OverseerrClient::with_oauth`] to add a `Bearer` token to every request.
///
/// # Example
///
/// ```no_run
/// # async fn run() -> Result<(), mcparr_client::ClientError> {
/// use mcparr_client::OverseerrClient;
///
/// let client = OverseerrClient::new("http://localhost:5055", "secret-key");
/// let status = client.status().await?;
/// println!("{status}");
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct OverseerrClient {
    /// Configured base `URL` of the upstream instance (no trailing slash).
    base_url: String,
    /// `API` key sent in the `X-Api-Key` header on every request.
    api_key: String,
    /// Inner `reqwest` client used for transport.
    http: reqwest::Client,
    /// Optional `OAuth2` token manager for upstreams behind an auth proxy.
    oauth: Option<TokenManager>,
}

/// Header name used by `Overseerr` / `Seerr` for `API`-key authentication.
const API_KEY_HEADER: &str = "X-Api-Key";

impl OverseerrClient {
    /// Construct a new [`OverseerrClient`] for the given `base_url` and
    /// `api_key`.
    ///
    /// # Panics
    ///
    /// Panics if a default [`reqwest::Client`] cannot be constructed (for
    /// example, when `TLS` backend initialisation fails).
    #[must_use]
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            api_key: api_key.into(),
            http: reqwest::Client::new(),
            oauth: None,
        }
    }

    /// Attach an `OAuth2` [`TokenManager`] so that every request to the
    /// upstream includes a `Bearer` token alongside the `X-Api-Key` header.
    #[must_use]
    pub fn with_oauth(mut self, oauth: TokenManager) -> Self {
        self.oauth = Some(oauth);
        self
    }

    /// Build a `GET` request with the `API` key header and, if configured, the
    /// `OAuth2` bearer token.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] if the `OAuth2` token cannot be obtained.
    async fn get_authenticated(&self, url: &str) -> Result<reqwest::RequestBuilder, ClientError> {
        let mut req = self.http.get(url).header(API_KEY_HEADER, &self.api_key);
        if let Some(oauth) = &self.oauth {
            let token = oauth.token().await?;
            req = req.bearer_auth(token);
        }
        Ok(req)
    }

    /// Build a request with a custom `HTTP` method, the `API` key header, an
    /// optional `JSON` body, and, if configured, the `OAuth2` bearer token.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] if the `OAuth2` token cannot be obtained or the
    /// `JSON` body cannot be serialised.
    async fn request_authenticated<T>(
        &self,
        method: reqwest::Method,
        url: &str,
        body: Option<&T>,
    ) -> Result<reqwest::RequestBuilder, ClientError>
    where
        T: Serialize,
    {
        let mut req = self
            .http
            .request(method, url)
            .header(API_KEY_HEADER, &self.api_key);
        if let Some(payload) = body {
            req = req.json(payload);
        }
        if let Some(oauth) = &self.oauth {
            let token = oauth.token().await?;
            req = req.bearer_auth(token);
        }
        Ok(req)
    }

    // ---- Query endpoints (raw JSON passthrough) ----

    /// Fetch server status from `GET /api/v1/status`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn status(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v1/status").await
    }

    /// Fetch all media requests from `GET /api/v1/request`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn requests(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v1/request").await
    }

    /// Fetch request counts from `GET /api/v1/request/count`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn request_count(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v1/request/count").await
    }

    /// Search for media via `GET /api/v1/search?query=TERM`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn search(&self, query: &str) -> Result<serde_json::Value, ClientError> {
        let url = build_query_url(&self.base_url, "/api/v1/search", &[("query", query)])?;
        let response = self.get_authenticated(url.as_str()).await?.send().await?;
        let response = crate::http::ensure_success(response).await?;
        Ok(response.json().await?)
    }

    /// Discover movies from `GET /api/v1/discover/movies`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn discover_movies(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v1/discover/movies").await
    }

    /// Discover TV from `GET /api/v1/discover/tv`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn discover_tv(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v1/discover/tv").await
    }

    /// Discover trending media from `GET /api/v1/discover/trending`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn discover_trending(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v1/discover/trending").await
    }

    /// Fetch movie details from `GET /api/v1/movie/{movieId}`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn get_movie(&self, movie_id: i64) -> Result<serde_json::Value, ClientError> {
        let path = build_url(&self.base_url, &format!("/api/v1/movie/{movie_id}"))?
            .path()
            .to_string();
        self.get_json(&path).await
    }

    /// Fetch TV details from `GET /api/v1/tv/{tvId}`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn get_tv(&self, tv_id: i64) -> Result<serde_json::Value, ClientError> {
        let path = build_url(&self.base_url, &format!("/api/v1/tv/{tv_id}"))?
            .path()
            .to_string();
        self.get_json(&path).await
    }

    /// Fetch person details from `GET /api/v1/person/{personId}`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn get_person(&self, person_id: i64) -> Result<serde_json::Value, ClientError> {
        let path = build_url(&self.base_url, &format!("/api/v1/person/{person_id}"))?
            .path()
            .to_string();
        self.get_json(&path).await
    }

    /// Fetch all media from `GET /api/v1/media`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn media(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v1/media").await
    }

    /// Fetch all users from `GET /api/v1/user`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn users(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v1/user").await
    }

    // ---- MediaManagement endpoints ----

    /// Submit a new request via `POST /api/v1/request`.
    ///
    /// `media_type` is either `"movie"` or `"tv"`, and `media_id` is the
    /// `TMDB` identifier of the media to request.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn submit_request(
        &self,
        media_type: &str,
        media_id: i64,
    ) -> Result<serde_json::Value, ClientError> {
        let body = serde_json::json!({ "mediaType": media_type, "mediaId": media_id });
        self.post_json("/api/v1/request", &body).await
    }

    /// Delete a request via `DELETE /api/v1/request/{requestId}`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn delete_request(&self, request_id: i64) -> Result<(), ClientError> {
        let path = build_url(&self.base_url, &format!("/api/v1/request/{request_id}"))?
            .path()
            .to_string();
        self.delete(&path).await
    }

    /// Retry a failed request via `POST /api/v1/request/{requestId}/retry`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn retry_request(&self, request_id: i64) -> Result<serde_json::Value, ClientError> {
        let path = build_url(
            &self.base_url,
            &format!("/api/v1/request/{request_id}/retry"),
        )?
        .path()
        .to_string();
        self.post_json(&path, &serde_json::json!({})).await
    }

    // ---- Settings endpoints ----

    /// Fetch main settings from `GET /api/v1/settings/main`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn main_settings(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v1/settings/main").await
    }

    /// Regenerate the `API` key via `POST /api/v1/settings/main/regenerate`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn regenerate_api_key(&self) -> Result<serde_json::Value, ClientError> {
        self.post_json("/api/v1/settings/main/regenerate", &serde_json::json!({}))
            .await
    }

    // ---- Shared helpers (same shape as ServarrClient) ----

    /// Fetch raw `JSON` from a `GET` endpoint, returning the deserialised
    /// [`serde_json::Value`] for the caller to inspect.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_json(&self, path: &str) -> Result<serde_json::Value, ClientError> {
        let url = build_url(&self.base_url, path)?.as_str().to_string();
        let response = self.get_authenticated(&url).await?.send().await?;
        let response = crate::http::ensure_success(response).await?;
        Ok(response.json().await?)
    }

    /// Send a `POST` with a `JSON` body and return the raw response as
    /// [`serde_json::Value`].
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn post_json(
        &self,
        path: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, ClientError> {
        let url = build_url(&self.base_url, path)?.as_str().to_string();
        let response = self
            .request_authenticated(reqwest::Method::POST, &url, Some(body))
            .await?
            .send()
            .await?;
        let response = crate::http::ensure_success(response).await?;
        Ok(response.json().await?)
    }

    /// Send a `DELETE` to the given path and discard the response body.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn delete(&self, path: &str) -> Result<(), ClientError> {
        let url = build_url(&self.base_url, path)?.as_str().to_string();
        let response = self
            .request_authenticated::<serde_json::Value>(reqwest::Method::DELETE, &url, None)
            .await?
            .send()
            .await?;
        crate::http::ensure_success(response).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_stores_base_url_and_api_key() {
        let client = OverseerrClient::new("http://example.com:5055", "secret-key");
        assert_eq!(
            client.base_url, "http://example.com:5055",
            "base_url should match the constructor argument",
        );
        assert_eq!(
            client.api_key, "secret-key",
            "api_key should match the constructor argument",
        );
    }

    #[test]
    fn with_oauth_attaches_a_token_manager() {
        let config = crate::oauth::OAuthConfig {
            token_url: "http://example.com/token".to_string(),
            client_id: "id".to_string(),
            client_secret: "secret".to_string(),
            scope: None,
        };
        let client = OverseerrClient::new("http://example.com:5055", "key")
            .with_oauth(TokenManager::new(config));
        assert!(
            client.oauth.is_some(),
            "with_oauth should set the oauth field to Some",
        );
    }

    #[test]
    fn new_without_oauth_has_no_token_manager() {
        let client = OverseerrClient::new("http://example.com:5055", "key");
        assert!(
            client.oauth.is_none(),
            "a client constructed without with_oauth should have oauth set to None",
        );
    }
}
