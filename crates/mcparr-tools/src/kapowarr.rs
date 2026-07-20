//! `MCP` tools wrapping [`KapowarrClient`] for `Kapowarr`.

use mcparr_client::{KapowarrClient, OAuthConfig, TokenManager};
use mcparr_server::{ToolCategory, ToolHandler, ToolOutput};
use rmcp::model::Tool;

use crate::{
    arg_tool, err_content, json_content, no_arg_mut_tool, no_arg_tool, require_string_arg,
};

// ---- Query tools (read-only) ----

/// Tool name for listing all comic volumes (`GET /api/volumes`).
const LIST_VOLUMES: &str = "list_volumes";

/// Tool name for searching the library (`GET /api/volumes?query=`).
const SEARCH_VOLUMES: &str = "search_volumes";

/// Tool name for fetching a single volume (`GET /api/volumes/{id}`).
const GET_VOLUME: &str = "get_volume";

/// Tool name for fetching volume statistics (`GET /api/volumes/stats`).
const VOLUME_STATS: &str = "volume_stats";

/// Tool name for fetching a single issue (`GET /api/issues/{id}`).
const GET_ISSUE: &str = "get_issue";

/// Tool name for searching Comic Vine (`GET /api/volumes/search?query=`).
const SEARCH_CV: &str = "search_cv";

/// Tool name for checking API-key validity (`POST /api/auth/check`).
const CHECK_AUTH: &str = "check_auth";

/// Tool name for listing stored credentials (`GET /api/credentials`).
const LIST_CREDENTIALS: &str = "list_credentials";

/// Tool name for listing tasks (`GET /api/system/tasks`).
const LIST_TASKS: &str = "list_tasks";

/// Tool name for fetching task history (`GET /api/system/tasks/history`).
const TASK_HISTORY: &str = "task_history";

/// Tool name for fetching task planning (`GET /api/system/tasks/planning`).
const TASK_PLANNING: &str = "task_planning";

/// Tool name for fetching system about info (`GET /api/system/about`).
const ABOUT: &str = "about";

/// Tool name for listing root folders (`GET /api/rootfolder`).
const ROOT_FOLDERS: &str = "root_folders";

/// Tool name for fetching the activity queue (`GET /api/activity/queue`).
const ACTIVITY_QUEUE: &str = "activity_queue";

/// Tool name for fetching activity history (`GET /api/activity/history`).
const ACTIVITY_HISTORY: &str = "activity_history";

/// Tool name for listing the blocklist (`GET /api/blocklist`).
const BLOCKLIST: &str = "blocklist";

// ---- MediaManagement tools (mutating) ----

/// Tool name for adding a volume by Comic Vine ID (`POST /api/volumes`).
const ADD_VOLUME: &str = "add_volume";

/// Tool name for deleting a volume (`DELETE /api/volumes/{id}`).
const DELETE_VOLUME: &str = "delete_volume";

/// Tool name for refreshing a volume (`POST /api/system/tasks`).
const REFRESH_VOLUME: &str = "refresh_volume";

/// Tool name for searching for a volume (`POST /api/system/tasks`).
const SEARCH_VOLUME: &str = "search_volume";

/// Tool name for regenerating the API key (`POST /api/settings/api_key`).
const REGENERATE_API_KEY: &str = "regenerate_api_key";

/// `MCP` tool handler exposing all `Kapowarr` endpoints.
///
/// Wraps a [`KapowarrClient`] and presents query tools (`list_volumes`,
/// `search_volumes`, `get_volume`, `get_issue`, `search_cv`, etc.) and
/// media-management tools (`add_volume`, `delete_volume`, `refresh_volume`,
/// `search_volume`, `regenerate_api_key`).
#[derive(Clone)]
pub struct KapowarrTools {
    /// The underlying typed `HTTP` client.
    client: KapowarrClient,
}

impl KapowarrTools {
    /// Create a new [`KapowarrTools`] pointing at the given `base_url`,
    /// authenticated with `api_key`.
    #[must_use]
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            client: KapowarrClient::new(base_url, api_key),
        }
    }

    /// Attach an `OAuth2` [`TokenManager`] for upstreams behind an auth proxy.
    #[must_use]
    pub fn with_oauth(mut self, config: OAuthConfig) -> Self {
        self.client = self.client.with_oauth(TokenManager::new(config));
        self
    }
}

impl ToolHandler for KapowarrTools {
    fn tools(&self) -> Vec<Tool> {
        vec![
            no_arg_tool(
                LIST_VOLUMES,
                "List all comic volumes in the Kapowarr library.",
            ),
            arg_tool(
                SEARCH_VOLUMES,
                "Search the Kapowarr volume library by query.",
                "query",
                "The search query (e.g. a comic title).",
            ),
            arg_tool(
                GET_VOLUME,
                "Fetch details for a single volume in Kapowarr.",
                "id",
                "The internal Kapowarr volume ID.",
            ),
            no_arg_tool(
                VOLUME_STATS,
                "Fetch volume statistics from the Kapowarr library.",
            ),
            arg_tool(
                GET_ISSUE,
                "Fetch details for a single issue in Kapowarr.",
                "id",
                "The internal Kapowarr issue ID.",
            ),
            arg_tool(
                SEARCH_CV,
                "Search Comic Vine for volumes by query in Kapowarr.",
                "query",
                "The search query (e.g. a comic title).",
            ),
            no_arg_mut_tool(CHECK_AUTH, "Verify the Kapowarr API key is valid."),
            no_arg_tool(
                LIST_CREDENTIALS,
                "List stored credentials (service accounts) in Kapowarr.",
            ),
            no_arg_tool(LIST_TASKS, "List scheduled and running tasks in Kapowarr."),
            no_arg_tool(TASK_HISTORY, "Fetch task history from Kapowarr."),
            no_arg_tool(
                TASK_PLANNING,
                "Fetch task scheduling/planning info from Kapowarr.",
            ),
            no_arg_tool(ABOUT, "Fetch system about info from Kapowarr."),
            no_arg_tool(ROOT_FOLDERS, "List configured root folders in Kapowarr."),
            no_arg_tool(
                ACTIVITY_QUEUE,
                "Fetch the activity/download queue from Kapowarr.",
            ),
            no_arg_tool(
                ACTIVITY_HISTORY,
                "Fetch activity/download history from Kapowarr.",
            ),
            no_arg_tool(BLOCKLIST, "List the blocklist in Kapowarr."),
            arg_tool(
                ADD_VOLUME,
                "Add a volume to Kapowarr by ComicVine ID and root folder.",
                "comicvine_id",
                "The ComicVine volume ID of the comic to add.",
            ),
            arg_tool(
                DELETE_VOLUME,
                "Delete a volume from Kapowarr by its ID.",
                "id",
                "The internal Kapowarr volume ID to delete.",
            ),
            arg_tool(
                REFRESH_VOLUME,
                "Trigger a refresh-and-scan task for a volume in Kapowarr.",
                "id",
                "The internal Kapowarr volume ID to refresh.",
            ),
            arg_tool(
                SEARCH_VOLUME,
                "Trigger an auto-search task for a volume in Kapowarr.",
                "id",
                "The internal Kapowarr volume ID to search for.",
            ),
            no_arg_mut_tool(REGENERATE_API_KEY, "Regenerate the Kapowarr API key."),
        ]
    }

    fn category(&self, name: &str) -> ToolCategory {
        match name {
            ADD_VOLUME | DELETE_VOLUME | REFRESH_VOLUME | SEARCH_VOLUME | REGENERATE_API_KEY
            | CHECK_AUTH => ToolCategory::MediaManagement,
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
                LIST_VOLUMES => crate::json_result(client.list_volumes().await),
                SEARCH_VOLUMES => {
                    let query = require_string_arg(args.as_ref(), "query")?;
                    crate::json_result(client.search_volumes(&query).await)
                }
                GET_VOLUME => {
                    let id = require_id(args.as_ref())?;
                    crate::json_result(client.get_volume(id).await)
                }
                VOLUME_STATS => crate::json_result(client.volume_stats().await),
                GET_ISSUE => {
                    let id = require_id(args.as_ref())?;
                    crate::json_result(client.get_issue(id).await)
                }
                SEARCH_CV => {
                    let query = require_string_arg(args.as_ref(), "query")?;
                    crate::json_result(client.search_cv(&query).await)
                }
                CHECK_AUTH => crate::json_result(client.check_auth().await),
                LIST_CREDENTIALS => crate::json_result(client.list_credentials().await),
                LIST_TASKS => crate::json_result(client.list_tasks().await),
                TASK_HISTORY => crate::json_result(client.task_history().await),
                TASK_PLANNING => crate::json_result(client.task_planning().await),
                ABOUT => crate::json_result(client.about().await),
                ROOT_FOLDERS => crate::json_result(client.root_folders().await),
                ACTIVITY_QUEUE => crate::json_result(client.activity_queue().await),
                ACTIVITY_HISTORY => crate::json_result(client.activity_history().await),
                BLOCKLIST => crate::json_result(client.blocklist().await),
                ADD_VOLUME => {
                    let comicvine_id = require_id_named(args.as_ref(), "comicvine_id")?;
                    let root_folder_id = require_id_named(args.as_ref(), "root_folder_id")?;
                    let v = client
                        .add_volume(comicvine_id, root_folder_id)
                        .await
                        .map_err(|e| err_content(&e))?;
                    Ok(json_content(&v))
                }
                DELETE_VOLUME => {
                    let id = require_id(args.as_ref())?;
                    let v = client
                        .delete_volume(id, false)
                        .await
                        .map_err(|e| err_content(&e))?;
                    Ok(json_content(&v))
                }
                REFRESH_VOLUME => {
                    let id = require_id(args.as_ref())?;
                    let v = client
                        .refresh_volume(id)
                        .await
                        .map_err(|e| err_content(&e))?;
                    Ok(json_content(&v))
                }
                SEARCH_VOLUME => {
                    let id = require_id(args.as_ref())?;
                    let v = client
                        .search_volume(id)
                        .await
                        .map_err(|e| err_content(&e))?;
                    Ok(json_content(&v))
                }
                REGENERATE_API_KEY => crate::json_result(client.regenerate_api_key().await),
                other => Err(err_content(&format!("unknown tool: {other}"))),
            }
        }
    }
}

/// Extract a numeric `ID` from the arguments map under the key `"id"`,
/// returning an error content vector if the field is missing or not a valid
/// number.
fn require_id(
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> Result<i64, Vec<rmcp::model::ContentBlock>> {
    require_id_named(args, "id")
}

/// Extract a numeric `ID` from the arguments map under the given key name.
///
/// Accepts both a `JSON` number and a numeric string, matching how `MCP`
/// clients may encode integer arguments.
fn require_id_named(
    args: Option<&serde_json::Map<String, serde_json::Value>>,
    key: &str,
) -> Result<i64, Vec<rmcp::model::ContentBlock>> {
    let args = args.ok_or_else(|| err_content(&format!("missing required argument: '{key}'")))?;
    let value = args
        .get(key)
        .ok_or_else(|| err_content(&format!("missing required argument: '{key}'")))?;
    if let Some(n) = value.as_i64() {
        return Ok(n);
    }
    if let Some(s) = value.as_str() {
        return s
            .parse::<i64>()
            .map_err(|_| err_content(&format!("argument '{key}' must be a number")));
    }
    Err(err_content(&format!("argument '{key}' must be a number")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mcparr_server::ToolHandler;
    use serde_json::{Map, json};

    /// Build a `JSON` arguments map with a single entry.
    #[must_use]
    fn single_arg(key: &str, value: serde_json::Value) -> Map<String, serde_json::Value> {
        let mut map = Map::new();
        map.insert(key.to_string(), value);
        map
    }

    // ---- ToolHandler::tools ----

    #[test]
    fn tools_returns_exactly_twenty_one_definitions() {
        let handler = KapowarrTools::new("http://127.0.0.1:1", "key");
        let all = handler.tools();
        assert_eq!(
            all.len(),
            21,
            "tools() should return 21 tool definitions, got: {}",
            all.len(),
        );
    }

    #[test]
    fn tools_advertises_the_expected_names() {
        let handler = KapowarrTools::new("http://127.0.0.1:1", "key");
        let tools = handler.tools();
        let names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
        for expected in [
            LIST_VOLUMES,
            GET_VOLUME,
            SEARCH_CV,
            ADD_VOLUME,
            DELETE_VOLUME,
            REGENERATE_API_KEY,
            BLOCKLIST,
        ] {
            assert!(
                names.contains(&expected),
                "tools() should include '{expected}', got: {names:?}",
            );
        }
    }

    // ---- ToolHandler::category ----

    #[test]
    fn category_classifies_every_management_tool_as_media_management() {
        let handler = KapowarrTools::new("http://127.0.0.1:1", "key");
        for name in [
            ADD_VOLUME,
            DELETE_VOLUME,
            REFRESH_VOLUME,
            SEARCH_VOLUME,
            REGENERATE_API_KEY,
            CHECK_AUTH,
        ] {
            assert_eq!(
                handler.category(name),
                ToolCategory::MediaManagement,
                "'{name}' should be MediaManagement category",
            );
        }
    }

    #[test]
    fn category_defaults_to_query_for_read_only_tools() {
        let handler = KapowarrTools::new("http://127.0.0.1:1", "key");
        for name in [LIST_VOLUMES, GET_VOLUME, ABOUT, BLOCKLIST] {
            assert_eq!(
                handler.category(name),
                ToolCategory::Query,
                "'{name}' should be Query category",
            );
        }
    }

    // ---- require_id ----

    #[test]
    fn require_id_returns_the_actual_value_from_a_json_number() {
        let args = single_arg("id", json!(42));
        let id = require_id(Some(&args)).expect("a JSON number should parse");
        assert_eq!(
            id, 42,
            "require_id should return the actual ID (42), not a constant, got: {id}",
        );
    }

    #[test]
    fn require_id_returns_the_actual_value_from_a_numeric_string() {
        let args = single_arg("id", json!("99"));
        let id = require_id(Some(&args)).expect("a numeric string should parse");
        assert_eq!(
            id, 99,
            "require_id should return the actual ID (99), not a constant, got: {id}",
        );
    }

    #[test]
    fn require_id_returns_error_when_args_is_none() {
        let result = require_id(None);
        assert!(result.is_err(), "None arguments should produce an error");
    }

    // ---- require_id_named ----

    #[test]
    fn require_id_named_returns_the_actual_value_from_a_json_number() {
        let args = single_arg("comicvine_id", json!(42));
        let id = require_id_named(Some(&args), "comicvine_id").expect("a JSON number should parse");
        assert_eq!(
            id, 42,
            "require_id_named should return the actual ID (42), not a constant, got: {id}",
        );
    }

    #[test]
    fn require_id_named_returns_the_actual_value_from_a_numeric_string() {
        let args = single_arg("root_folder_id", json!("7"));
        let id =
            require_id_named(Some(&args), "root_folder_id").expect("a numeric string should parse");
        assert_eq!(
            id, 7,
            "require_id_named should return the actual ID (7), not a constant, got: {id}",
        );
    }

    #[test]
    fn require_id_named_returns_error_when_key_is_missing() {
        let args = Map::new();
        let result = require_id_named(Some(&args), "comicvine_id");
        assert!(result.is_err(), "a missing key should produce an error");
    }

    #[test]
    fn require_id_named_returns_error_for_a_non_numeric_value() {
        let args = single_arg("id", json!("not-a-number"));
        let result = require_id_named(Some(&args), "id");
        assert!(
            result.is_err(),
            "a non-numeric value should produce an error",
        );
    }
}
