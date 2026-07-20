//! `MCP` tools wrapping [`BazarrClient`] for `Bazarr`.

use mcparr_client::{BazarrClient, OAuthConfig, TokenManager};
use mcparr_server::{ToolCategory, ToolHandler, ToolOutput};
use rmcp::model::Tool;

use crate::{
    arg_tool, err_content, json_content, no_arg_mut_tool, no_arg_tool, require_string_arg,
};

// ---- Query tools (read-only) ----

/// Tool name for listing episodes by series (`GET /api/episodes?seriesid[]=`).
const LIST_EPISODES: &str = "list_episodes";

/// Tool name for listing movies (`GET /api/movies`).
const LIST_MOVIES: &str = "list_movies";

/// Tool name for listing series (`GET /api/series`).
const LIST_SERIES: &str = "list_series";

/// Tool name for listing wanted episode subtitles (`GET /api/episodes/wanted`).
const WANTED_EPISODES: &str = "wanted_episodes";

/// Tool name for listing wanted movie subtitles (`GET /api/movies/wanted`).
const WANTED_MOVIES: &str = "wanted_movies";

/// Tool name for listing episode subtitle history (`GET /api/episodes/history`).
const EPISODE_HISTORY: &str = "episode_history";

/// Tool name for listing movie subtitle history (`GET /api/movies/history`).
const MOVIE_HISTORY: &str = "movie_history";

/// Tool name for fetching system status (`GET /api/system/status`).
const SYSTEM_STATUS: &str = "system_status";

/// Tool name for fetching configured languages (`GET /api/system/languages`).
const LANGUAGES: &str = "languages";

/// Tool name for fetching language profiles
/// (`GET /api/system/languages/profiles`).
const LANGUAGE_PROFILES: &str = "language_profiles";

/// Tool name for fetching provider status (`GET /api/providers`).
const PROVIDERS: &str = "providers";

/// Tool name for fetching history statistics (`GET /api/history/stats`).
const HISTORY_STATS: &str = "history_stats";

/// Tool name for fetching health issues (`GET /api/system/health`).
const SYSTEM_HEALTH: &str = "system_health";

/// Tool name for fetching the jobs queue (`GET /api/system/jobs`).
const SYSTEM_JOBS: &str = "system_jobs";

/// Tool name for fetching badges / counts (`GET /api/badges`).
const BADGES: &str = "badges";

/// Tool name for searching for series or movies (`GET /api/system/searches`).
const SEARCH: &str = "search";

/// Tool name for fetching releases (`GET /api/system/releases`).
const SYSTEM_RELEASES: &str = "system_releases";

// ---- MediaManagement tools (mutating) ----

/// Tool name for downloading an episode subtitle
/// (`PATCH /api/episodes/subtitles`).
const DOWNLOAD_EPISODE_SUBTITLE: &str = "download_episode_subtitle";

/// Tool name for downloading a movie subtitle
/// (`PATCH /api/movies/subtitles`).
const DOWNLOAD_MOVIE_SUBTITLE: &str = "download_movie_subtitle";

/// Tool name for deleting an episode subtitle
/// (`DELETE /api/episodes/subtitles`).
const DELETE_EPISODE_SUBTITLE: &str = "delete_episode_subtitle";

/// Tool name for deleting a movie subtitle
/// (`DELETE /api/movies/subtitles`).
const DELETE_MOVIE_SUBTITLE: &str = "delete_movie_subtitle";

/// Tool name for running a series action (`PATCH /api/series`).
const SERIES_ACTION: &str = "series_action";

/// Tool name for running a movie action (`PATCH /api/movies`).
const MOVIE_ACTION: &str = "movie_action";

/// Tool name for resetting throttled providers (`POST /api/providers`).
const RESET_PROVIDERS: &str = "reset_providers";

/// `MCP` tool handler exposing all `Bazarr` endpoints.
///
/// Wraps a [`BazarrClient`] and presents query tools (`list_episodes`,
/// `list_movies`, `list_series`, `system_status`, `languages`,
/// `language_profiles`, `providers`, `history_stats`, `badges`, `search`, etc.)
/// and media-management tools (`download_episode_subtitle`,
/// `download_movie_subtitle`, `delete_episode_subtitle`,
/// `delete_movie_subtitle`, `series_action`, `movie_action`,
/// `reset_providers`).
#[derive(Clone)]
pub struct BazarrTools {
    /// The underlying typed `HTTP` client.
    client: BazarrClient,
}

impl BazarrTools {
    /// Create a new [`BazarrTools`] pointing at the given `base_url`,
    /// authenticated with `api_key`.
    #[must_use]
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            client: BazarrClient::new(base_url, api_key),
        }
    }

    /// Attach an `OAuth2` [`TokenManager`] for upstreams behind an auth proxy.
    #[must_use]
    pub fn with_oauth(mut self, config: OAuthConfig) -> Self {
        self.client = self.client.with_oauth(TokenManager::new(config));
        self
    }

    /// Definitions for all read-only query tools.
    fn query_tools() -> Vec<Tool> {
        vec![
            arg_tool(
                LIST_EPISODES,
                "List episodes with subtitles for a given series in Bazarr.",
                "seriesid",
                "The Sonarr series ID to list episodes for.",
            ),
            no_arg_tool(LIST_MOVIES, "List all movies with subtitles in Bazarr."),
            no_arg_tool(LIST_SERIES, "List all series in Bazarr."),
            no_arg_tool(
                WANTED_EPISODES,
                "List episodes with missing wanted subtitles in Bazarr.",
            ),
            no_arg_tool(
                WANTED_MOVIES,
                "List movies with missing wanted subtitles in Bazarr.",
            ),
            no_arg_tool(
                EPISODE_HISTORY,
                "List episode subtitle download history in Bazarr.",
            ),
            no_arg_tool(
                MOVIE_HISTORY,
                "List movie subtitle download history in Bazarr.",
            ),
            no_arg_tool(
                SYSTEM_STATUS,
                "Fetch Bazarr system status (versions, environment).",
            ),
            no_arg_tool(LANGUAGES, "List configured subtitle languages in Bazarr."),
            no_arg_tool(LANGUAGE_PROFILES, "List language profiles in Bazarr."),
            no_arg_tool(PROVIDERS, "List subtitle provider status in Bazarr."),
            no_arg_tool(
                HISTORY_STATS,
                "Fetch subtitle download history statistics from Bazarr.",
            ),
            no_arg_tool(SYSTEM_HEALTH, "List health issues in Bazarr."),
            no_arg_tool(SYSTEM_JOBS, "List scheduled and running jobs in Bazarr."),
            no_arg_tool(
                BADGES,
                "Fetch badge counts (wanted episodes/movies, provider issues, health) from Bazarr.",
            ),
            arg_tool(
                SEARCH,
                "Search for series or movies by name in Bazarr.",
                "query",
                "The search query (a series or movie title).",
            ),
            no_arg_tool(
                SYSTEM_RELEASES,
                "Fetch the latest Bazarr releases from GitHub.",
            ),
        ]
    }

    /// Definitions for all mutating media-management tools.
    fn management_tools() -> Vec<Tool> {
        vec![
            arg_tool(
                DOWNLOAD_EPISODE_SUBTITLE,
                "Search and download a subtitle for a specific episode in Bazarr.",
                "seriesid",
                "Comma-separated: seriesid,episodeid,language[,forced][,hi]. e.g. \"42,100,en,true,false\"",
            ),
            arg_tool(
                DOWNLOAD_MOVIE_SUBTITLE,
                "Search and download a subtitle for a specific movie in Bazarr.",
                "radarrid",
                "Comma-separated: radarrid,language[,forced][,hi]. e.g. \"10,en,false,false\"",
            ),
            arg_tool(
                DELETE_EPISODE_SUBTITLE,
                "Delete a subtitle file for a specific episode in Bazarr.",
                "seriesid",
                "Comma-separated: seriesid,episodeid,language,forced,hi,path",
            ),
            arg_tool(
                DELETE_MOVIE_SUBTITLE,
                "Delete a subtitle file for a specific movie in Bazarr.",
                "radarrid",
                "Comma-separated: radarrid,language,forced,hi,path",
            ),
            arg_tool(
                SERIES_ACTION,
                "Run an action on a series in Bazarr (scan-disk, search-missing, search-wanted, sync).",
                "seriesid",
                "Comma-separated: seriesid,action. e.g. \"42,search-missing\"",
            ),
            arg_tool(
                MOVIE_ACTION,
                "Run an action on a movie in Bazarr (scan-disk, search-missing, search-wanted, sync).",
                "radarrid",
                "Comma-separated: radarrid,action. e.g. \"10,scan-disk\"",
            ),
            no_arg_mut_tool(
                RESET_PROVIDERS,
                "Reset all throttled subtitle providers in Bazarr.",
            ),
        ]
    }
}

impl ToolHandler for BazarrTools {
    fn tools(&self) -> Vec<Tool> {
        let mut tools = Self::query_tools();
        tools.append(&mut Self::management_tools());
        tools
    }

    fn category(&self, name: &str) -> ToolCategory {
        match name {
            DOWNLOAD_EPISODE_SUBTITLE
            | DOWNLOAD_MOVIE_SUBTITLE
            | DELETE_EPISODE_SUBTITLE
            | DELETE_MOVIE_SUBTITLE
            | SERIES_ACTION
            | MOVIE_ACTION
            | RESET_PROVIDERS => ToolCategory::MediaManagement,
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
                LIST_EPISODES => {
                    let series_id = require_id(args.as_ref())?;
                    let v = client
                        .list_episodes(&[series_id])
                        .await
                        .map_err(|e| err_content(&e))?;
                    Ok(json_content(&v))
                }
                LIST_MOVIES => crate::json_result(client.list_movies(&[], None, None).await),
                LIST_SERIES => crate::json_result(client.list_series(&[], None, None).await),
                WANTED_EPISODES => crate::json_result(client.wanted_episodes(None, None).await),
                WANTED_MOVIES => crate::json_result(client.wanted_movies(None, None).await),
                EPISODE_HISTORY => {
                    crate::json_result(client.episode_history(None, None, None).await)
                }
                MOVIE_HISTORY => crate::json_result(client.movie_history(None, None, None).await),
                SYSTEM_STATUS => crate::json_result(client.system_status().await),
                LANGUAGES => crate::json_result(client.languages().await),
                LANGUAGE_PROFILES => crate::json_result(client.language_profiles().await),
                PROVIDERS => crate::json_result(client.providers().await),
                HISTORY_STATS => crate::json_result(client.history_stats(None).await),
                SYSTEM_HEALTH => crate::json_result(client.system_health().await),
                SYSTEM_JOBS => crate::json_result(client.system_jobs(None, None).await),
                BADGES => crate::json_result(client.badges().await),
                SEARCH => {
                    let query = require_string_arg(args.as_ref(), "query")?;
                    crate::json_result(client.search(&query).await)
                }
                SYSTEM_RELEASES => crate::json_result(client.system_releases().await),
                // ---- Mutating tools with argument parsing ----
                DOWNLOAD_EPISODE_SUBTITLE => download_episode_subtitle(client, args.as_ref()).await,
                DOWNLOAD_MOVIE_SUBTITLE => download_movie_subtitle(client, args.as_ref()).await,
                DELETE_EPISODE_SUBTITLE => delete_episode_subtitle(client, args.as_ref()).await,
                DELETE_MOVIE_SUBTITLE => delete_movie_subtitle(client, args.as_ref()).await,
                SERIES_ACTION => series_action(client, args.as_ref()).await,
                MOVIE_ACTION => movie_action(client, args.as_ref()).await,
                RESET_PROVIDERS => crate::json_result(client.reset_providers().await),
                other => Err(err_content(&format!("unknown tool: {other}"))),
            }
        }
    }
}

// ---- Helpers for mutating tools (parse + execute) ----

async fn download_episode_subtitle(
    client: &BazarrClient,
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> ToolOutput {
    let raw = require_string_arg(args, "seriesid")?;
    let parts: Vec<&str> = raw.split(',').collect();
    if parts.len() < 3 {
        return Err(err_content(
            "expected: seriesid,episodeid,language[,forced][,hi]",
        ));
    }
    let series_id: i64 = parts[0]
        .parse()
        .map_err(|_| err_content("seriesid must be a number"))?;
    let episode_id: i64 = parts[1]
        .parse()
        .map_err(|_| err_content("episodeid must be a number"))?;
    let language = parts[2];
    let forced = parts.get(3).is_some_and(|v| parse_bool(v));
    let hi = parts.get(4).is_some_and(|v| parse_bool(v));
    client
        .download_episode_subtitle(series_id, episode_id, language, forced, hi)
        .await
        .map_err(|e| err_content(&e))?;
    Ok(json_content(
        &serde_json::json!({"result": "download queued"}),
    ))
}

async fn download_movie_subtitle(
    client: &BazarrClient,
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> ToolOutput {
    let raw = require_string_arg(args, "radarrid")?;
    let parts: Vec<&str> = raw.split(',').collect();
    if parts.len() < 2 {
        return Err(err_content("expected: radarrid,language[,forced][,hi]"));
    }
    let radarr_id: i64 = parts[0]
        .parse()
        .map_err(|_| err_content("radarrid must be a number"))?;
    let language = parts[1];
    let forced = parts.get(2).is_some_and(|v| parse_bool(v));
    let hi = parts.get(3).is_some_and(|v| parse_bool(v));
    client
        .download_movie_subtitle(radarr_id, language, forced, hi)
        .await
        .map_err(|e| err_content(&e))?;
    Ok(json_content(
        &serde_json::json!({"result": "download queued"}),
    ))
}

async fn delete_episode_subtitle(
    client: &BazarrClient,
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> ToolOutput {
    let raw = require_string_arg(args, "seriesid")?;
    let parts: Vec<&str> = raw.split(',').collect();
    if parts.len() < 6 {
        return Err(err_content(
            "expected: seriesid,episodeid,language,forced,hi,path",
        ));
    }
    let series_id: i64 = parts[0]
        .parse()
        .map_err(|_| err_content("seriesid must be a number"))?;
    let episode_id: i64 = parts[1]
        .parse()
        .map_err(|_| err_content("episodeid must be a number"))?;
    let language = parts[2];
    let forced = parse_bool(parts[3]);
    let hi = parse_bool(parts[4]);
    let path = parts[5];
    client
        .delete_episode_subtitle(series_id, episode_id, language, forced, hi, path)
        .await
        .map_err(|e| err_content(&e))?;
    Ok(json_content(&serde_json::json!({"result": "deleted"})))
}

async fn delete_movie_subtitle(
    client: &BazarrClient,
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> ToolOutput {
    let raw = require_string_arg(args, "radarrid")?;
    let parts: Vec<&str> = raw.split(',').collect();
    if parts.len() < 5 {
        return Err(err_content("expected: radarrid,language,forced,hi,path"));
    }
    let radarr_id: i64 = parts[0]
        .parse()
        .map_err(|_| err_content("radarrid must be a number"))?;
    let language = parts[1];
    let forced = parse_bool(parts[2]);
    let hi = parse_bool(parts[3]);
    let path = parts[4];
    client
        .delete_movie_subtitle(radarr_id, language, forced, hi, path)
        .await
        .map_err(|e| err_content(&e))?;
    Ok(json_content(&serde_json::json!({"result": "deleted"})))
}

/// Parse `<arg_name>,action` from the arguments map.
fn parse_action(
    args: Option<&serde_json::Map<String, serde_json::Value>>,
    arg_name: &str,
) -> Result<(i64, String), Vec<rmcp::model::ContentBlock>> {
    let raw = require_string_arg(args, arg_name)?;
    let parts: Vec<&str> = raw.split(',').collect();
    if parts.len() < 2 {
        return Err(err_content(&format!("expected: {arg_name},action")));
    }
    let id: i64 = parts[0]
        .parse()
        .map_err(|_| err_content(&format!("{arg_name} must be a number")))?;
    Ok((id, parts[1].to_string()))
}

async fn series_action(
    client: &BazarrClient,
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> ToolOutput {
    let (series_id, action) = parse_action(args, "seriesid")?;
    client
        .series_action(series_id, &action)
        .await
        .map_err(|e| err_content(&e))?;
    Ok(json_content(
        &serde_json::json!({"result": "action triggered"}),
    ))
}

async fn movie_action(
    client: &BazarrClient,
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> ToolOutput {
    let (radarr_id, action) = parse_action(args, "radarrid")?;
    client
        .movie_action(radarr_id, &action)
        .await
        .map_err(|e| err_content(&e))?;
    Ok(json_content(
        &serde_json::json!({"result": "action triggered"}),
    ))
}

/// Extract a numeric `ID` from the arguments map under the key `"seriesid"`,
/// returning an error content vector if the field is missing or not a valid
/// number.
fn require_id(
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> Result<i64, Vec<rmcp::model::ContentBlock>> {
    let args = args.ok_or_else(|| err_content("missing required argument: 'seriesid'"))?;
    let value = args
        .get("seriesid")
        .ok_or_else(|| err_content("missing required argument: 'seriesid'"))?;
    if let Some(n) = value.as_i64() {
        return Ok(n);
    }
    if let Some(s) = value.as_str() {
        return s
            .parse::<i64>()
            .map_err(|_| err_content("argument 'seriesid' must be a number"));
    }
    Err(err_content("argument 'seriesid' must be a number"))
}

/// Parse a string as a boolean, treating `"true"` (case-insensitive) as
/// `true` and everything else as `false`.
fn parse_bool(value: &str) -> bool {
    value.eq_ignore_ascii_case("true")
}

#[cfg(test)]
mod tests {
    use super::*;
    use mcparr_server::ToolHandler;
    use rmcp::model::ContentBlock;
    use serde_json::{Map, json};

    /// Build a `JSON` arguments map with a single string-valued entry.
    #[must_use]
    fn str_args(key: &str, value: &str) -> Map<String, serde_json::Value> {
        let mut map = Map::new();
        map.insert(key.to_string(), json!(value));
        map
    }

    /// Return the text of the first content block in an error vector.
    fn err_text(blocks: &[ContentBlock]) -> &str {
        blocks
            .first()
            .expect("an error should carry at least one content block")
            .as_text()
            .expect("error content should be a text block")
            .text
            .as_str()
    }

    /// A [`BazarrClient`] pointed at a closed port, used to exercise argument
    /// parsing without a mock server. `HTTP` calls fail immediately with a
    /// connection-refused error.
    #[must_use]
    fn dead_client() -> BazarrClient {
        BazarrClient::new("http://127.0.0.1:1", "test-key")
    }

    // ---- BazarrTools::query_tools ----

    #[test]
    fn query_tools_returns_exactly_seventeen_definitions() {
        let tools = BazarrTools::query_tools();
        assert_eq!(
            tools.len(),
            17,
            "query_tools should return 17 tool definitions, got: {}",
            tools.len(),
        );
    }

    #[test]
    fn query_tools_advertises_the_expected_names() {
        let tools = BazarrTools::query_tools();
        let names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
        for expected in [
            LIST_EPISODES,
            LIST_MOVIES,
            LIST_SERIES,
            SYSTEM_STATUS,
            SEARCH,
        ] {
            assert!(
                names.contains(&expected),
                "query_tools should include '{expected}', got: {names:?}",
            );
        }
    }

    // ---- BazarrTools::management_tools ----

    #[test]
    fn management_tools_returns_exactly_seven_definitions() {
        let tools = BazarrTools::management_tools();
        assert_eq!(
            tools.len(),
            7,
            "management_tools should return 7 tool definitions, got: {}",
            tools.len(),
        );
    }

    #[test]
    fn management_tools_advertises_the_expected_names() {
        let tools = BazarrTools::management_tools();
        let names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
        for expected in [
            DOWNLOAD_EPISODE_SUBTITLE,
            DELETE_MOVIE_SUBTITLE,
            SERIES_ACTION,
            RESET_PROVIDERS,
        ] {
            assert!(
                names.contains(&expected),
                "management_tools should include '{expected}', got: {names:?}",
            );
        }
    }

    // ---- ToolHandler::tools ----

    #[test]
    fn tools_returns_the_combined_query_and_management_set() {
        let handler = BazarrTools::new("http://127.0.0.1:1", "key");
        let all = handler.tools();
        assert_eq!(
            all.len(),
            24,
            "tools() should return 24 total tools (17 query + 7 management), got: {}",
            all.len(),
        );
        let names: Vec<&str> = all.iter().map(|t| t.name.as_ref()).collect();
        assert!(
            names.contains(&LIST_SERIES),
            "tools() should include 'list_series', got: {names:?}",
        );
        assert!(
            names.contains(&MOVIE_ACTION),
            "tools() should include 'movie_action', got: {names:?}",
        );
    }

    // ---- ToolHandler::category ----

    #[test]
    fn category_classifies_every_management_tool_as_media_management() {
        let handler = BazarrTools::new("http://127.0.0.1:1", "key");
        for name in [
            DOWNLOAD_EPISODE_SUBTITLE,
            DOWNLOAD_MOVIE_SUBTITLE,
            DELETE_EPISODE_SUBTITLE,
            DELETE_MOVIE_SUBTITLE,
            SERIES_ACTION,
            MOVIE_ACTION,
            RESET_PROVIDERS,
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
        let handler = BazarrTools::new("http://127.0.0.1:1", "key");
        for name in [LIST_MOVIES, SYSTEM_STATUS, SEARCH, SYSTEM_RELEASES] {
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
        let mut args = Map::new();
        args.insert("seriesid".to_string(), json!(42));
        let id = require_id(Some(&args)).expect("a JSON number should parse");
        assert_eq!(
            id, 42,
            "require_id should return the actual ID (42), not a constant, got: {id}",
        );
    }

    #[test]
    fn require_id_returns_the_actual_value_from_a_numeric_string() {
        let args = str_args("seriesid", "99");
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

    #[test]
    fn require_id_returns_error_when_seriesid_key_is_missing() {
        let args = Map::new();
        let result = require_id(Some(&args));
        assert!(
            result.is_err(),
            "a missing 'seriesid' key should produce an error",
        );
    }

    #[test]
    fn require_id_returns_error_for_a_non_numeric_string() {
        let args = str_args("seriesid", "not-a-number");
        let result = require_id(Some(&args));
        assert!(
            result.is_err(),
            "a non-numeric seriesid should produce an error",
        );
    }

    // ---- parse_bool ----

    #[test]
    fn parse_bool_recognises_lowercase_true() {
        assert!(
            parse_bool("true"),
            "parse_bool(\"true\") should return true"
        );
    }

    #[test]
    fn parse_bool_recognises_uppercase_true_case_insensitively() {
        assert!(
            parse_bool("TRUE"),
            "parse_bool(\"TRUE\") should return true (case-insensitive)",
        );
    }

    #[test]
    fn parse_bool_returns_false_for_non_true_strings() {
        assert!(
            !parse_bool("false"),
            "parse_bool(\"false\") should return false",
        );
        assert!(!parse_bool(""), "parse_bool(\"\") should return false");
    }

    // ---- parse_action ----

    #[test]
    fn parse_action_returns_the_actual_id_and_action_from_valid_input() {
        let args = str_args("seriesid", "42,search-missing");
        let (id, action) = parse_action(Some(&args), "seriesid").expect("valid input should parse");
        assert_eq!(
            id, 42,
            "parse_action should return the actual ID (42), not a constant, got: {id}",
        );
        assert_eq!(
            action, "search-missing",
            "parse_action should return the actual action string, got: {action}",
        );
    }

    #[test]
    fn parse_action_returns_error_when_only_one_part_is_given() {
        let args = str_args("seriesid", "42");
        let result = parse_action(Some(&args), "seriesid");
        let err = result.expect_err("a single part should be too few");
        assert!(
            err_text(&err).contains("expected:"),
            "the error should mention the expected format, got: {}",
            err_text(&err),
        );
    }

    #[test]
    fn parse_action_returns_error_when_args_is_none() {
        let result = parse_action(None, "seriesid");
        assert!(result.is_err(), "None arguments should produce an error");
    }

    // ---- download_episode_subtitle arg-count boundary (< 3) ----

    #[tokio::test]
    async fn download_episode_subtitle_with_two_parts_returns_arg_count_error() {
        let client = dead_client();
        let args = str_args("seriesid", "42,100");
        let result = download_episode_subtitle(&client, Some(&args)).await;
        let err = result.expect_err("two parts should be too few");
        assert!(
            err_text(&err).contains("expected:"),
            "the error should mention the expected format, got: {}",
            err_text(&err),
        );
    }

    #[tokio::test]
    async fn download_episode_subtitle_with_three_parts_passes_the_arg_count_check() {
        let client = dead_client();
        let args = str_args("seriesid", "42,100,en");
        let result = download_episode_subtitle(&client, Some(&args)).await;
        if let Err(blocks) = &result {
            assert!(
                !err_text(blocks).contains("expected:"),
                "three parts should pass the arg-count check, got: {}",
                err_text(blocks),
            );
        }
    }

    // ---- download_movie_subtitle arg-count boundary (< 2) ----

    #[tokio::test]
    async fn download_movie_subtitle_with_one_part_returns_arg_count_error() {
        let client = dead_client();
        let args = str_args("radarrid", "10");
        let result = download_movie_subtitle(&client, Some(&args)).await;
        let err = result.expect_err("one part should be too few");
        assert!(
            err_text(&err).contains("expected:"),
            "the error should mention the expected format, got: {}",
            err_text(&err),
        );
    }

    #[tokio::test]
    async fn download_movie_subtitle_with_two_parts_passes_the_arg_count_check() {
        let client = dead_client();
        let args = str_args("radarrid", "10,en");
        let result = download_movie_subtitle(&client, Some(&args)).await;
        if let Err(blocks) = &result {
            assert!(
                !err_text(blocks).contains("expected:"),
                "two parts should pass the arg-count check, got: {}",
                err_text(blocks),
            );
        }
    }

    // ---- delete_episode_subtitle arg-count boundary (< 6) ----

    #[tokio::test]
    async fn delete_episode_subtitle_with_five_parts_returns_arg_count_error() {
        let client = dead_client();
        let args = str_args("seriesid", "42,100,en,true,false");
        let result = delete_episode_subtitle(&client, Some(&args)).await;
        let err = result.expect_err("five parts should be too few");
        assert!(
            err_text(&err).contains("expected:"),
            "the error should mention the expected format, got: {}",
            err_text(&err),
        );
    }

    #[tokio::test]
    async fn delete_episode_subtitle_with_six_parts_passes_the_arg_count_check() {
        let client = dead_client();
        let args = str_args("seriesid", "42,100,en,true,false,/subs/ep.srt");
        let result = delete_episode_subtitle(&client, Some(&args)).await;
        if let Err(blocks) = &result {
            assert!(
                !err_text(blocks).contains("expected:"),
                "six parts should pass the arg-count check, got: {}",
                err_text(blocks),
            );
        }
    }

    // ---- delete_movie_subtitle arg-count boundary (< 5) ----

    #[tokio::test]
    async fn delete_movie_subtitle_with_four_parts_returns_arg_count_error() {
        let client = dead_client();
        let args = str_args("radarrid", "10,en,true,false");
        let result = delete_movie_subtitle(&client, Some(&args)).await;
        let err = result.expect_err("four parts should be too few");
        assert!(
            err_text(&err).contains("expected:"),
            "the error should mention the expected format, got: {}",
            err_text(&err),
        );
    }

    #[tokio::test]
    async fn delete_movie_subtitle_with_five_parts_passes_the_arg_count_check() {
        let client = dead_client();
        let args = str_args("radarrid", "10,en,true,false,/subs/movie.srt");
        let result = delete_movie_subtitle(&client, Some(&args)).await;
        if let Err(blocks) = &result {
            assert!(
                !err_text(blocks).contains("expected:"),
                "five parts should pass the arg-count check, got: {}",
                err_text(blocks),
            );
        }
    }
}
