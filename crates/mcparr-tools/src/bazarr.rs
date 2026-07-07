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
}

impl ToolHandler for BazarrTools {
    #[allow(clippy::too_many_lines)]
    fn tools(&self) -> Vec<Tool> {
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

    #[allow(clippy::too_many_lines)]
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
                DOWNLOAD_EPISODE_SUBTITLE => {
                    let raw = require_string_arg(args.as_ref(), "seriesid")?;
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
                DOWNLOAD_MOVIE_SUBTITLE => {
                    let raw = require_string_arg(args.as_ref(), "radarrid")?;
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
                DELETE_EPISODE_SUBTITLE => {
                    let raw = require_string_arg(args.as_ref(), "seriesid")?;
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
                DELETE_MOVIE_SUBTITLE => {
                    let raw = require_string_arg(args.as_ref(), "radarrid")?;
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
                SERIES_ACTION => {
                    let raw = require_string_arg(args.as_ref(), "seriesid")?;
                    let parts: Vec<&str> = raw.split(',').collect();
                    if parts.len() < 2 {
                        return Err(err_content("expected: seriesid,action"));
                    }
                    let series_id: i64 = parts[0]
                        .parse()
                        .map_err(|_| err_content("seriesid must be a number"))?;
                    let action = parts[1];
                    client
                        .series_action(series_id, action)
                        .await
                        .map_err(|e| err_content(&e))?;
                    Ok(json_content(
                        &serde_json::json!({"result": "action triggered"}),
                    ))
                }
                MOVIE_ACTION => {
                    let raw = require_string_arg(args.as_ref(), "radarrid")?;
                    let parts: Vec<&str> = raw.split(',').collect();
                    if parts.len() < 2 {
                        return Err(err_content("expected: radarrid,action"));
                    }
                    let radarr_id: i64 = parts[0]
                        .parse()
                        .map_err(|_| err_content("radarrid must be a number"))?;
                    let action = parts[1];
                    client
                        .movie_action(radarr_id, action)
                        .await
                        .map_err(|e| err_content(&e))?;
                    Ok(json_content(
                        &serde_json::json!({"result": "action triggered"}),
                    ))
                }
                RESET_PROVIDERS => crate::json_result(client.reset_providers().await),
                other => Err(err_content(&format!("unknown tool: {other}"))),
            }
        }
    }
}

/// Extract a numeric `ID` from the arguments map under the key `"seriesid"`,
/// returning an error content vector if the field is missing or not a valid
/// number.
fn require_id(
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> Result<i64, Vec<rmcp::model::Content>> {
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
