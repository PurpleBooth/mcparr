//! `MCP` tools wrapping [`MylarClient`] for `Mylar3`.

use mcparr_client::{MylarClient, OAuthConfig, TokenManager};
use mcparr_server::{ToolCategory, ToolHandler, ToolOutput};
use rmcp::model::Tool;

use crate::{
    arg_tool, err_content, json_content, no_arg_mut_tool, no_arg_tool, require_string_arg,
};

// ---- Query tools (read-only) ----

/// Tool name for listing all monitored comics (`getIndex`).
const LIST_COMICS: &str = "list_comics";

/// Tool name for fetching a single comic's details (`getComic`).
const GET_COMIC: &str = "get_comic";

/// Tool name for listing issues of a comic (`getIssues`).
const LIST_ISSUES: &str = "list_issues";

/// Tool name for listing wanted comics (`getWanted`).
const LIST_WANTED: &str = "list_wanted";

/// Tool name for listing download history (`getHistory`).
const HISTORY: &str = "history";

/// Tool name for fetching recent log entries (`getLogs`).
const LOGS: &str = "logs";

/// Tool name for searching Comic Vine (`searchit`).
const SEARCH: &str = "search";

// ---- Mutating tools (MediaManagement / Settings) ----

/// Tool name for adding a comic by `ComicVine` ID (`addComic`).
const ADD_COMIC: &str = "add_comic";

/// Tool name for queueing a comic for download (`queueComic`).
const QUEUE_COMIC: &str = "queue_comic";

/// Tool name for forcing a search (`forceSearch`).
const SEARCH_WANTED: &str = "search_wanted";

/// Tool name for refreshing a comic (`refreshComic`).
const REFRESH_COMIC: &str = "refresh_comic";

/// `MCP` tool handler exposing all `Mylar3` endpoints.
///
/// Wraps a [`MylarClient`] and presents query tools (`list_comics`,
/// `get_comic`, `list_issues`, `list_wanted`, `history`, `logs`, `search`)
/// and media-management / settings tools (`add_comic`, `queue_comic`,
/// `search_wanted`, `refresh_comic`).
#[derive(Clone)]
pub struct MylarTools {
    /// The underlying typed `HTTP` client.
    client: MylarClient,
}

impl MylarTools {
    /// Create a new [`MylarTools`] pointing at the given `base_url`,
    /// authenticated with `api_key`.
    #[must_use]
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            client: MylarClient::new(base_url, api_key),
        }
    }

    /// Attach an `OAuth2` [`TokenManager`] for upstreams behind an auth proxy.
    #[must_use]
    pub fn with_oauth(mut self, config: OAuthConfig) -> Self {
        self.client = self.client.with_oauth(TokenManager::new(config));
        self
    }
}

impl ToolHandler for MylarTools {
    fn tools(&self) -> Vec<Tool> {
        vec![
            no_arg_tool(
                LIST_COMICS,
                "List all comics monitored by the Mylar3 instance.",
            ),
            arg_tool(
                GET_COMIC,
                "Fetch details for a single comic in Mylar3.",
                "id",
                "The ComicVine volume ID of the comic.",
            ),
            arg_tool(
                LIST_ISSUES,
                "List all issues for a comic in Mylar3.",
                "id",
                "The ComicVine volume ID of the comic.",
            ),
            no_arg_tool(
                LIST_WANTED,
                "List comics currently marked as wanted in Mylar3.",
            ),
            no_arg_tool(HISTORY, "List download history from the Mylar3 instance."),
            no_arg_tool(LOGS, "Fetch recent log entries from the Mylar3 instance."),
            arg_tool(
                SEARCH,
                "Search Comic Vine for a comic by name in Mylar3.",
                "name",
                "The comic name to search for (e.g. a title).",
            ),
            arg_tool(
                ADD_COMIC,
                "Add a comic to Mylar3 by ComicVine ID.",
                "id",
                "The ComicVine volume ID of the comic to add.",
            ),
            arg_tool(
                QUEUE_COMIC,
                "Queue a comic for download in Mylar3.",
                "id",
                "The ComicVine volume ID of the comic to queue.",
            ),
            no_arg_mut_tool(
                SEARCH_WANTED,
                "Force a search for all wanted comics in Mylar3.",
            ),
            arg_tool(
                REFRESH_COMIC,
                "Refresh (reload) a comic in Mylar3.",
                "id",
                "The ComicVine volume ID of the comic to refresh.",
            ),
        ]
    }

    fn category(&self, name: &str) -> ToolCategory {
        match name {
            ADD_COMIC | QUEUE_COMIC | SEARCH_WANTED | REFRESH_COMIC => {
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
        let args = arguments.cloned();
        async move {
            match name.as_str() {
                LIST_COMICS => crate::json_result(client.get_index().await),
                GET_COMIC => {
                    let id = require_string_arg(args.as_ref(), "id")?;
                    crate::json_result(client.get_comic(&id).await)
                }
                LIST_ISSUES => {
                    let id = require_string_arg(args.as_ref(), "id")?;
                    crate::json_result(client.get_issues(&id).await)
                }
                LIST_WANTED => crate::json_result(client.get_wanted().await),
                HISTORY => crate::json_result(client.get_history().await),
                LOGS => crate::json_result(client.get_logs().await),
                SEARCH => {
                    let name = require_string_arg(args.as_ref(), "name")?;
                    crate::json_result(client.searchit(&name).await)
                }
                ADD_COMIC => {
                    let id = require_string_arg(args.as_ref(), "id")?;
                    let text = client.add_comic(&id).await.map_err(|e| err_content(&e))?;
                    Ok(json_content(&serde_json::json!({"result": text})))
                }
                QUEUE_COMIC => {
                    let id = require_string_arg(args.as_ref(), "id")?;
                    let text = client.queue_comic(&id).await.map_err(|e| err_content(&e))?;
                    Ok(json_content(&serde_json::json!({"result": text})))
                }
                SEARCH_WANTED => {
                    let text = client.force_search().await.map_err(|e| err_content(&e))?;
                    Ok(json_content(&serde_json::json!({"result": text})))
                }
                REFRESH_COMIC => {
                    let id = require_string_arg(args.as_ref(), "id")?;
                    let text = client
                        .refresh_comic(&id)
                        .await
                        .map_err(|e| err_content(&e))?;
                    Ok(json_content(&serde_json::json!({"result": text})))
                }
                other => Err(err_content(&format!("unknown tool: {other}"))),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mcparr_server::ToolHandler;

    // ---- ToolHandler::tools ----

    #[test]
    fn tools_returns_exactly_eleven_definitions() {
        let handler = MylarTools::new("http://127.0.0.1:1", "key");
        let all = handler.tools();
        assert_eq!(
            all.len(),
            11,
            "tools() should return 11 tool definitions, got: {}",
            all.len(),
        );
    }

    #[test]
    fn tools_advertises_the_expected_names() {
        let handler = MylarTools::new("http://127.0.0.1:1", "key");
        let tools = handler.tools();
        let names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
        for expected in [
            LIST_COMICS,
            GET_COMIC,
            HISTORY,
            SEARCH,
            ADD_COMIC,
            REFRESH_COMIC,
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
        let handler = MylarTools::new("http://127.0.0.1:1", "key");
        for name in [ADD_COMIC, QUEUE_COMIC, SEARCH_WANTED, REFRESH_COMIC] {
            assert_eq!(
                handler.category(name),
                ToolCategory::MediaManagement,
                "'{name}' should be MediaManagement category",
            );
        }
    }

    #[test]
    fn category_defaults_to_query_for_read_only_tools() {
        let handler = MylarTools::new("http://127.0.0.1:1", "key");
        for name in [LIST_COMICS, GET_COMIC, HISTORY, LOGS, SEARCH] {
            assert_eq!(
                handler.category(name),
                ToolCategory::Query,
                "'{name}' should be Query category",
            );
        }
    }
}
