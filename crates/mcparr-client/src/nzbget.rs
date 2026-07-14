//! Async client for the `NZBGet` `JSON-RPC` `API`.

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::ClientError;
use crate::oauth::TokenManager;
use crate::url_builder::build_url;

/// `JSON-RPC` 1.0 request envelope sent to the `NZBGet` `/jsonrpc` endpoint.
///
/// `NZBGet` speaks `JSON-RPC` 1.0: positional `params` (an array), no
/// `"jsonrpc"` version field, and a numeric `id` that is echoed back in the
/// response.
#[derive(Serialize)]
struct RpcRequest<'a> {
    /// The `RPC` method name (e.g. `"status"`, `"listgroups"`).
    method: &'a str,
    /// Positional parameters for the method call.
    params: Vec<Value>,
    /// Request identifier; `NZBGet` echoes this back but does not interpret it.
    id: i64,
}

/// `JSON-RPC` 1.0 response envelope returned by `NZBGet`.
///
/// Only the `result` field is retained; `error` and `id` are always
/// present in real responses but never read (serde ignores unrecognised
/// fields by default, so omitting them is safe).
#[derive(Deserialize)]
struct RpcResponse {
    /// The method result — may be an array, object, number, string, or
    /// boolean depending on the method called.
    result: Value,
}

/// Typed `HTTP` client for an `NZBGet` upstream.
///
/// `NZBGet` authenticates via `HTTP` basic authentication
/// (`username:password`), `NOT` via an `API` key — this is a different
/// mechanism from every other app supported by `mcparr`. The credentials are
/// attached to every request using `reqwest`'s [`.basic_auth()`] builder. When
/// the upstream sits behind an `OAuth2` proxy, a [`TokenManager`] may be
/// attached via [`NzbgetClient::with_oauth`] to add a `Bearer` token alongside
/// the basic-auth header.
///
/// # Example
///
/// ```no_run
/// # async fn run() -> Result<(), mcparr_client::ClientError> {
/// use mcparr_client::NzbgetClient;
///
/// let client = NzbgetClient::new(
///     "http://localhost:6789/jsonrpc",
///     "nzbget",
///     "tegbzn6789",
/// );
/// let status = client.status().await?;
/// println!("{status}");
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct NzbgetClient {
    /// Full `URL` of the `JSON-RPC` endpoint, including the `/jsonrpc` path
    /// (e.g. `http://host:6789/jsonrpc`).
    base_url: String,
    /// `HTTP` basic-auth username (`ControlUsername` in `NZBGet` config).
    username: String,
    /// `HTTP` basic-auth password (`ControlPassword` in `NZBGet` config).
    password: String,
    /// Inner `reqwest` client used for transport.
    http: reqwest::Client,
    /// Optional `OAuth2` token manager for upstreams behind an auth proxy.
    oauth: Option<TokenManager>,
}

impl NzbgetClient {
    /// Construct a new [`NzbgetClient`] for the given `base_url` (which must
    /// include the `/jsonrpc` path), authenticating with `username` and
    /// `password` via `HTTP` basic auth.
    ///
    /// # Panics
    ///
    /// Panics if a default [`reqwest::Client`] cannot be constructed (for
    /// example, when `TLS` backend initialisation fails).
    #[must_use]
    pub fn new(
        base_url: impl Into<String>,
        username: impl Into<String>,
        password: impl Into<String>,
    ) -> Self {
        Self {
            base_url: base_url.into(),
            username: username.into(),
            password: password.into(),
            http: reqwest::Client::new(),
            oauth: None,
        }
    }

    /// Attach an `OAuth2` [`TokenManager`] so that every request to the
    /// upstream includes a `Bearer` token alongside the `HTTP` basic-auth
    /// header.
    #[must_use]
    pub fn with_oauth(mut self, oauth: TokenManager) -> Self {
        self.oauth = Some(oauth);
        self
    }

    /// Send a `JSON-RPC` 1.0 request to the `NZBGet` `/jsonrpc` endpoint and
    /// return the `result` field from the response.
    ///
    /// This is the building block for every `NZBGet` `API` call. It builds the
    /// request envelope `{method, params, id}`, attaches `HTTP` basic auth
    /// (and an optional `OAuth2` bearer token), `POST`s it as `JSON`, and
    /// extracts the `result` field.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure,
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status, [`ClientError::Parse`] if the response body cannot be
    /// deserialised, or [`ClientError::OAuth`] if the `OAuth2` token cannot be
    /// obtained.
    async fn rpc(&self, method: &str, params: Vec<Value>) -> Result<Value, ClientError> {
        let url = build_url(&self.base_url, "")?;
        let body = RpcRequest {
            method,
            params,
            id: 1,
        };
        let mut req = self
            .http
            .post(url.as_str())
            .json(&body)
            .basic_auth(&self.username, Some(&self.password));
        if let Some(oauth) = &self.oauth {
            let token = oauth.token().await?;
            req = req.bearer_auth(token);
        }
        let response = req.send().await?;
        let response = crate::http::ensure_success(response).await?;
        let parsed: RpcResponse = response.json().await?;
        Ok(parsed.result)
    }

    // ---- Query endpoints (raw `JSON` passthrough) ----

    /// Fetch server status from `RPC` method `status`.
    ///
    /// Returns the raw `JSON` object containing download speed, remaining
    /// size, free disk space, uptime, etc.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn status(&self) -> Result<Value, ClientError> {
        self.rpc("status", vec![]).await
    }

    /// List active download groups from `RPC` method `listgroups`.
    ///
    /// Returns the raw `JSON` array of group objects, each containing the
    /// group name, status, size, downloaded bytes, speed, etc.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn list_groups(&self) -> Result<Value, ClientError> {
        // Parameter: max number of groups to return (0 = all).
        self.rpc("listgroups", vec![Value::Number(0.into())]).await
    }

    /// Fetch download history from `RPC` method `history`.
    ///
    /// Returns the raw `JSON` array of completed or failed download entries.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_history(&self) -> Result<Value, ClientError> {
        // Parameter: hidden flag (false = do not include hidden entries).
        self.rpc("history", vec![Value::Bool(false)]).await
    }

    /// Load recent log entries from `RPC` method `loadlog`.
    ///
    /// Returns the raw `JSON` array of log messages, each containing an ID,
    /// type/kind, time, and text.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn load_log(&self) -> Result<Value, ClientError> {
        // Parameters: id_from (0 = from the beginning), limit (0 = all).
        self.rpc(
            "loadlog",
            vec![Value::Number(0.into()), Value::Number(0.into())],
        )
        .await
    }

    /// Fetch configuration values from `RPC` method `config`.
    ///
    /// Returns the raw `JSON` array of configuration objects, each containing
    /// a name and value.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_config(&self) -> Result<Value, ClientError> {
        // Parameter: optional name filter (empty = all options).
        self.rpc("config", vec![Value::String(String::new())]).await
    }

    // ---- Download control ----

    /// Add an `NZB` to the download queue via `RPC` method `append`.
    ///
    /// The `content` is the raw `NZB` file body (`XML`) and is base64-encoded
    /// by the client before sending, as required by the `NZBGet` `API`.
    /// Returns the `NZBID` assigned by `NZBGet` (a positive number on
    /// success).
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure,
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status, or [`ClientError::BadStatus`] if the `NZB` could not be
    /// added (the `RPC` result is `<= 0`).
    pub async fn append_nzb(&self, filename: &str, content: &str) -> Result<i64, ClientError> {
        let encoded = base64::engine::general_purpose::STANDARD.encode(content.as_bytes());
        let result = self
            .rpc(
                "append",
                vec![
                    Value::String(filename.to_string()),
                    Value::String(encoded),
                    // Category — empty string means "no category".
                    Value::String(String::new()),
                    // Priority — 0 means "default priority".
                    Value::Number(0.into()),
                    // AddToTop — false: append at the end of the queue.
                    Value::Bool(false),
                    // AddPaused — false: add in the normal (unpaused) state.
                    Value::Bool(false),
                    // DupeKey — empty: no duplicate key.
                    Value::String(String::new()),
                    // DupeScore — 0: no duplicate score.
                    Value::Number(0.into()),
                    // DupeMode — "SCORE": standard duplicate handling.
                    Value::String("SCORE".to_string()),
                    // Parameters — empty array: no post-processing parameters.
                    Value::Array(Vec::new()),
                ],
            )
            .await?;
        let nzb_id = result.as_i64().ok_or(ClientError::BadStatus {
            status: 200,
            body: "NZBGet append returned a non-integer NZBID".to_string(),
        })?;
        if nzb_id > 0 {
            Ok(nzb_id)
        } else {
            Err(ClientError::BadStatus {
                status: 200,
                body: format!("NZBGet append failed with code {nzb_id}"),
            })
        }
    }

    /// Edit the download queue via `RPC` method `editqueue`.
    ///
    /// The `action` identifies the operation (e.g. `"GroupPause"`,
    /// `"GroupResume"`, `"GroupDelete"`). `ids` lists the target `NZBID`s.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn edit_queue(
        &self,
        action: &str,
        offset: i64,
        edit_text: &str,
        ids: &[i64],
    ) -> Result<Value, ClientError> {
        let ids_array: Vec<Value> = ids.iter().map(|id| Value::Number((*id).into())).collect();
        self.rpc(
            "editqueue",
            vec![
                Value::String(action.to_string()),
                Value::Number(offset.into()),
                Value::String(edit_text.to_string()),
                Value::Array(ids_array),
            ],
        )
        .await
    }

    /// Pause a single download group by its `NZBID`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn pause_group(&self, nzb_id: i64) -> Result<Value, ClientError> {
        self.edit_queue("GroupPause", nzb_id, "", &[nzb_id]).await
    }

    /// Resume a single download group by its `NZBID`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn resume_group(&self, nzb_id: i64) -> Result<Value, ClientError> {
        self.edit_queue("GroupResume", nzb_id, "", &[nzb_id]).await
    }

    /// Delete a single download group by its `NZBID`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn delete_group(&self, nzb_id: i64) -> Result<Value, ClientError> {
        self.edit_queue("GroupDelete", nzb_id, "", &[nzb_id]).await
    }

    /// Pause the entire download via `RPC` method `pausedownload`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn pause_download(&self) -> Result<Value, ClientError> {
        self.rpc("pausedownload", vec![]).await
    }

    /// Resume the entire download via `RPC` method `resumedownload`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn resume_download(&self) -> Result<Value, ClientError> {
        self.rpc("resumedownload", vec![]).await
    }

    /// Scan the `NZB` directory for new files via `RPC` method `scan`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn scan(&self) -> Result<Value, ClientError> {
        self.rpc("scan", vec![]).await
    }
}
