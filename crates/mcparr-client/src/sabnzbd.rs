//! Async client for the `SABnzbd` `JSON` `API`.

use serde::Deserialize;
use serde_json::Value;

use crate::error::ClientError;
use crate::models::QueueWrapperDto;
use crate::oauth::TokenManager;
use crate::url_builder::build_query_url;

/// Typed `HTTP` client for a `SABnzbd` upstream.
///
/// `SABnzbd` authenticates purely through an `apikey` query parameter, so no
/// login step is required. When the upstream is behind an `OAuth2` proxy, a
/// [`TokenManager`] may be attached via [`SabnzbdClient::with_oauth`] to add a
/// `Bearer` token to every request.
///
/// # Example
///
/// ```no_run
/// # async fn run() -> Result<(), mcparr_client::ClientError> {
/// use mcparr_client::SabnzbdClient;
///
/// let client = SabnzbdClient::new("http://localhost:8080", "secret-key");
/// let queue = client.queue().await?;
/// println!("{}", queue.speed);
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct SabnzbdClient {
    /// Configured base `URL` of the upstream instance (no trailing slash).
    base_url: String,
    /// `API` key appended to every request as `apikey=<value>`.
    api_key: String,
    /// Inner `reqwest` client used for transport.
    http: reqwest::Client,
    /// Optional `OAuth2` token manager for upstreams behind an auth proxy.
    oauth: Option<TokenManager>,
}

/// Response body from `GET /api?mode=addurl`, containing the `nzo_id` of the
/// newly added job.
#[derive(Debug, Deserialize)]
struct AddNzbResponse {
    /// The `nzo_id` assigned by `SABnzbd` to the newly submitted `NZB`.
    nzo_ids: Vec<String>,
}

impl SabnzbdClient {
    /// Construct a new [`SabnzbdClient`] for the given `base_url` and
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
    /// upstream includes a `Bearer` token alongside the `apikey` query
    /// parameter.
    #[must_use]
    pub fn with_oauth(mut self, oauth: TokenManager) -> Self {
        self.oauth = Some(oauth);
        self
    }

    /// Build a `GET` request and, if configured, add the `OAuth2` bearer token.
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

    /// Perform a `GET /api?mode=<mode>&output=json&apikey=<key>&<params>`
    /// request and return the raw `JSON` response body as a
    /// [`serde_json::Value`].
    ///
    /// This is the building block for all `SABnzbd` `API` calls that return
    /// raw `JSON` to the consuming `LLM`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    async fn get_json(&self, mode: &str, params: &[(&str, &str)]) -> Result<Value, ClientError> {
        let mut all_params = vec![
            ("mode", mode),
            ("output", "json"),
            ("apikey", &self.api_key),
        ];
        all_params.extend(params.iter().map(|(k, v)| (*k, *v)));
        let url = build_query_url(&self.base_url, "/api", &all_params)?;
        let response = self.get_authenticated(url.as_str()).await?.send().await?;
        let response = crate::http::ensure_success(response).await?;
        Ok(response.json::<Value>().await?)
    }

    /// Fetch the download queue from `GET /api?mode=queue&output=json`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn queue(&self) -> Result<mcparr_domain::Queue, ClientError> {
        let url = build_query_url(
            &self.base_url,
            "/api",
            &[
                ("mode", "queue"),
                ("output", "json"),
                ("apikey", &self.api_key),
            ],
        )?;
        let response = self.get_authenticated(url.as_str()).await?.send().await?;
        let response = crate::http::ensure_success(response).await?;
        let wrapper: QueueWrapperDto = response.json().await?;
        Ok(wrapper.queue.into())
    }

    /// Add an `NZB` by `URL` via `GET /api?mode=addurl&output=json&name=<url>`.
    ///
    /// Returns the `nzo_id` assigned by `SABnzbd` to the newly submitted job.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure,
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status, or [`ClientError::BadStatus`] if the response body cannot
    /// be deserialised.
    pub async fn add_nzb(&self, url: &str) -> Result<String, ClientError> {
        let request_url = build_query_url(
            &self.base_url,
            "/api",
            &[
                ("mode", "addurl"),
                ("output", "json"),
                ("apikey", &self.api_key),
                ("name", url),
            ],
        )?;
        let response = self
            .get_authenticated(request_url.as_str())
            .await?
            .send()
            .await?;
        let response = crate::http::ensure_success(response).await?;
        let parsed: AddNzbResponse = response.json().await?;
        parsed
            .nzo_ids
            .into_iter()
            .next()
            .ok_or(ClientError::BadStatus {
                status: 200,
                body: "SABnzbd addurl response contained no nzo_ids".to_string(),
            })
    }

    /// Pause the entire download queue via
    /// `GET /api?mode=queue&output=json&name=pause`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn pause_queue(&self) -> Result<(), ClientError> {
        let url = build_query_url(
            &self.base_url,
            "/api",
            &[
                ("mode", "queue"),
                ("output", "json"),
                ("apikey", &self.api_key),
                ("name", "pause"),
            ],
        )?;
        let response = self.get_authenticated(url.as_str()).await?.send().await?;
        let _response = crate::http::ensure_success(response).await?;
        Ok(())
    }

    /// Resume the entire download queue via
    /// `GET /api?mode=queue&output=json&name=resume`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn resume_queue(&self) -> Result<(), ClientError> {
        let url = build_query_url(
            &self.base_url,
            "/api",
            &[
                ("mode", "queue"),
                ("output", "json"),
                ("apikey", &self.api_key),
                ("name", "resume"),
            ],
        )?;
        let response = self.get_authenticated(url.as_str()).await?.send().await?;
        let _response = crate::http::ensure_success(response).await?;
        Ok(())
    }

    /// Fetch the download history via
    /// `GET /api?mode=history&output=json`.
    ///
    /// Returns the raw `JSON` response from `SABnzbd` so the consuming `LLM`
    /// can inspect all available fields without a typed model.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_history(&self) -> Result<Value, ClientError> {
        self.get_json("history", &[]).await
    }

    /// Fetch server statistics via
    /// `GET /api?mode=server_stats&output=json`.
    ///
    /// Returns the raw `JSON` response containing per-server download totals.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_server_stats(&self) -> Result<Value, ClientError> {
        self.get_json("server_stats", &[]).await
    }

    /// Fetch the full status object via
    /// `GET /api?mode=fullstatus&output=json`.
    ///
    /// Returns the raw `JSON` response with speed, disk space, and queue
    /// summary fields.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_full_status(&self) -> Result<Value, ClientError> {
        self.get_json("fullstatus", &[]).await
    }

    /// Fetch the `SABnzbd` version via
    /// `GET /api?mode=version&output=json`.
    ///
    /// Returns the raw `JSON` response containing the version string.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_version(&self) -> Result<Value, ClientError> {
        self.get_json("version", &[]).await
    }

    /// Fetch the `SABnzbd` configuration via
    /// `GET /api?mode=get_config&output=json`.
    ///
    /// Returns the raw `JSON` response containing the full configuration
    /// tree.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_config(&self) -> Result<Value, ClientError> {
        self.get_json("get_config", &[]).await
    }

    /// Delete a job from the queue via
    /// `GET /api?mode=queue&name=delete&value=<nzo_id>`.
    ///
    /// Returns the raw `JSON` response confirming the deletion.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn delete_job(&self, nzo_id: &str) -> Result<Value, ClientError> {
        self.get_json("queue", &[("name", "delete"), ("value", nzo_id)])
            .await
    }

    /// Retry a failed job via
    /// `GET /api?mode=retry&value=<nzo_id>`.
    ///
    /// Returns the raw `JSON` response confirming the retry.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn retry_job(&self, nzo_id: &str) -> Result<Value, ClientError> {
        self.get_json("retry", &[("value", nzo_id)]).await
    }

    /// Set the download speed limit via
    /// `GET /api?mode=config&name=speedlimit&value=<limit>`.
    ///
    /// Returns the raw `JSON` response confirming the new speed limit.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn set_speed_limit(&self, limit: &str) -> Result<Value, ClientError> {
        self.get_json("config", &[("name", "speedlimit"), ("value", limit)])
            .await
    }

    /// Pause a single job in the queue via
    /// `GET /api?mode=queue&name=pause&value=<nzo_id>`.
    ///
    /// Returns the raw `JSON` response confirming the pause.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn toggle_pause(&self, nzo_id: &str) -> Result<Value, ClientError> {
        self.get_json("queue", &[("name", "pause"), ("value", nzo_id)])
            .await
    }

    /// Change the post-complete action for a job via
    /// `GET /api?mode=queue&name=change_complete_action&value=<action>`.
    ///
    /// Returns the raw `JSON` response confirming the new action.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn change_complete_action(&self, action: &str) -> Result<Value, ClientError> {
        self.get_json(
            "queue",
            &[("name", "change_complete_action"), ("value", action)],
        )
        .await
    }

    /// Purge the entire download queue via
    /// `GET /api?mode=queue&name=purge`.
    ///
    /// Returns the raw `JSON` response confirming the purge.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn purge_queue(&self) -> Result<Value, ClientError> {
        self.get_json("queue", &[("name", "purge")]).await
    }

    /// Restart `SABnzbd` and trigger a queue repair via
    /// `GET /api?mode=restart_repair&output=json`.
    ///
    /// Returns the raw `JSON` response confirming the restart.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn restart_repair(&self) -> Result<Value, ClientError> {
        self.get_json("restart_repair", &[]).await
    }

    /// Restart `SABnzbd` via
    /// `GET /api?mode=shutdown&name=restart`.
    ///
    /// Returns the raw `JSON` response confirming the restart.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn shutdown_restart(&self) -> Result<Value, ClientError> {
        self.get_json("shutdown", &[("name", "restart")]).await
    }
}
