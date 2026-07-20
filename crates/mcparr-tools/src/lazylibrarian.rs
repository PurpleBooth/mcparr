//! `MCP` tools wrapping [`LazyLibrarianClient`] for `LazyLibrarian`.

use mcparr_client::{LazyLibrarianClient, OAuthConfig, TokenManager};
use mcparr_server::{ToolCategory, ToolHandler, ToolOutput};
use rmcp::model::Tool;

use crate::{
    arg_tool, err_content, json_content, no_arg_mut_tool, no_arg_tool, require_string_arg,
};

// ---- Query tools (read-only) ----

/// Tool name for listing all authors (`getIndex`).
const LIST_AUTHORS: &str = "list_authors";

/// Tool name for listing all books (`getAllBooks`).
const LIST_BOOKS: &str = "list_books";

/// Tool name for listing wanted books (`getWanted`).
const LIST_WANTED: &str = "list_wanted";

/// Tool name for listing magazines (`getMagazines`).
const LIST_MAGAZINES: &str = "list_magazines";

/// Tool name for fetching version information (`getVersion`).
const VERSION: &str = "version";

/// Tool name for fetching database statistics (`showStats`).
const STATS: &str = "stats";

/// Tool name for searching for an item (`searchItem`).
const SEARCH: &str = "search";

// ---- Mutating tools (MediaManagement / Settings) ----

/// Tool name for adding an author by name (`addAuthor`).
const ADD_AUTHOR: &str = "add_author";

/// Tool name for marking a book as wanted (`queueBook`).
const QUEUE_BOOK: &str = "queue_book";

/// Tool name for forcing a search for all wanted books (`forceBookSearch`).
const SEARCH_WANTED: &str = "search_wanted";

/// Tool name for refreshing an author (`refreshAuthor`).
const REFRESH_AUTHOR: &str = "refresh_author";

/// Tool name for restarting `LazyLibrarian` (`restart`).
const RESTART: &str = "restart";

/// `MCP` tool handler exposing all `LazyLibrarian` endpoints.
///
/// Wraps a [`LazyLibrarianClient`] and presents query tools (`list_authors`,
/// `list_books`, `list_wanted`, `list_magazines`, `version`, `stats`,
/// `search`) and media-management / settings tools (`add_author`,
/// `queue_book`, `search_wanted`, `refresh_author`, `restart`).
#[derive(Clone)]
pub struct LazyLibrarianTools {
    /// The underlying typed `HTTP` client.
    client: LazyLibrarianClient,
}

impl LazyLibrarianTools {
    /// Create a new [`LazyLibrarianTools`] pointing at the given `base_url`,
    /// authenticated with `api_key`.
    #[must_use]
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            client: LazyLibrarianClient::new(base_url, api_key),
        }
    }

    /// Attach an `OAuth2` [`TokenManager`] for upstreams behind an auth proxy.
    #[must_use]
    pub fn with_oauth(mut self, config: OAuthConfig) -> Self {
        self.client = self.client.with_oauth(TokenManager::new(config));
        self
    }
}

impl ToolHandler for LazyLibrarianTools {
    fn tools(&self) -> Vec<Tool> {
        vec![
            no_arg_tool(
                LIST_AUTHORS,
                "List all authors tracked by the LazyLibrarian instance.",
            ),
            no_arg_tool(LIST_BOOKS, "List all books in the LazyLibrarian database."),
            no_arg_tool(
                LIST_WANTED,
                "List books currently marked as wanted in LazyLibrarian.",
            ),
            no_arg_tool(
                LIST_MAGAZINES,
                "List magazines tracked by the LazyLibrarian instance.",
            ),
            no_arg_tool(
                VERSION,
                "Fetch version information from the LazyLibrarian instance.",
            ),
            no_arg_tool(
                STATS,
                "Fetch database statistics from the LazyLibrarian instance.",
            ),
            arg_tool(
                SEARCH,
                "Search for books or authors by term in LazyLibrarian.",
                "term",
                "The search term (e.g. a book title or author name).",
            ),
            arg_tool(
                ADD_AUTHOR,
                "Add an author to LazyLibrarian by name.",
                "name",
                "The name of the author to add.",
            ),
            arg_tool(
                QUEUE_BOOK,
                "Mark a book as wanted in LazyLibrarian.",
                "id",
                "The internal LazyLibrarian book identifier.",
            ),
            no_arg_mut_tool(
                SEARCH_WANTED,
                "Force a search for all wanted books in LazyLibrarian.",
            ),
            arg_tool(
                REFRESH_AUTHOR,
                "Refresh (reload) an author in LazyLibrarian.",
                "name",
                "The name of the author to refresh.",
            ),
            no_arg_mut_tool(RESTART, "Restart the LazyLibrarian service."),
        ]
    }

    fn category(&self, name: &str) -> ToolCategory {
        match name {
            ADD_AUTHOR | QUEUE_BOOK | SEARCH_WANTED | REFRESH_AUTHOR | RESTART => {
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
                LIST_AUTHORS => crate::json_result(client.get_index().await),
                LIST_BOOKS => crate::json_result(client.get_all_books().await),
                LIST_WANTED => crate::json_result(client.get_wanted().await),
                LIST_MAGAZINES => crate::json_result(client.get_magazines().await),
                VERSION => crate::json_result(client.get_version().await),
                STATS => crate::json_result(client.show_stats().await),
                SEARCH => {
                    let term = require_string_arg(args.as_ref(), "term")?;
                    crate::json_result(client.search_item(&term).await)
                }
                ADD_AUTHOR => {
                    let author_name = require_string_arg(args.as_ref(), "name")?;
                    let text = client
                        .add_author(&author_name)
                        .await
                        .map_err(|e| err_content(&e))?;
                    Ok(json_content(&serde_json::json!({"result": text})))
                }
                QUEUE_BOOK => {
                    let id = require_string_arg(args.as_ref(), "id")?;
                    let text = client.queue_book(&id).await.map_err(|e| err_content(&e))?;
                    Ok(json_content(&serde_json::json!({"result": text})))
                }
                SEARCH_WANTED => {
                    let text = client
                        .force_book_search()
                        .await
                        .map_err(|e| err_content(&e))?;
                    Ok(json_content(&serde_json::json!({"result": text})))
                }
                REFRESH_AUTHOR => {
                    let author_name = require_string_arg(args.as_ref(), "name")?;
                    let text = client
                        .refresh_author(&author_name)
                        .await
                        .map_err(|e| err_content(&e))?;
                    Ok(json_content(&serde_json::json!({"result": text})))
                }
                RESTART => {
                    let text = client.restart().await.map_err(|e| err_content(&e))?;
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
    fn tools_returns_exactly_twelve_definitions() {
        let handler = LazyLibrarianTools::new("http://127.0.0.1:1", "key");
        let all = handler.tools();
        assert_eq!(
            all.len(),
            12,
            "tools() should return 12 tool definitions, got: {}",
            all.len(),
        );
    }

    #[test]
    fn tools_advertises_the_expected_names() {
        let handler = LazyLibrarianTools::new("http://127.0.0.1:1", "key");
        let tools = handler.tools();
        let names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
        for expected in [
            LIST_AUTHORS,
            LIST_BOOKS,
            VERSION,
            SEARCH,
            ADD_AUTHOR,
            RESTART,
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
        let handler = LazyLibrarianTools::new("http://127.0.0.1:1", "key");
        for name in [
            ADD_AUTHOR,
            QUEUE_BOOK,
            SEARCH_WANTED,
            REFRESH_AUTHOR,
            RESTART,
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
        let handler = LazyLibrarianTools::new("http://127.0.0.1:1", "key");
        for name in [LIST_AUTHORS, LIST_BOOKS, VERSION, STATS, SEARCH] {
            assert_eq!(
                handler.category(name),
                ToolCategory::Query,
                "'{name}' should be Query category",
            );
        }
    }
}
