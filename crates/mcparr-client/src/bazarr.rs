//! Async client for the `Bazarr` `REST` `API`.
//!
//! `Bazarr` is a subtitle manager that companions `Sonarr` and `Radarr`. It
//! manages and downloads subtitles based on configured language profiles.
//!
//! Unlike the `Servarr` family which uses an `X-Api-Key` header, `Bazarr`
//! authenticates via the `X-API-KEY` header (note the hyphenation), a query
//! parameter `apikey`, or `POST` form data `apikey`. The `@authenticate`
//! decorator in the upstream `bazarr/api/utils.py` checks all three sources.
//! This client uses the header approach (most robust) but the query-parameter
//! approach is equally valid.
//!
//! All endpoints live under the `/api` prefix (no version segment, unlike
//! `Servarr`'s `/api/v3`). Most responses wrap their payload in an envelope
//! `{"data": ...}` via `flask_restx`'s `marshal(..., envelope='data')`, but
//! some return raw objects or bare `204` status codes.

use serde::Serialize;
use serde_json::Value;

use crate::error::ClientError;
use crate::oauth::TokenManager;
use crate::url_builder::build_query_url;
#[cfg(test)]
use crate::url_builder::build_url;

/// Header name used by `Bazarr` for `API`-key authentication.
///
/// The upstream `@authenticate` decorator in `bazarr/api/utils.py` checks three
/// sources: the `apikey` query parameter, the `apikey` `POST` form field, and
/// this `X-API-KEY` header. Using the header avoids embedding the key in
/// `URL`s (which can leak via logs) and is the method documented in the
/// `Swagger` spec.
const API_KEY_HEADER: &str = "X-API-KEY";

/// The `URL` prefix shared by every `Bazarr` endpoint.
const API_PREFIX: &str = "/api";

/// Typed `HTTP` client for a `Bazarr` upstream.
///
/// `Bazarr` authenticates through an `API` key sent in the `X-API-KEY` header
/// on every request, so no login step is required. When the upstream is behind
/// an `OAuth2` proxy, a [`TokenManager`] may be attached via
/// [`BazarrClient::with_oauth`] to add a `Bearer` token to every request.
///
/// # Example
///
/// ```no_run
/// # async fn run() -> Result<(), mcparr_client::ClientError> {
/// use mcparr_client::BazarrClient;
///
/// let client = BazarrClient::new("http://localhost:6767", "secret-key");
/// let episodes = client.list_episodes(&[42]).await?;
/// println!("{episodes}");
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct BazarrClient {
    /// Configured base `URL` of the upstream instance (no trailing slash).
    base_url: String,
    /// `API` key sent in the `X-API-KEY` header on every request.
    api_key: String,
    /// Inner `reqwest` client used for transport.
    http: reqwest::Client,
    /// Optional `OAuth2` token manager for upstreams behind an auth proxy.
    oauth: Option<TokenManager>,
}

impl BazarrClient {
    /// Construct a new [`BazarrClient`] for the given `base_url` and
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
    /// use mcparr_client::BazarrClient;
    /// let client = BazarrClient::new("http://localhost:6767", "my-api-key");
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
    /// upstream includes a `Bearer` token alongside the `X-API-KEY` header.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use mcparr_client::{BazarrClient, OAuthConfig, TokenManager};
    /// let client = BazarrClient::new("http://localhost:6767", "k")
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

    /// Build a `GET` request to `url`, attaching the `API` key header and the
    /// `OAuth2` bearer token if configured.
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
    /// optional `JSON` body, and the `OAuth2` bearer token if configured.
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

    /// Build a `URL` for `<base>/api/<path>` with optional query parameters.
    ///
    /// All values are percent-encoded via [`build_query_url`].
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] if the `URL` cannot be constructed.
    fn build_api_url(&self, path: &str, params: &[(&str, &str)]) -> Result<url::Url, ClientError> {
        let full_path = format!("{API_PREFIX}/{path}");
        Ok(build_query_url(&self.base_url, &full_path, params)?)
    }

    /// Perform a `GET` to `/api/<path>[?params]` and return the response body
    /// as a [`Value`].
    ///
    /// Unlike `Kapowarr`, `Bazarr` does not use a uniform envelope. Some
    /// endpoints wrap data under `"data"`, others return bare arrays, and some
    /// return `204 No Content`. This method returns the raw parsed `JSON` and
    /// leaves envelope extraction to the caller.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure,
    /// [`ClientError::BadStatus`] on a non-success `HTTP` status, or
    /// [`ClientError::Parse`] if the body is not valid `JSON`.
    async fn get_json(&self, path: &str, params: &[(&str, &str)]) -> Result<Value, ClientError> {
        let url = self.build_api_url(path, params)?;
        let response = self.get_authenticated(url.as_str()).await?.send().await?;
        let response = crate::http::ensure_success(response).await?;
        let value: Value = response.json().await?;
        Ok(value)
    }

    /// Perform a request to `/api/<path>` with optional query params and an
    /// optional `JSON` body, returning the response body as a [`Value`].
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    async fn send_json(
        &self,
        method: reqwest::Method,
        path: &str,
        params: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Result<Value, ClientError> {
        let url = self.build_api_url(path, params)?;
        let response = self
            .request_authenticated(method, url.as_str(), body)
            .await?
            .send()
            .await?;
        let response = crate::http::ensure_success(response).await?;
        // Some mutating endpoints return 204 No Content
        if response.status() == reqwest::StatusCode::NO_CONTENT {
            return Ok(Value::Null);
        }
        let value: Value = response.json().await?;
        Ok(value)
    }

    // ------------------------------------------------------------------
    // Read-only endpoints — Episodes
    // ------------------------------------------------------------------

    /// List episodes metadata for specific series via
    /// `GET /api/episodes?seriesid[]=42`.
    ///
    /// The `series_ids` slice is converted to repeated `seriesid[]` query
    /// parameters. At least one series or episode `ID` is required by the
    /// upstream (it returns `404` otherwise).
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn list_episodes(&self, series_ids: &[i64]) -> Result<Value, ClientError> {
        let params: Vec<(String, String)> = series_ids
            .iter()
            .map(|id| ("seriesid[]".to_string(), id.to_string()))
            .collect();
        let params_ref: Vec<(&str, &str)> = params
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        self.get_json("episodes", &params_ref).await
    }

    /// List episodes for specific episode `IDs` via
    /// `GET /api/episodes?episodeid[]=42&episodeid[]=43`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn get_episodes(&self, episode_ids: &[i64]) -> Result<Value, ClientError> {
        let params: Vec<(String, String)> = episode_ids
            .iter()
            .map(|id| ("episodeid[]".to_string(), id.to_string()))
            .collect();
        let params_ref: Vec<(&str, &str)> = params
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        self.get_json("episodes", &params_ref).await
    }

    /// List episodes with missing subtitles via `GET /api/episodes/wanted`.
    ///
    /// Supports optional pagination via `start` and `length` parameters.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn wanted_episodes(
        &self,
        start: Option<i64>,
        length: Option<i64>,
    ) -> Result<Value, ClientError> {
        let mut params: Vec<(&str, String)> = Vec::new();
        if let Some(s) = start {
            params.push(("start", s.to_string()));
        }
        if let Some(l) = length {
            params.push(("length", l.to_string()));
        }
        let params_ref: Vec<(&str, &str)> = params.iter().map(|(k, v)| (*k, v.as_str())).collect();
        self.get_json("episodes/wanted", &params_ref).await
    }

    /// List episode subtitle download history via
    /// `GET /api/episodes/history`.
    ///
    /// Supports optional pagination and an `episodeid` filter.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn episode_history(
        &self,
        episode_id: Option<i64>,
        start: Option<i64>,
        length: Option<i64>,
    ) -> Result<Value, ClientError> {
        let mut params: Vec<(&str, String)> = Vec::new();
        if let Some(id) = episode_id {
            params.push(("episodeid", id.to_string()));
        }
        if let Some(s) = start {
            params.push(("start", s.to_string()));
        }
        if let Some(l) = length {
            params.push(("length", l.to_string()));
        }
        let params_ref: Vec<(&str, &str)> = params.iter().map(|(k, v)| (*k, v.as_str())).collect();
        self.get_json("episodes/history", &params_ref).await
    }

    // ------------------------------------------------------------------
    // Read-only endpoints — Movies
    // ------------------------------------------------------------------

    /// List all movies metadata via `GET /api/movies`.
    ///
    /// Supports optional pagination (`start`, `length`) and an optional
    /// `radarrid[]` filter.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn list_movies(
        &self,
        radarr_ids: &[i64],
        start: Option<i64>,
        length: Option<i64>,
    ) -> Result<Value, ClientError> {
        let mut params: Vec<(String, String)> = Vec::new();
        for id in radarr_ids {
            params.push(("radarrid[]".to_string(), id.to_string()));
        }
        if let Some(s) = start {
            params.push(("start".to_string(), s.to_string()));
        }
        if let Some(l) = length {
            params.push(("length".to_string(), l.to_string()));
        }
        let params_ref: Vec<(&str, &str)> = params
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        self.get_json("movies", &params_ref).await
    }

    /// List movies with missing subtitles via `GET /api/movies/wanted`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn wanted_movies(
        &self,
        start: Option<i64>,
        length: Option<i64>,
    ) -> Result<Value, ClientError> {
        let mut params: Vec<(&str, String)> = Vec::new();
        if let Some(s) = start {
            params.push(("start", s.to_string()));
        }
        if let Some(l) = length {
            params.push(("length", l.to_string()));
        }
        let params_ref: Vec<(&str, &str)> = params.iter().map(|(k, v)| (*k, v.as_str())).collect();
        self.get_json("movies/wanted", &params_ref).await
    }

    /// List movie subtitle download history via `GET /api/movies/history`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn movie_history(
        &self,
        radarr_id: Option<i64>,
        start: Option<i64>,
        length: Option<i64>,
    ) -> Result<Value, ClientError> {
        let mut params: Vec<(&str, String)> = Vec::new();
        if let Some(id) = radarr_id {
            params.push(("radarrid", id.to_string()));
        }
        if let Some(s) = start {
            params.push(("start", s.to_string()));
        }
        if let Some(l) = length {
            params.push(("length", l.to_string()));
        }
        let params_ref: Vec<(&str, &str)> = params.iter().map(|(k, v)| (*k, v.as_str())).collect();
        self.get_json("movies/history", &params_ref).await
    }

    // ------------------------------------------------------------------
    // Read-only endpoints — Series
    // ------------------------------------------------------------------

    /// List series metadata via `GET /api/series`.
    ///
    /// Supports optional pagination and an optional `seriesid[]` filter.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn list_series(
        &self,
        series_ids: &[i64],
        start: Option<i64>,
        length: Option<i64>,
    ) -> Result<Value, ClientError> {
        let mut params: Vec<(String, String)> = Vec::new();
        for id in series_ids {
            params.push(("seriesid[]".to_string(), id.to_string()));
        }
        if let Some(s) = start {
            params.push(("start".to_string(), s.to_string()));
        }
        if let Some(l) = length {
            params.push(("length".to_string(), l.to_string()));
        }
        let params_ref: Vec<(&str, &str)> = params
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        self.get_json("series", &params_ref).await
    }

    // ------------------------------------------------------------------
    // Read-only endpoints — System
    // ------------------------------------------------------------------

    /// Fetch system status (versions, environment) via
    /// `GET /api/system/status`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn system_status(&self) -> Result<Value, ClientError> {
        self.get_json("system/status", &[]).await
    }

    /// Fetch configured languages via `GET /api/system/languages`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn languages(&self) -> Result<Value, ClientError> {
        self.get_json("system/languages", &[]).await
    }

    /// Fetch language profiles via `GET /api/system/languages/profiles`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn language_profiles(&self) -> Result<Value, ClientError> {
        self.get_json("system/languages/profiles", &[]).await
    }

    /// Fetch health issues via `GET /api/system/health`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn system_health(&self) -> Result<Value, ClientError> {
        self.get_json("system/health", &[]).await
    }

    /// Fetch the jobs queue via `GET /api/system/jobs`.
    ///
    /// Optionally filter by `job_id` or `status`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn system_jobs(
        &self,
        job_id: Option<i64>,
        status: Option<&str>,
    ) -> Result<Value, ClientError> {
        let mut params: Vec<(&str, String)> = Vec::new();
        if let Some(id) = job_id {
            params.push(("id", id.to_string()));
        }
        if let Some(s) = status {
            params.push(("status", s.to_string()));
        }
        let params_ref: Vec<(&str, &str)> = params.iter().map(|(k, v)| (*k, v.as_str())).collect();
        self.get_json("system/jobs", &params_ref).await
    }

    /// Fetch the latest `Bazarr` releases via `GET /api/system/releases`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn system_releases(&self) -> Result<Value, ClientError> {
        self.get_json("system/releases", &[]).await
    }

    /// Search for series or movies by name via `GET /api/system/searches`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn search(&self, query: &str) -> Result<Value, ClientError> {
        self.get_json("system/searches", &[("query", query)]).await
    }

    /// Fetch badges (wanted counts, provider issues, health) via
    /// `GET /api/badges`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn badges(&self) -> Result<Value, ClientError> {
        self.get_json("badges", &[]).await
    }

    // ------------------------------------------------------------------
    // Read-only endpoints — Providers & History
    // ------------------------------------------------------------------

    /// Fetch subtitle provider status via `GET /api/providers`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn providers(&self) -> Result<Value, ClientError> {
        self.get_json("providers", &[]).await
    }

    /// Fetch subtitle download history statistics via
    /// `GET /api/history/stats`.
    ///
    /// Supports optional `timeFrame`, `action`, `provider`, and `language`
    /// filters.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn history_stats(&self, timeframe: Option<&str>) -> Result<Value, ClientError> {
        let mut params: Vec<(&str, &str)> = Vec::new();
        if let Some(tf) = timeframe {
            params.push(("timeFrame", tf));
        }
        self.get_json("history/stats", &params).await
    }

    // ------------------------------------------------------------------
    // Mutating endpoints — Subtitles search/download
    // ------------------------------------------------------------------

    /// Download subtitles for a specific episode via
    /// `PATCH /api/episodes/subtitles`.
    ///
    /// Triggers a search for the specified `language` (code2, e.g. `"en"`)
    /// and downloads the best matching subtitle for the episode.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn download_episode_subtitle(
        &self,
        series_id: i64,
        episode_id: i64,
        language: &str,
        forced: bool,
        hi: bool,
    ) -> Result<Value, ClientError> {
        let params: [(&str, String); 5] = [
            ("seriesid", series_id.to_string()),
            ("episodeid", episode_id.to_string()),
            ("language", language.to_string()),
            ("forced", bool_str(forced)),
            ("hi", bool_str(hi)),
        ];
        let params_ref: [(&str, &str); 5] = [
            ("seriesid", &params[0].1),
            ("episodeid", &params[1].1),
            ("language", &params[2].1),
            ("forced", &params[3].1),
            ("hi", &params[4].1),
        ];
        self.send_json(
            reqwest::Method::PATCH,
            "episodes/subtitles",
            &params_ref,
            None,
        )
        .await
    }

    /// Download subtitles for a specific movie via
    /// `PATCH /api/movies/subtitles`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn download_movie_subtitle(
        &self,
        radarr_id: i64,
        language: &str,
        forced: bool,
        hi: bool,
    ) -> Result<Value, ClientError> {
        let params: [(&str, String); 4] = [
            ("radarrid", radarr_id.to_string()),
            ("language", language.to_string()),
            ("forced", bool_str(forced)),
            ("hi", bool_str(hi)),
        ];
        let params_ref: [(&str, &str); 4] = [
            ("radarrid", &params[0].1),
            ("language", &params[1].1),
            ("forced", &params[2].1),
            ("hi", &params[3].1),
        ];
        self.send_json(
            reqwest::Method::PATCH,
            "movies/subtitles",
            &params_ref,
            None,
        )
        .await
    }

    /// Delete an episode subtitle via `DELETE /api/episodes/subtitles`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn delete_episode_subtitle(
        &self,
        series_id: i64,
        episode_id: i64,
        language: &str,
        forced: bool,
        hi: bool,
        subtitles_path: &str,
    ) -> Result<Value, ClientError> {
        let params: [(&str, String); 6] = [
            ("seriesid", series_id.to_string()),
            ("episodeid", episode_id.to_string()),
            ("language", language.to_string()),
            ("forced", bool_str(forced)),
            ("hi", bool_str(hi)),
            ("path", subtitles_path.to_string()),
        ];
        let params_ref: [(&str, &str); 6] = [
            ("seriesid", &params[0].1),
            ("episodeid", &params[1].1),
            ("language", &params[2].1),
            ("forced", &params[3].1),
            ("hi", &params[4].1),
            ("path", &params[5].1),
        ];
        self.send_json(
            reqwest::Method::DELETE,
            "episodes/subtitles",
            &params_ref,
            None,
        )
        .await
    }

    /// Delete a movie subtitle via `DELETE /api/movies/subtitles`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn delete_movie_subtitle(
        &self,
        radarr_id: i64,
        language: &str,
        forced: bool,
        hi: bool,
        subtitles_path: &str,
    ) -> Result<Value, ClientError> {
        let params: [(&str, String); 5] = [
            ("radarrid", radarr_id.to_string()),
            ("language", language.to_string()),
            ("forced", bool_str(forced)),
            ("hi", bool_str(hi)),
            ("path", subtitles_path.to_string()),
        ];
        let params_ref: [(&str, &str); 5] = [
            ("radarrid", &params[0].1),
            ("language", &params[1].1),
            ("forced", &params[2].1),
            ("hi", &params[3].1),
            ("path", &params[4].1),
        ];
        self.send_json(
            reqwest::Method::DELETE,
            "movies/subtitles",
            &params_ref,
            None,
        )
        .await
    }

    // ------------------------------------------------------------------
    // Mutating endpoints — Series/Movie actions
    // ------------------------------------------------------------------

    /// Run an action on a series via `PATCH /api/series`.
    ///
    /// Valid actions: `"scan-disk"`, `"search-missing"`, `"search-wanted"`,
    /// `"sync"`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn series_action(&self, series_id: i64, action: &str) -> Result<Value, ClientError> {
        self.send_json(
            reqwest::Method::PATCH,
            "series",
            &[("seriesid", &series_id.to_string()), ("action", action)],
            None,
        )
        .await
    }

    /// Run an action on a movie via `PATCH /api/movies`.
    ///
    /// Valid actions: `"scan-disk"`, `"search-missing"`, `"search-wanted"`,
    /// `"sync"`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn movie_action(&self, radarr_id: i64, action: &str) -> Result<Value, ClientError> {
        self.send_json(
            reqwest::Method::PATCH,
            "movies",
            &[("radarrid", &radarr_id.to_string()), ("action", action)],
            None,
        )
        .await
    }

    /// Reset all throttled subtitle providers via `POST /api/providers`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP`
    /// status.
    pub async fn reset_providers(&self) -> Result<Value, ClientError> {
        self.send_json(
            reqwest::Method::POST,
            "providers",
            &[("action", "reset")],
            None,
        )
        .await
    }
}

/// Render a `bool` as the lowercase string `Bazarr` expects in query
/// parameters (`"true"` / `"false"`).
fn bool_str(value: bool) -> String {
    if value {
        "true".to_string()
    } else {
        "false".to_string()
    }
}

/// Build a plain `URL` for `<base>/api/<path>` without query parameters.
///
/// Test-only helper used by the `build_simple_api_url` test module to verify
/// the `URL` builder directly.
#[cfg(test)]
fn build_simple_api_url(base: &str, path: &str) -> Result<url::Url, ClientError> {
    let full_path = format!("{API_PREFIX}/{path}");
    Ok(build_url(base, &full_path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    mod build_api_url {
        use super::*;

        #[test]
        fn targets_the_api_prefix() {
            let client = BazarrClient::new("http://localhost:6767", "secret");
            let url = client
                .build_api_url("system/status", &[])
                .expect("system/status should build a URL");
            assert!(
                url.path().ends_with("/api/system/status"),
                "the path must include the /api prefix: got {}",
                url.path(),
            );
        }

        #[test]
        fn appends_query_params() {
            let client = BazarrClient::new("http://localhost:6767", "secret");
            let url = client
                .build_api_url("episodes", &[("seriesid[]", "42")])
                .expect("a query param should build a URL");
            let query = url.query().unwrap_or_default();
            assert!(
                query.contains("seriesid%5B%5D=42"),
                "the seriesid[] param must be percent-encoded: got {query}",
            );
        }

        #[test]
        fn percent_encodes_special_chars_in_params() {
            let client = BazarrClient::new("http://localhost:6767", "secret");
            let url = client
                .build_api_url("system/searches", &[("query", "a & b=c")])
                .expect("special characters should be percent-encoded");
            let query = url.query().unwrap_or_default();
            assert!(
                !query.contains("a & b=c"),
                "raw special characters must NOT appear unencoded: got {query}",
            );
        }

        #[test]
        fn does_not_embed_api_key_in_url() {
            // Unlike Kapowarr (which puts the key in the query string), Bazarr
            // sends it via the X-API-KEY header, so the URL must NOT contain
            // the key.
            let client = BazarrClient::new("http://localhost:6767", "topsecret");
            let url = client
                .build_api_url("movies", &[])
                .expect("movies should build a URL");
            let query = url.query().unwrap_or_default();
            assert!(
                !query.contains("topsecret") && !query.contains("apikey"),
                "the API key must NOT appear in the URL: got {query}",
            );
        }
    }

    mod build_simple_api_url {
        use super::*;

        #[test]
        fn builds_a_plain_api_url() {
            let url = build_simple_api_url("http://localhost:6767", "badges")
                .expect("badges should build a URL");
            assert!(
                url.path().ends_with("/api/badges"),
                "path must include /api prefix: got {}",
                url.path(),
            );
            assert!(
                url.query().is_none(),
                "no query string for a plain URL: got {:?}",
                url.query(),
            );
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

    mod new {
        use super::*;

        #[test]
        fn stores_base_url_and_api_key() {
            let client = BazarrClient::new("http://localhost:6767", "my-key");
            assert_eq!(
                client.base_url, "http://localhost:6767",
                "base_url must be stored as-is",
            );
            assert_eq!(client.api_key, "my-key", "api_key must be stored as-is");
        }

        #[test]
        fn starts_without_oauth() {
            let client = BazarrClient::new("http://localhost:6767", "k");
            assert!(
                client.oauth.is_none(),
                "a new client must not have OAuth configured",
            );
        }
    }

    mod with_oauth {
        use super::*;
        use crate::OAuthConfig;

        #[test]
        fn sets_the_token_manager() {
            let client = BazarrClient::new("http://localhost:6767", "k");
            let oauth = TokenManager::new(OAuthConfig {
                token_url: "https://auth.example.com/token".into(),
                client_id: "id".into(),
                client_secret: "secret".into(),
                scope: None,
            });
            let client = client.with_oauth(oauth);
            assert!(
                client.oauth.is_some(),
                "with_oauth must attach a TokenManager",
            );
        }
    }
}
