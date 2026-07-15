//! Async client for the `qBittorrent` `Web API`.

use crate::error::ClientError;
use crate::models::TorrentDto;
use crate::oauth::TokenManager;
use crate::url_builder::{build_query_url, build_url};

/// Typed `HTTP` client for a `qBittorrent` upstream.
///
/// `qBittorrent` authenticates with a session cookie obtained from the
/// `POST /api/v2/auth/login` endpoint; callers must invoke [`login`](Self::login)
/// before any protected endpoint. When the upstream is behind an `OAuth2`
/// proxy, a [`TokenManager`] may be attached via [`QbittorrentClient::with_oauth`]
/// to add a `Bearer` token to every request.
///
/// # Example
///
/// ```no_run
/// # async fn run() -> Result<(), mcparr_client::ClientError> {
/// use mcparr_client::QbittorrentClient;
///
/// let mut client = QbittorrentClient::new("http://localhost:8080");
/// client.login("admin", "adminadmin").await?;
/// let torrents = client.torrents().await?;
/// println!("{torrents:?}");
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct QbittorrentClient {
    /// Configured base `URL` of the upstream instance (no trailing slash).
    base_url: String,
    /// Inner `reqwest` client used for transport.
    http: reqwest::Client,
    /// Session identifier cookie returned by `POST /api/v2/auth/login`, if any.
    sid: Option<String>,
    /// Optional `OAuth2` token manager for upstreams behind an auth proxy.
    oauth: Option<TokenManager>,
}

impl QbittorrentClient {
    /// Construct a new [`QbittorrentClient`] for the given `base_url`.
    ///
    /// The client starts unauthenticated; call [`login`](Self::login) before
    /// requesting protected endpoints.
    ///
    /// # Panics
    ///
    /// Panics if a default [`reqwest::Client`] cannot be constructed (for
    /// example, when `TLS` backend initialisation fails).
    #[must_use]
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            http: reqwest::Client::new(),
            sid: None,
            oauth: None,
        }
    }

    /// Attach an `OAuth2` [`TokenManager`] so that every request to the
    /// upstream includes a `Bearer` token.
    #[must_use]
    pub fn with_oauth(mut self, oauth: TokenManager) -> Self {
        self.oauth = Some(oauth);
        self
    }

    /// Authenticate against `POST /api/v2/auth/login` and store the session
    /// cookie.
    ///
    /// The cookie is sent as `SID=<value>` in the `Set-Cookie` response header.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn login(&mut self, username: &str, password: &str) -> Result<(), ClientError> {
        let url = build_url(&self.base_url, "/api/v2/auth/login")?
            .as_str()
            .to_string();
        let mut req = self
            .http
            .post(&url)
            .form(&[("username", username), ("password", password)]);
        if let Some(oauth) = &self.oauth {
            let token = oauth.token().await?;
            req = req.bearer_auth(token);
        }
        let response = req.send().await?;
        let response = crate::http::ensure_success(response).await?;
        if let Some(value) = response.cookies().find(|c| c.name() == "SID") {
            self.sid = Some(value.value().to_string());
        }
        Ok(())
    }

    /// Fetch the current torrent list from `GET /api/v2/torrents/info`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn torrents(&self) -> Result<Vec<mcparr_domain::Torrent>, ClientError> {
        let value = self.get_json("/api/v2/torrents/info").await?;
        let torrents: Vec<TorrentDto> = serde_json::from_value(value)?;
        Ok(torrents.into_iter().map(Into::into).collect())
    }

    /// Add a torrent by `magnet` or `.torrent` `URL` via
    /// `POST /api/v2/torrents/add`.
    ///
    /// The `url` argument is sent as the `urls` form field, matching the
    /// `qBittorrent` `Web API` contract for either a `magnet:` link or an
    /// `HTTP(S)` pointer to a `.torrent` file.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn add_torrent(&self, url: &str) -> Result<(), ClientError> {
        self.post_form("/api/v2/torrents/add", &[("urls", url)])
            .await?;
        Ok(())
    }

    /// Pause a torrent by its info-hash via `POST /api/v2/torrents/pause`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn pause_torrent(&self, hash: &str) -> Result<(), ClientError> {
        self.torrent_action("pause", hash).await
    }

    /// Resume a torrent by its info-hash via `POST /api/v2/torrents/resume`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn resume_torrent(&self, hash: &str) -> Result<(), ClientError> {
        self.torrent_action("resume", hash).await
    }

    /// Delete a torrent (and its downloaded files) by its info-hash via
    /// `POST /api/v2/torrents/delete`.
    ///
    /// The `deleteFiles` flag is always set to `true`, matching the destructive
    /// semantics expected by operators invoking this tool.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn delete_torrent(&self, hash: &str) -> Result<(), ClientError> {
        self.post_form(
            "/api/v2/torrents/delete",
            &[("hashes", hash), ("deleteFiles", "true")],
        )
        .await?;
        Ok(())
    }

    // ---- Query endpoints (raw `JSON` passthrough) ----

    /// Fetch torrent properties from `GET /api/v2/torrents/properties?hash=H`.
    ///
    /// Returns the raw `JSON` response as [`serde_json::Value`], preserving
    /// all fields the upstream provides (save path, creation date, comment,
    /// etc.) for the consuming `LLM` to inspect.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_torrent_properties(
        &self,
        hash: &str,
    ) -> Result<serde_json::Value, ClientError> {
        let url = build_query_url(
            &self.base_url,
            "/api/v2/torrents/properties",
            &[("hash", hash)],
        )?;
        let sid = self.sid.as_ref().ok_or(ClientError::NotAuthenticated)?;
        let mut req = self
            .http
            .get(url.as_str())
            .header("Cookie", format!("SID={sid}"));
        if let Some(oauth) = &self.oauth {
            let token = oauth.token().await?;
            req = req.bearer_auth(token);
        }
        let response = req.send().await?;
        let response = crate::http::ensure_success(response).await?;
        Ok(response.json().await?)
    }

    /// Fetch the file list for a torrent from
    /// `GET /api/v2/torrents/files?hash=H`.
    ///
    /// Returns the raw `JSON` array as [`serde_json::Value`], preserving all
    /// fields (file name, size, priority, progress, etc.).
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_torrent_files(&self, hash: &str) -> Result<serde_json::Value, ClientError> {
        let url = build_query_url(&self.base_url, "/api/v2/torrents/files", &[("hash", hash)])?;
        let sid = self.sid.as_ref().ok_or(ClientError::NotAuthenticated)?;
        let mut req = self
            .http
            .get(url.as_str())
            .header("Cookie", format!("SID={sid}"));
        if let Some(oauth) = &self.oauth {
            let token = oauth.token().await?;
            req = req.bearer_auth(token);
        }
        let response = req.send().await?;
        let response = crate::http::ensure_success(response).await?;
        Ok(response.json().await?)
    }

    /// Fetch the tracker list for a torrent from
    /// `GET /api/v2/torrents/trackers?hash=H`.
    ///
    /// Returns the raw `JSON` array as [`serde_json::Value`], preserving all
    /// fields (`URL`, status, peer count, seed count, etc.).
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_torrent_trackers(&self, hash: &str) -> Result<serde_json::Value, ClientError> {
        let url = build_query_url(
            &self.base_url,
            "/api/v2/torrents/trackers",
            &[("hash", hash)],
        )?;
        let sid = self.sid.as_ref().ok_or(ClientError::NotAuthenticated)?;
        let mut req = self
            .http
            .get(url.as_str())
            .header("Cookie", format!("SID={sid}"));
        if let Some(oauth) = &self.oauth {
            let token = oauth.token().await?;
            req = req.bearer_auth(token);
        }
        let response = req.send().await?;
        let response = crate::http::ensure_success(response).await?;
        Ok(response.json().await?)
    }

    /// Fetch the peer list for a torrent from
    /// `GET /api/v2/torrents/peers?hash=H`.
    ///
    /// Returns the raw `JSON` object as [`serde_json::Value`], preserving all
    /// fields (peer `IP`, port, client, progress, speed, etc.).
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_torrent_peers(&self, hash: &str) -> Result<serde_json::Value, ClientError> {
        let url = build_query_url(&self.base_url, "/api/v2/torrents/peers", &[("hash", hash)])?;
        let sid = self.sid.as_ref().ok_or(ClientError::NotAuthenticated)?;
        let mut req = self
            .http
            .get(url.as_str())
            .header("Cookie", format!("SID={sid}"));
        if let Some(oauth) = &self.oauth {
            let token = oauth.token().await?;
            req = req.bearer_auth(token);
        }
        let response = req.send().await?;
        let response = crate::http::ensure_success(response).await?;
        Ok(response.json().await?)
    }

    /// Fetch all category definitions from `GET /api/v2/torrents/categories`.
    ///
    /// Returns the raw `JSON` object as [`serde_json::Value`], mapping category
    /// names to their `save_path` and other metadata.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_categories(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v2/torrents/categories").await
    }

    /// Fetch global transfer statistics from `GET /api/v2/transfer/info`.
    ///
    /// Returns the raw `JSON` object as [`serde_json::Value`], preserving all
    /// fields (download/upload speed, session totals, all-time totals, etc.).
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_transfer_info(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v2/transfer/info").await
    }

    /// Fetch the current speed-limits mode from
    /// `GET /api/v2/transfer/speedLimitsMode`.
    ///
    /// Returns `0` when the alternative speed limits are disabled and `1` when
    /// they are enabled.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_speed_limits_mode(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v2/transfer/speedLimitsMode").await
    }

    /// Fetch `qBittorrent` preferences from `GET /api/v2/app/preferences`.
    ///
    /// Returns the raw `JSON` object as [`serde_json::Value`], preserving all
    /// preference fields (download/upload limits, web `UI` port, language,
    /// etc.).
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_preferences(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v2/app/preferences").await
    }

    /// Fetch the `qBittorrent` application version from
    /// `GET /api/v2/app/version`.
    ///
    /// Returns the version string as [`serde_json::Value`].
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_app_version(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v2/app/version").await
    }

    /// Fetch the `qBittorrent` `Web API` version from
    /// `GET /api/v2/app/webapiVersion`.
    ///
    /// Returns the `Web API` version string as [`serde_json::Value`].
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_app_webapi_version(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v2/app/webapiVersion").await
    }

    /// Fetch `qBittorrent` build information from
    /// `GET /api/v2/app/buildInfo`.
    ///
    /// Returns the raw `JSON` object as [`serde_json::Value`], preserving all
    /// fields (`Qt` version, `libtorrent` version, Boost version, etc.).
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_build_info(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v2/app/buildInfo").await
    }

    /// Fetch `RSS` feed articles from `GET /api/v2/rss/items`.
    ///
    /// Returns the raw `JSON` object as [`serde_json::Value`], preserving the
    /// full `RSS` item tree (feeds, folders, article metadata).
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_rss_items(&self) -> Result<serde_json::Value, ClientError> {
        self.get_json("/api/v2/rss/items").await
    }

    // ---- MediaManagement endpoints (mutating `POST` operations) ----

    /// Pause all torrents via `POST /api/v2/torrents/pauseAll`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn pause_all_torrents(&self) -> Result<(), ClientError> {
        self.post_form("/api/v2/torrents/pauseAll", &[]).await?;
        Ok(())
    }

    /// Resume all torrents via `POST /api/v2/torrents/resumeAll`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn resume_all_torrents(&self) -> Result<(), ClientError> {
        self.post_form("/api/v2/torrents/resumeAll", &[]).await?;
        Ok(())
    }

    /// Recheck one or more torrents by info-hash via
    /// `POST /api/v2/torrents/recheck`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn recheck_torrent(&self, hash: &str) -> Result<(), ClientError> {
        self.torrent_action("recheck", hash).await
    }

    /// Reannounce one or more torrents by info-hash via
    /// `POST /api/v2/torrents/reannounce`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn reannounce_torrent(&self, hash: &str) -> Result<(), ClientError> {
        self.torrent_action("reannounce", hash).await
    }

    /// Assign one or more torrents to a category via
    /// `POST /api/v2/torrents/setCategory`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn set_category(&self, hash: &str, category: &str) -> Result<(), ClientError> {
        self.post_form(
            "/api/v2/torrents/setCategory",
            &[("hashes", hash), ("category", category)],
        )
        .await?;
        Ok(())
    }

    /// Create a new category with an optional save path via
    /// `POST /api/v2/torrents/createCategory`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn add_category(&self, category: &str, save_path: &str) -> Result<(), ClientError> {
        self.post_form(
            "/api/v2/torrents/createCategory",
            &[("category", category), ("savePath", save_path)],
        )
        .await?;
        Ok(())
    }

    /// Toggle the alternative speed-limits mode via
    /// `POST /api/v2/transfer/toggleSpeedLimitsMode`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn toggle_speed_limits(&self) -> Result<(), ClientError> {
        self.post_form("/api/v2/transfer/toggleSpeedLimitsMode", &[])
            .await?;
        Ok(())
    }

    /// Start a search job via `POST /api/v2/search/start`.
    ///
    /// Returns the raw `JSON` response as [`serde_json::Value`], which includes
    /// the search job `id` the caller can poll.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when [`login`](Self::login)
    /// has not been called, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn search(
        &self,
        pattern: &str,
        category: &str,
    ) -> Result<serde_json::Value, ClientError> {
        self.post_form(
            "/api/v2/search/start",
            &[("pattern", pattern), ("category", category)],
        )
        .await
    }

    // ---- Internal helpers ----

    /// Send a form-encoded `POST` to the `pause` or `resume` torrent
    /// endpoints, sending `hash` as the `hashes` field.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when no `SID` cookie is
    /// stored, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    async fn torrent_action(&self, action: &str, hash: &str) -> Result<(), ClientError> {
        let path = format!("/api/v2/torrents/{action}");
        self.post_form(&path, &[("hashes", hash)]).await?;
        Ok(())
    }

    /// Fetch raw `JSON` from a `GET` endpoint, returning the deserialised
    /// [`serde_json::Value`] for the caller to inspect.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when no `SID` cookie is
    /// stored, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn get_json(&self, path: &str) -> Result<serde_json::Value, ClientError> {
        let sid = self.sid.as_ref().ok_or(ClientError::NotAuthenticated)?;
        let url = build_url(&self.base_url, path)?.as_str().to_string();
        let mut req = self.http.get(&url).header("Cookie", format!("SID={sid}"));
        if let Some(oauth) = &self.oauth {
            let token = oauth.token().await?;
            req = req.bearer_auth(token);
        }
        let response = req.send().await?;
        let response = crate::http::ensure_success(response).await?;
        Ok(response.json().await?)
    }

    /// Send a form-encoded `POST` and return the raw response as
    /// [`serde_json::Value`].
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::NotAuthenticated`] when no `SID` cookie is
    /// stored, [`ClientError::Http`] on transport failure, or
    /// [`ClientError::BadStatus`] when the upstream replies with a non-success
    /// `HTTP` status.
    pub async fn post_form(
        &self,
        path: &str,
        form: &[(&str, &str)],
    ) -> Result<serde_json::Value, ClientError> {
        let sid = self.sid.as_ref().ok_or(ClientError::NotAuthenticated)?;
        let url = build_url(&self.base_url, path)?.as_str().to_string();
        let mut req = self
            .http
            .post(&url)
            .header("Cookie", format!("SID={sid}"))
            .form(form);
        if let Some(oauth) = &self.oauth {
            let token = oauth.token().await?;
            req = req.bearer_auth(token);
        }
        let response = req.send().await?;
        let response = crate::http::ensure_success(response).await?;
        let text = response.text().await?;
        if text.is_empty() {
            return Ok(serde_json::Value::Null);
        }
        Ok(serde_json::from_str(&text).unwrap_or(serde_json::Value::String(text)))
    }
}
