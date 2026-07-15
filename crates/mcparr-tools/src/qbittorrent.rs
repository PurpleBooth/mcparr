//! `MCP` tools wrapping [`QbittorrentClient`] for `qBittorrent`.

use mcparr_client::{OAuthConfig, QbittorrentClient, TokenManager};
use mcparr_server::{ToolCategory, ToolHandler, ToolOutput};
use rmcp::model::Tool;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::{arg_tool, domain_content, err_content, json_content, no_arg_tool, require_string_arg};

/// Tool name for listing torrents.
const LIST_TORRENTS: &str = "list_torrents";

/// Tool name for adding a torrent.
const ADD_TORRENT: &str = "add_torrent";

/// Tool name for pausing a torrent.
const PAUSE_TORRENT: &str = "pause_torrent";

/// Tool name for resuming a torrent.
const RESUME_TORRENT: &str = "resume_torrent";

/// Tool name for deleting a torrent.
const DELETE_TORRENT: &str = "delete_torrent";

/// `MCP` tool handler exposing `qBittorrent` endpoints.
///
/// The handler stores the `qBittorrent` login credentials internally (they are
/// not passed as `MCP` arguments) and calls `login` before each protected
/// request. Because [`QbittorrentClient::login`] requires `&mut self` while
/// [`ToolHandler::call`] only provides `&self`, the client is wrapped in a
/// [`Mutex`].
///
/// [`ToolHandler::call`]: mcparr_server::ToolHandler::call
#[derive(Clone)]
pub struct QbittorrentTools {
    /// The underlying typed `HTTP` client, guarded for interior mutability.
    client: Arc<Mutex<QbittorrentClient>>,
    /// `qBittorrent` username used for `POST /api/v2/auth/login`.
    username: String,
    /// `qBittorrent` password used for `POST /api/v2/auth/login`.
    password: String,
}

impl QbittorrentTools {
    /// Create a new [`QbittorrentTools`] pointing at the given `base_url`,
    /// authenticating with `username` and `password`.
    #[must_use]
    pub fn new(
        base_url: impl Into<String>,
        username: impl Into<String>,
        password: impl Into<String>,
    ) -> Self {
        Self {
            client: Arc::new(Mutex::new(QbittorrentClient::new(base_url))),
            username: username.into(),
            password: password.into(),
        }
    }

    /// Attach an `OAuth2` [`TokenManager`] for upstreams behind an auth proxy.
    #[must_use]
    pub fn with_oauth(self, config: OAuthConfig) -> Self {
        let inner = match Arc::try_unwrap(self.client) {
            Ok(mutex) => mutex.into_inner().with_oauth(TokenManager::new(config)),
            Err(arc) => arc
                .blocking_lock()
                .clone()
                .with_oauth(TokenManager::new(config)),
        };
        Self {
            client: Arc::new(Mutex::new(inner)),
            username: self.username,
            password: self.password,
        }
    }
}

impl ToolHandler for QbittorrentTools {
    fn tools(&self) -> Vec<Tool> {
        vec![
            no_arg_tool(
                LIST_TORRENTS,
                "List all torrents from the qBittorrent instance (authenticates first).",
            ),
            arg_tool(
                ADD_TORRENT,
                "Add a torrent by magnet link or torrent file URL.",
                "url",
                "The magnet link or HTTP URL of the torrent to add.",
            ),
            arg_tool(
                PAUSE_TORRENT,
                "Pause a torrent by its info hash.",
                "hash",
                "The info hash of the torrent to pause.",
            ),
            arg_tool(
                RESUME_TORRENT,
                "Resume a paused torrent by its info hash.",
                "hash",
                "The info hash of the torrent to resume.",
            ),
            arg_tool(
                DELETE_TORRENT,
                "Delete a torrent by its info hash.",
                "hash",
                "The info hash of the torrent to delete.",
            ),
        ]
    }

    fn category(&self, name: &str) -> ToolCategory {
        match name {
            ADD_TORRENT | PAUSE_TORRENT | RESUME_TORRENT | DELETE_TORRENT => {
                ToolCategory::MediaManagement
            }
            _ => ToolCategory::Query,
        }
    }

    fn call(
        &self,
        name: &str,
        arguments: Option<&serde_json::Map<String, serde_json::Value>>,
    ) -> impl Future<Output = ToolOutput> + Send {
        let name = name.to_string();
        let client = &self.client;
        let username = &self.username;
        let password = &self.password;
        let args = arguments.cloned();
        async move {
            let mut guard = client.lock().await;
            guard
                .login(username, password)
                .await
                .map_err(|err| err_content(&err))?;
            match name.as_str() {
                LIST_TORRENTS => {
                    let torrents = guard.torrents().await.map_err(|err| err_content(&err))?;
                    Ok(domain_content::<_, Vec<mcparr_client::TorrentDto>, _>(
                        torrents,
                        |t| t.into_iter().map(mcparr_client::TorrentDto::from).collect(),
                    ))
                }
                ADD_TORRENT => {
                    let url = require_string_arg(args.as_ref(), "url")?;
                    guard
                        .add_torrent(&url)
                        .await
                        .map_err(|err| err_content(&err))?;
                    Ok(json_content(&serde_json::json!({"added": url})))
                }
                PAUSE_TORRENT => {
                    let hash = require_string_arg(args.as_ref(), "hash")?;
                    guard
                        .pause_torrent(&hash)
                        .await
                        .map_err(|err| err_content(&err))?;
                    Ok(json_content(&serde_json::json!({"paused": hash})))
                }
                RESUME_TORRENT => {
                    let hash = require_string_arg(args.as_ref(), "hash")?;
                    guard
                        .resume_torrent(&hash)
                        .await
                        .map_err(|err| err_content(&err))?;
                    Ok(json_content(&serde_json::json!({"resumed": hash})))
                }
                DELETE_TORRENT => {
                    let hash = require_string_arg(args.as_ref(), "hash")?;
                    guard
                        .delete_torrent(&hash)
                        .await
                        .map_err(|err| err_content(&err))?;
                    Ok(json_content(&serde_json::json!({"deleted": hash})))
                }
                other => Err(err_content(&format!("unknown tool: {other}"))),
            }
        }
    }
}
