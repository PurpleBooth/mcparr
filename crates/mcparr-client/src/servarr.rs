//! Async client for the shared `Servarr` `REST` contract spoken by `Sonarr`,
//! `Radarr`, `Lidarr`, and `Prowlarr`.

use serde::Serialize;

use crate::error::ClientError;
use crate::models::{CommandStatusDto, SeriesDto, SystemStatusDto};
use crate::oauth::TokenManager;
use crate::url_builder::{build_query_url, build_url};

/// Typed `HTTP` client for a `Servarr`-family upstream (`Sonarr`, `Radarr`,
/// `Lidarr`, or `Prowlarr`).
///
/// All three services expose the same `/api/v{1,3}` `REST` surface and
/// authenticate with a single `X-Api-Key` header, so one client covers them all.
/// When the upstream is behind an `OAuth2` proxy, a [`TokenManager`] may be
/// attached via [`ServarrClient::with_oauth`] to add a `Bearer` token to every
/// request.
///
/// # Example
///
/// ```no_run
/// # async fn run() -> Result<(), mcparr_client::ClientError> {
/// use mcparr_client::ServarrClient;
///
/// let client = ServarrClient::new("http://localhost:8989", "secret-key");
/// let status = client.system_status().await?;
/// println!("{}", status.app_name);
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct ServarrClient {
    /// Configured base `URL` of the upstream instance (no trailing slash).
    base_url: String,
    /// `API` key sent in the `X-Api-Key` header on every request.
    api_key: String,
    /// Inner `reqwest` client used for transport.
    http: reqwest::Client,
    /// Optional `OAuth2` token manager for upstreams behind an auth proxy.
    oauth: Option<TokenManager>,
}

/// Header name used by the `Servarr` family for `API`-key authentication.
const API_KEY_HEADER: &str = "X-Api-Key";

impl ServarrClient {
    /// Construct a new [`ServarrClient`] for the given `base_url` and `api_key`.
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

    /// Fetch the monitored series list from `GET /api/v3/series`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn series(&self) -> Result<Vec<mcparr_domain::Series>, ClientError> {
        let url = build_url(&self.base_url, "/api/v3/series")?
            .as_str()
            .to_string();
        let response = self.get_authenticated(&url).await?.send().await?;
        let response = crate::http::ensure_success(response).await?;
        let series: Vec<SeriesDto> = response.json().await?;
        Ok(series.into_iter().map(Into::into).collect())
    }

    /// Fetch system status from `GET /api/v3/system/status`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn system_status(&self) -> Result<mcparr_domain::SystemStatus, ClientError> {
        let url = build_url(&self.base_url, "/api/v3/system/status")?
            .as_str()
            .to_string();
        let response = self.get_authenticated(&url).await?.send().await?;
        let response = crate::http::ensure_success(response).await?;
        let status: SystemStatusDto = response.json().await?;
        Ok(status.into())
    }

    /// Add a series to the library via `POST /api/v3/series`.
    ///
    /// `title` is the display title of the series, and `tvdb_id` is the
    /// `TheTVDB.com` identifier used by the upstream to look up metadata.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn add_series(
        &self,
        title: &str,
        tvdb_id: i64,
    ) -> Result<mcparr_domain::Series, ClientError> {
        let url = build_url(&self.base_url, "/api/v3/series")?
            .as_str()
            .to_string();
        let body = serde_json::json!({ "title": title, "tvdbId": tvdb_id });
        let response = self
            .request_authenticated(reqwest::Method::POST, &url, Some(&body))
            .await?
            .send()
            .await?;
        let response = crate::http::ensure_success(response).await?;
        let series: SeriesDto = response.json().await?;
        Ok(series.into())
    }

    /// Delete a series from the library via `DELETE /api/v3/series/{id}`.
    ///
    /// `id` is the internal `Servarr` identifier of the series to remove.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn delete_series(&self, id: i64) -> Result<(), ClientError> {
        let url = build_url(&self.base_url, &format!("/api/v3/series/{id}"))?
            .as_str()
            .to_string();
        let response = self
            .request_authenticated::<serde_json::Value>(reqwest::Method::DELETE, &url, None)
            .await?
            .send()
            .await?;
        crate::http::ensure_success(response).await?;
        Ok(())
    }

    /// Trigger a series refresh via `POST /api/v3/command`.
    ///
    /// Posts a `RefreshSeries` command targeting the series identified by `id`.
    /// The upstream returns a [`mcparr_domain::CommandStatus`] describing the queued command.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn refresh_series(
        &self,
        id: i64,
    ) -> Result<mcparr_domain::CommandStatus, ClientError> {
        let url = build_url(&self.base_url, "/api/v3/command")?
            .as_str()
            .to_string();
        let body = serde_json::json!({ "name": "RefreshSeries", "seriesId": id });
        let response = self
            .request_authenticated(reqwest::Method::POST, &url, Some(&body))
            .await?
            .send()
            .await?;
        let response = crate::http::ensure_success(response).await?;
        let status: CommandStatusDto = response.json().await?;
        Ok(status.into())
    }

    // ---- Query endpoints (raw JSON passthrough) ----

    /// Search for new series via `GET /api/v3/search`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn search(&self, term: &str) -> Result<serde_json::Value, ClientError> {
        let url = build_query_url(&self.base_url, "/api/v3/search", &[("q", term)])?;
        let response = self.get_authenticated(url.as_str()).await?.send().await?;
        let response = crate::http::ensure_success(response).await?;
        Ok(response.json().await?)
    }

    /// Fetch a single series by `ID` via `GET /api/v3/series/{id}`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn get_series(&self, id: i64) -> Result<serde_json::Value, ClientError> {
        self.get_json(&format!("/api/v3/series/{id}")).await
    }

    /// Fetch episodes via `GET /api/v3/episode`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn episodes(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/episode").await
    }

    /// Fetch episode files via `GET /api/v3/episodeFile`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn episode_files(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/episodeFile").await
    }

    /// Fetch history via `GET /api/v3/history`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn history(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/history").await
    }

    /// Fetch calendar events via `GET /api/v3/calendar`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn calendar(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/calendar").await
    }

    /// Fetch wanted/missing episodes via `GET /api/v3/wanted/missing`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn wanted_missing(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/wanted/missing").await
    }

    /// Fetch the activity queue via `GET /api/v3/queue`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn queue(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/queue").await
    }

    /// Fetch logs via `GET /api/v3/log`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn logs(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/log").await
    }

    /// Fetch quality profiles via `GET /api/v3/qualityProfile`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn quality_profiles(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/qualityProfile").await
    }

    /// Fetch tags via `GET /api/v3/tag`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn tags(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/tag").await
    }

    /// Fetch notification settings via `GET /api/v3/notification`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn notifications(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/notification").await
    }

    /// Fetch health checks via `GET /api/v3/health`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn health(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/health").await
    }

    /// Fetch disk space info via `GET /api/v3/diskspace`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn disk_space(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/diskspace").await
    }

    /// Fetch running commands via `GET /api/v3/command`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn commands(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/command").await
    }

    /// Fetch metadata consumer settings via `GET /api/v3/metadata`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn metadata(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/metadata").await
    }

    /// Fetch import lists via `GET /api/v3/importlist`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn import_lists(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/importlist").await
    }

    /// Fetch manual import entries via `GET /api/v3/manualImport`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn manual_imports(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/manualImport").await
    }

    /// Fetch the blocklist via `GET /api/v3/blocklist`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn blocklist(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/blocklist").await
    }

    /// Fetch root folders via `GET /api/v3/rootFolder`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn root_folders(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/rootFolder").await
    }

    /// Fetch system backups via `GET /api/v3/system/backup`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn backups(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v3/system/backup").await
    }

    // ---- MediaManagement endpoints (raw JSON passthrough) ----

    /// Update an existing series via `PUT /api/v3/series/{id}`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn update_series(
        &self,
        id: i64,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, ClientError> {
        let url = build_url(&self.base_url, &format!("/api/v3/series/{id}"))?
            .as_str()
            .to_string();
        let response = self
            .request_authenticated(reqwest::Method::PUT, &url, Some(body))
            .await?
            .send()
            .await?;
        let response = crate::http::ensure_success(response).await?;
        Ok(response.json().await?)
    }

    /// Trigger a `SeriesSearch` command for a series via `POST /api/v3/command`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn search_series(&self, id: i64) -> Result<serde_json::Value, ClientError> {
        let body = serde_json::json!({ "name": "SeriesSearch", "seriesId": id });
        self.post_json("/api/v3/command", &body).await
    }

    /// Trigger a `RenameSeries` command via `POST /api/v3/command`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn rename_series(&self, id: i64) -> Result<serde_json::Value, ClientError> {
        let body = serde_json::json!({ "name": "RenameSeries", "seriesId": id });
        self.post_json("/api/v3/command", &body).await
    }

    /// Trigger a `Backup` command via `POST /api/v3/command`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on transport failure or non-success `HTTP` status.
    pub async fn backup(&self) -> Result<serde_json::Value, ClientError> {
        let body = serde_json::json!({ "name": "Backup" });
        self.post_json("/api/v3/command", &body).await
    }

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
