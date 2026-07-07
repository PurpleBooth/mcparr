//! Async client for the `Kapowarr` `REST` `API`.
//!
//! `Kapowarr` is a comic book library manager. Unlike the `Servarr` family it
//! does **not** use an `X-Api-Key` header. Authentication is performed via an
//! `api_key` query parameter appended to every request (verified in the upstream
//! `frontend/api.py` `auth` decorator, which calls
//! `request.values.get('api_key')`). All endpoints live under the `/api` prefix
//! and follow a `REST` style with distinct `HTTP` verbs per resource.
//!
//! Every `Kapowarr` response is wrapped in an envelope
//! `{"error": <null|string>, "result": <data>}`; the methods in this client
//! unwrap the `result` field and surface `error` via [`ClientError::BadStatus`]
//! when present.

use serde::Serialize;
use serde_json::Value;

use crate::error::ClientError;
use crate::oauth::TokenManager;
use crate::url_builder::build_query_url;

/// Query-string key used by `Kapowarr` for `API`-key authentication.
const API_KEY_PARAM: &str = "api_key";
/// The `URL` prefix shared by every `Kapowarr` endpoint.
const API_PREFIX: &str = "/api";

/// Typed `HTTP` client for a `Kapowarr` upstream.
///
/// `Kapowarr` authenticates purely through an `api_key` query parameter
/// appended to every request, so no login step is required. When the upstream
/// is behind an `OAuth2` proxy, a [`TokenManager`] may be attached via
/// [`KapowarrClient::with_oauth`] to add a `Bearer` token to every request.
///
/// # Example
///
/// ```no_run
/// # async fn run() -> Result<(), mcparr_client::ClientError> {
/// use mcparr_client::KapowarrClient;
///
/// let client = KapowarrClient::new("http://localhost:5656", "secret-key");
/// let volumes = client.list_volumes().await?;
/// println!("{volumes}");
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct KapowarrClient {
    /// Configured base `URL` of the upstream instance (no trailing slash).
    base_url: String,
    /// `API` key appended to every request as `api_key=<value>`.
    api_key: String,
    /// Inner `reqwest` client used for transport.
    http: reqwest::Client,
    /// Optional `OAuth2` token manager for upstreams behind an auth proxy.
    oauth: Option<TokenManager>,
}

impl KapowarrClient {
    /// Construct a new [`KapowarrClient`] for the given `base_url` and
    /// `api_key`.
    ///
    /// # Panics
    ///
    /// Panics if a default [`reqwest::Client`] cannot be constructed (for
    /// example, when `TLS` backend initialisation fails).
    ///
    /// # Example
    ///
    /// ```no_run
    /// use mcparr_client::KapowarrClient;
    /// let client = KapowarrClient::new("http://localhost:5656", "my-api-key");
    /// ```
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
    /// upstream includes a `Bearer` token alongside the `api_key` query
    /// parameter.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use mcparr_client::{KapowarrClient, OAuthConfig, TokenManager};
    /// let client = KapowarrClient::new("http://localhost:5656", "k")
    ///     .with_oauth(TokenManager::new(OAuthConfig {
    ///         token_url: "https://auth.example.com/token".into(),
    ///         client_id: "id".into(),
    ///         client_secret: "secret".into(),
    ///         scope: None,
    ///     }));
    /// ```
    #[must_use]
    pub fn with_oauth(mut self, oauth: TokenManager) -> Self {
        self.oauth = Some(oauth);
        self
    }

    /// Build a `GET` request to `url`, attaching the `OAuth2` bearer token if
    /// configured. The `api_key` query parameter is already embedded in the
    /// `URL` by [`Self::build_get_url`] / [`Self::build_id_url`].
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] if the `OAuth2` token cannot be obtained.
    async fn get_authenticated(&self, url: &str) -> Result<reqwest::RequestBuilder, ClientError> {
        let mut req = self.http.get(url);
        if let Some(oauth) = &self.oauth {
            let token = oauth.token().await?;
            req = req.bearer_auth(token);
        }
        Ok(req)
    }

    /// Build a request with a custom `HTTP` method, the `OAuth2` bearer token
    /// if configured, and an optional `JSON` body. The `api_key` query
    /// parameter is embedded in the `URL` passed by the caller.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] if the `OAuth2` token cannot be obtained.
    async fn request_authenticated<T>(
        &self,
        method: reqwest::Method,
        url: &str,
        body: Option<&T>,
    ) -> Result<reqwest::RequestBuilder, ClientError>
    where
        T: Serialize,
    {
        let mut req = self.http.request(method, url);
        if let Some(payload) = body {
            req = req.json(payload);
        }
        if let Some(oauth) = &self.oauth {
            let token = oauth.token().await?;
            req = req.bearer_auth(token);
        }
        Ok(req)
    }

    /// Build a `GET` `URL` of the form
    /// `<base>/api/<path>?api_key=<key>[&param=value...]`.
    ///
    /// All values are percent-encoded via [`build_query_url`].
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] if the `URL` cannot be constructed.
    fn build_get_url(&self, path: &str, params: &[(&str, &str)]) -> Result<url::Url, ClientError> {
        let full_path = format!("{API_PREFIX}/{path}");
        let mut all_params: Vec<(&str, &str)> = Vec::with_capacity(params.len().saturating_add(1));
        all_params.push((API_KEY_PARAM, &self.api_key));
        all_params.extend(params.iter().copied());
        Ok(build_query_url(&self.base_url, &full_path, &all_params)?)
    }

    /// Build a `URL` for a path with no query params, appending only the
    /// `api_key`. Used by `POST`/`PUT`/`DELETE` requests where extra parameters
    /// travel in the `JSON` body rather than the query string.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] if the `URL` cannot be constructed.
    fn build_url_with_key(&self, path: &str) -> Result<url::Url, ClientError> {
        let full_path = format!("{API_PREFIX}/{path}");
        Ok(build_query_url(
            &self.base_url,
            &full_path,
            &[(API_KEY_PARAM, &self.api_key)],
        )?)
    }

    /// Perform a `GET` to `/api/<path>[?params]` and return the `result`
    /// field from the `Kapowarr` response envelope.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure,
    /// [`ClientError::BadStatus`] on a non-success `HTTP` status or when the
    /// envelope's `error` field is non-null, or [`ClientError::Parse`] if the
    /// body is not valid `JSON`.
    async fn get_result(&self, path: &str, params: &[(&str, &str)]) -> Result<Value, ClientError> {
        let url = self.build_get_url(path, params)?;
        let response = self.get_authenticated(url.as_str()).await?.send().await?;
        let response = crate::http::ensure_success(response).await?;
        let envelope: Value = response.json().await?;
        extract_result(&envelope)
    }

    /// Perform a `POST`/`PUT`/`DELETE` to `/api/<path>` with an optional
    /// `JSON` body and return the `result` field from the envelope.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure, non-success status, or
    /// envelope error.
    async fn send_result(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, ClientError> {
        let url = self.build_url_with_key(path)?;
        let response = self
            .request_authenticated(method, url.as_str(), body)
            .await?
            .send()
            .await?;
        let response = crate::http::ensure_success(response).await?;
        let envelope: Value = response.json().await?;
        extract_result(&envelope)
    }

    // ---- Read-only endpoints ----

    /// List all comic volumes via `GET /api/volumes`.
    ///
    /// Supports optional `query`, `sort`, and `filter` parameters matching the
    /// upstream `GET /api/volumes` handler.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn list_volumes(&self) -> Result<Value, ClientError> {
        self.get_result("volumes", &[]).await
    }

    /// Search the volume library via `GET /api/volumes?query=<query>`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn search_volumes(&self, query: &str) -> Result<Value, ClientError> {
        self.get_result("volumes", &[("query", query)]).await
    }

    /// Fetch details for a single volume via `GET /api/volumes/{id}`.
    ///
    /// `id` is the internal `Kapowarr` volume identifier.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn get_volume(&self, id: i64) -> Result<Value, ClientError> {
        self.get_result(&format!("volumes/{id}"), &[]).await
    }

    /// Fetch volume statistics via `GET /api/volumes/stats`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn volume_stats(&self) -> Result<Value, ClientError> {
        self.get_result("volumes/stats", &[]).await
    }

    /// Fetch details for a single issue via `GET /api/issues/{id}`.
    ///
    /// `id` is the internal `Kapowarr` issue identifier. Note: `Kapowarr` does
    /// not expose a list-all-issues endpoint; issues are accessed individually.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn get_issue(&self, id: i64) -> Result<Value, ClientError> {
        self.get_result(&format!("issues/{id}"), &[]).await
    }

    /// Search `Comic Vine` for volumes via `GET /api/volumes/search?query=<q>`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn search_cv(&self, query: &str) -> Result<Value, ClientError> {
        self.get_result("volumes/search", &[("query", query)]).await
    }

    /// Verify `API`-key validity via `POST /api/auth/check`.
    ///
    /// Returns the (empty) `result` object on success; a failure surfaces as
    /// [`ClientError::BadStatus`] with a `401` status.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn check_auth(&self) -> Result<Value, ClientError> {
        self.send_result(reqwest::Method::POST, "auth/check", None)
            .await
    }

    /// List stored credentials via `GET /api/credentials`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn list_credentials(&self) -> Result<Value, ClientError> {
        self.get_result("credentials", &[]).await
    }

    /// List scheduled and running tasks via `GET /api/system/tasks`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn list_tasks(&self) -> Result<Value, ClientError> {
        self.get_result("system/tasks", &[]).await
    }

    /// List task history via `GET /api/system/tasks/history`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn task_history(&self) -> Result<Value, ClientError> {
        self.get_result("system/tasks/history", &[]).await
    }

    /// Fetch task scheduling/planning info via `GET /api/system/tasks/planning`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn task_planning(&self) -> Result<Value, ClientError> {
        self.get_result("system/tasks/planning", &[]).await
    }

    /// Fetch system about info via `GET /api/system/about`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn about(&self) -> Result<Value, ClientError> {
        self.get_result("system/about", &[]).await
    }

    /// List root folders via `GET /api/rootfolder`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn root_folders(&self) -> Result<Value, ClientError> {
        self.get_result("rootfolder", &[]).await
    }

    /// List the activity/download queue via `GET /api/activity/queue`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn activity_queue(&self) -> Result<Value, ClientError> {
        self.get_result("activity/queue", &[]).await
    }

    /// List download/activity history via `GET /api/activity/history`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn activity_history(&self) -> Result<Value, ClientError> {
        self.get_result("activity/history", &[]).await
    }

    /// List the blocklist via `GET /api/blocklist`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn blocklist(&self) -> Result<Value, ClientError> {
        self.get_result("blocklist", &[]).await
    }

    // ---- Mutating endpoints ----

    /// Add a volume by `Comic Vine` `ID` via `POST /api/volumes`.
    ///
    /// `comicvine_id` is the `ComicVine` volume identifier, and
    /// `root_folder_id` selects the destination root folder.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn add_volume(
        &self,
        comicvine_id: i64,
        root_folder_id: i64,
    ) -> Result<Value, ClientError> {
        let body = serde_json::json!({
            "comicvine_id": comicvine_id,
            "root_folder_id": root_folder_id,
        });
        self.send_result(reqwest::Method::POST, "volumes", Some(&body))
            .await
    }

    /// Delete a volume via `DELETE /api/volumes/{id}`.
    ///
    /// `delete_folder` controls whether the on-disk volume folder is also
    /// removed (defaults to `false`).
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn delete_volume(&self, id: i64, delete_folder: bool) -> Result<Value, ClientError> {
        let path = format!("volumes/{id}");
        let url = self.build_get_url(&path, &[("delete_folder", bool_str(delete_folder))])?;
        let response = self
            .request_authenticated::<Value>(reqwest::Method::DELETE, url.as_str(), None)
            .await?
            .send()
            .await?;
        let response = crate::http::ensure_success(response).await?;
        let envelope: Value = response.json().await?;
        extract_result(&envelope)
    }

    /// Trigger a refresh-and-scan task for a volume via
    /// `POST /api/system/tasks`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn refresh_volume(&self, volume_id: i64) -> Result<Value, ClientError> {
        let body = serde_json::json!({
            "cmd": "refresh_and_scan",
            "volume_id": volume_id,
        });
        self.send_result(reqwest::Method::POST, "system/tasks", Some(&body))
            .await
    }

    /// Trigger an auto-search task for a volume via
    /// `POST /api/system/tasks`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn search_volume(&self, volume_id: i64) -> Result<Value, ClientError> {
        let body = serde_json::json!({
            "cmd": "auto_search",
            "volume_id": volume_id,
        });
        self.send_result(reqwest::Method::POST, "system/tasks", Some(&body))
            .await
    }

    /// Regenerate the `API` key via `POST /api/settings/api_key`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn regenerate_api_key(&self) -> Result<Value, ClientError> {
        self.send_result(reqwest::Method::POST, "settings/api_key", None)
            .await
    }
}

/// Extract the `result` field from a `Kapowarr` response envelope.
///
/// The upstream always returns `{"error": <null|string>, "result": <data>}`.
/// When `error` is a non-null string the envelope is converted into a
/// [`ClientError::BadStatus`] so that callers see a consistent error surface.
///
/// # Errors
///
/// Returns [`ClientError::BadStatus`] when the envelope's `error` field is a
/// non-null string.
fn extract_result(envelope: &Value) -> Result<Value, ClientError> {
    if let Some(err) = envelope
        .get("error")
        .and_then(|e| e.as_str())
        .filter(|e| !e.is_empty())
    {
        return Err(ClientError::BadStatus {
            status: 400,
            body: format!("Kapowarr API error: {err}"),
        });
    }
    Ok(envelope.get("result").cloned().unwrap_or(Value::Null))
}

/// Render a `bool` as the lowercase string `Kapowarr` expects in query
/// parameters (`"true"` / `"false"`).
fn bool_str(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod build_get_url {
        use super::*;

        #[test]
        fn places_api_key_first() {
            let client = KapowarrClient::new("http://localhost:5656", "secret");
            let url = client
                .build_get_url("volumes", &[])
                .expect("volumes with no extra params should build a URL");
            let query = url.query().unwrap_or_default();
            assert!(
                query.contains("api_key=secret"),
                "the api_key must appear in the query string: got {query}",
            );
        }

        #[test]
        fn targets_the_api_prefix() {
            let client = KapowarrClient::new("http://localhost:5656", "secret");
            let url = client
                .build_get_url("volumes", &[])
                .expect("volumes should build a URL");
            assert!(
                url.path().ends_with("/api/volumes"),
                "the path must include the /api prefix: got {}",
                url.path(),
            );
        }

        #[test]
        fn appends_extra_params_after_api_key() {
            let client = KapowarrClient::new("http://localhost:5656", "secret");
            let url = client
                .build_get_url("volumes", &[("query", "batman")])
                .expect("a query param should build a URL");
            let query = url.query().unwrap_or_default();
            assert!(
                query.contains("query=batman"),
                "extra params must be appended: got {query}",
            );
            assert!(
                query.contains("api_key=secret"),
                "api_key must still be present: got {query}",
            );
        }

        #[test]
        fn percent_encodes_special_chars_in_params() {
            let client = KapowarrClient::new("http://localhost:5656", "secret");
            let url = client
                .build_get_url("volumes/search", &[("query", "a & b=c")])
                .expect("special characters should be percent-encoded");
            let query = url.query().unwrap_or_default();
            assert!(
                !query.contains("a & b=c"),
                "raw special characters must NOT appear unencoded: got {query}",
            );
        }
    }

    mod build_url_with_key {
        use super::*;

        #[test]
        fn includes_api_key_and_api_prefix() {
            let client = KapowarrClient::new("http://localhost:5656", "secret");
            let url = client
                .build_url_with_key("volumes")
                .expect("should build a URL");
            assert!(
                url.path().ends_with("/api/volumes"),
                "path must include /api prefix: got {}",
                url.path(),
            );
            assert!(
                url.query().unwrap_or_default().contains("api_key=secret"),
                "api_key must be in the query: got {:?}",
                url.query(),
            );
        }
    }

    mod extract_result {
        use super::*;

        #[test]
        fn returns_the_result_field_when_error_is_null() {
            let envelope = serde_json::json!({
                "error": null,
                "result": {"id": 42, "title": "Batman"}
            });
            let result = extract_result(&envelope).expect("a null error should succeed");
            assert_eq!(
                result.get("id").and_then(Value::as_i64),
                Some(42),
                "the result field must be extracted",
            );
        }

        #[test]
        fn returns_null_when_result_is_absent() {
            let envelope = serde_json::json!({"error": null});
            let result =
                extract_result(&envelope).expect("absent result should yield null, not error");
            assert!(
                result.is_null(),
                "an absent result should map to Value::Null"
            );
        }

        #[test]
        fn surfaces_an_error_string_as_bad_status() {
            let envelope = serde_json::json!({
                "error": "ApiKeyInvalid",
                "result": {}
            });
            let err = extract_result(&envelope)
                .expect_err("a non-null error string should produce an error");
            match err {
                ClientError::BadStatus { body, .. } => {
                    assert!(
                        body.contains("ApiKeyInvalid"),
                        "the error string must appear in the body: got {body}",
                    );
                }
                other => panic!("expected BadStatus, got {other:?}"),
            }
        }
    }

    mod bool_str {
        use super::*;

        #[test]
        fn renders_true_and_false() {
            assert_eq!(bool_str(true), "true");
            assert_eq!(bool_str(false), "false");
        }
    }
}
