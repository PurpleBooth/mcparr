//! `MCP` tools wrapping [`NzbgetClient`] for `NZBGet`.

use mcparr_client::{NzbgetClient, OAuthConfig, TokenManager};
use mcparr_server::{ToolCategory, ToolHandler, ToolOutput};
use rmcp::model::Tool;
use serde_json::Value;

use crate::{
    arg_tool, err_content, json_content, no_arg_mut_tool, no_arg_tool, require_string_arg,
};

/// Tool name for fetching server status.
const STATUS: &str = "status";

/// Tool name for listing active download groups.
const LIST_GROUPS: &str = "list_groups";

/// Tool name for fetching download history.
const GET_HISTORY: &str = "get_history";

/// Tool name for fetching recent log entries.
const LOAD_LOG: &str = "load_log";

/// Tool name for fetching configuration values.
const GET_CONFIG: &str = "get_config";

/// Tool name for adding an `NZB` to the queue.
const APPEND_NZB: &str = "append_nzb";

/// Tool name for pausing a download group.
const PAUSE_GROUP: &str = "pause_group";

/// Tool name for resuming a download group.
const RESUME_GROUP: &str = "resume_group";

/// Tool name for deleting a download group.
const DELETE_GROUP: &str = "delete_group";

/// Tool name for pausing all downloads.
const PAUSE_DOWNLOAD: &str = "pause_download";

/// Tool name for resuming all downloads.
const RESUME_DOWNLOAD: &str = "resume_download";

/// Tool name for scanning the `nzb` directory.
const SCAN: &str = "scan";

/// `MCP` tool handler exposing `NZBGet` endpoints.
///
/// Wraps an [`NzbgetClient`] and presents query tools (`status`,
/// `list_groups`, `get_history`, `load_log`, `get_config`) and
/// media-management tools (`append_nzb`, `pause_group`, `resume_group`,
/// `delete_group`, `pause_download`, `resume_download`, `scan`).
#[derive(Clone)]
pub struct NzbgetTools {
    /// The underlying typed `HTTP` client.
    client: NzbgetClient,
}

impl NzbgetTools {
    /// Create a new [`NzbgetTools`] pointing at the given `base_url` (which
    /// must include the `/jsonrpc` path), authenticated with `username` and
    /// `password` via `HTTP` basic auth.
    #[must_use]
    pub fn new(
        base_url: impl Into<String>,
        username: impl Into<String>,
        password: impl Into<String>,
    ) -> Self {
        Self {
            client: NzbgetClient::new(base_url, username, password),
        }
    }

    /// Attach an `OAuth2` [`TokenManager`] for upstreams behind an auth proxy.
    #[must_use]
    pub fn with_oauth(mut self, config: OAuthConfig) -> Self {
        self.client = self.client.with_oauth(TokenManager::new(config));
        self
    }
}

impl ToolHandler for NzbgetTools {
    fn tools(&self) -> Vec<Tool> {
        vec![
            no_arg_tool(
                STATUS,
                "Fetch the NZBGet server status (speed, remaining size, free disk space).",
            ),
            no_arg_tool(
                LIST_GROUPS,
                "List active download groups from the NZBGet instance.",
            ),
            no_arg_tool(
                GET_HISTORY,
                "Fetch the download history (completed and failed) from NZBGet.",
            ),
            no_arg_tool(
                LOAD_LOG,
                "Fetch recent log entries from the NZBGet instance.",
            ),
            no_arg_tool(GET_CONFIG, "Fetch the NZBGet configuration values."),
            append_nzb_tool(),
            arg_tool(
                PAUSE_GROUP,
                "Pause a single download group in NZBGet by its NZBID.",
                "nzb_id",
                "The NZBID of the download group to pause.",
            ),
            arg_tool(
                RESUME_GROUP,
                "Resume a single download group in NZBGet by its NZBID.",
                "nzb_id",
                "The NZBID of the download group to resume.",
            ),
            arg_tool(
                DELETE_GROUP,
                "Delete a download group from NZBGet by its NZBID.",
                "nzb_id",
                "The NZBID of the download group to delete.",
            ),
            no_arg_mut_tool(PAUSE_DOWNLOAD, "Pause all downloads in NZBGet."),
            no_arg_mut_tool(RESUME_DOWNLOAD, "Resume all downloads in NZBGet."),
            no_arg_mut_tool(SCAN, "Scan the NZB directory for new NZB files."),
        ]
    }

    fn category(&self, name: &str) -> ToolCategory {
        match name {
            APPEND_NZB | PAUSE_GROUP | RESUME_GROUP | DELETE_GROUP | PAUSE_DOWNLOAD
            | RESUME_DOWNLOAD | SCAN => ToolCategory::MediaManagement,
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
                STATUS => crate::json_result(client.status().await),
                LIST_GROUPS => crate::json_result(client.list_groups().await),
                GET_HISTORY => crate::json_result(client.get_history().await),
                LOAD_LOG => crate::json_result(client.load_log().await),
                GET_CONFIG => crate::json_result(client.get_config().await),
                APPEND_NZB => {
                    let filename = require_string_arg(args.as_ref(), "filename")?;
                    let content = require_string_arg(args.as_ref(), "content")?;
                    let nzb_id = client
                        .append_nzb(&filename, &content)
                        .await
                        .map_err(|err| err_content(&err))?;
                    Ok(json_content(&serde_json::json!({"nzb_id": nzb_id})))
                }
                PAUSE_GROUP => {
                    let nzb_id = require_string_arg(args.as_ref(), "nzb_id")?
                        .parse::<i64>()
                        .map_err(|_| err_content(&"nzb_id must be a valid integer".to_string()))?;
                    crate::json_result(client.pause_group(nzb_id).await)
                }
                RESUME_GROUP => {
                    let nzb_id = require_string_arg(args.as_ref(), "nzb_id")?
                        .parse::<i64>()
                        .map_err(|_| err_content(&"nzb_id must be a valid integer".to_string()))?;
                    crate::json_result(client.resume_group(nzb_id).await)
                }
                DELETE_GROUP => {
                    let nzb_id = require_string_arg(args.as_ref(), "nzb_id")?
                        .parse::<i64>()
                        .map_err(|_| err_content(&"nzb_id must be a valid integer".to_string()))?;
                    crate::json_result(client.delete_group(nzb_id).await)
                }
                PAUSE_DOWNLOAD => crate::json_result(client.pause_download().await),
                RESUME_DOWNLOAD => crate::json_result(client.resume_download().await),
                SCAN => crate::json_result(client.scan().await),
                other => Err(err_content(&format!("unknown tool: {other}"))),
            }
        }
    }
}

/// Build the [`Tool`] for `append_nzb`, which accepts two string arguments
/// (`filename` and `content`). The single-argument [`crate::arg_tool`] helper
/// is not sufficient, so this builds the schema inline.
fn append_nzb_tool() -> Tool {
    let mut props = serde_json::Map::new();
    let mut filename_prop = serde_json::Map::new();
    filename_prop.insert("type".to_string(), Value::String("string".to_string()));
    filename_prop.insert(
        "description".to_string(),
        Value::String(
            "The filename to assign to the NZB in the queue (e.g. \"movie.nzb\").".to_string(),
        ),
    );
    let mut content_prop = serde_json::Map::new();
    content_prop.insert("type".to_string(), Value::String("string".to_string()));
    content_prop.insert(
        "description".to_string(),
        Value::String("The full NZB file body (XML content) to add to the queue.".to_string()),
    );
    props.insert("filename".to_string(), Value::Object(filename_prop));
    props.insert("content".to_string(), Value::Object(content_prop));

    let mut schema = serde_json::Map::new();
    schema.insert("type".to_string(), Value::String("object".to_string()));
    schema.insert("properties".to_string(), Value::Object(props));
    schema.insert(
        "required".to_string(),
        Value::Array(vec![
            Value::String("filename".to_string()),
            Value::String("content".to_string()),
        ]),
    );

    Tool::new(
        APPEND_NZB.to_string(),
        "Add an NZB file to the NZBGet download queue.".to_string(),
        std::sync::Arc::new(schema),
    )
}
