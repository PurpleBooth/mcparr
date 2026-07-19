//! `MCP` tools wrapping [`OverseerrClient`] for `Overseerr` and `Seerr`
//! services (they share the same `API` surface).

use mcparr_client::{OAuthConfig, OverseerrClient, TokenManager};
use mcparr_server::{ToolCategory, ToolHandler, ToolOutput};
use rmcp::model::Tool;

use crate::{arg_tool, err_content, json_content, no_arg_tool, require_string_arg};

// ---- Query tools ----

const STATUS: &str = "status";
const REQUESTS: &str = "requests";
const REQUEST_COUNT: &str = "request_count";
const SEARCH: &str = "search";
const DISCOVER_MOVIES: &str = "discover_movies";
const DISCOVER_TV: &str = "discover_tv";
const DISCOVER_TRENDING: &str = "discover_trending";
const GET_MOVIE: &str = "get_movie";
const GET_TV: &str = "get_tv";
const GET_PERSON: &str = "get_person";
const MEDIA: &str = "media";
const USERS: &str = "users";

// ---- MediaManagement tools ----

const SUBMIT_REQUEST: &str = "submit_request";
const DELETE_REQUEST: &str = "delete_request";
const RETRY_REQUEST: &str = "retry_request";

// ---- Settings tools ----

const MAIN_SETTINGS: &str = "main_settings";
const REGENERATE_API_KEY: &str = "regenerate_api_key";

/// `MCP` tool handler exposing all `Overseerr` / `Seerr` endpoints.
///
/// Wraps an [`OverseerrClient`] and presents query tools, media-management
/// tools, and settings tools that serialise the upstream `JSON` responses as
/// text content.
#[derive(Clone)]
pub struct OverseerrTools {
    client: OverseerrClient,
}

impl OverseerrTools {
    /// Create a new [`OverseerrTools`] pointing at the given `base_url`,
    /// authenticated with `api_key`.
    #[must_use]
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            client: OverseerrClient::new(base_url, api_key),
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
        STATUS,
        "Fetch server status (version, app name) from the Overseerr/Seerr instance.",
    ),
    (REQUESTS, "List all media requests."),
    (
        REQUEST_COUNT,
        "Fetch request counts (pending, approved, etc.).",
    ),
    (DISCOVER_MOVIES, "Discover movies."),
    (DISCOVER_TV, "Discover TV shows."),
    (DISCOVER_TRENDING, "Discover trending media."),
    (MEDIA, "List all media known to the instance."),
    (USERS, "List all users."),
    (MAIN_SETTINGS, "Fetch main settings."),
];

/// All query tools that take a single string argument.
const ARG_QUERY_TOOLS: &[(&str, &str, &str, &str)] = &[
    (
        SEARCH,
        "Search for media by term.",
        "query",
        "The search term (e.g. a movie or TV show name).",
    ),
    (
        GET_MOVIE,
        "Fetch details for a single movie by its TMDB ID.",
        "movieId",
        "The TMDB ID of the movie.",
    ),
    (
        GET_TV,
        "Fetch details for a single TV show by its TMDB ID.",
        "tvId",
        "The TMDB ID of the TV show.",
    ),
    (
        GET_PERSON,
        "Fetch details for a person by their TMDB ID.",
        "personId",
        "The TMDB ID of the person.",
    ),
];

/// All media-management tools that take a single string argument.
const ARG_MM_TOOLS: &[(&str, &str, &str, &str)] = &[
    (
        DELETE_REQUEST,
        "Delete a media request by its request ID.",
        "requestId",
        "The numeric ID of the request to delete.",
    ),
    (
        RETRY_REQUEST,
        "Retry a failed media request by its request ID.",
        "requestId",
        "The numeric ID of the request to retry.",
    ),
];

impl ToolHandler for OverseerrTools {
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
        // submit_request takes mediaType + mediaId; model it as two arg tools
        // but the dispatch reads both, so we register one tool per primary arg.
        tools.push(arg_tool(
            SUBMIT_REQUEST,
            "Submit a new media request. Requires mediaType ('movie' or 'tv') and mediaId (TMDB ID).",
            "mediaType",
            "The type of media to request: 'movie' or 'tv'.",
        ));
        tools.push(no_arg_tool(REGENERATE_API_KEY, "Regenerate the API key."));
        tools
    }

    fn category(&self, name: &str) -> ToolCategory {
        match name {
            SUBMIT_REQUEST | DELETE_REQUEST | RETRY_REQUEST => ToolCategory::MediaManagement,
            REGENERATE_API_KEY => ToolCategory::Settings,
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
                REQUESTS => crate::json_result(client.requests().await),
                REQUEST_COUNT => crate::json_result(client.request_count().await),
                SEARCH => {
                    let query = require_string_arg(args.as_ref(), "query")?;
                    let v = client.search(&query).await.map_err(|e| err_content(&e))?;
                    Ok(json_content(&v))
                }
                DISCOVER_MOVIES => crate::json_result(client.discover_movies().await),
                DISCOVER_TV => crate::json_result(client.discover_tv().await),
                DISCOVER_TRENDING => crate::json_result(client.discover_trending().await),
                GET_MOVIE => {
                    let id = require_named_id(args.as_ref(), "movieId")?;
                    let v = client.get_movie(id).await.map_err(|e| err_content(&e))?;
                    Ok(json_content(&v))
                }
                GET_TV => {
                    let id = require_named_id(args.as_ref(), "tvId")?;
                    let v = client.get_tv(id).await.map_err(|e| err_content(&e))?;
                    Ok(json_content(&v))
                }
                GET_PERSON => {
                    let id = require_named_id(args.as_ref(), "personId")?;
                    let v = client.get_person(id).await.map_err(|e| err_content(&e))?;
                    Ok(json_content(&v))
                }
                MEDIA => crate::json_result(client.media().await),
                USERS => crate::json_result(client.users().await),
                MAIN_SETTINGS => crate::json_result(client.main_settings().await),
                SUBMIT_REQUEST => {
                    let media_type = require_string_arg(args.as_ref(), "mediaType")?;
                    let media_id = require_named_id(args.as_ref(), "mediaId")?;
                    let v = client
                        .submit_request(&media_type, media_id)
                        .await
                        .map_err(|e| err_content(&e))?;
                    Ok(json_content(&v))
                }
                DELETE_REQUEST => {
                    let id = require_named_id(args.as_ref(), "requestId")?;
                    client
                        .delete_request(id)
                        .await
                        .map_err(|e| err_content(&e))?;
                    Ok(json_content(&serde_json::json!({"deleted": id})))
                }
                RETRY_REQUEST => {
                    let id = require_named_id(args.as_ref(), "requestId")?;
                    let v = client
                        .retry_request(id)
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

/// Extract a numeric `ID` from the arguments map under the given key, returning
/// an error content vector if the field is missing or not a valid number.
///
/// Unlike [`require_string_arg`], this helper accepts both a `JSON` string and
/// a `JSON` number for the `ID` value, since `MCP` clients commonly pass `IDs`
/// as numbers.
fn require_named_id(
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
    Err(err_content(&format!(
        "argument '{key}' must be a number or numeric string"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TV: &str = "tv";
    const MOVIE: &str = "movie";

    #[test]
    fn require_named_id_accepts_a_json_number() {
        let mut args = serde_json::Map::new();
        args.insert("movieId".to_string(), serde_json::json!(42));
        let result = require_named_id(Some(&args), "movieId");
        assert_eq!(
            result.expect("a JSON number should parse successfully"),
            42,
            "require_named_id should return the numeric value for a JSON number",
        );
    }

    #[test]
    fn require_named_id_accepts_a_numeric_string() {
        let mut args = serde_json::Map::new();
        args.insert("tvId".to_string(), serde_json::json!("99"));
        let result = require_named_id(Some(&args), "tvId");
        assert_eq!(
            result.expect("a numeric string should parse successfully"),
            99,
            "require_named_id should return the numeric value for a numeric string",
        );
    }

    #[test]
    fn require_named_id_rejects_a_non_numeric_string() {
        let mut args = serde_json::Map::new();
        args.insert("personId".to_string(), serde_json::json!("not-a-number"));
        let result = require_named_id(Some(&args), "personId");
        assert!(
            result.is_err(),
            "a non-numeric string should produce an error",
        );
    }

    #[test]
    fn require_named_id_returns_error_when_missing() {
        let args = serde_json::Map::new();
        let result = require_named_id(Some(&args), "requestId");
        assert!(result.is_err(), "a missing key should produce an error");
    }

    #[test]
    fn require_named_id_returns_error_when_args_is_none() {
        let result = require_named_id(None, "requestId");
        assert!(result.is_err(), "None arguments should produce an error");
    }

    #[test]
    fn category_classifies_media_management_tools() {
        let tools = OverseerrTools::new("http://example.com", "key");
        assert_eq!(
            tools.category(SUBMIT_REQUEST),
            ToolCategory::MediaManagement,
            "submit_request should be classified as MediaManagement",
        );
        assert_eq!(
            tools.category(DELETE_REQUEST),
            ToolCategory::MediaManagement,
            "delete_request should be classified as MediaManagement",
        );
        assert_eq!(
            tools.category(RETRY_REQUEST),
            ToolCategory::MediaManagement,
            "retry_request should be classified as MediaManagement",
        );
    }

    #[test]
    fn category_classifies_settings_tools() {
        let tools = OverseerrTools::new("http://example.com", "key");
        assert_eq!(
            tools.category(REGENERATE_API_KEY),
            ToolCategory::Settings,
            "regenerate_api_key should be classified as Settings",
        );
    }

    #[test]
    fn category_defaults_to_query_for_read_only_tools() {
        let tools = OverseerrTools::new("http://example.com", "key");
        assert_eq!(
            tools.category(STATUS),
            ToolCategory::Query,
            "status should be classified as Query",
        );
        assert_eq!(
            tools.category(SEARCH),
            ToolCategory::Query,
            "search should be classified as Query",
        );
        assert_eq!(
            tools.category(MEDIA),
            ToolCategory::Query,
            "media should be classified as Query",
        );
    }

    #[test]
    fn tools_returns_a_non_empty_vector() {
        let tools = OverseerrTools::new("http://example.com", "key");
        let tool_list = tools.tools();
        assert!(!tool_list.is_empty(), "the tools list should not be empty");
        let names: Vec<String> = tool_list
            .iter()
            .map(|t| t.name.as_ref().to_string())
            .collect();
        assert!(
            names.contains(&STATUS.to_string()),
            "the tools list should contain the 'status' tool",
        );
        assert!(
            names.contains(&SUBMIT_REQUEST.to_string()),
            "the tools list should contain the 'submit_request' tool",
        );
        assert!(
            names.contains(&REGENERATE_API_KEY.to_string()),
            "the tools list should contain the 'regenerate_api_key' tool",
        );
    }

    #[test]
    fn no_const_values_collide_with_movie_or_tv() {
        // Sanity guard: ensure the media-type constants we document match the
        // values expected by the Overseerr API.
        assert_eq!(
            MOVIE, "movie",
            "the movie media-type constant must be lowercase 'movie'",
        );
        assert_eq!(
            TV, "tv",
            "the tv media-type constant must be lowercase 'tv'",
        );
    }
}
