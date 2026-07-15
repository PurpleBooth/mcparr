//! `MCP` tools wrapping [`SabnzbdClient`] for `SABnzbd`.

use mcparr_client::{OAuthConfig, SabnzbdClient, TokenManager};
use mcparr_server::{ToolCategory, ToolHandler, ToolOutput};
use rmcp::model::Tool;

use crate::{
    arg_tool, domain_content, err_content, json_content, no_arg_mut_tool, no_arg_tool,
    require_string_arg,
};

/// Tool name for fetching the download queue.
const QUEUE_STATUS: &str = "queue_status";

/// Tool name for adding an `NZB` by `URL`.
const ADD_NZB: &str = "add_nzb";

/// Tool name for pausing the download queue.
const PAUSE_QUEUE: &str = "pause_queue";

/// Tool name for resuming the download queue.
const RESUME_QUEUE: &str = "resume_queue";

/// Tool name for fetching download history.
const GET_HISTORY: &str = "get_history";

/// Tool name for fetching server statistics.
const GET_SERVER_STATS: &str = "get_server_stats";

/// Tool name for fetching the full status object.
const GET_FULL_STATUS: &str = "get_full_status";

/// Tool name for fetching the `SABnzbd` version.
const GET_VERSION: &str = "get_version";

/// Tool name for fetching the `SABnzbd` configuration.
const GET_CONFIG: &str = "get_config";

/// Tool name for deleting a job from the queue.
const DELETE_JOB: &str = "delete_job";

/// Tool name for retrying a failed job.
const RETRY_JOB: &str = "retry_job";

/// Tool name for setting the download speed limit.
const SET_SPEED_LIMIT: &str = "set_speed_limit";

/// Tool name for pausing a single job in the queue.
const TOGGLE_PAUSE: &str = "toggle_pause";

/// Tool name for changing the post-complete action of a job.
const CHANGE_COMPLETE_ACTION: &str = "change_complete_action";

/// Tool name for purging the entire download queue.
const PURGE_QUEUE: &str = "purge_queue";

/// Tool name for restarting `SABnzbd` and triggering a queue repair.
const RESTART_REPAIR: &str = "restart_repair";

/// Tool name for restarting `SABnzbd`.
const SHUTDOWN_RESTART: &str = "shutdown_restart";

/// `MCP` tool handler exposing `SABnzbd` endpoints.
///
/// Wraps a [`SabnzbdClient`] and presents query tools (`queue_status`,
/// `get_history`, `get_server_stats`, `get_full_status`, `get_version`,
/// `get_config`) and media-management tools (`add_nzb`, `pause_queue`,
/// `resume_queue`, `delete_job`, `retry_job`, `set_speed_limit`,
/// `toggle_pause`, `change_complete_action`, `purge_queue`,
/// `restart_repair`, `shutdown_restart`).
#[derive(Clone)]
pub struct SabnzbdTools {
    /// The underlying typed `HTTP` client.
    client: SabnzbdClient,
}

impl SabnzbdTools {
    /// Create a new [`SabnzbdTools`] pointing at the given `base_url`,
    /// authenticated with `api_key`.
    #[must_use]
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            client: SabnzbdClient::new(base_url, api_key),
        }
    }

    /// Attach an `OAuth2` [`TokenManager`] for upstreams behind an auth proxy.
    #[must_use]
    pub fn with_oauth(mut self, config: OAuthConfig) -> Self {
        self.client = self.client.with_oauth(TokenManager::new(config));
        self
    }
}

impl ToolHandler for SabnzbdTools {
    fn tools(&self) -> Vec<Tool> {
        vec![
            no_arg_tool(
                QUEUE_STATUS,
                "Fetch the current download queue from the SABnzbd instance.",
            ),
            arg_tool(
                ADD_NZB,
                "Add an NZB download by its URL.",
                "url",
                "The HTTP URL of the NZB file to add to the download queue.",
            ),
            no_arg_tool(PAUSE_QUEUE, "Pause the entire SABnzbd download queue."),
            no_arg_tool(
                RESUME_QUEUE,
                "Resume the SABnzbd download queue after it has been paused.",
            ),
            no_arg_tool(
                GET_HISTORY,
                "Fetch the download history from the SABnzbd instance.",
            ),
            no_arg_tool(
                GET_SERVER_STATS,
                "Fetch per-server download statistics from SABnzbd.",
            ),
            no_arg_tool(
                GET_FULL_STATUS,
                "Fetch the full status object (speed, disk space, queue summary) from SABnzbd.",
            ),
            no_arg_tool(GET_VERSION, "Fetch the SABnzbd version string."),
            no_arg_tool(GET_CONFIG, "Fetch the SABnzbd configuration tree."),
            arg_tool(
                DELETE_JOB,
                "Delete a job from the SABnzbd download queue.",
                "nzo_id",
                "The nzo_id of the job to delete from the queue.",
            ),
            arg_tool(
                RETRY_JOB,
                "Retry a failed job in SABnzbd.",
                "nzo_id",
                "The nzo_id of the failed job to retry.",
            ),
            arg_tool(
                SET_SPEED_LIMIT,
                "Set the SABnzbd download speed limit.",
                "limit",
                "The speed limit value in kilobytes per second (e.g. \"500\" for 500 KB/s).",
            ),
            arg_tool(
                TOGGLE_PAUSE,
                "Pause a single job in the SABnzbd queue.",
                "nzo_id",
                "The nzo_id of the job to pause.",
            ),
            arg_tool(
                CHANGE_COMPLETE_ACTION,
                "Change the post-complete action for a job in the SABnzbd queue.",
                "action",
                "The action identifier to set as the post-complete action.",
            ),
            no_arg_mut_tool(
                PURGE_QUEUE,
                "Purge the entire SABnzbd download queue, removing all jobs.",
            ),
            no_arg_mut_tool(
                RESTART_REPAIR,
                "Restart SABnzbd and trigger a queue repair.",
            ),
            no_arg_mut_tool(SHUTDOWN_RESTART, "Restart the SABnzbd service."),
        ]
    }

    fn category(&self, name: &str) -> ToolCategory {
        match name {
            ADD_NZB
            | PAUSE_QUEUE
            | RESUME_QUEUE
            | DELETE_JOB
            | RETRY_JOB
            | SET_SPEED_LIMIT
            | TOGGLE_PAUSE
            | CHANGE_COMPLETE_ACTION
            | PURGE_QUEUE
            | RESTART_REPAIR
            | SHUTDOWN_RESTART => ToolCategory::MediaManagement,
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
        let args = arguments.cloned();
        async move {
            match name.as_str() {
                QUEUE_STATUS => {
                    let queue = client.queue().await.map_err(|err| err_content(&err))?;
                    Ok(domain_content(queue, mcparr_client::QueueDto::from))
                }
                ADD_NZB => {
                    let url = require_string_arg(args.as_ref(), "url")?;
                    let nzo_id = client
                        .add_nzb(&url)
                        .await
                        .map_err(|err| err_content(&err))?;
                    Ok(json_content(&serde_json::json!({"nzo_id": nzo_id})))
                }
                PAUSE_QUEUE => {
                    client
                        .pause_queue()
                        .await
                        .map_err(|err| err_content(&err))?;
                    Ok(json_content(&serde_json::json!({"status": "paused"})))
                }
                RESUME_QUEUE => {
                    client
                        .resume_queue()
                        .await
                        .map_err(|err| err_content(&err))?;
                    Ok(json_content(&serde_json::json!({"status": "resumed"})))
                }
                GET_HISTORY => crate::json_result(client.get_history().await),
                GET_SERVER_STATS => crate::json_result(client.get_server_stats().await),
                GET_FULL_STATUS => crate::json_result(client.get_full_status().await),
                GET_VERSION => crate::json_result(client.get_version().await),
                GET_CONFIG => crate::json_result(client.get_config().await),
                DELETE_JOB => {
                    let nzo_id = require_string_arg(args.as_ref(), "nzo_id")?;
                    crate::json_result(client.delete_job(&nzo_id).await)
                }
                RETRY_JOB => {
                    let nzo_id = require_string_arg(args.as_ref(), "nzo_id")?;
                    crate::json_result(client.retry_job(&nzo_id).await)
                }
                SET_SPEED_LIMIT => {
                    let limit = require_string_arg(args.as_ref(), "limit")?;
                    crate::json_result(client.set_speed_limit(&limit).await)
                }
                TOGGLE_PAUSE => {
                    let nzo_id = require_string_arg(args.as_ref(), "nzo_id")?;
                    crate::json_result(client.toggle_pause(&nzo_id).await)
                }
                CHANGE_COMPLETE_ACTION => {
                    let action = require_string_arg(args.as_ref(), "action")?;
                    crate::json_result(client.change_complete_action(&action).await)
                }
                PURGE_QUEUE => crate::json_result(client.purge_queue().await),
                RESTART_REPAIR => crate::json_result(client.restart_repair().await),
                SHUTDOWN_RESTART => crate::json_result(client.shutdown_restart().await),
                other => Err(err_content(&format!("unknown tool: {other}"))),
            }
        }
    }
}
