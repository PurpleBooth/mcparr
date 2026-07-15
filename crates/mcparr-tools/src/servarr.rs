//! `MCP` tools wrapping [`ServarrClient`] for `Sonarr`, `Radarr`, `Lidarr`, and
//! `Prowlarr`-family services.

use mcparr_client::{OAuthConfig, ServarrClient, TokenManager};
use mcparr_server::{ToolCategory, ToolHandler, ToolOutput};
use rmcp::model::Tool;

use crate::{arg_tool, domain_content, err_content, json_content, no_arg_tool, require_string_arg};

// ---- Query tools ----

const LIST_SERIES: &str = "list_series";
const SYSTEM_STATUS: &str = "system_status";
const SEARCH: &str = "search";
const GET_SERIES: &str = "get_series";
const EPISODES: &str = "episodes";
const EPISODE_FILES: &str = "episode_files";
const HISTORY: &str = "history";
const CALENDAR: &str = "calendar";
const WANTED_MISSING: &str = "wanted_missing";
const QUEUE: &str = "queue";
const LOGS: &str = "logs";
const QUALITY_PROFILES: &str = "quality_profiles";
const TAGS: &str = "tags";
const NOTIFICATIONS: &str = "notifications";
const HEALTH: &str = "health";
const DISK_SPACE: &str = "disk_space";
const COMMANDS: &str = "commands";
const METADATA: &str = "metadata";
const IMPORT_LISTS: &str = "import_lists";
const MANUAL_IMPORTS: &str = "manual_imports";
const BLOCKLIST: &str = "blocklist";
const ROOT_FOLDERS: &str = "root_folders";
const BACKUPS: &str = "backups";

// ---- MediaManagement tools ----

const ADD_SERIES: &str = "add_series";
const DELETE_SERIES: &str = "delete_series";
const REFRESH_SERIES: &str = "refresh_series";
const UPDATE_SERIES: &str = "update_series";
const SEARCH_SERIES: &str = "search_series";
const RENAME_SERIES: &str = "rename_series";
const BACKUP: &str = "backup";

/// `MCP` tool handler exposing all `Servarr`-family endpoints.
///
/// Wraps a [`ServarrClient`] and presents query tools and media-management
/// tools that serialise the upstream `JSON` responses as text content.
#[derive(Clone)]
pub struct ServarrTools {
    client: ServarrClient,
}

impl ServarrTools {
    /// Create a new [`ServarrTools`] pointing at the given `base_url`,
    /// authenticated with `api_key`.
    #[must_use]
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            client: ServarrClient::new(base_url, api_key),
        }
    }

    /// Attach an `OAuth2` [`TokenManager`] for upstreams behind an auth proxy.
    #[must_use]
    pub fn with_oauth(mut self, config: OAuthConfig) -> Self {
        self.client = self.client.with_oauth(TokenManager::new(config));
        self
    }
}

/// All query tool names that take no arguments and return raw `JSON`.
const NO_ARG_QUERY_TOOLS: &[(&str, &str)] = &[
    (
        LIST_SERIES,
        "List all monitored series from the Servarr-family instance.",
    ),
    (
        SYSTEM_STATUS,
        "Fetch system status (version, app name) from the Servarr-family instance.",
    ),
    (EPISODES, "List all episodes."),
    (EPISODE_FILES, "List all episode files."),
    (
        HISTORY,
        "Fetch recent history (grabbed, imported, failed events).",
    ),
    (
        CALENDAR,
        "Fetch calendar events (upcoming and recently aired episodes).",
    ),
    (
        WANTED_MISSING,
        "Fetch wanted/missing episodes that have not been downloaded.",
    ),
    (
        QUEUE,
        "Fetch the current activity queue (downloads in progress).",
    ),
    (LOGS, "Fetch recent log entries."),
    (QUALITY_PROFILES, "Fetch quality profiles."),
    (TAGS, "Fetch all tags."),
    (NOTIFICATIONS, "Fetch notification settings."),
    (HEALTH, "Fetch health check results."),
    (
        DISK_SPACE,
        "Fetch disk space information for media folders.",
    ),
    (COMMANDS, "Fetch currently running commands."),
    (METADATA, "Fetch metadata consumer settings."),
    (IMPORT_LISTS, "Fetch import list configurations."),
    (MANUAL_IMPORTS, "Fetch manual import entries."),
    (BLOCKLIST, "Fetch the blocklist of blocked releases."),
    (ROOT_FOLDERS, "Fetch configured root folders."),
    (BACKUPS, "Fetch available database backups."),
];

/// All query tools that take a single string argument (e.g. a series `ID` or
/// search term).
const ARG_QUERY_TOOLS: &[(&str, &str, &str, &str)] = &[
    (
        SEARCH,
        "Search for new series by term.",
        "term",
        "The search term (e.g. a series name).",
    ),
    (
        GET_SERIES,
        "Fetch a single series by its internal ID.",
        "id",
        "The numeric ID of the series.",
    ),
];

/// All media-management tools that take a single string argument.
const ARG_MM_TOOLS: &[(&str, &str, &str, &str)] = &[
    (
        DELETE_SERIES,
        "Delete a series by its ID.",
        "id",
        "The numeric ID of the series to delete.",
    ),
    (
        REFRESH_SERIES,
        "Trigger a refresh (disk scan) for a series by ID.",
        "id",
        "The numeric ID of the series to refresh.",
    ),
    (
        SEARCH_SERIES,
        "Trigger an episode search for a series by ID.",
        "id",
        "The numeric ID of the series to search for.",
    ),
    (
        RENAME_SERIES,
        "Trigger a rename for a series by ID.",
        "id",
        "The numeric ID of the series to rename.",
    ),
];

impl ToolHandler for ServarrTools {
    fn tools(&self) -> Vec<Tool> {
        let mut tools: Vec<Tool> = NO_ARG_QUERY_TOOLS
            .iter()
            .map(|(name, desc)| no_arg_tool(name, desc))
            .collect();
        tools.extend(
            ARG_QUERY_TOOLS
                .iter()
                .map(|(n, d, a, ad)| arg_tool(n, d, a, ad)),
        );
        tools.extend(
            ARG_MM_TOOLS
                .iter()
                .map(|(n, d, a, ad)| arg_tool(n, d, a, ad)),
        );
        tools.push(arg_tool(
            ADD_SERIES,
            "Add a new series by title and TVDb ID.",
            "title",
            "The title of the series to add.",
        ));
        tools.push(arg_tool(
            UPDATE_SERIES,
            "Update an existing series. Pass the full series JSON object.",
            "id",
            "The numeric ID of the series to update.",
        ));
        tools.push(no_arg_tool(BACKUP, "Trigger a database backup."));
        tools
    }

    fn category(&self, name: &str) -> ToolCategory {
        match name {
            ADD_SERIES | DELETE_SERIES | REFRESH_SERIES | UPDATE_SERIES | SEARCH_SERIES
            | RENAME_SERIES | BACKUP => ToolCategory::MediaManagement,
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
                LIST_SERIES => {
                    let v = client.series().await.map_err(|e| err_content(&e))?;
                    Ok(domain_content::<_, Vec<mcparr_client::SeriesDto>, _>(
                        v,
                        |s| s.into_iter().map(mcparr_client::SeriesDto::from).collect(),
                    ))
                }
                SYSTEM_STATUS => {
                    let v = client.system_status().await.map_err(|e| err_content(&e))?;
                    Ok(domain_content(v, mcparr_client::SystemStatusDto::from))
                }
                ADD_SERIES => {
                    let title = require_string_arg(args.as_ref(), "title")?;
                    let id_str = require_string_arg(args.as_ref(), "tvdb_id").or_else(|_| {
                        args.as_ref()
                            .and_then(|a| a.get("tvdb_id"))
                            .and_then(serde_json::Value::as_i64)
                            .map(|i| i.to_string())
                            .ok_or_else(|| err_content(&"missing required argument: 'tvdb_id'"))
                    })?;
                    let tvdb_id = id_str
                        .parse::<i64>()
                        .map_err(|_| err_content(&"tvdb_id must be a number"))?;
                    let v = client
                        .add_series(&title, tvdb_id)
                        .await
                        .map_err(|e| err_content(&e))?;
                    Ok(domain_content(v, mcparr_client::SeriesDto::from))
                }
                REFRESH_SERIES | DELETE_SERIES | SEARCH_SERIES | RENAME_SERIES => {
                    handle_id_tool(client, name.as_str(), args.as_ref()).await
                }
                SEARCH => {
                    let term = require_string_arg(args.as_ref(), "term")?;
                    let v = client.search(&term).await.map_err(|e| err_content(&e))?;
                    Ok(json_content(&v))
                }
                GET_SERIES => {
                    let id = require_id(args.as_ref())?;
                    let v = client.get_series(id).await.map_err(|e| err_content(&e))?;
                    Ok(json_content(&v))
                }
                UPDATE_SERIES => {
                    let id = require_id(args.as_ref())?;
                    let body = args
                        .as_ref()
                        .and_then(|a| a.get("body").cloned())
                        .unwrap_or_else(|| serde_json::json!({}));
                    let v = client
                        .update_series(id, &body)
                        .await
                        .map_err(|e| err_content(&e))?;
                    Ok(json_content(&v))
                }
                BACKUP => {
                    let v = client.backup().await.map_err(|e| err_content(&e))?;
                    Ok(json_content(&v))
                }
                EPISODES => crate::json_result(client.episodes().await),
                EPISODE_FILES => crate::json_result(client.episode_files().await),
                HISTORY => crate::json_result(client.history().await),
                CALENDAR => crate::json_result(client.calendar().await),
                WANTED_MISSING => crate::json_result(client.wanted_missing().await),
                QUEUE => crate::json_result(client.queue().await),
                LOGS => crate::json_result(client.logs().await),
                QUALITY_PROFILES => crate::json_result(client.quality_profiles().await),
                TAGS => crate::json_result(client.tags().await),
                NOTIFICATIONS => crate::json_result(client.notifications().await),
                HEALTH => crate::json_result(client.health().await),
                DISK_SPACE => crate::json_result(client.disk_space().await),
                COMMANDS => crate::json_result(client.commands().await),
                METADATA => crate::json_result(client.metadata().await),
                IMPORT_LISTS => crate::json_result(client.import_lists().await),
                MANUAL_IMPORTS => crate::json_result(client.manual_imports().await),
                BLOCKLIST => crate::json_result(client.blocklist().await),
                ROOT_FOLDERS => crate::json_result(client.root_folders().await),
                BACKUPS => crate::json_result(client.backups().await),
                other => Err(err_content(&format!("unknown tool: {other}"))),
            }
        }
    }
}

/// Dispatch tools that take an `ID` argument and perform a media-management
/// action.
async fn handle_id_tool(
    client: &ServarrClient,
    name: &str,
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> ToolOutput {
    let id = require_id(args)?;
    match name {
        REFRESH_SERIES => {
            let v = client
                .refresh_series(id)
                .await
                .map_err(|e| err_content(&e))?;
            Ok(domain_content(v, mcparr_client::CommandStatusDto::from))
        }
        DELETE_SERIES => {
            client
                .delete_series(id)
                .await
                .map_err(|e| err_content(&e))?;
            Ok(json_content(&serde_json::json!({"deleted": id})))
        }
        SEARCH_SERIES => {
            let v = client
                .search_series(id)
                .await
                .map_err(|e| err_content(&e))?;
            Ok(json_content(&v))
        }
        RENAME_SERIES => {
            let v = client
                .rename_series(id)
                .await
                .map_err(|e| err_content(&e))?;
            Ok(json_content(&v))
        }
        _ => Err(err_content(&format!("unknown tool: {name}"))),
    }
}

/// Extract a numeric `ID` from the arguments map, returning an error content
/// vector if the `id` field is missing or not a valid number.
fn require_id(
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> Result<i64, Vec<rmcp::model::Content>> {
    let id_str = require_string_arg(args, "id")?;
    id_str
        .parse::<i64>()
        .map_err(|_| err_content(&"id must be a number"))
}
